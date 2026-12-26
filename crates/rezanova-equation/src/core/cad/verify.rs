// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Evidence for answers decided by cylindrical decomposition (port of `core/cad/verify.ts`, W0C-1 PORT4;
//! EQUATION-SEMIALGEBRAIC1), at re-derivation strength:
//!
//! 1. Every claimed cell is non-empty and inside the solutions: at one sample point of it, chosen from its own ends
//!    (outer coordinates first), the original rows hold — decided by exact evaluation of the rows themselves, not of
//!    the polynomials the decomposition worked with.
//! 2. Nothing is missing or extra: an independent decomposition in another variable order has cells on which the
//!    rows' truth is constant; at each cell's sample the claimed answer must contain the point exactly when the rows
//!    hold there.
//!
//! An answer in one unknown with parameters that is proven as a list of cases (`parameters/prove_case.rs`,
//! EQUATION-CHECK1 part 3) needs neither step.
//!
//! W2d (`docs/architecture/equation/w2-spec.md` §7.2.5, decisions 39, 40 and 50): the other order is the legal one
//! (free names in any order, bound variables only within their quantifier block) whose first projection has the least
//! sotd, other than the solver's; before W2d it was the free names reversed (a setting keeps that). This is a check by
//! re-derivation, not a proof: one sample per cell of a decomposition built from the rows' polynomials. Where no
//! other legal order exists (one free name and quantifier blocks of one variable), the second decomposition repeats
//! the solver's order: it re-checks the lifting and the signs, not the order. The verifier refines on a cache of its
//! own, apart from the solver's. Where the solver's decomposition lifts sectors only at bound levels (a closed formula
//! under ∀, an open one under ∃), so does the second decomposition (decision 51): it re-derives the answer in another
//! order but trusts that rule, which unit tests compare with full lifting, rather than re-checking it.
//!
//! The dynamic failure texts of TypeScript ("… at a sample (detail)", "… is never <kind>") keep their static prefix
//! here (spec §14, port notes).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::atoms::{bound_quantifiers, cad_problem, cad_problem_in, quantifier_blocks};
use crate::core::cad::decompose::{CadCell, Quantifier, decompose, first_projection, sector_sample, sotd};
use crate::core::cad::fiber::fiber_roots;
use crate::core::cad::locate::locate;
use crate::core::cad::prove_region::prove;
use crate::core::cad::recursive::from_mpoly;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res, measured};
use crate::core::parameters::mpoly::fraction_of;
use crate::core::parameters::prover::refute_at;
use crate::core::parameters::specialize::instantiate;
use crate::core::parameters::verify::proven_as_cases;
use crate::core::representation::evaluate::{Evaluation, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::formula::has_quantifier;
use crate::core::representation::real_order::exact_sign;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Formula, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, PointValue, RegionCell, SolutionSet, assert_outcome, compare_values, finite_set,
    normalize_set,
};

pub(super) type Env = BTreeMap<String, ExprId>;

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

pub(super) fn value_expression(store: &mut ExpressionStore, v: &ExactValue) -> Res<ExprId> {
    match v {
        ExactValue::Rational(q) => store.number(q.clone()),
        ExactValue::Algebraic(root) => store.algebraic(root),
    }
}

/// Keeps a point at which the answer and the rows disagree.
fn refute_point(store: &mut ExpressionStore, names: &[String], point: &[ExactValue]) -> Res<()> {
    let mut at = Vec::with_capacity(point.len());
    for v in point {
        at.push(value_expression(store, v)?);
    }
    refute_at(store, names, &at)
}

fn point_value(v: &ExactValue) -> PointValue {
    PointValue::from(v.clone())
}

fn ordering(o: Ordering) -> i32 {
    match o {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// The sign of an expression at a point, or `None` outside its natural domain (`signAt`).
fn sign_at(store: &mut ExpressionStore, e: ExprId, env: &Env) -> Res<Option<i8>> {
    let at = store.substitute(e, env)?;
    match evaluate_exact(store, at, Domain::Real)? {
        Evaluation::Undefined(_) => Ok(None),
        Evaluation::NotExact(..) => no_method("a row could not be evaluated exactly at a test value"),
        Evaluation::Exact(v) => Ok(Some(exact_sign(&mut store.ctx, &v)?)),
    }
}

fn relation_holds(store: &mut ExpressionStore, r: &Relation, env: &Env) -> Res<bool> {
    let d = store.sub(r.lhs, r.rhs)?;
    let Some(s) = sign_at(store, d, env)? else {
        return Ok(false);
    };
    Ok(match r.op {
        Op::Eq => s == 0,
        Op::Ne => s != 0,
        Op::Lt => s < 0,
        _ => s <= 0,
    })
}

fn formula_holds(store: &mut ExpressionStore, f: &Formula, env: &Env) -> Res<bool> {
    match f {
        Formula::Rel(r) => relation_holds(store, r, env),
        Formula::And(args) => {
            for g in args {
                if !formula_holds(store, g, env)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Formula::Or(args) => {
            for g in args {
                if formula_holds(store, g, env)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        _ => no_method("there is no check for this kind of row with a quantifier"),
    }
}

fn condition_expr(store: &mut ExpressionStore, c: &Condition) -> Res<ExprId> {
    match c.other {
        Some(o) => store.sub(c.expr, o),
        None => Ok(c.expr),
    }
}

/// Whether the problem's rows hold at a point, one exact value per target (`rowsHold`).
pub fn rows_hold(store: &mut ExpressionStore, problem: &RelationProblem, point: &[ExactValue]) -> Res<bool> {
    let mut env = Env::new();
    for (i, t) in problem.targets.iter().enumerate() {
        let v = value_expression(store, &point[i])?;
        env.insert(t.clone(), v);
    }
    rows_hold_at(store, problem, &env)
}

/// Whether the problem's rows hold where every letter and unknown has its value in `env`.
pub fn rows_hold_at(store: &mut ExpressionStore, problem: &RelationProblem, env: &Env) -> Res<bool> {
    // Every row must be defined at the point (its natural domain), then hold.
    for r in &problem.relations {
        if !relation_holds(store, r, env)? {
            return Ok(false);
        }
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let e = condition_expr(store, c)?;
        let Some(s) = sign_at(store, e, env)? else {
            return Ok(false);
        };
        let ok = match c.kind {
            ConditionKind::Nonzero | ConditionKind::NotEqual => s != 0,
            ConditionKind::Positive => s > 0,
            ConditionKind::Nonnegative => s >= 0,
            _ => s == 0,
        };
        if !ok {
            return Ok(false);
        }
    }
    for f in &problem.formulas {
        if !formula_holds(store, f, env)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A cell end (or point coordinate) at a point (`endAt`): `names` is the order of the point's coordinates, `outer`
/// the values of the names before this one. Closed forms are evaluated by substitution, roots by the decomposition's
/// fibres.
pub(super) fn end_at(
    store: &mut ExpressionStore,
    e: &Endpoint,
    outer: &[ExactValue],
    names: &[String],
) -> Res<Endpoint> {
    let v = match e {
        Endpoint::Infinity(_) => return Ok(e.clone()),
        Endpoint::Value(v) => v,
    };
    match v {
        PointValue::Rational(_) | PointValue::Algebraic { .. } => Ok(e.clone()),
        PointValue::Root(r) => {
            // The index-th root of the cell's polynomial at the outer point, by the decomposition's fibres (norms by
            // resultants).
            let k = names.iter().position(|n| *n == r.variable).map_or(0, |i| i + 1);
            let f = fraction_of(store, r.poly, &names[..k])?;
            let Some(f) = f.filter(|_| k == outer.len() + 1) else {
                return fail("a cell end is not a root in its cell's variable");
            };
            let levels: Vec<usize> = (1..=k).collect();
            let a = from_mpoly(&mut store.ctx, &f.num, &levels, k)?;
            match fiber_roots(store, &a, k, outer)? {
                Some(roots) if r.index <= roots.len() => Ok(Endpoint::Value(point_value(&roots[r.index - 1]))),
                _ => fail("an end of the answer has no value here"),
            }
        }
        PointValue::Expression(_) => {
            let mut values = Env::new();
            for (i, v) in outer.iter().enumerate() {
                let x = value_expression(store, v)?;
                values.insert(names[i].clone(), x);
            }
            let Some(name) = names.get(outer.len()) else {
                return fail("an end of the answer has no value here");
            };
            let one = finite_set(std::slice::from_ref(name), vec![vec![v.clone()]])?;
            match instantiate(store, &one, &values, Domain::Real)? {
                Some(SolutionSet::Finite { mut points, .. }) if points.len() == 1 => {
                    Ok(Endpoint::Value(points.remove(0).remove(0)))
                }
                _ => fail("an end of the answer has no value here"),
            }
        }
    }
}

pub(super) fn compare_end(store: &mut ExpressionStore, a: &Endpoint, b: &ExactValue) -> Res<i32> {
    match a {
        Endpoint::Infinity(s) => Ok(i32::from(*s)),
        Endpoint::Value(v) => Ok(ordering(compare_values(store, v, &point_value(b))?)),
    }
}

fn inside(
    store: &mut ExpressionStore,
    lo: &Endpoint,
    hi: &Endpoint,
    closed: (bool, bool),
    v: &ExactValue,
) -> Res<bool> {
    let a = compare_end(store, lo, v)?;
    let b = compare_end(store, hi, v)?;
    Ok((a < 0 || (a == 0 && closed.0)) && (b > 0 || (b == 0 && closed.1)))
}

/// Whether a parameter case's conditions hold at the parameters' values, exactly (`conditionsHold`).
pub(super) fn conditions_hold(store: &mut ExpressionStore, conditions: &[Condition], env: &Env) -> Res<bool> {
    for c in conditions {
        let e = condition_expr(store, c)?;
        let ok = match sign_at(store, e, env)? {
            None => false,
            Some(s) => match c.kind {
                ConditionKind::Equal => s == 0,
                ConditionKind::Positive => s > 0,
                ConditionKind::Nonnegative => s >= 0,
                ConditionKind::InDomain => true,
                _ => s != 0,
            },
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

fn as_cells(set: &SolutionSet) -> Option<Vec<RegionCell>> {
    match set {
        SolutionSet::Cylindrical { cells, .. } => Some(cells.clone()),
        SolutionSet::Intervals { intervals, .. } => Some(
            intervals
                .iter()
                .map(|i| RegionCell {
                    lo: i.lo.clone(),
                    hi: i.hi.clone(),
                    lo_closed: i.lo_closed,
                    hi_closed: i.hi_closed,
                    children: None,
                })
                .collect(),
        ),
        _ => None,
    }
}

/// Whether the claimed answer contains a point whose coordinates follow `names` (the parameters, then the unknowns);
/// `start` is the first coordinate the set describes. A case tree must have exactly one case holding there
/// (`contains`).
pub fn contains(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
    point: &[ExactValue],
    names: &[String],
    start: usize,
) -> Res<bool> {
    if let SolutionSet::CaseTree(cases) = set {
        let mut env = Env::new();
        for (i, n) in names.iter().take(problem.parameters.len()).enumerate() {
            let v = value_expression(store, &point[i])?;
            env.insert(n.clone(), v);
        }
        let mut holding = Vec::new();
        for c in cases {
            if conditions_hold(store, &c.conditions, &env)? {
                holding.push(c);
            }
        }
        if holding.len() != 1 {
            return fail(if holding.is_empty() {
                "no case covers these values"
            } else {
                "two cases with different answers hold for these values"
            });
        }
        return contains(store, problem, &holding[0].set, point, names, problem.parameters.len());
    }
    if let SolutionSet::Finite { points, .. } = set {
        for p in points {
            let mut all = true;
            for (i, v) in p.iter().enumerate() {
                let at = end_at(store, &Endpoint::Value(v.clone()), &point[..start + i], names)?;
                let same = match &at {
                    Endpoint::Infinity(_) => false,
                    Endpoint::Value(a) => compare_values(store, a, &point_value(&point[start + i]))? == Ordering::Equal,
                };
                if !same {
                    all = false;
                    break;
                }
            }
            if all {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    let Some(mut cells) = as_cells(set).map(Some) else {
        return no_method("there is no check for this kind of answer to a problem about regions");
    };
    for d in start..point.len() {
        store.ctx.tick(1)?;
        let Some(list) = cells else {
            return Ok(true);
        };
        let (outer, v) = (&point[..d], &point[d]);
        let mut found = None;
        for c in list {
            let lo = end_at(store, &c.lo, outer, names)?;
            let hi = end_at(store, &c.hi, outer, names)?;
            if inside(store, &lo, &hi, (c.lo_closed, c.hi_closed), v)? {
                found = Some(c);
                break;
            }
        }
        let Some(cell) = found else {
            return Ok(false);
        };
        cells = cell.children;
    }
    Ok(true)
}

pub(super) fn exact_end(e: &Endpoint) -> Res<Option<ExactValue>> {
    match e {
        Endpoint::Infinity(_) => Ok(None),
        Endpoint::Value(PointValue::Rational(q)) => Ok(Some(ExactValue::Rational(q.clone()))),
        Endpoint::Value(PointValue::Algebraic { root, .. }) => Ok(Some(ExactValue::Algebraic((**root).clone()))),
        _ => no_method("an end of the answer could not be computed exactly"),
    }
}

struct Samples<'a> {
    names: &'a [String],
    n: usize,
    out: Vec<Vec<ExactValue>>,
}

impl Samples<'_> {
    fn walk(&mut self, store: &mut ExpressionStore, cells: &[RegionCell], outer: &[ExactValue]) -> Res<()> {
        for c in cells {
            store.ctx.tick(1)?;
            let lo = exact_end(&end_at(store, &c.lo, outer, self.names)?)?;
            let hi = exact_end(&end_at(store, &c.hi, outer, self.names)?)?;
            let mut v = None;
            if let (Some(a), Some(b)) = (&lo, &hi)
                && compare_values(store, &point_value(a), &point_value(b))? == Ordering::Equal
            {
                v = Some(a.clone());
            }
            let v = match v {
                Some(v) => v,
                None => {
                    if let (Some(a), Some(b)) = (&lo, &hi)
                        && compare_values(store, &point_value(a), &point_value(b))? == Ordering::Greater
                    {
                        return fail("a reversed cell");
                    }
                    ExactValue::Rational(sector_sample(&mut store.ctx, lo.as_ref(), hi.as_ref())?)
                }
            };
            let mut point = outer.to_vec();
            point.push(v);
            match &c.children {
                Some(children) => self.walk(store, children, &point)?,
                None => {
                    while point.len() < self.n {
                        point.push(ExactValue::Rational(rational(
                            &mut store.ctx,
                            BigInt::ZERO,
                            BigInt::ONE,
                        )?));
                    }
                    self.out.push(point);
                }
            }
        }
        Ok(())
    }
}

/// One sample point per claimed cell, outer coordinates first, free variables at 0 (`claimedSamples`).
fn claimed_samples(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
) -> Res<Vec<Vec<ExactValue>>> {
    if let SolutionSet::Finite { points, .. } = set {
        let mut out = Vec::new();
        for p in points {
            let mut row = Vec::new();
            for v in p {
                match v {
                    PointValue::Rational(q) => row.push(ExactValue::Rational(q.clone())),
                    PointValue::Algebraic { root, .. } => row.push(ExactValue::Algebraic((**root).clone())),
                    _ => return no_method("a point of the answer could not be computed exactly"),
                }
            }
            out.push(row);
        }
        return Ok(out);
    }
    let Some(cells) = as_cells(set) else {
        return no_method("there is no check for this kind of answer to a problem about regions");
    };
    let mut s = Samples {
        names: &problem.targets,
        n: problem.targets.len(),
        out: Vec::new(),
    };
    s.walk(store, &cells, &[])?;
    Ok(s.out)
}

fn leaves(c: &CadCell) -> Vec<&CadCell> {
    match &c.children {
        Some(children) => children.iter().flat_map(leaves).collect(),
        None => vec![c],
    }
}

fn substitute_formula(store: &mut ExpressionStore, f: &Formula, env: &Env) -> Res<Formula> {
    Ok(match f {
        Formula::Rel(r) => {
            let lhs = store.substitute(r.lhs, env)?;
            let rhs = store.substitute(r.rhs, env)?;
            Formula::Rel(Relation { op: r.op, lhs, rhs })
        }
        Formula::And(args) | Formula::Or(args) => {
            let mut out = Vec::new();
            for g in args {
                out.push(substitute_formula(store, g, env)?);
            }
            if matches!(f, Formula::And(_)) {
                Formula::And(out)
            } else {
                Formula::Or(out)
            }
        }
        Formula::Forall(v, body) => Formula::Forall(v.clone(), Box::new(substitute_formula(store, body, env)?)),
        Formula::Exists(v, body) => Formula::Exists(v.clone(), Box::new(substitute_formula(store, body, env)?)),
    })
}

/// The problem with its unknowns fixed at rational values: only quantified names remain, a decided statement
/// (`atRationalPoint`).
fn at_rational_point(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    point: &[ExactValue],
) -> Res<RelationProblem> {
    let mut env = Env::new();
    for (i, t) in problem.targets.iter().enumerate() {
        let v = value_expression(store, &point[i])?;
        env.insert(t.clone(), v);
    }
    let mut relations = Vec::new();
    for r in &problem.relations {
        let lhs = store.substitute(r.lhs, &env)?;
        let rhs = store.substitute(r.rhs, &env)?;
        relations.push(Relation { op: r.op, lhs, rhs });
    }
    let mut conditions = Vec::new();
    for c in &problem.conditions {
        let expr = store.substitute(c.expr, &env)?;
        let other = match c.other {
            Some(o) => Some(store.substitute(o, &env)?),
            None => None,
        };
        conditions.push(Condition {
            kind: c.kind,
            expr,
            other,
        });
    }
    let mut formulas = Vec::new();
    for f in &problem.formulas {
        formulas.push(substitute_formula(store, f, &env)?);
    }
    relation_problem(
        store,
        ProblemInput {
            domain: Domain::Real,
            relations,
            targets: Vec::new(),
            conditions,
            generators: Vec::new(),
            constraints: Vec::new(),
            formulas,
        },
    )
}

/// The decomposition verifier (`verifyCadOutcome`).
/// W2d profile section (feature `profile` only): the work of `verify_cad_outcome`.
pub fn verify_cad_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = store.ctx.usage().0;
    let r = verify_cad_outcome_profiled(store, problem, outcome);
    #[cfg(feature = "profile")]
    crate::core::profile::close("cad_verify", store.ctx.usage().0 - start);
    let _ = start;
    r
}

fn verify_cad_outcome_profiled(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    // The verifier refines on a cache of its own: the solver's narrowed intervals are set aside and given back after.
    if !store.ctx.cad().separate_caches {
        return verify_cad_outcome_inner(store, problem, outcome);
    }
    let solver = std::mem::take(&mut store.ctx.refined);
    let r = verify_cad_outcome_inner(store, problem, outcome);
    store.ctx.refined = solver;
    r
}

fn verify_cad_outcome_inner(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let (set, proof) = match outcome {
        EquationOutcome::Solved { set, proof } => (Some(set), proof),
        EquationOutcome::Empty { proof } => (None, proof),
        _ => return Ok(Evidence::Proven),
    };
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    if proven_as_cases(store, problem, outcome)? {
        return Ok(Evidence::Proven);
    }
    let n = problem.targets.len();
    let quantified = problem.formulas.iter().any(has_quantifier);
    let claimed = match set {
        Some(s) => normalize_set(store, s, Domain::Real)?,
        None if n > 0 => finite_set(&problem.targets, Vec::new())?,
        None => return fail("a statement is true or false"),
    };
    // EQUATION-CHECK1 part 4: a proof, with the exact values where the answer is wrong. The second decomposition below
    // stays as evidence of its own.
    let evidence = Evidence::proven_if(n > 0 && prove(store, problem, &claimed)?);
    // Coordinates: the parameters, then the unknowns.
    let mut names = problem.parameters.clone();
    names.extend(problem.targets.iter().cloned());
    // A decomposition in another legal order (with quantifiers: lifted in full, every cell, no early truth).
    #[cfg(feature = "profile")]
    if crate::core::profile::try_orders() {
        try_every_order(store, problem, &names, quantified);
    }
    let chosen = if store.ctx.cad().ranked_orders {
        measured!(
            "cad_verify_order",
            store.ctx,
            second_order(store, problem, &names, quantified)
        )?
    } else {
        let quantifiers = bound_quantifiers(store, problem, &names)?;
        Order {
            free: names.iter().rev().cloned().collect(),
            bound: (0..quantifiers.len()).collect(),
        }
    };
    let order: Vec<String> = chosen.free.clone();
    let Some(p) = cad_problem_in(store, problem, &order, Some(&chosen.bound))? else {
        return no_method("the problem is not polynomial");
    };
    let second = measured!("cad_verify_second", store.ctx, decompose(store, &p, quantified))?;
    if let SolutionSet::Truth(value) = claimed {
        if n != 0 || second.free != 0 || value != (second.root.truth == Some(true)) {
            return fail("the statement's truth differs from a second decomposition");
        }
        // The statement itself has no ends: both decompositions decide it for every value.
        return Ok(Evidence::Proven);
    }
    let index = |list: &[String], t: &String| list.iter().position(|x| x == t);
    // 1. Each claimed cell holds at a sample of it: the rows themselves, exactly; quantified rows by deciding the
    //    statement at a rational sample (a smaller decomposition), or by the second decomposition's cell there.
    //    Answers with parameters are checked by step 2 alone (case trees: the cases disjoint and covering).
    let samples = if problem.parameters.is_empty() {
        claimed_samples(store, problem, &claimed)?
    } else {
        Vec::new()
    };
    measured!(
        "cad_verify_samples",
        store.ctx,
        (|| -> Res<()> {
            for pt in &samples {
                store.ctx.tick(1)?;
                let holds = if !quantified {
                    rows_hold(store, problem, pt)?
                } else if pt.iter().all(|v| matches!(v, ExactValue::Rational(_))) {
                    let fixed = at_rational_point(store, problem, pt)?;
                    match cad_problem(store, &fixed, &[])? {
                        Some(q) => decompose(store, &q, false)?.root.truth == Some(true),
                        None => return no_method("a row is not a polynomial at a test value"),
                    }
                } else {
                    let at: Vec<ExactValue> = order
                        .iter()
                        .map(|t| pt[index(&problem.targets, t).expect("a target")].clone())
                        .collect();
                    locate(store, &second, &at)?.1
                };
                if !holds {
                    refute_point(store, &problem.targets, pt)?;
                    return fail("a point of the answer does not satisfy the rows");
                }
            }
            Ok(())
        })()
    )?;
    // 2. The second decomposition agrees at every one of its cells.
    let zero = ExactValue::Rational(rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?);
    let start = if matches!(claimed, SolutionSet::CaseTree(_)) {
        0
    } else {
        problem.parameters.len()
    };
    measured!(
        "cad_verify_cells",
        store.ctx,
        (|| -> Res<()> {
            for leaf in leaves(&second.root) {
                store.ctx.tick(1)?;
                let mut sample = leaf.sample.clone();
                sample.extend(std::iter::repeat_n(
                    zero.clone(),
                    second.free.saturating_sub(leaf.level),
                ));
                let point: Vec<ExactValue> = names
                    .iter()
                    .map(|t| sample[index(&order, t).expect("a name")].clone())
                    .collect();
                if contains(store, problem, &claimed, &point, &names, start)? != (leaf.truth == Some(true)) {
                    refute_point(store, &names, &point)?;
                    return fail("the answer differs from a decomposition in another variable order");
                }
            }
            Ok(())
        })()
    )?;
    Ok(evidence)
}

/// One order of a decomposition: the free names in order, and the bound variables' order (indices into
/// `cad_problem`'s order, permuted only within blocks of equal quantifiers).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    /// The free names, outermost first.
    pub free: Vec<String>,
    /// The bound variables' order.
    pub bound: Vec<usize>,
}

/// The permutations of 0…n − 1 in lexicographic order, at most `cap` of them.
pub(super) fn permutations(n: usize, cap: usize) -> Vec<Vec<usize>> {
    fn walk(prefix: &mut Vec<usize>, used: &mut [bool], cap: usize, out: &mut Vec<Vec<usize>>) {
        if out.len() >= cap {
            return;
        }
        if prefix.len() == used.len() {
            out.push(prefix.clone());
            return;
        }
        for i in 0..used.len() {
            if !used[i] {
                used[i] = true;
                prefix.push(i);
                walk(prefix, used, cap, out);
                prefix.pop();
                used[i] = false;
            }
        }
    }
    let mut out = Vec::new();
    walk(&mut Vec::new(), &mut vec![false; n], cap, &mut out);
    out
}

/// The legal orders of a decomposition (spec §7.2.5): the free names in any order, and each block of equal
/// quantifiers in any order; the solver's order (the names as given, the blocks as `cad_problem` makes them) first.
/// At most `cap` orders, in a fixed enumeration.
pub fn legal_orders(names: &[String], quantifiers: &[Quantifier], cap: usize) -> Vec<Order> {
    let blocks = quantifier_blocks(quantifiers);
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for (i, b) in blocks.iter().enumerate() {
        if groups.len() <= *b {
            groups.push(Vec::new());
        }
        groups[*b].push(i);
    }
    // The bound orders: the product of each block's permutations.
    let mut bound: Vec<Vec<usize>> = vec![Vec::new()];
    for g in &groups {
        let mut next = Vec::new();
        for prefix in &bound {
            for p in permutations(g.len(), cap) {
                let mut b = prefix.clone();
                b.extend(p.iter().map(|&i| g[i]));
                next.push(b);
                if next.len() >= cap {
                    break;
                }
            }
            if next.len() >= cap {
                break;
            }
        }
        bound = next;
    }
    let mut out = Vec::new();
    'all: for f in permutations(names.len(), cap) {
        for b in &bound {
            out.push(Order {
                free: f.iter().map(|&i| names[i].clone()).collect(),
                bound: b.clone(),
            });
            if out.len() >= cap {
                break 'all;
            }
        }
    }
    out
}

/// At most this many legal orders other than the solver's are ranked (all of them for four free names or fewer).
const RANKED_ORDERS: usize = 24;

/// The second decomposition's order (spec §7.2.5, decisions 39 and 40): among the legal orders other than the
/// solver's, the one whose first projection has the least sotd, then the fewest polynomials, then the first in the
/// enumeration (with more than [`RANKED_ORDERS`] candidates, those first and the free names reversed). The solver's own
/// order when it is the only legal one: the check then repeats the solver's order. A heuristic chooses only speed:
/// every order decomposes the same rows.
fn second_order(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    names: &[String],
    quantified: bool,
) -> Res<Order> {
    let quantifiers = bound_quantifiers(store, problem, names)?;
    let mut orders = legal_orders(names, &quantifiers, RANKED_ORDERS + 1);
    let solver = orders.remove(0);
    let reversed = Order {
        free: names.iter().rev().cloned().collect(),
        bound: solver.bound.clone(),
    };
    if reversed != solver && !orders.contains(&reversed) {
        orders.push(reversed);
    }
    let mut best: Option<((u64, usize), Order)> = None;
    for o in orders {
        store.ctx.tick(1)?;
        let Some(q) = cad_problem_in(store, problem, &o.free, Some(&o.bound))? else {
            continue;
        };
        let projection = first_projection(store, &q, quantified)?;
        let key = (sotd(&projection), projection.basis.iter().map(Vec::len).sum::<usize>());
        if best.as_ref().is_none_or(|(k, _)| key < *k) {
            best = Some((key, o));
        }
    }
    Ok(best.map_or(solver, |(_, o)| o))
}

/// W2d Gate 0 (measurements only): the second decomposition in every legal order, each on its own context with the
/// page's work budget, as an observation, with the order's sotd and the number of its projection's polynomials; the
/// run's context then hands out root identities above theirs.
#[cfg(feature = "profile")]
fn try_every_order(store: &mut ExpressionStore, problem: &RelationProblem, names: &[String], quantified: bool) {
    let Ok(quantifiers) = bound_quantifiers(store, problem, names) else {
        return;
    };
    for order in legal_orders(names, &quantifiers, 720) {
        let mut fresh = crate::core::execution::Ctx::new(20_000_000_000, u64::MAX / 4);
        fresh.skip_root_ids_to(store.ctx.root_ids());
        let saved = std::mem::replace(&mut store.ctx, fresh);
        let r = crate::core::profile::observing_in(|| -> Res<(bool, u64, usize)> {
            let Some(q) = cad_problem_in(store, problem, &order.free, Some(&order.bound))? else {
                return Ok((false, 0, 0));
            };
            let projection = first_projection(store, &q, quantified)?;
            let measure = (sotd(&projection), projection.basis.iter().map(Vec::len).sum());
            let finished = decompose(store, &q, quantified).is_ok();
            Ok((finished, measure.0, measure.1))
        });
        let work = store.ctx.usage().0;
        let ids = store.ctx.root_ids();
        store.ctx = saved;
        store.ctx.skip_root_ids_to(ids);
        let (finished, sotd, polys) = r.unwrap_or((false, 0, 0));
        let label = format!("{} | {:?}", order.free.join(","), order.bound);
        crate::core::profile::order_tried(label, work, finished, sotd, polys);
    }
}

#[cfg(test)]
mod order_tests {
    use super::{Order, legal_orders};
    use crate::core::cad::decompose::Quantifier;

    fn names(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn every_order_of_the_free_names_with_the_solvers_first() {
        let orders = legal_orders(&names(&["x", "y", "z"]), &[], 100);
        assert_eq!(orders.len(), 6);
        assert_eq!(orders[0].free, names(&["x", "y", "z"]));
        assert_eq!(orders[1].free, names(&["x", "z", "y"]));
        assert_eq!(orders[5].free, names(&["z", "y", "x"]));
        assert!(orders.iter().all(|o| o.bound.is_empty()));
    }

    #[test]
    fn bound_variables_move_only_within_their_block() {
        use Quantifier::{Exists, Forall};
        let orders = legal_orders(&names(&["m"]), &[Forall, Forall, Exists, Forall], 100);
        // Blocks {0, 1}, {2}, {3}: two orders, the solver's first.
        assert_eq!(
            orders,
            vec![
                Order {
                    free: names(&["m"]),
                    bound: vec![0, 1, 2, 3]
                },
                Order {
                    free: names(&["m"]),
                    bound: vec![1, 0, 2, 3]
                },
            ]
        );
        // One free name and blocks of one variable: the solver's order only.
        assert_eq!(legal_orders(&names(&["a"]), &[Forall, Exists], 100).len(), 1);
    }

    #[test]
    fn the_enumeration_stops_at_the_cap() {
        let orders = legal_orders(&names(&["a", "b", "c", "d", "e"]), &[], 25);
        assert_eq!(orders.len(), 25);
        assert_eq!(orders[0].free, names(&["a", "b", "c", "d", "e"]));
    }
}
