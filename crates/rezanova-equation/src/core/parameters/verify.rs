// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent evidence for a parameters outcome (port of `core/parameters/verify.ts`, W0C-1 PORT4):
//! - the proof log is the problem itself (one state, no steps);
//! - specialization: parameter samples are taken from the cases' own conditions (one parameter: every zero of every
//!   condition and a rational between and beyond them; ℂ: those zeros and generic rationals; several: the grid
//!   {0, ±1, 2, ½}ᵏ, plus one sample from a wider grid for each case the grid misses). Every sample must satisfy the
//!   conditions of exactly one case (the cases tile the parameter space), and there the case's set must equal the
//!   problem decided by slice 1 with the parameters replaced by the sample. With one parameter every case must be
//!   sampled;
//! - finally, re-deriving gives the same canonical case tree.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divides, rational_to_primitive};
use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, sign_at_real};
use crate::core::decision::rational_form::{CPoly, ExactPoly, LeafPoly, Recognition, exact_polynomial, rational_form};
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::zeros_of;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res, Stop};
use crate::core::parameters::mpoly::fraction_of;
use crate::core::parameters::solve::decide_parametric_problem;
use crate::core::parameters::specialize::{Specialized, canonical, decide_at, instantiate};
use crate::core::periodic::rectangular::complex_bounds;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::{START_BITS, real_sign};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, Interval, Point, PointValue, SolutionSet, assert_outcome, compare_values,
    finite_set, normalize_set, set_key, value_expression,
};
use crate::core::representation::transform::verify_proof_log;

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

/// Parameter values.
pub type Values = BTreeMap<String, ExprId>;

/// A re-derivation of the problem.
pub type Rederive<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem) -> Res<EquationOutcome> + 'a;

/// The cases of a decided outcome.
pub fn cases_of(outcome: &EquationOutcome, targets: &[String]) -> Res<Vec<Case>> {
    Ok(match outcome {
        EquationOutcome::Empty { .. } => vec![Case {
            conditions: Vec::new(),
            set: finite_set(targets, Vec::new())?,
        }],
        EquationOutcome::Solved { set, .. } => match set {
            SolutionSet::CaseTree(cases) => cases.clone(),
            other => vec![Case {
                conditions: Vec::new(),
                set: other.clone(),
            }],
        },
        _ => Vec::new(),
    })
}

/// The verifier with the slice's own re-derivation (`verifyParametricOutcome`).
pub fn verify_parametric_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    let mut rederive = |s: &mut ExpressionStore, p: &RelationProblem| decide_parametric_problem(s, p);
    verify_parametric_outcome_with(store, problem, outcome, &mut rederive)
}

/// `verifyParametricOutcome` with a given re-derivation.
pub fn verify_parametric_outcome_with(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    rederive: &mut Rederive,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let proof = match outcome {
        EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } => proof,
        _ => return Ok(Evidence::Proven),
    };
    let domain = problem.domain;
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    let report = verify_proof_log(store, proof, &[])?;
    if report.leaves.len() != 1 || report.leaves[0] != problem.hash {
        return fail("a parameters proof is the problem itself");
    }
    let cases = cases_of(outcome, &problem.targets)?;
    let mut hit = BTreeSet::new();
    for sample in samples(store, problem, &cases)? {
        store.ctx.tick(1)?;
        let mut matching = Vec::new();
        for (i, c) in cases.iter().enumerate() {
            if all_hold(store, &c.conditions, &sample, domain)? {
                matching.push(i);
            }
        }
        if matching.len() != 1 {
            return fail(if matching.is_empty() {
                "no case covers a sample"
            } else {
                "cases overlap at a sample"
            });
        }
        hit.insert(matching[0]);
        let decided = match decide_at(store, problem, &sample)? {
            Specialized::Refused(_) => return no_method("a sample is not decidable"),
            Specialized::Set(s) => s,
        };
        let claimed = instantiate(store, &cases[matching[0]].set, &sample, domain)?;
        let ok = match claimed {
            None => false,
            Some(claimed) => {
                let c = canonical(store, &decided, domain)?;
                same_set(store, &claimed, &c)?
            }
        };
        if !ok {
            return fail("a case set differs from the decision at a sample");
        }
    }
    // One parameter: every case whose conditions are polynomial has a sample (cells are never empty).
    if problem.parameters.len() == 1 {
        let p = &problem.parameters[0];
        for (i, c) in cases.iter().enumerate() {
            if hit.contains(&i) {
                continue;
            }
            let mut all = true;
            for k in &c.conditions {
                if !polynomial_in(store, k, p)? {
                    all = false;
                    break;
                }
            }
            if all {
                return no_method("a case is never sampled");
            }
        }
    }
    let again = rederive(store, problem)?;
    if let EquationOutcome::Resource(stop) = again {
        // The budget ran out while re-deriving: the typed stop, never a claim that the outcomes differ.
        return Err(EqError {
            code: Code::Resource(stop),
            reason: match stop {
                Stop::Work => "stopped: work",
                Stop::Allocation => "stopped: allocation",
            },
        });
    }
    if again.kind() != outcome.kind() {
        return fail("re-derivation gives a different outcome");
    }
    if let (EquationOutcome::Solved { set: a, .. }, EquationOutcome::Solved { set: b, .. }) = (outcome, &again) {
        let na = normalize_set(store, a, domain)?;
        let ka = set_key(store, &na)?;
        let nb = normalize_set(store, b, domain)?;
        if ka != set_key(store, &nb)? {
            return fail("case tree differs from the re-derived tree");
        }
    }
    Ok(Evidence::Tested)
}

fn all_hold(store: &mut ExpressionStore, conditions: &[Condition], values: &Values, domain: Domain) -> Res<bool> {
    for k in conditions {
        if !condition_holds(store, k, values, domain)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The set of the one case whose conditions hold at the given parameter values, instantiated there (`caseAt`).
pub fn case_at(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
    values: &Values,
) -> Res<Option<SolutionSet>> {
    let cases = match set {
        SolutionSet::CaseTree(cases) => cases.clone(),
        other => vec![Case {
            conditions: Vec::new(),
            set: other.clone(),
        }],
    };
    let mut matching = Vec::new();
    for c in &cases {
        if all_hold(store, &c.conditions, values, problem.domain)? {
            matching.push(c);
        }
    }
    if matching.len() != 1 {
        return fail("expected exactly one matching case");
    }
    instantiate(store, &matching[0].set, values, problem.domain)
}

/// A sign, or "non-real" (TypeScript's NaN).
type Sign = Option<i32>;

fn holds(kind: ConditionKind, sign: Sign) -> bool {
    match kind {
        ConditionKind::Equal => sign == Some(0),
        ConditionKind::Nonzero | ConditionKind::NotEqual => sign != Some(0),
        ConditionKind::Positive => sign.is_some_and(|s| s > 0),
        ConditionKind::Nonnegative => sign.is_some_and(|s| s >= 0),
        ConditionKind::InDomain => true,
    }
}

/// Whether a condition holds at parameter values: exactly, or by certified sign for transcendental values over ℝ
/// (`conditionHolds`).
pub fn condition_holds(store: &mut ExpressionStore, c: &Condition, values: &Values, domain: Domain) -> Res<bool> {
    if c.kind == ConditionKind::InDomain {
        return Ok(true);
    }
    let raw = match c.other {
        Some(o) => store.sub(c.expr, o)?,
        None => c.expr,
    };
    let real = matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative) || domain == Domain::Real;
    if let Some(at_root) = sign_at_algebraic_sample(store, raw, values, real)? {
        return Ok(holds(c.kind, at_root));
    }
    let e = store.substitute(raw, values)?;
    // A certified enclosure that excludes 0 settles the sign without exact arithmetic; equal values cancel by
    // structure or reach the exact evaluation below.
    if store.free_symbols(&[e])?.is_empty() {
        if real {
            if let Enclosed::Bounds(b) = enclose(store, e, START_BITS * 2)?
                && (b.lo.num.is_positive() || b.hi.num.is_negative())
            {
                return Ok(holds(c.kind, Some(if b.lo.num.is_positive() { 1 } else { -1 })));
            }
        } else if let Some((re, im)) = complex_bounds(store, e, START_BITS * 2)?
            && (re.lo.num.is_positive()
                || re.hi.num.is_negative()
                || im.lo.num.is_positive()
                || im.hi.num.is_negative())
        {
            return Ok(holds(c.kind, None));
        }
    }
    let ed = if real { EvaluationDomain::Real } else { domain };
    let sign: Sign = match evaluate_exact(store, e, ed)? {
        Evaluation::Exact(ExactValue::Algebraic(RootOf::Complex(_))) => None,
        Evaluation::Exact(v) => {
            let zero = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
            Some(
                match compare_values(store, &PointValue::from(v), &PointValue::Rational(zero))? {
                    Ordering::Less => -1,
                    Ordering::Equal => 0,
                    Ordering::Greater => 1,
                },
            )
        }
        Evaluation::NotExact(NotExactReason::Transcendental, _) if real => Some(i32::from(real_sign(store, e)?)),
        Evaluation::Undefined(_) => return Ok(false),
        _ => return no_method("a condition is not evaluable at a sample"),
    };
    Ok(holds(c.kind, sign))
}

/// The sign of a condition n(p)/d(p) with rational coefficients at one parameter p = α, α an algebraic sample, by
/// arithmetic modulo α's minimal polynomial (`signAtAlgebraicSample`): `Some(None)` for a nonzero value at a non-real
/// α, `None` when not of this form.
fn sign_at_algebraic_sample(
    store: &mut ExpressionStore,
    raw: ExprId,
    values: &Values,
    real: bool,
) -> Res<Option<Sign>> {
    let free = store.free_symbols(&[raw])?;
    if free.len() != 1 {
        return Ok(None);
    }
    let Some(&value) = values.get(&free[0]) else {
        return Ok(None);
    };
    let ed = if real {
        EvaluationDomain::Real
    } else {
        EvaluationDomain::Complex
    };
    let Evaluation::Exact(ExactValue::Algebraic(root)) = evaluate_exact(store, value, ed)? else {
        return Ok(None);
    };
    let Recognition::Form(form) = rational_form(store, raw, &free[0])? else {
        return Ok(None);
    };
    let (CPoly::Q(nc), CPoly::Q(dc)) = (&form.num, &form.den) else {
        return Ok(None);
    };
    let ctx = &mut store.ctx;
    let n = poly::make::<QQ>(ctx, nc.clone())?;
    let d = poly::make::<QQ>(ctx, dc.clone())?;
    match &root {
        RootOf::Real(r) => {
            let sd = sign_at_real(ctx, &d, r)?;
            if sd == 0 {
                return Ok(None);
            }
            Ok(Some(Some(sign_at_real(ctx, &n, r)? * sd)))
        }
        RootOf::Complex(c) => {
            let mut vanishes = |g: &[crate::core::algebra::rational::Rational]| -> Res<bool> {
                ctx.tick(1)?;
                if g.is_empty() {
                    return Ok(true);
                }
                let (_, primitive) = rational_to_primitive(ctx, g)?;
                divides::<ZZ>(ctx, &c.poly, &primitive)
            };
            if vanishes(&d)? {
                return Ok(None);
            }
            if vanishes(&n)? {
                return Ok(Some(Some(0)));
            }
            Ok(if real { None } else { Some(None) })
        }
    }
}

fn polynomial_in(store: &mut ExpressionStore, c: &Condition, p: &str) -> Res<bool> {
    if c.kind == ConditionKind::InDomain {
        return Ok(true);
    }
    let e = match c.other {
        Some(o) => store.sub(c.expr, o)?,
        None => c.expr,
    };
    let Recognition::Form(form) = rational_form(store, e, p)? else {
        return Ok(false);
    };
    Ok(matches!(
        exact_polynomial(store, &form.num, EvaluationDomain::Complex)?,
        ExactPoly::Ok(_)
    ))
}

/// Equality of two canonical sets by value: the same kind and shape, and every value equal by exact comparison
/// (`sameSet`).
pub fn same_set(store: &mut ExpressionStore, a: &SolutionSet, b: &SolutionSet) -> Res<bool> {
    if set_key(store, a)? == set_key(store, b)? {
        return Ok(true);
    }
    fn eq(store: &mut ExpressionStore, x: &PointValue, y: &PointValue) -> Res<bool> {
        Ok(compare_values(store, x, y)? == Ordering::Equal)
    }
    fn end(store: &mut ExpressionStore, x: &Endpoint, y: &Endpoint) -> Res<bool> {
        match (x, y) {
            (Endpoint::Infinity(s), Endpoint::Infinity(t)) => Ok(s == t),
            (Endpoint::Infinity(_), _) | (_, Endpoint::Infinity(_)) => Ok(false),
            (Endpoint::Value(u), Endpoint::Value(v)) => eq(store, u, v),
        }
    }
    fn iv(store: &mut ExpressionStore, x: &Interval, y: &Interval) -> Res<bool> {
        Ok(x.lo_closed == y.lo_closed
            && x.hi_closed == y.hi_closed
            && end(store, &x.lo, &y.lo)?
            && end(store, &x.hi, &y.hi)?)
    }
    fn point(store: &mut ExpressionStore, x: &Point, y: &Point) -> Res<bool> {
        if x.len() != y.len() {
            return Ok(false);
        }
        for (u, v) in x.iter().zip(y) {
            if !eq(store, u, v)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    fn matched<T>(
        store: &mut ExpressionStore,
        xs: &[T],
        ys: &[T],
        same: &mut dyn FnMut(&mut ExpressionStore, &T, &T) -> Res<bool>,
    ) -> Res<bool> {
        if xs.len() != ys.len() {
            return Ok(false);
        }
        let mut used = BTreeSet::new();
        for x in xs {
            let mut found = None;
            for (k, y) in ys.iter().enumerate() {
                if !used.contains(&k) && same(store, x, y)? {
                    found = Some(k);
                    break;
                }
            }
            let Some(j) = found else {
                return Ok(false);
            };
            used.insert(j);
        }
        Ok(true)
    }
    match (a, b) {
        (SolutionSet::Finite { points: x, .. }, SolutionSet::Finite { points: y, .. }) => {
            matched(store, x, y, &mut point)
        }
        (SolutionSet::Cofinite { except: x, .. }, SolutionSet::Cofinite { except: y, .. }) => {
            matched(store, x, y, &mut point)
        }
        (SolutionSet::Intervals { intervals: x, .. }, SolutionSet::Intervals { intervals: y, .. }) => {
            matched(store, x, y, &mut iv)
        }
        (SolutionSet::PeriodicSet(x), SolutionSet::PeriodicSet(y)) => Ok(eq(store, &x.period, &y.period)?
            && iv(store, &x.range, &y.range)?
            && matched(store, &x.components, &y.components, &mut iv)?),
        (SolutionSet::Union(x), SolutionSet::Union(y)) => matched(store, x, y, &mut |s, u, v| same_set(s, u, v)),
        (
            SolutionSet::Parametric {
                variables: va,
                values: xa,
                free_parameters: fa,
                constraints: ca,
            },
            SolutionSet::Parametric {
                variables: vb,
                values: xb,
                free_parameters: fb,
                constraints: cb,
            },
        ) => {
            // Same free targets, and every coordinate and constraint equal as rational functions of them.
            if va.join(",") != vb.join(",") || fa.join(",") != fb.join(",") {
                return Ok(false);
            }
            let zero_diff = |store: &mut ExpressionStore, u: ExprId, v: ExprId| -> Res<bool> {
                let d = store.sub(u, v)?;
                Ok(match fraction_of(store, d, fa)? {
                    Some(f) => f.num.terms.is_empty(),
                    None => u == v,
                })
            };
            for (i, v) in xa.iter().enumerate() {
                if !zero_diff(store, *v, xb[i])? {
                    return Ok(false);
                }
            }
            let mut cond = |store: &mut ExpressionStore, c: &Condition, d: &Condition| -> Res<bool> {
                if c.kind != d.kind {
                    return Ok(false);
                }
                if zero_diff(store, c.expr, d.expr)? {
                    return Ok(true);
                }
                if matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative) {
                    return Ok(false);
                }
                let n = store.neg(d.expr)?;
                zero_diff(store, c.expr, n)
            };
            matched(store, ca, cb, &mut cond)
        }
        _ => Ok(false),
    }
}

const GRID: [(i64, i64); 7] = [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (3, 1)];
const SMALL: [(i64, i64); 5] = [(0, 1), (1, 1), (-1, 1), (2, 1), (1, 2)];

fn tuple_at(store: &mut ExpressionStore, ps: &[String], t: &[usize], grid: &[(i64, i64)]) -> Res<Values> {
    let mut out = Values::new();
    for (j, p) in ps.iter().enumerate() {
        let (n, d) = grid[t[j]];
        let q = rational(&mut store.ctx, BigInt::from(n), BigInt::from(d))?;
        out.insert(p.clone(), store.number(q)?);
    }
    Ok(out)
}

fn enumerate(store: &mut ExpressionStore, k: usize, size: usize, max: usize) -> Res<Vec<Vec<usize>>> {
    let total = (size as u64).saturating_pow(k as u32);
    let mut all: Vec<Vec<usize>> = Vec::new();
    let mut i: u64 = 0;
    while i < total && all.len() < max {
        store.ctx.tick(1)?;
        let mut t = Vec::with_capacity(k);
        let mut r = i;
        for _ in 0..k {
            t.push((r % size as u64) as usize);
            r /= size as u64;
        }
        all.push(t);
        i += 1;
    }
    all.sort_by_key(|t| t.iter().sum::<usize>());
    Ok(all)
}

fn samples(store: &mut ExpressionStore, problem: &RelationProblem, cases: &[Case]) -> Res<Vec<Values>> {
    let ps = &problem.parameters;
    if ps.len() == 1 {
        let p = &ps[0];
        let mut zeros: Vec<ExactValue> = Vec::new();
        // Zeros of the polynomial conditions; a transcendental condition (from an x-free kernel relation) adds none.
        for c in cases.iter().flat_map(|k| k.conditions.iter()) {
            if c.kind == ConditionKind::InDomain || !polynomial_in(store, c, p)? {
                continue;
            }
            let e = match c.other {
                Some(o) => store.sub(c.expr, o)?,
                None => c.expr,
            };
            let Recognition::Form(form) = rational_form(store, e, p)? else {
                continue;
            };
            if let ExactPoly::Ok(leaf) = exact_polynomial(store, &form.num, problem.domain)? {
                let len = match &leaf {
                    LeafPoly::Rational(c) => c.len(),
                    LeafPoly::Algebraic(c) => c.len(),
                };
                if len > 1 {
                    zeros.extend(zeros_of(store, &leaf, problem.domain)?);
                }
            }
        }
        let at = |e: ExprId| Values::from([(p.clone(), e)]);
        let mut generic = Vec::with_capacity(GRID.len());
        for (n, d) in GRID {
            let q = rational(&mut store.ctx, BigInt::from(n), BigInt::from(d))?;
            generic.push(store.number(q)?);
        }
        if problem.domain == Domain::Complex {
            let mut out = Vec::with_capacity(zeros.len() + generic.len());
            for z in &zeros {
                out.push(at(value_expression(store, &PointValue::from(z.clone()))?));
            }
            out.extend(generic.iter().map(|g| at(*g)));
            return Ok(out);
        }
        let distinct = sorted_distinct(store, &zeros)?;
        let mut cells = Vec::new();
        for piece in pieces(store, &distinct)? {
            cells.push(at(match piece {
                Piece::Open(sample) => store.number(sample)?,
                Piece::Point(v) => value_expression(store, &PointValue::from(v))?,
            }));
        }
        let mut all_polynomial = true;
        'cases: for k in cases {
            for c in &k.conditions {
                if !polynomial_in(store, c, p)? {
                    all_polynomial = false;
                    break 'cases;
                }
            }
        }
        if !all_polynomial {
            cells.extend(generic.iter().map(|g| at(*g)));
        }
        return Ok(cells);
    }
    // Several parameters: the grid {0, ±1, 2, ½}ᵏ in order of total index (all of it up to k = 3, otherwise the
    // first 512), then, for each case none of those satisfies, the first tuple of the wider grid that does.
    let k = ps.len();
    let limit = if k <= 3 { SMALL.len().pow(k as u32) } else { 512 };
    let mut out = Vec::new();
    for t in enumerate(store, k, SMALL.len(), 4 * limit)?.into_iter().take(limit) {
        out.push(tuple_at(store, ps, &t, &SMALL)?);
    }
    let wide_limit = if k <= 3 { GRID.len().pow(k as u32) } else { 512 };
    let mut wide: Option<Vec<Values>> = None;
    for c in cases {
        let mut covered = false;
        for v in &out {
            if all_hold(store, &c.conditions, v, problem.domain)? {
                covered = true;
                break;
            }
        }
        if covered {
            continue;
        }
        if wide.is_none() {
            let mut w = Vec::new();
            for t in enumerate(store, k, GRID.len(), 4 * wide_limit)?
                .into_iter()
                .take(wide_limit)
            {
                w.push(tuple_at(store, ps, &t, &GRID)?);
            }
            wide = Some(w);
        }
        let mut found = None;
        for v in wide.as_ref().expect("built") {
            if all_hold(store, &c.conditions, v, problem.domain)? {
                found = Some(v.clone());
                break;
            }
        }
        if let Some(v) = found {
            out.push(v);
        }
    }
    Ok(out)
}
