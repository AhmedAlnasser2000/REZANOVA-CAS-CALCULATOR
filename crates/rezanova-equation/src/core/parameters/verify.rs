// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent evidence for a parameters outcome (port of `core/parameters/verify.ts`, W0C-1 PORT4):
//! - the proof log is the problem itself (one state, no steps);
//! - a proof (EQUATION-CHECK1 part 3): the cases cover every value of the parameters once (`cover_cases.rs`), and each
//!   is right wherever its conditions hold (`prove_case.rs`);
//! - where that is not reached, specialization: parameter samples are taken from the cases' own conditions (one
//!   parameter: every zero of every condition and a rational between and beyond them; ℂ: those zeros and generic
//!   rationals; several: the grid {0, ±1, 2, ½}ᵏ, plus an exact example from the prover for each case the grid
//!   misses). Every sample must satisfy the conditions of a case, and of no two with different sets, and there the
//!   case's set must equal the problem decided by slice 1 with the parameters replaced by the sample. Every case that
//!   can hold must be proven or sampled. Finally, re-deriving gives the same canonical case tree.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divides, rational_to_primitive};
use crate::core::algebra::rational::rational;
use crate::core::algebraic::root_of::{RootOf, sign_at_real};
use crate::core::cad::prove_region::prove as prove_region;
use crate::core::decision::rational_form::{CPoly, ExactPoly, LeafPoly, Recognition, exact_polynomial, rational_form};
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::zeros_of;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res, Stop};
use crate::core::parameters::cover_cases::{Coverage, covers};
use crate::core::parameters::mpoly::fraction_of;
use crate::core::parameters::prove_case::{Shape, prove, shape_of};
use crate::core::parameters::prover::{Held, look_inside, written};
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
    let keys = keys_of(store, &cases, domain)?;
    let covered = cover_once(store, &cases, &keys, domain)?;
    let mut right = match shape_of(store, problem)? {
        Some(shape) => right_cases(store, problem, &shape, &cases)?,
        None => BTreeSet::new(),
    };
    if covered && right.len() == cases.len() {
        return Ok(Evidence::Proven);
    }
    // Polynomial rows over ℝ, of any degree: cell by cell (EQUATION-CHECK1 part 4).
    let claimed = match outcome {
        EquationOutcome::Solved { set, .. } => set.clone(),
        _ => finite_set(&problem.targets, Vec::new())?,
    };
    if problem.parameters.len() <= REGION_LETTERS && prove_region(store, problem, &claimed)? {
        return Ok(Evidence::Proven);
    }
    let checker = Checker {
        problem,
        cases: &cases,
        keys: &keys,
    };
    for sample in samples(store, problem, &cases)? {
        right.extend(checker.agrees_at(store, &sample)?);
    }
    checker.other_cases(store, &mut right)?;
    same_again(store, problem, outcome, rederive)?;
    Ok(Evidence::Tested)
}

/// Whether the exact method gives the same answer when it runs again.
pub(super) fn same_again(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    rederive: &mut Rederive,
) -> Res<()> {
    let domain = problem.domain;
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
        return fail("the exact method differs from the answer when it runs again");
    }
    if let (EquationOutcome::Solved { set: a, .. }, EquationOutcome::Solved { set: b, .. }) = (outcome, &again) {
        let na = normalize_set(store, a, domain)?;
        let ka = set_key(store, &na)?;
        let nb = normalize_set(store, b, domain)?;
        if ka != set_key(store, &nb)? {
            return fail("the list of cases differs from the one the exact method gives when it runs again");
        }
    }
    Ok(())
}

/// The test of cases that are not all of the problem's, at exact values of the letters inside each (W3a task 4: around
/// the constants that some letters stand for).
pub(super) fn tested_inside(store: &mut ExpressionStore, problem: &RelationProblem, cases: &[Case]) -> Res<()> {
    let keys = keys_of(store, cases, problem.domain)?;
    let checker = Checker {
        problem,
        cases,
        keys: &keys,
    };
    checker.other_cases(store, &mut BTreeSet::new())
}

/// The test of an answer's cases at one sample each, found by the caller; a case without one cannot hold (W3a task 4).
pub(super) fn agrees_at_each(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: &[Case],
    samples: Vec<Option<Values>>,
) -> Res<()> {
    let keys = keys_of(store, cases, problem.domain)?;
    let checker = Checker {
        problem,
        cases,
        keys: &keys,
    };
    for (i, sample) in samples.into_iter().enumerate() {
        let Some(sample) = sample else {
            continue;
        };
        if !checker.agrees_at(store, &sample)?.contains(&i) {
            return no_method("no exact value of the letters was found inside a case");
        }
    }
    Ok(())
}

const NO_CASE: &str = "no case covers these values";
const TWO_CASES: &str = "two cases with different answers hold for these values";

/// The most parameters a problem of this route may have for the cell-by-cell proof, whose cells grow very fast with
/// them.
const REGION_LETTERS: usize = 3;

/// The work the proof that the cases cover everything may take, and the proofs of all the cases together.
const COVER_CAP: u64 = 20_000_000;
const CASES_CAP: u64 = 20_000_000;

/// A contradiction at these exact values.
fn refuted<T>(store: &mut ExpressionStore, values: &Values, reason: &'static str) -> Res<T> {
    let text = written(store, values)?;
    store.ctx.refute(text);
    fail(reason)
}

/// The keys of the cases' sets: equal keys, equal sets.
fn keys_of(store: &mut ExpressionStore, cases: &[Case], domain: Domain) -> Res<Vec<String>> {
    let mut keys = Vec::with_capacity(cases.len());
    for c in cases {
        let set = normalize_set(store, &c.set, domain)?;
        keys.push(set_key(store, &set)?);
    }
    Ok(keys)
}

/// Whether the cases are proven to cover every value of the parameters once; exact values that say otherwise are a
/// failure.
fn cover_once(store: &mut ExpressionStore, cases: &[Case], keys: &[String], domain: Domain) -> Res<bool> {
    match store.capped(COVER_CAP, |s| covers(s, cases, keys, domain))? {
        Some(Coverage::Gap(values)) => refuted(store, &values, NO_CASE),
        Some(Coverage::Overlap(values)) => refuted(store, &values, TWO_CASES),
        Some(Coverage::Proven) => Ok(true),
        Some(Coverage::Open) | None => Ok(false),
    }
}

/// The cases proven right wherever their conditions hold.
fn right_cases(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    shape: &Shape,
    cases: &[Case],
) -> Res<BTreeSet<usize>> {
    let mut right = BTreeSet::new();
    let start = store.ctx.usage().0;
    for (i, c) in cases.iter().enumerate() {
        let left = CASES_CAP.saturating_sub(store.ctx.usage().0 - start);
        if store.capped(left, |s| prove(s, problem, shape, c))? == Some(true) {
            right.insert(i);
        }
    }
    Ok(right)
}

/// Whether an answer in one unknown with parameters is proven as a list of cases, whichever route gave it.
pub fn proven_as_cases(store: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome) -> Res<bool> {
    if problem.targets.len() != 1 || problem.parameters.is_empty() {
        return Ok(false);
    }
    let Some(shape) = shape_of(store, problem)? else {
        return Ok(false);
    };
    let cases = cases_of(outcome, &problem.targets)?;
    let keys = keys_of(store, &cases, problem.domain)?;
    Ok(cover_once(store, &cases, &keys, problem.domain)?
        && right_cases(store, problem, &shape, &cases)?.len() == cases.len())
}

struct Checker<'a> {
    problem: &'a RelationProblem,
    cases: &'a [Case],
    keys: &'a [String],
}

impl Checker<'_> {
    /// The cases that hold at `sample`, whose set there is the problem's own: decided with these values in place of
    /// the parameters.
    fn agrees_at(&self, store: &mut ExpressionStore, sample: &Values) -> Res<Vec<usize>> {
        let domain = self.problem.domain;
        store.ctx.tick(1)?;
        let mut matching = Vec::new();
        for (i, c) in self.cases.iter().enumerate() {
            if all_hold(store, &c.conditions, sample, domain)? {
                matching.push(i);
            }
        }
        let Some(&first) = matching.first() else {
            return refuted(store, sample, NO_CASE);
        };
        if matching.iter().any(|&i| self.keys[i] != self.keys[first]) {
            return refuted(store, sample, TWO_CASES);
        }
        let decided = match decide_at(store, self.problem, sample)? {
            Specialized::Refused(_) => return no_method("the problem could not be decided at a test value"),
            Specialized::Set(s) => s,
        };
        let same = match instantiate(store, &self.cases[first].set, sample, domain)? {
            None => false,
            Some(claimed) => {
                let c = canonical(store, &decided, domain)?;
                same_set(store, &claimed, &c)?
            }
        };
        if !same {
            return refuted(
                store,
                sample,
                "the answer for these values is not the solution of the rows",
            );
        }
        Ok(matching)
    }

    /// The parameters that `values` leaves free: different values, so that no two solutions meet.
    fn with_free_letters(&self, store: &mut ExpressionStore, mut values: Values) -> Res<Values> {
        for (k, p) in self.problem.parameters.iter().enumerate() {
            if !values.contains_key(p) {
                values.insert(p.clone(), store.integer(k as u64 + 2)?);
            }
        }
        Ok(values)
    }

    /// The cases not in `right` that can hold, each at exact values of the letters where it does.
    fn other_cases(&self, store: &mut ExpressionStore, right: &mut BTreeSet<usize>) -> Res<()> {
        for (i, c) in self.cases.iter().enumerate() {
            if right.contains(&i) {
                continue;
            }
            match look_inside(store, &c.conditions, self.problem.domain)? {
                Held::Never => {}
                Held::At(values) => {
                    let values = self.with_free_letters(store, values)?;
                    right.extend(self.agrees_at(store, &values)?);
                }
                Held::Unknown => {
                    store.ctx.refute(format!("case {}", i + 1));
                    return no_method("no exact value of the letters was found inside a case");
                }
            }
        }
        Ok(())
    }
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
            match enclose(store, e, START_BITS * 2)? {
                Enclosed::Bounds(b) if b.lo.num.is_positive() || b.hi.num.is_negative() => {
                    return Ok(holds(c.kind, Some(if b.lo.num.is_positive() { 1 } else { -1 })));
                }
                // No value, such as arccos(5): nothing holds of it.
                Enclosed::Undefined(_) => return Ok(false),
                _ => {}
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
        _ => return no_method("a condition could not be decided at a test value"),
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
    // first 512).
    let k = ps.len();
    let limit = if k <= 3 { SMALL.len().pow(k as u32) } else { 512 };
    let mut out = Vec::new();
    for t in enumerate(store, k, SMALL.len(), 4 * limit)?.into_iter().take(limit) {
        out.push(tuple_at(store, ps, &t, &SMALL)?);
    }
    Ok(out)
}
