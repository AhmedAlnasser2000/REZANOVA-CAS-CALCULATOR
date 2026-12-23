// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Assumptions (port of `core/parameters/assume.ts`; PORT2b ported the path without assumptions, W0C-1 PORT4 the
//! rest): relations on the parameters only, entered beside a problem (a > 0 beside x² = a).
//!
//! The problem is decided without them; then every case whose conditions cannot hold together with the assumptions is
//! dropped, and every case condition the assumptions imply is removed. Decisions are exact:
//! - conditions on one parameter p (rational in p, exact coefficients) are decided by cells: every real zero of a
//!   numerator or denominator, and a rational in every gap and beyond (over ℂ: every zero and one generic rational);
//! - a condition on several parameters whose expression is c·∏ pᵢ^eᵢ is decided from the signs each pᵢ can take;
//! - conditions coupling several parameters (over ℝ, polynomial) by a partial cylindrical decomposition.
//!
//! Anything else is kept as it is (still true, possibly vacuous), and the result is marked incomplete.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::feasible::conditions_satisfiable;
use crate::core::decision::rational_form::{ExactPoly, LeafPoly, Recognition, exact_polynomial, rational_form};
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::decision::univariate::zeros_of;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::solve::simplify_cases;
use crate::core::parameters::tidy::tidy_conditions;
use crate::core::parameters::verify::{cases_of, condition_holds};
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, Relation, RelationProblem, condition_key, condition_negation,
};
use crate::core::representation::solution_set::{
    Case, EquationOutcome, PointValue, SolutionSet, compare_values, normalize_set, set_key, value_expression, value_key,
};

/// An outcome with assumptions applied, and whether every decision was exact.
pub struct AssumedOutcome {
    /// The outcome.
    pub outcome: EquationOutcome,
    /// Whether nothing was left undecided.
    pub complete: bool,
}

fn expr_of(store: &mut ExpressionStore, c: &Condition) -> Res<ExprId> {
    match c.other {
        Some(o) => store.sub(c.expr, o),
        None => Ok(c.expr),
    }
}

fn free(store: &mut ExpressionStore, c: &Condition) -> Res<Vec<String>> {
    let e = expr_of(store, c)?;
    store.free_symbols(&[e])
}

/// An assumption as a condition (canonical relations are eq, ne, lt and le) (`assumptionCondition`).
pub fn assumption_condition(store: &mut ExpressionStore, r: &Relation) -> Res<Condition> {
    Ok(match r.op {
        Op::Eq => Condition::binary(ConditionKind::Equal, r.lhs, r.rhs),
        Op::Ne => Condition::binary(ConditionKind::NotEqual, r.lhs, r.rhs),
        Op::Lt => Condition::unary(ConditionKind::Positive, store.sub(r.rhs, r.lhs)?),
        Op::Le => Condition::unary(ConditionKind::Nonnegative, store.sub(r.rhs, r.lhs)?),
        Op::Gt => Condition::unary(ConditionKind::Positive, store.sub(r.lhs, r.rhs)?),
        Op::Ge => Condition::unary(ConditionKind::Nonnegative, store.sub(r.lhs, r.rhs)?),
    })
}

/// Sample values of one parameter at which every condition's sign pattern occurs; `None` when not decidable here
/// (`parameterSamples`).
pub fn parameter_samples(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    p: &str,
    domain: Domain,
) -> Res<Option<Vec<ExprId>>> {
    let mut critical: Vec<ExactValue> = Vec::new();
    for c in conditions {
        store.ctx.tick(1)?;
        if c.kind == ConditionKind::InDomain {
            return Ok(None);
        }
        let e = expr_of(store, c)?;
        let Recognition::Form(form) = rational_form(store, e, p)? else {
            return Ok(None);
        };
        for part in [&form.num, &form.den] {
            let ExactPoly::Ok(leaf) = exact_polynomial(store, part, domain)? else {
                return Ok(None);
            };
            let zero = match &leaf {
                LeafPoly::Rational(c) => c.is_empty(),
                LeafPoly::Algebraic(c) => c.is_empty(),
            };
            if !zero {
                critical.extend(zeros_of(store, &leaf, domain)?);
            }
        }
    }
    if domain == Domain::Real {
        let distinct = sorted_distinct(store, &critical)?;
        let mut out = Vec::new();
        for x in pieces(store, &distinct)? {
            out.push(match x {
                Piece::Open(sample) => store.number(sample)?,
                Piece::Point(v) => value_expression(store, &PointValue::from(v))?,
            });
        }
        return Ok(Some(out));
    }
    let mut distinct: InsertionMap<String, ExactValue> = InsertionMap::new();
    for v in critical {
        let k = value_key(store, &PointValue::from(v.clone()))?;
        distinct.insert(k, v);
    }
    let values: Vec<ExactValue> = distinct.into_entries().into_iter().map(|(_, v)| v).collect();
    let mut n: i64 = 0;
    let mut t = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
    // One generic rational: not a zero of anything above (there are finitely many).
    loop {
        let mut hit = false;
        for v in &values {
            if compare_values(store, &PointValue::from(v.clone()), &PointValue::Rational(t.clone()))? == Ordering::Equal
            {
                hit = true;
                break;
            }
        }
        if !hit {
            break;
        }
        n += 1;
        let k = if n % 2 == 1 { (n + 1) / 2 } else { -n / 2 };
        t = rational(&mut store.ctx, BigInt::from(k), BigInt::ONE)?;
    }
    let mut out = Vec::with_capacity(values.len() + 1);
    for v in values {
        out.push(value_expression(store, &PointValue::from(v))?);
    }
    out.push(store.number(t)?);
    Ok(Some(out))
}

/// Whether the conditions can hold together; `None` when not decidable here (`satisfiable`).
pub fn satisfiable(store: &mut ExpressionStore, conditions: &[Condition], domain: Domain) -> Res<Option<bool>> {
    let mut exprs = Vec::with_capacity(conditions.len());
    for c in conditions {
        exprs.push(expr_of(store, c)?);
    }
    let params = store.free_symbols(&exprs)?;
    if params.len() > 1 {
        return if domain == Domain::Real {
            conditions_satisfiable(store, conditions)
        } else {
            Ok(None)
        };
    }
    let p = params.first().cloned().unwrap_or_else(|| "_".to_string());
    let Some(samples) = parameter_samples(store, conditions, &p, domain)? else {
        return Ok(None);
    };
    for e in samples {
        let values = BTreeMap::from([(p.clone(), e)]);
        let mut all = true;
        for c in conditions {
            if !condition_holds(store, c, &values, domain)? {
                all = false;
                break;
            }
        }
        if all {
            return Ok(Some(true));
        }
    }
    Ok(Some(false))
}

/// c·∏ pᵢ^eᵢ with integer eᵢ ≠ 0: the sign of c and the powers, or `None` (`monomial`).
fn monomial(store: &ExpressionStore, id: ExprId) -> Option<(i32, Vec<(String, BigInt)>)> {
    let factors = match store.node(id) {
        Node::Mul(args) => args.clone(),
        _ => vec![id],
    };
    let mut sign = 1;
    let mut powers = Vec::new();
    for f in factors {
        if let Some(q) = store.number_value(f) {
            if q.num.is_zero() {
                return None;
            }
            sign *= if q.num.is_negative() { -1 } else { 1 };
            continue;
        }
        match store.node(f) {
            Node::Symbol(name) => powers.push((name.clone(), BigInt::ONE)),
            Node::Pow { base, exponent } => {
                let Node::Symbol(name) = store.node(*base) else {
                    return None;
                };
                let e = store.number_value(*exponent)?;
                if !e.den.is_one() || e.num.is_zero() {
                    return None;
                }
                powers.push((name.clone(), e.num.clone()));
            }
            _ => return None,
        }
    }
    Some((sign, powers))
}

/// A value of the monomial: a sign, or undefined (a zero to a negative power).
#[derive(Clone, Copy, PartialEq, Eq)]
enum MonoValue {
    Sign(i32),
    Undefined,
}

/// Truth of a monomial condition over every combination of possible signs: `Some(true)`, `Some(false)` or `None`
/// (mixed) (`monomialTruth`).
fn monomial_truth(
    store: &mut ExpressionStore,
    c: &Condition,
    signs: &InsertionMap<String, Vec<i32>>,
) -> Res<Option<bool>> {
    if c.kind == ConditionKind::InDomain {
        return Ok(None);
    }
    let e = expr_of(store, c)?;
    let Some((sign, powers)) = monomial(store, e) else {
        return Ok(None);
    };
    if powers.iter().any(|(p, _)| !signs.contains_key(p)) {
        return Ok(None);
    }
    let mut values = vec![MonoValue::Sign(sign)];
    for (p, e) in &powers {
        store.ctx.tick(values.len() as u64)?;
        let mut next = Vec::new();
        for v in &values {
            for s in signs.get(p).expect("known") {
                let w = match v {
                    MonoValue::Undefined => MonoValue::Undefined,
                    _ if *s == 0 && e.is_negative() => MonoValue::Undefined,
                    MonoValue::Sign(v) => MonoValue::Sign(
                        v * if *s == 0 {
                            0
                        } else if *s < 0 && !e.is_even() {
                            -1
                        } else {
                            1
                        },
                    ),
                };
                if !next.contains(&w) {
                    next.push(w);
                }
            }
        }
        values = next;
    }
    let truth: Vec<bool> = values
        .iter()
        .map(|v| match v {
            MonoValue::Undefined => false,
            MonoValue::Sign(v) => match c.kind {
                ConditionKind::Positive => *v > 0,
                ConditionKind::Nonnegative => *v >= 0,
                ConditionKind::Nonzero | ConditionKind::NotEqual => *v != 0,
                ConditionKind::Equal => *v == 0,
                ConditionKind::InDomain => false,
            },
        })
        .collect();
    Ok(if truth.iter().all(|t| *t) {
        Some(true)
    } else if truth.iter().any(|t| *t) {
        None
    } else {
        Some(false)
    })
}

fn single(store: &mut ExpressionStore, c: &Condition) -> Res<bool> {
    Ok(free(store, c)?.len() <= 1)
}

/// The conditions of `cs` about the parameter of `c` alone (`group`).
fn group(store: &mut ExpressionStore, cs: &[Condition], c: &Condition) -> Res<Vec<Condition>> {
    let own = free(store, c)?;
    let mut out = Vec::new();
    for k in cs {
        if !single(store, k)? {
            continue;
        }
        if !free(store, k)?.iter().all(|s| own.contains(s)) {
            continue;
        }
        if own.len() == 1 || free(store, k)?.is_empty() {
            out.push(*k);
        }
    }
    Ok(out)
}

/// The kept conditions of one case and whether every decision was exact, or `None` when the case cannot hold under
/// the assumptions (`prune`).
fn prune(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    assumptions: &[Condition],
    domain: Domain,
) -> Res<Option<(Vec<Condition>, bool)>> {
    let mut complete = true;
    let all: Vec<Condition> = conditions.iter().chain(assumptions).copied().collect();
    // One group per parameter: the case is dropped when a group cannot hold.
    let mut exprs = Vec::with_capacity(all.len());
    for c in &all {
        exprs.push(expr_of(store, c)?);
    }
    for p in store.free_symbols(&exprs)? {
        let mut own = Vec::new();
        for c in &all {
            if single(store, c)? && free(store, c)?.contains(&p) {
                own.push(*c);
            }
        }
        if own.is_empty() {
            continue;
        }
        match satisfiable(store, &own, domain)? {
            Some(false) => return Ok(None),
            None => complete = false,
            Some(true) => {}
        }
    }
    let mut closed = Vec::new();
    for c in &all {
        if free(store, c)?.is_empty() {
            closed.push(*c);
        }
    }
    if satisfiable(store, &closed, domain)? == Some(false) {
        return Ok(None);
    }
    let mut kept: Vec<usize> = (0..conditions.len()).collect();
    for (ci, c) in conditions.iter().enumerate() {
        store.ctx.tick(1)?;
        let mut rest: Vec<Condition> = kept.iter().filter(|&&k| k != ci).map(|&k| conditions[k]).collect();
        rest.extend(assumptions.iter().copied());
        if single(store, c)? {
            let not = condition_negation(store, c)?;
            let s = match not {
                Some(not) => {
                    let mut g = group(store, &rest, c)?;
                    g.push(not);
                    satisfiable(store, &g, domain)?
                }
                None => None,
            };
            match s {
                Some(false) => kept.retain(|&k| k != ci),
                None => complete = false,
                Some(true) => {}
            }
            continue;
        }
        // Several parameters: the signs each one can take under the single-parameter conditions.
        let mut signs: InsertionMap<String, Vec<i32>> = InsertionMap::new();
        for p in free(store, c)? {
            let mut own = Vec::new();
            for k in &rest {
                if single(store, k)? && free(store, k)?.contains(&p) {
                    own.push(*k);
                }
            }
            let x = store.symbol(&p)?;
            let zero = store.integer(BigInt::ZERO)?;
            let mut possible = Vec::new();
            for s in [-1, 0, 1] {
                let extra = if s == 0 {
                    Condition::binary(ConditionKind::Equal, x, zero)
                } else {
                    Condition::unary(ConditionKind::Positive, if s > 0 { x } else { store.neg(x)? })
                };
                let mut cs = own.clone();
                cs.push(extra);
                if satisfiable(store, &cs, domain)? != Some(false) {
                    possible.push(s);
                }
            }
            signs.insert(p, possible);
        }
        let mut t = if domain == Domain::Real {
            monomial_truth(store, c, &signs)?
        } else {
            None
        };
        if t.is_none() && domain == Domain::Real {
            // Coupled conditions: decided by the decomposition — implied when its negation cannot hold with the rest,
            // impossible when it cannot hold with them.
            let not = condition_negation(store, c)?;
            let mut relevant = Vec::new();
            for k in &rest {
                if !free(store, k)?.is_empty() {
                    relevant.push(*k);
                }
            }
            let with = |extra: Condition| {
                let mut cs = relevant.clone();
                cs.push(extra);
                cs
            };
            if let Some(n) = not
                && satisfiable(store, &with(n), domain)? == Some(false)
            {
                t = Some(true);
            } else if satisfiable(store, &with(*c), domain)? == Some(false) {
                t = Some(false);
            } else if let Some(n) = not
                && satisfiable(store, &with(n), domain)? == Some(true)
            {
                continue;
            }
        }
        match t {
            Some(false) => return Ok(None),
            Some(true) => kept.retain(|&k| k != ci),
            None => complete = false,
        }
    }
    Ok(Some((kept.into_iter().map(|k| conditions[k]).collect(), complete)))
}

fn is_empty(s: &SolutionSet) -> bool {
    matches!(s, SolutionSet::Finite { points, .. } if points.is_empty())
}

/// Apply assumptions to a decided outcome (see the module comment). Non-case answers are unchanged (`assumeOutcome`).
pub fn assume_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
    outcome: &EquationOutcome,
) -> Res<AssumedOutcome> {
    let (cases_in, proof) = match outcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof,
        } if !assumptions.is_empty() => (cases, proof),
        _ => {
            return Ok(AssumedOutcome {
                outcome: outcome.clone(),
                complete: true,
            });
        }
    };
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    let mut cases = Vec::new();
    let mut complete = true;
    let domain = problem.domain;
    let mut decide = |s: &mut ExpressionStore, cs: &[Condition]| satisfiable(s, cs, domain);
    for c in cases_in {
        let Some((kept, done)) = prune(store, &c.conditions, &given, domain)? else {
            continue;
        };
        complete &= done;
        // TIDY1 step 2: factors whose sign the assumptions fix are dropped, each rewrite certified equivalent.
        let conditions = tidy_conditions(store, &kept, &given, &mut decide)?;
        cases.push(Case {
            conditions,
            set: c.set.clone(),
        });
    }
    let cases = simplify_cases(store, &cases)?;
    let proof = proof.clone();
    if cases.iter().all(|c| is_empty(&c.set)) {
        return Ok(AssumedOutcome {
            outcome: EquationOutcome::Empty { proof },
            complete,
        });
    }
    if cases.len() == 1 && cases[0].conditions.is_empty() {
        return Ok(AssumedOutcome {
            outcome: EquationOutcome::Solved {
                set: normalize_set(store, &cases[0].set, domain)?,
                proof,
            },
            complete,
        });
    }
    Ok(AssumedOutcome {
        outcome: EquationOutcome::Solved {
            set: normalize_set(store, &SolutionSet::CaseTree(cases), domain)?,
            proof,
        },
        complete,
    })
}

/// Whether the assumptions can hold together: false only when that is decided exactly (`assumptionsSatisfiable`).
pub fn assumptions_satisfiable(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
) -> Res<bool> {
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    let mut exprs = Vec::with_capacity(given.len());
    for c in &given {
        exprs.push(expr_of(store, c)?);
    }
    for p in store.free_symbols(&exprs)? {
        let mut own = Vec::new();
        for c in &given {
            let f = free(store, c)?;
            if f.len() == 1 && f[0] == p {
                own.push(*c);
            }
        }
        if satisfiable(store, &own, problem.domain)? == Some(false) {
            return Ok(false);
        }
    }
    let mut closed = Vec::new();
    for c in &given {
        if free(store, c)?.is_empty() {
            closed.push(*c);
        }
    }
    Ok(satisfiable(store, &closed, problem.domain)? != Some(false))
}

// ---- independent evidence ----

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn norm(store: &mut ExpressionStore, s: &SolutionSet, domain: Domain) -> Res<String> {
    let n = normalize_set(store, s, domain)?;
    set_key(store, &n)
}

fn all_hold(
    store: &mut ExpressionStore,
    cs: &[Condition],
    sample: &BTreeMap<String, ExprId>,
    domain: Domain,
) -> Res<bool> {
    for k in cs {
        if !condition_holds(store, k, sample, domain)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Whether an assumed outcome changes nothing about a non-answer: TypeScript compares the two outcomes by identity,
/// and `assumeOutcome` returns a non-answer unchanged.
fn unchanged(full: &EquationOutcome, assumed: &EquationOutcome) -> bool {
    match (full, assumed) {
        (EquationOutcome::Undecided(a), EquationOutcome::Undecided(b))
        | (EquationOutcome::IncompleteImplementation(a), EquationOutcome::IncompleteImplementation(b))
        | (EquationOutcome::Unsupported(a), EquationOutcome::Unsupported(b)) => a == b,
        (EquationOutcome::Resource(a), EquationOutcome::Resource(b)) => a == b,
        _ => false,
    }
}

/// Evidence for an assumed outcome against the full (independently verified) outcome (`verifyAssumedOutcome`):
/// - every kept case is a case of the full outcome with a subset of its conditions;
/// - at a grid of parameter values where every assumption holds, exactly one assumed case holds, with the same set as
///   the full outcome's case there;
/// - re-deriving gives the same outcome.
pub fn verify_assumed_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
    full: &EquationOutcome,
    assumed: &EquationOutcome,
) -> Res<Evidence> {
    let domain = problem.domain;
    if !matches!(full, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        if !unchanged(full, assumed) {
            return fail("an assumed outcome changes a non-answer");
        }
        return Ok(Evidence::Proven);
    }
    if !matches!(assumed, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return fail("assumptions turned an answer into a non-answer");
    }
    let full_cases = cases_of(full, &problem.targets)?;
    let kept = cases_of(assumed, &problem.targets)?;
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    // A kept condition C′ not in the full case must be proven equivalent to one of its conditions C, checked here and
    // not by the tidier (TIDY1 §4).
    let equivalent = |store: &mut ExpressionStore, c: &Condition, d: &Condition, others: &[Condition]| -> Res<bool> {
        let mut params = free(store, c)?;
        params.extend(free(store, d)?);
        let mut facts = Vec::new();
        for x in given.iter().chain(others) {
            let f = free(store, x)?;
            if !f.is_empty() && f.iter().all(|p| params.contains(p)) {
                facts.push(*x);
            }
        }
        let not_c = condition_negation(store, c)?;
        let not_d = condition_negation(store, d)?;
        let (Some(not_c), Some(not_d)) = (not_c, not_d) else {
            return Ok(false);
        };
        let mut first = facts.clone();
        first.extend([*c, not_d]);
        if satisfiable(store, &first, domain)? != Some(false) {
            return Ok(false);
        }
        let mut second = facts;
        second.extend([*d, not_c]);
        Ok(satisfiable(store, &second, domain)? == Some(false))
    };
    for k in &kept {
        let mut source = false;
        for f in &full_cases {
            if norm(store, &f.set, domain)? != norm(store, &k.set, domain)? {
                continue;
            }
            let keys: Vec<String> = f.conditions.iter().map(|c| condition_key(store, c)).collect();
            let mut every = true;
            for (i, d) in k.conditions.iter().enumerate() {
                if keys.contains(&condition_key(store, d)) {
                    continue;
                }
                let others: Vec<Condition> = k
                    .conditions
                    .iter()
                    .enumerate()
                    .filter(|(j, _)| *j != i)
                    .map(|(_, c)| *c)
                    .collect();
                let mut any = false;
                for c in &f.conditions {
                    if equivalent(store, c, d, &others)? {
                        any = true;
                        break;
                    }
                }
                if !any {
                    every = false;
                    break;
                }
            }
            if every {
                source = true;
                break;
            }
        }
        if !source && !(is_empty(&k.set) && k.conditions.is_empty()) {
            return fail("a kept case is not a case of the full outcome");
        }
    }
    let all_conditions: Vec<Condition> = given
        .iter()
        .copied()
        .chain(full_cases.iter().flat_map(|c| c.conditions.iter().copied()))
        .collect();
    let mut grid: Vec<BTreeMap<String, ExprId>> = vec![BTreeMap::new()];
    let mut fixed = Vec::with_capacity(6);
    for n in [-2i64, -1, 0, 1, 2] {
        fixed.push(store.integer(BigInt::from(n))?);
    }
    fixed.push(store.fraction(1, 2)?);
    for p in &problem.parameters {
        let mut own = Vec::new();
        for c in &all_conditions {
            let f = free(store, c)?;
            if f.len() == 1 && f[0] == *p {
                own.push(*c);
            }
        }
        let mut values = parameter_samples(store, &own, p, domain)?.unwrap_or_default();
        values.extend(fixed.iter().copied());
        let mut next = Vec::with_capacity(grid.len() * values.len());
        for g in &grid {
            for v in &values {
                store.ctx.tick(1)?;
                let mut m = g.clone();
                m.insert(p.clone(), *v);
                next.push(m);
            }
        }
        grid = next;
    }
    for sample in &grid {
        store.ctx.tick(1)?;
        if !all_hold(store, &given, sample, domain)? {
            continue;
        }
        let mut f = Vec::new();
        for c in &full_cases {
            if all_hold(store, &c.conditions, sample, domain)? {
                f.push(c);
            }
        }
        if f.len() != 1 {
            continue;
        }
        let mut a = Vec::new();
        for c in &kept {
            if all_hold(store, &c.conditions, sample, domain)? {
                a.push(c);
            }
        }
        if a.len() != 1 {
            return fail(if a.is_empty() {
                "no assumed case covers a sample"
            } else {
                "assumed cases overlap at a sample"
            });
        }
        if norm(store, &a[0].set, domain)? != norm(store, &f[0].set, domain)? {
            return fail("an assumed case differs from the full outcome at a sample");
        }
    }
    let again = assume_outcome(store, problem, assumptions, full)?.outcome;
    let differs = match (&again, assumed) {
        (EquationOutcome::Solved { set: x, .. }, EquationOutcome::Solved { set: y, .. }) => {
            norm(store, x, domain)? != norm(store, y, domain)?
        }
        _ => again.kind() != assumed.kind(),
    };
    if differs {
        return fail("re-deriving the assumed outcome differs");
    }
    Ok(Evidence::Tested)
}
