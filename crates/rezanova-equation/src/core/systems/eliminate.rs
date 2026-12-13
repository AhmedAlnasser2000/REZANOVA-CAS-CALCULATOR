// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Systems with exp, log, trig or radicals of the targets, by elimination (port of `core/systems/eliminate.ts`, W0C-1
//! PORT4): an equation in which some target v occurs only as c·v (c a nonzero constant, no target elsewhere in the
//! term) is solved for v = −rest/c and v is substituted everywhere else. Each step is an equivalence. When one target
//! is left, its problem goes to slices 1–5 (`decide_one`). The tuples are rebuilt by substituting back:
//! - a finite set gives points (a closed form that is undefined there drops the point);
//! - a real family {cⱼ} + P·ℤ gives the `periodic` kind in a fresh integer k;
//! - a target that is free (no equation left) gives a parametric set when the eliminated expressions are defined
//!   everywhere (exp, sin, cos, polynomials).
//!
//! When no target is isolable, the remaining square system goes to certified numerics (EQUATION-CERTIFIED-NUMERICS1
//! PR B), with range rows as its search box.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::decision::rational_form::owners;
use crate::core::execution::Res;
use crate::core::numeric::identity::distribute;
use crate::core::numeric::systems::{SearchRange, SystemRoots, satisfies_range, solve_square_system};
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::product::Decide;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node, is_symbol_name};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Point, PointValue, SolutionSet, finite_set, normalize_set, value_expression, value_key,
};
use crate::core::systems::polynomial::SystemResult;

const CERTIFIED_NUMERICS: &str = "EQUATION-CERTIFIED-NUMERICS1";

struct Eliminated {
    v: String,
    value: ExprId,
}

fn has(store: &mut ExpressionStore, id: ExprId, v: &str) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.iter().any(|s| s == v))
}

fn empty_cases(order: &[String]) -> Res<SystemResult> {
    Ok(SystemResult::Cases(vec![ParamCase {
        conditions: Vec::new(),
        set: finite_set(order, Vec::new())?,
    }]))
}

fn cases(set: SolutionSet) -> SystemResult {
    SystemResult::Cases(vec![ParamCase {
        conditions: Vec::new(),
        set,
    }])
}

/// Whether a number-only equation is false: exactly nonzero, or (over ℝ) of nonzero certified sign.
fn false_equation(store: &mut ExpressionStore, e: ExprId, domain: Domain) -> Res<bool> {
    Ok(match evaluate_exact(store, e, domain)? {
        Evaluation::Exact(v) => !matches!(v, ExactValue::Rational(q) if q.num.is_zero()),
        _ => domain == Domain::Real && real_sign(store, e)? != 0,
    })
}

/// A system decided by elimination, then the one remaining target (`decideByElimination`).
pub fn decide_by_elimination(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide_one: &mut Decide,
    ranges: &BTreeMap<String, SearchRange>,
    rows: &[Relation],
) -> Res<SystemResult> {
    let mut equations = Vec::new();
    for r in problem.relations.iter().filter(|r| r.op == Op::Eq) {
        let d = store.sub(r.lhs, r.rhs)?;
        equations.push(distribute(store, d)?);
    }
    let mut targets = problem.targets.clone();
    let mut eliminated: Vec<Eliminated> = Vec::new();
    while targets.len() > 1 {
        store.ctx.tick(1)?;
        let Some((index, v, value)) = pick(store, &equations, &targets)? else {
            // No target occurs linearly: the remaining square system goes to certified numerics (PR B).
            return numeric_remainder(store, problem, &equations, &targets, &eliminated, ranges);
        };
        eliminated.push(Eliminated { v: v.clone(), value });
        // Numeric multiples are distributed after substituting, so −(y − z) leaves z isolable as a term of its own.
        let env = BTreeMap::from([(v.clone(), value)]);
        let mut next = Vec::with_capacity(equations.len());
        for (i, e) in equations.iter().enumerate() {
            if i == index {
                continue;
            }
            let s = store.substitute(*e, &env)?;
            next.push(distribute(store, s)?);
        }
        equations = next;
        let last = eliminated.len() - 1;
        for e in eliminated.iter_mut().take(last) {
            e.value = store.substitute(e.value, &env)?;
        }
        targets.retain(|t| *t != v);
        equations.retain(|e| !store.number_value(*e).is_some_and(|q| q.num.is_zero()));
    }
    let x = targets[0].clone();
    let mut in_x = Vec::new();
    let mut leftover = Vec::new();
    for e in &equations {
        if has(store, *e, &x)? {
            in_x.push(*e);
        } else {
            leftover.push(*e);
        }
    }
    for e in leftover {
        if false_equation(store, e, problem.domain)? {
            return empty_cases(&problem.targets);
        }
    }
    let order = &problem.targets;
    let tuple = |store: &mut ExpressionStore, xv: ExprId| -> Res<Vec<ExprId>> {
        let mut out = Vec::with_capacity(order.len());
        for t in order {
            out.push(if *t == x {
                xv
            } else {
                let e = eliminated.iter().find(|e| e.v == *t).expect("eliminated");
                store.substitute(e.value, &BTreeMap::from([(x.clone(), xv)]))?
            });
        }
        Ok(out)
    };
    if in_x.is_empty() {
        // x is free: the eliminated targets are functions of x, defined everywhere only for exp, sin, cos and
        // polynomials.
        let mut unsafe_domain = false;
        'outer: for e in &eliminated {
            for n in store.postorder(&[e.value])? {
                let bad = match store.node(n).clone() {
                    Node::Apply { func, .. } => !matches!(func, Func::Exp | Func::Sin | Func::Cos),
                    Node::Pow { exponent, .. } => {
                        has(store, n, &x)?
                            && store
                                .number_value(exponent)
                                .is_none_or(|q| !q.den.is_one() || q.num.is_negative())
                    }
                    _ => false,
                };
                if bad {
                    unsafe_domain = true;
                    break 'outer;
                }
            }
        }
        if unsafe_domain {
            return Ok(SystemResult::Refused(format!(
                "{}: a free target whose eliminated expressions have a restricted domain (follow-up ledger)",
                owners::SYSTEMS
            )));
        }
        let xs = store.symbol(&x)?;
        let values = tuple(store, xs)?;
        return Ok(cases(SolutionSet::Parametric {
            variables: order.clone(),
            values,
            free_parameters: vec![x.clone()],
            constraints: Vec::new(),
        }));
    }
    // The one-target problem; where an eliminated expression is undefined, its point is dropped when rebuilt.
    // Range rows on x bound the one-target search; rows on eliminated targets filter the rebuilt points.
    let own = |store: &mut ExpressionStore, r: &Relation| -> Res<bool> {
        let d = store.sub(r.lhs, r.rhs)?;
        Ok(store.free_symbols(&[d])?.iter().all(|s| *s == x))
    };
    let mut relations = Vec::new();
    for e in &in_x {
        let zero = store.integer(BigInt::ZERO)?;
        relations.push(Relation {
            op: Op::Eq,
            lhs: *e,
            rhs: zero,
        });
    }
    for r in rows {
        if own(store, r)? {
            relations.push(*r);
        }
    }
    let one = relation_problem(store, ProblemInput::new(problem.domain, relations, vec![x.clone()]))?;
    let o = decide_one(store, &one)?;
    let raw = match &o {
        EquationOutcome::Empty { .. } => return empty_cases(order),
        EquationOutcome::Solved { set, .. } => set.clone(),
        EquationOutcome::Undecided(r)
        | EquationOutcome::IncompleteImplementation(r)
        | EquationOutcome::Unsupported(r) => return Ok(SystemResult::Refused(r.clone())),
        EquationOutcome::Resource(_) => {
            return Ok(SystemResult::Refused(format!("{}: a resource stop", owners::SYSTEMS)));
        }
    };
    let set = normalize_set(store, &raw, problem.domain)?;
    let Some(rebuilt) = rebuild(store, &set, order, &x, &tuple, problem)? else {
        return Ok(SystemResult::Refused(format!(
            "{}: {} answers of the remaining target in a system with kernels (follow-up ledger)",
            owners::SYSTEMS,
            raw.kind()
        )));
    };
    let mut others = Vec::new();
    for r in rows {
        if !own(store, r)? {
            others.push(*r);
        }
    }
    if others.is_empty() {
        return Ok(cases(rebuilt));
    }
    let SolutionSet::Finite { points, .. } = rebuilt else {
        return Ok(SystemResult::Refused(format!(
            "{}: range rows on eliminated targets with an infinite answer (follow-up ledger)",
            owners::SYSTEMS
        )));
    };
    let mut kept: Vec<Point> = Vec::new();
    for p in points {
        let mut inside = Vec::with_capacity(order.len());
        for (i, t) in order.iter().enumerate() {
            let e = value_expression(store, &p[i])?;
            inside.push(satisfies_range(store, e, ranges.get(t))?);
        }
        if inside.iter().any(Option::is_none) {
            return Ok(SystemResult::Refused(format!(
                "{CERTIFIED_NUMERICS}: a solution on the boundary of a range row"
            )));
        }
        if inside.iter().all(|v| *v == Some(true)) {
            kept.push(p);
        }
    }
    Ok(cases(finite_set(order, kept)?))
}

type Tuple<'a> = dyn Fn(&mut ExpressionStore, ExprId) -> Res<Vec<ExprId>> + 'a;

/// The tuples of a one-target answer, or `None` for a set kind that cannot be rebuilt (`rebuild`).
fn rebuild(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    order: &[String],
    x: &str,
    tuple: &Tuple,
    problem: &RelationProblem,
) -> Res<Option<SolutionSet>> {
    match set {
        SolutionSet::Finite { points, .. } => {
            let mut out = Vec::new();
            for p in points {
                let xv = &p[0];
                let e = value_expression(store, xv)?;
                let ids = tuple(store, e)?;
                let mut defined = true;
                for id in &ids {
                    if matches!(evaluate_exact(store, *id, problem.domain)?, Evaluation::Undefined(_)) {
                        defined = false;
                        break;
                    }
                }
                if !defined {
                    continue;
                }
                out.push(
                    ids.iter()
                        .enumerate()
                        .map(|(i, id)| {
                            if order[i] == x {
                                xv.clone()
                            } else {
                                PointValue::Expression(*id)
                            }
                        })
                        .collect(),
                );
            }
            Ok(Some(finite_set(order, out)?))
        }
        SolutionSet::PeriodicSet(ps) => {
            let mut ok = true;
            for c in &ps.components {
                let (Endpoint::Value(lo), Endpoint::Value(hi)) = (&c.lo, &c.hi) else {
                    ok = false;
                    break;
                };
                if !c.lo_closed || !c.hi_closed || value_key(store, lo)? != value_key(store, hi)? {
                    ok = false;
                    break;
                }
            }
            let infinite = |e: &Endpoint| matches!(e, Endpoint::Infinity(_));
            if !ok || !infinite(&ps.range.lo) || !infinite(&ps.range.hi) {
                return Ok(None);
            }
            let mut roots = Vec::new();
            for r in &problem.relations {
                roots.push(r.lhs);
                roots.push(r.rhs);
            }
            let mut k = "k".to_string();
            let mut i = 1;
            while !is_symbol_name(&k) || order.contains(&k) || store.free_symbols(&roots)?.contains(&k) {
                k = format!("k{i}");
                i += 1;
            }
            let period = value_expression(store, &ps.period)?;
            let mut sets = Vec::with_capacity(ps.components.len());
            for c in &ps.components {
                let Endpoint::Value(lo) = &c.lo else {
                    unreachable!("checked");
                };
                let l = value_expression(store, lo)?;
                let ks = store.symbol(&k)?;
                let m = store.mul(&[ks, period])?;
                let a = store.add(&[l, m])?;
                sets.push(SolutionSet::Periodic {
                    variables: order.to_vec(),
                    values: tuple(store, a)?,
                    integer_parameters: vec![k.clone()],
                    constraints: Vec::new(),
                });
            }
            Ok(Some(if sets.len() == 1 {
                sets.remove(0)
            } else {
                SolutionSet::Union(sets)
            }))
        }
        SolutionSet::Periodic {
            values,
            integer_parameters,
            constraints,
            ..
        } => Ok(Some(SolutionSet::Periodic {
            variables: order.to_vec(),
            values: tuple(store, values[0])?,
            integer_parameters: integer_parameters.clone(),
            constraints: constraints.clone(),
        })),
        SolutionSet::Union(sets) => {
            let mut out = Vec::with_capacity(sets.len());
            for s in sets {
                let Some(r) = rebuild(store, s, order, x, tuple, problem)? else {
                    return Ok(None);
                };
                out.push(r);
            }
            Ok(Some(SolutionSet::Union(out)))
        }
        _ => Ok(None),
    }
}

/// The square remainder of a system after exact elimination, solved by certified numerics; eliminated targets rebuilt
/// (`numericRemainder`).
fn numeric_remainder(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    equations: &[ExprId],
    targets: &[String],
    eliminated: &[Eliminated],
    ranges: &BTreeMap<String, SearchRange>,
) -> Res<SystemResult> {
    let order = &problem.targets;
    let mut live = Vec::new();
    for e in equations {
        if store.free_symbols(&[*e])?.iter().any(|s| targets.contains(s)) {
            live.push(*e);
            continue;
        }
        if false_equation(store, *e, problem.domain)? {
            return empty_cases(order);
        }
    }
    if problem.domain != Domain::Real {
        return Ok(SystemResult::Refused(format!(
            "{CERTIFIED_NUMERICS}: no target can be isolated exactly in a complex system with kernels (certified numerics is real only)"
        )));
    }
    if live.len() != targets.len() {
        return Ok(SystemResult::Refused(format!(
            "{CERTIFIED_NUMERICS}: {} equations in {} unknowns with no unknown isolable exactly (certified numerics takes square systems)",
            live.len(),
            targets.len()
        )));
    }
    let own_ranges: BTreeMap<String, SearchRange> = targets
        .iter()
        .filter_map(|t| ranges.get(t).map(|r| (t.clone(), r.clone())))
        .collect();
    let points = match solve_square_system(store, &live, targets, &own_ranges)? {
        SystemRoots::Refused(r) => return Ok(SystemResult::Refused(format!("{}: {}", r.owner, r.detail))),
        SystemRoots::Points(points) => points,
    };
    let mut out: Vec<Point> = Vec::new();
    for p in points {
        let env: BTreeMap<String, ExprId> = targets.iter().cloned().zip(p.iter().copied()).collect();
        let mut tuple = Vec::with_capacity(order.len());
        for t in order {
            tuple.push(match env.get(t) {
                Some(v) => *v,
                None => {
                    let e = eliminated.iter().find(|e| e.v == *t).expect("eliminated");
                    store.substitute(e.value, &env)?
                }
            });
        }
        // An eliminated target undefined there (a log of a negative value) drops the point.
        let mut undefined = false;
        for id in &tuple {
            if matches!(enclose(store, *id, 64)?, Enclosed::Undefined(_)) {
                undefined = true;
                break;
            }
        }
        if undefined {
            continue;
        }
        let mut inside = Vec::with_capacity(order.len());
        for (i, t) in order.iter().enumerate() {
            inside.push(satisfies_range(store, tuple[i], ranges.get(t))?);
        }
        if inside.iter().any(Option::is_none) {
            return Ok(SystemResult::Refused(format!(
                "{CERTIFIED_NUMERICS}: a solution on the boundary of a range row"
            )));
        }
        if inside.iter().all(|v| *v == Some(true)) {
            out.push(tuple.iter().map(|id| PointValue::Expression(*id)).collect());
        }
    }
    Ok(cases(finite_set(order, out)?))
}

/// An equation and a target in it that occurs only as c·v with a nonzero constant c; v = −rest/c (`pick`).
fn pick(store: &mut ExpressionStore, equations: &[ExprId], targets: &[String]) -> Res<Option<(usize, String, ExprId)>> {
    let mut candidates: Vec<(usize, String, ExprId, u32)> = Vec::new();
    for (index, e) in equations.iter().enumerate() {
        let terms = match store.node(*e) {
            Node::Add(args) => args.clone(),
            _ => vec![*e],
        };
        for v in targets {
            let mut c = Vec::new();
            let mut ok = true;
            let mut rest = Vec::new();
            for t in &terms {
                if !has(store, *t, v)? {
                    rest.push(*t);
                    continue;
                }
                let sv = store.symbol(v)?;
                if *t == sv {
                    c.push(store.integer(1u64)?);
                    continue;
                }
                if let Node::Mul(args) = store.node(*t).clone()
                    && args.iter().filter(|a| **a == sv).count() == 1
                {
                    let mut all = true;
                    for a in &args {
                        if *a != sv && !store.free_symbols(&[*a])?.is_empty() {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        let others: Vec<ExprId> = args.iter().copied().filter(|a| *a != sv).collect();
                        c.push(store.mul(&others)?);
                        continue;
                    }
                }
                ok = false;
                break;
            }
            if !ok || c.is_empty() {
                continue;
            }
            let coefficient = store.add(&c)?;
            match evaluate_exact(store, coefficient, Domain::Complex)? {
                Evaluation::Exact(ExactValue::Rational(q)) if q.num.is_zero() => continue,
                Evaluation::Exact(_) => {}
                _ => continue,
            }
            let mut parts = vec![store.integer(BigInt::ZERO)?];
            parts.extend(rest);
            let rest_sum = store.add(&parts)?;
            // Prefer isolations whose value involves no other target, then none inside a kernel.
            let other = store.free_symbols(&[rest_sum])?.iter().any(|s| targets.contains(s));
            let mut kernel = false;
            for n in store.postorder(&[rest_sum])? {
                if matches!(store.node(n), Node::Apply { .. }) {
                    kernel = true;
                    break;
                }
            }
            let score = if other { 2 } else { 0 } + u32::from(kernel);
            let n = store.neg(rest_sum)?;
            let value = store.div(n, coefficient)?;
            candidates.push((index, v.clone(), value, score));
        }
    }
    candidates.sort_by_key(|c| c.3);
    Ok(candidates.into_iter().next().map(|(i, v, value, _)| (i, v, value)))
}
