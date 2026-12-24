// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent check of a generators-slice outcome (port of `generators/verify.ts`):
//! - the proof log replays (hashes, continuity, condition bookkeeping, measures, rule checkers);
//! - one leaf, in final form; re-deciding it gives the same canonical set (or empty);
//! - independent evidence against the original relations: at every claimed point, closed endpoint and interval
//!   sample, each relation holds exactly when its value is algebraic (an undefined value fails), and otherwise each
//!   equation's residual enclosure contains 0 at high precision and no inequality's enclosure certifies the wrong sign
//!   — so a spurious radical candidate or a wrong zero interval is caught without the zero finder;
//! - periodic sets: members and interval samples at several periods satisfy the original relations, and a full-line
//!   periodic set needs every trig inequality structurally periodic with a multiple of its period; families: their
//!   first members;
//! - a rational sample inside every interval satisfies all leaf atoms and one in every gap fails;
//! - every Lambert W in a value has its argument in the branch domain, and every radical form evaluates to its root.
//!
//! TypeScript's messages that name the checked value are kept word for word; the one that quotes an enclosure's
//! detail (`value is not a defined real number: …`) keeps its fixed part.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{r_subtract, rational};
use crate::core::constraints::radical_chain::{chain_zero_at, radical_chain};
use crate::core::decision::radical_forms::form_matches;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::numeric::cover::verify_numeric_answer;
use crate::core::parameters::prover::refute_at;
use crate::core::representation::closed_zero::closed_form_is_zero;
use crate::core::representation::enclosure::{Bounds, Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::real_order::{START_BITS, exact_sign};
use crate::core::representation::relation::{ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PeriodicSet, PointValue, SolutionSet, assert_outcome, normalize_set, set_key,
    value_expression,
};
use crate::core::representation::solution_set::{compare_endpoints, floor_exact};
use crate::core::representation::transform::verify_proof_log;

use super::closed_form_set::{ClosedDecision, all_hold, closed_atoms, decide_closed_form, holds};
use super::samples::{rational_between, simplest_between};
use super::solve::FINAL_FORM_RULES;
use crate::core::periodic::families::{common_period, has_trig, kernel_periods, periodic_in};
use crate::core::periodic::repeats::steps_to_repeat;

const RESIDUAL_BITS: u64 = 192;
/// The work of one exact zero test of a residual.
const ZERO_CAP: u64 = 2_000_000;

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

fn id_of(store: &mut ExpressionStore, v: &PointValue) -> Res<ExprId> {
    value_expression(store, v)
}

fn bounds(store: &mut ExpressionStore, id: ExprId) -> Res<Bounds> {
    let mut bits = START_BITS;
    loop {
        match enclose(store, id, bits)? {
            Enclosed::Bounds(b) => return Ok(b),
            Enclosed::Unknown => {}
            _ => return fail("value is not a defined real number"),
        }
        bits = bits.saturating_mul(2);
    }
}

/// What a checked value is, for the failure messages.
#[derive(Clone, Copy)]
enum Label {
    Point,
    ClosedEndpoint,
    IntervalSample,
    PeriodicMember,
    PeriodicIntervalSample,
    FamilyEnd,
    FamilySample,
    FamilyMember,
}

macro_rules! by_label {
    ($label:expr, $suffix:literal) => {
        match $label {
            Label::Point => concat!("a point of the answer", $suffix),
            Label::ClosedEndpoint => concat!("an end of the answer", $suffix),
            Label::IntervalSample => concat!("a value inside the answer", $suffix),
            Label::PeriodicMember => concat!("a repeated point of the answer", $suffix),
            Label::PeriodicIntervalSample => concat!("a value inside a repeated part of the answer", $suffix),
            Label::FamilyEnd => concat!("an end in the answer's family", $suffix),
            Label::FamilySample => concat!("a value inside the answer's family", $suffix),
            Label::FamilyMember => concat!("a member of the answer's family", $suffix),
        }
    };
}

struct Check<'p> {
    problem: &'p RelationProblem,
    x0: String,
}

impl Check<'_> {
    /// A contradiction at a value of the unknown.
    fn refuted<T>(&self, store: &mut ExpressionStore, point: ExprId, reason: &'static str) -> Res<T> {
        refute_at(store, std::slice::from_ref(&self.x0), &[point])?;
        fail(reason)
    }

    /// The point put back into every relation: proven when each holds exactly or by a certified sign, tested when the
    /// residual is only shown to be near 0. A certified numeric root is `verify_numeric_answer`'s to prove.
    fn satisfies_problem(&self, store: &mut ExpressionStore, point: ExprId, label: Label) -> Res<Evidence> {
        let x = self.x0.as_str();
        let mut evidence = Evidence::Proven;
        for r in &self.problem.relations {
            // A chain of square roots: the isolate-and-square equivalence proves a zero exactly, without composing
            // the radicals (F(x₀) = 0 and every sign condition, modulo x₀'s minimal polynomial).
            let chain = if r.op == Op::Eq {
                let d = store.sub(r.lhs, r.rhs)?;
                radical_chain(store, d, x)?
            } else {
                None
            };
            if let Some(chain) = &chain
                && let Evaluation::Exact(v) = evaluate_exact(store, point, EvaluationDomain::Real)?
                && chain_zero_at(&mut store.ctx, chain, &v)?
            {
                continue;
            }
            // A point that is not a zero falls through to exact substitution, which names why (domain or value).
            let s = store.sub(r.lhs, r.rhs)?;
            let d = store.substitute(s, &BTreeMap::from([(x.to_string(), point)]))?;
            match evaluate_exact(store, d, EvaluationDomain::Real)? {
                Evaluation::Undefined(_) => {
                    return self.refuted(store, point, by_label!(label, " is where a row is not defined"));
                }
                Evaluation::Exact(v) => {
                    if !holds(r.op, exact_sign(&mut store.ctx, &v)?) {
                        return self.refuted(store, point, by_label!(label, " does not satisfy the rows"));
                    }
                    continue;
                }
                Evaluation::NotExact(..) => {}
            }
            // A certified numeric root is proven by its certificate and the exclusion cover (verify_numeric_answer):
            // a residual enclosure would add only weak evidence at a high precision cost.
            let mut isolated = false;
            for n in store.postorder(&[point])? {
                if matches!(store.node(n), Node::Isolated { .. }) {
                    isolated = true;
                    break;
                }
            }
            if isolated {
                continue;
            }
            let Enclosed::Bounds(residual) = enclose(store, d, RESIDUAL_BITS)? else {
                evidence = Evidence::Tested;
                continue;
            };
            if r.op == Op::Eq && (residual.lo.num.is_positive() || residual.hi.num.is_negative()) {
                return self.refuted(store, point, by_label!(label, " does not satisfy the rows"));
            }
            let holds_at_zero = matches!(r.op, Op::Eq | Op::Le | Op::Ge);
            if holds_at_zero
                && !residual.lo.num.is_positive()
                && !residual.hi.num.is_negative()
                && store.capped(ZERO_CAP, |s| closed_form_is_zero(s, d))? == Some(true)
            {
                continue;
            }
            // Inequalities: a certified sign that contradicts the relation (an inconclusive enclosure proves
            // nothing).
            let certain = if residual.lo.num.is_positive() {
                Some(1)
            } else if residual.hi.num.is_negative() {
                Some(-1)
            } else {
                None
            };
            if r.op != Op::Eq
                && let Some(c) = certain
                && !holds(r.op, c)
            {
                return self.refuted(store, point, by_label!(label, " does not satisfy the rows"));
            }
            evidence = evidence.and(Evidence::proven_if(r.op != Op::Eq && certain.is_some()));
        }
        Ok(evidence)
    }
}

fn sample_between(store: &mut ExpressionStore, lo: &Endpoint, hi: &Endpoint) -> Res<ExprId> {
    let below = match lo {
        Endpoint::Infinity(_) => None,
        Endpoint::Value(v) => {
            let id = id_of(store, v)?;
            Some(bounds(store, id)?.hi)
        }
    };
    let above = match hi {
        Endpoint::Infinity(_) => None,
        Endpoint::Value(v) => {
            let id = id_of(store, v)?;
            Some(bounds(store, id)?.lo)
        }
    };
    match (below, above) {
        (None, None) => store.integer(0),
        (None, Some(above)) => {
            let ctx = &mut store.ctx;
            let two = rational(ctx, BigInt::from(2), BigInt::ONE)?;
            let a = r_subtract(ctx, &above, &two)?;
            let q = simplest_between(ctx, &a, Some(&above))?;
            store.number(q)
        }
        // Both ends finite: enclosures refined until they separate (narrow members overlap at a fixed precision).
        (Some(_), Some(_)) => {
            let (Endpoint::Value(l), Endpoint::Value(h)) = (lo, hi) else {
                unreachable!("finite ends")
            };
            let a = id_of(store, l)?;
            let b = id_of(store, h)?;
            // A one-point interval [c, c] is how a point is written beside intervals ({0} ∪ [1, ∞) is [0, 0] and
            // [1, ∞)); normalization admits equal ends only closed, so its one member, c, is the sample. Refining
            // between c and c never ended (W1a). Ids are interned, so equal values have one id.
            if a == b {
                return Ok(a);
            }
            let q = rational_between(store, a, b)?;
            store.number(q)
        }
        (Some(below), None) => {
            let q = simplest_between(&mut store.ctx, &below, None)?;
            store.number(q)
        }
    }
}

fn expr_end(id: ExprId) -> Endpoint {
    Endpoint::Value(PointValue::Expression(id))
}

fn in_range(store: &mut ExpressionStore, r: &Interval, v: ExprId) -> Res<bool> {
    let pv = expr_end(v);
    let lo = match &r.lo {
        Endpoint::Infinity(_) => 1,
        e => compare_endpoints(store, &pv, e)? as i8,
    };
    let hi = match &r.hi {
        Endpoint::Infinity(_) => -1,
        e => compare_endpoints(store, &pv, e)? as i8,
    };
    Ok((lo > 0 || (lo == 0 && r.lo_closed)) && (hi < 0 || (hi == 0 && r.hi_closed)))
}

fn values(set: &SolutionSet) -> Vec<PointValue> {
    let ends = |e: &Endpoint| match e {
        Endpoint::Infinity(_) => Vec::new(),
        Endpoint::Value(v) => vec![v.clone()],
    };
    match set {
        SolutionSet::Finite { points, .. } => points.iter().flatten().cloned().collect(),
        SolutionSet::Intervals { intervals, .. } => intervals
            .iter()
            .flat_map(|i| [ends(&i.lo), ends(&i.hi)].concat())
            .collect(),
        SolutionSet::Union(sets) => sets.iter().flat_map(values).collect(),
        SolutionSet::PeriodicSet(p) => {
            let mut out = vec![p.period.clone()];
            for i in &p.components {
                out.extend(ends(&i.lo));
                out.extend(ends(&i.hi));
            }
            out.extend(ends(&p.range.lo));
            out.extend(ends(&p.range.hi));
            out
        }
        _ => Vec::new(),
    }
}

/// Checks a closed-form outcome over ℝ; a failure is `verification-failed` naming the broken property.
pub fn verify_generator_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let (proof, set) = match outcome {
        EquationOutcome::Solved { set, proof } => (proof, Some(set)),
        EquationOutcome::Empty { proof } => (proof, None),
        _ => return Ok(Evidence::Proven),
    };
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    let report = verify_proof_log(store, proof, &FINAL_FORM_RULES)?;
    if report.leaves.len() != 1 {
        return fail("expected exactly one leaf");
    }
    let Some(leaf) = proof.states.get(&report.leaves[0]).cloned() else {
        return fail("leaf state missing");
    };
    for rule in FINAL_FORM_RULES {
        if rule.apply(store, &leaf)?.is_some() {
            return fail("leaf is not in final form");
        }
    }
    let Some(set) = set else {
        if !matches!(decide_closed_form(store, &leaf)?, ClosedDecision::Empty) {
            return fail("claimed empty, but the leaf has solutions");
        }
        return Ok(Evidence::Proven);
    };
    let claimed = normalize_set(store, set, Domain::Real)?;
    for v in values(&claimed) {
        let id = id_of(store, &v)?;
        bounds(store, id)?; // every value, including each Lambert W in it, is a defined real number
        if let PointValue::Algebraic { root, form: Some(form) } = &v
            && !form_matches(store, *form, root)?
        {
            return fail("radical form does not match its root");
        }
    }
    // Independent evidence against the original relations, before re-deriving anything.
    let check = Check {
        problem,
        x0: problem.targets[0].clone(),
    };
    let mut found = evidence(store, &check, &claimed)?;
    // Certified numeric roots: their certificates, and an exclusion cover of the rest of the line or range.
    found = found.and(verify_numeric_answer(store, problem, &claimed)?);

    let decided = match decide_closed_form(store, &leaf)? {
        ClosedDecision::Refused(_) => return no_method("a row could not be decided a second time"),
        ClosedDecision::Empty => return fail("the answer has solutions where the exact method finds none"),
        ClosedDecision::Set(s) => s,
    };
    let again = normalize_set(store, &decided, Domain::Real)?;
    if set_key(store, &claimed)? != set_key(store, &again)? {
        return fail("the answer differs from the one the exact method gives when it runs again");
    }
    if !matches!(claimed, SolutionSet::Finite { .. } | SolutionSet::Intervals { .. }) {
        return Ok(found);
    }
    let atoms = match closed_atoms(store, &leaf)? {
        Err(_) => return no_method("a row could not be decided a second time"),
        Ok(atoms) => atoms,
    };
    let x = leaf.targets[0].clone();
    match &claimed {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                let id = id_of(store, &p[0])?;
                if !all_hold(store, &atoms, &x, id)? {
                    refute_at(store, &leaf.targets, &[id])?;
                    return fail("a point of the answer does not satisfy the rows");
                }
            }
        }
        SolutionSet::Intervals { intervals: ivs, .. } => {
            // Every interval is sampled (a one-point interval [c, c] at c, see `sample_between`). TypeScript's
            // `i.lo !== i.hi` compared objects, so it sampled [c, c] like any interval and divided by zero (W1a).
            for i in ivs {
                let s = sample_between(store, &i.lo, &i.hi)?;
                if !all_hold(store, &atoms, &x, s)? {
                    refute_at(store, &leaf.targets, &[s])?;
                    return fail("a value inside the answer does not satisfy the rows");
                }
            }
            let mut gaps: Vec<(Endpoint, Endpoint)> = Vec::new();
            if !matches!(ivs[0].lo, Endpoint::Infinity(_)) {
                gaps.push((Endpoint::Infinity(-1), ivs[0].lo.clone()));
            }
            for i in 0..ivs.len() - 1 {
                gaps.push((ivs[i].hi.clone(), ivs[i + 1].lo.clone()));
            }
            let last = &ivs[ivs.len() - 1];
            if !matches!(last.hi, Endpoint::Infinity(_)) {
                gaps.push((last.hi.clone(), Endpoint::Infinity(1)));
            }
            for (lo, hi) in gaps {
                if let (Endpoint::Value(a), Endpoint::Value(b)) = (&lo, &hi)
                    && id_of(store, a)? == id_of(store, b)?
                {
                    continue;
                }
                let s = sample_between(store, &lo, &hi)?;
                if all_hold(store, &atoms, &x, s)? {
                    refute_at(store, &leaf.targets, &[s])?;
                    return fail("a value outside the answer satisfies the rows");
                }
            }
        }
        _ => {}
    }
    Ok(found)
}

/// Every point, closed end and a value inside every interval of m periods put back: proven when each is.
fn whole_periods(
    store: &mut ExpressionStore,
    check: &Check<'_>,
    ps: &PeriodicSet,
    period: ExprId,
    m: i64,
) -> Res<Evidence> {
    let mut found = Evidence::Proven;
    for j in 0..m {
        let j = store.integer(j)?;
        let shift = store.mul(&[j, period])?;
        for c in &ps.components {
            let (Endpoint::Value(lo), Endpoint::Value(hi)) = (&c.lo, &c.hi) else {
                return Ok(Evidence::Tested);
            };
            let (lo, hi) = (id_of(store, lo)?, id_of(store, hi)?);
            let (lo, hi) = (store.add(&[lo, shift])?, store.add(&[hi, shift])?);
            if c.lo_closed {
                found = found.and(check.satisfies_problem(store, lo, Label::PeriodicMember)?);
            }
            if lo == hi {
                continue;
            }
            if c.hi_closed {
                found = found.and(check.satisfies_problem(store, hi, Label::PeriodicMember)?);
            }
            let inside = sample_between(store, &expr_end(lo), &expr_end(hi))?;
            found = found.and(check.satisfies_problem(store, inside, Label::PeriodicIntervalSample)?);
        }
    }
    Ok(found)
}

/// The members of `set` put back into the problem: every point and closed end, and a sample of every interval. A set
/// with infinitely many members of its own (a period, a family) is tested at a few of them.
fn evidence(store: &mut ExpressionStore, check: &Check<'_>, set: &SolutionSet) -> Res<Evidence> {
    let mut found = Evidence::Proven;
    match set {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                let id = id_of(store, &p[0])?;
                found = found.and(check.satisfies_problem(store, id, Label::Point)?);
            }
        }
        SolutionSet::Intervals { intervals, .. } => {
            for i in intervals {
                if i.lo_closed
                    && let Endpoint::Value(v) = &i.lo
                {
                    let id = id_of(store, v)?;
                    found = found.and(check.satisfies_problem(store, id, Label::ClosedEndpoint)?);
                }
                if i.hi_closed
                    && let Endpoint::Value(v) = &i.hi
                {
                    let id = id_of(store, v)?;
                    found = found.and(check.satisfies_problem(store, id, Label::ClosedEndpoint)?);
                }
                // Every interval is sampled (a one-point interval [c, c] at c, see `sample_between`).
                let s = sample_between(store, &i.lo, &i.hi)?;
                found = found.and(check.satisfies_problem(store, s, Label::IntervalSample)?);
            }
        }
        SolutionSet::Union(sets) => {
            for s in sets {
                found = found.and(evidence(store, check, s)?);
            }
        }
        SolutionSet::PeriodicSet(ps) => {
            let x0 = check.x0.as_str();
            let period = id_of(store, &ps.period)?;
            // On the whole line, where every row repeats after m periods: the members of m periods are all of them.
            if matches!(
                (&ps.range.lo, &ps.range.hi),
                (Endpoint::Infinity(_), Endpoint::Infinity(_))
            ) {
                let mut rows = Vec::with_capacity(check.problem.relations.len());
                for r in &check.problem.relations {
                    rows.push(store.sub(r.lhs, r.rhs)?);
                }
                if let Some(m) = steps_to_repeat(store, &rows, x0, period)? {
                    return whole_periods(store, check, ps, period, m);
                }
            }
            // A full-line periodic set needs every trig relation periodic (structurally) with a period that is an
            // integer multiple of the claimed one.
            if matches!(ps.range.lo, Endpoint::Infinity(_)) && matches!(ps.range.hi, Endpoint::Infinity(_)) {
                for r in &check.problem.relations {
                    // An inequality, or each trig factor of it, has a period that is a multiple of P (equations
                    // depend only on their zero sets, checked by members and re-derivation).
                    if r.op == Op::Eq || r.op == Op::Ne {
                        continue;
                    }
                    let d = store.sub(r.lhs, r.rhs)?;
                    let factors = match store.node(d) {
                        Node::Mul(args) => args.clone(),
                        _ => vec![d],
                    };
                    for factor in factors {
                        if !has_trig(store, factor, x0)? {
                            continue;
                        }
                        let periods = kernel_periods(store, factor, x0)?;
                        let q = common_period(store, &periods)?;
                        let ok = match q {
                            None => false,
                            Some(q) => {
                                let ratio = store.div(q, period)?;
                                store.number_value(ratio).is_some_and(|r| r.den.is_one())
                                    && periodic_in(store, factor, x0, q)?
                            }
                        };
                        if !ok {
                            return no_method("the answer repeats, and no matching period was found in the rows");
                        }
                    }
                }
            }
            // Members and samples at several periods (within the range).
            let anchor = match (&ps.range.lo, &ps.range.hi) {
                (Endpoint::Value(v), _) | (Endpoint::Infinity(_), Endpoint::Value(v)) => id_of(store, v)?,
                _ => store.integer(0)?,
            };
            let q = store.div(anchor, period)?;
            let base = floor_exact(store, q)?.0;
            for d in [-2i64, -1, 0, 1, 2] {
                let k = &base + &BigInt::from(d);
                let ki = store.integer(k)?;
                let shift = store.mul(&[ki, period])?;
                for c in &ps.components {
                    let (Endpoint::Value(cl), Endpoint::Value(ch)) = (&c.lo, &c.hi) else {
                        continue;
                    };
                    let a = id_of(store, cl)?;
                    let lo = store.add(&[a, shift])?;
                    let b = id_of(store, ch)?;
                    let hi = store.add(&[b, shift])?;
                    if c.lo_closed && in_range(store, &ps.range, lo)? {
                        found = found.and(check.satisfies_problem(store, lo, Label::PeriodicMember)?);
                    }
                    if c.hi_closed && in_range(store, &ps.range, hi)? {
                        found = found.and(check.satisfies_problem(store, hi, Label::PeriodicMember)?);
                    }
                    if lo != hi {
                        let sample = sample_between(store, &expr_end(lo), &expr_end(hi))?;
                        if in_range(store, &ps.range, sample)? {
                            found = found.and(check.satisfies_problem(store, sample, Label::PeriodicIntervalSample)?);
                        }
                    }
                }
            }
        }
        SolutionSet::IntervalFamily {
            parameter,
            from,
            to,
            lo,
            hi,
            lo_closed,
            hi_closed,
            ..
        } => {
            // The first members: closed ends and inner samples satisfy the problem; the gap to the next member fails.
            let first = match (from, to) {
                (Some(f), _) => f.clone(),
                (None, Some(t)) => t - &BigInt::from(2),
                (None, None) => BigInt::from(-1),
            };
            for d in 0..3i64 {
                let k = &first + &BigInt::from(d);
                if from.as_ref().is_some_and(|f| k < *f) || to.as_ref().is_some_and(|t| k > *t) {
                    continue;
                }
                let ki = store.integer(k.clone())?;
                let at = BTreeMap::from([(parameter.clone(), ki)]);
                let l = store.substitute(*lo, &at)?;
                let ki = store.integer(k)?;
                let at = BTreeMap::from([(parameter.clone(), ki)]);
                let h = store.substitute(*hi, &at)?;
                if *lo_closed {
                    found = found.and(check.satisfies_problem(store, l, Label::FamilyEnd)?);
                }
                if *hi_closed {
                    found = found.and(check.satisfies_problem(store, h, Label::FamilyEnd)?);
                }
                let s = sample_between(store, &expr_end(l), &expr_end(h))?;
                found = found.and(check.satisfies_problem(store, s, Label::FamilySample)?);
            }
        }
        SolutionSet::Periodic {
            values,
            integer_parameters,
            constraints,
            ..
        } => {
            // The first members allowed by the parameter constraints (each parameter from its lower bound, or 0).
            let lower = |store: &mut ExpressionStore, name: &str| -> Res<BigInt> {
                for c in constraints {
                    let s = store.symbol(name)?;
                    let d = store.sub(c.expr, s)?;
                    if c.kind == ConditionKind::Nonnegative
                        && let Some(shift) = store.number_value(d)
                    {
                        return Ok(-(&shift.num / &shift.den));
                    }
                }
                Ok(BigInt::ZERO)
            };
            for j in 0..3i64 {
                let mut at = BTreeMap::new();
                for n in integer_parameters {
                    let l = lower(store, n)?;
                    at.insert(n.clone(), store.integer(&l + &BigInt::from(j))?);
                }
                let mut skip = false;
                for c in constraints {
                    let v = store.substitute(c.expr, &at)?;
                    if store.number_value(v).is_some_and(|q| q.num.is_negative()) {
                        skip = true;
                        break;
                    }
                }
                if skip {
                    continue;
                }
                let m = store.substitute(values[0], &at)?;
                found = found.and(check.satisfies_problem(store, m, Label::FamilyMember)?);
            }
        }
        _ => {}
    }
    Ok(match set {
        SolutionSet::Finite { .. } | SolutionSet::Intervals { .. } | SolutionSet::Union(_) => found,
        _ => Evidence::Tested,
    })
}
