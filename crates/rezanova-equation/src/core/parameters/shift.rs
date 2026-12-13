// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The shift test (port of `core/parameters/shift.ts`, W0C-1 PORT4): polynomial decomposition with a linear inner
//! component, P = f∘(x + s). For a polynomial equation P(x) = 0 of degree n ≥ 3 whose coefficients carry several
//! parameters, with a rational leading coefficient aₙ, the substitution x = t − s with s = aₙ₋₁/(n·aₙ) removes the
//! tⁿ⁻¹ term (Tschirnhaus). When Q(t) = P(t − s) has at most one parameter left ((x + a)¹³ − b → t¹³ − b, decided by
//! exact cells at any degree), Q is decided instead and every value maps back by x = t − s, which is increasing: a
//! closed form v becomes v − s, and the i-th real root of Q the i-th real root of P. Cases are conditions on the
//! parameters only, so they carry over. `None` when the test does not apply or does not reduce the parameters; the
//! verifier checks the outcome against the original problem like any other.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, constant_value, exps, fraction_of, to_expression};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Op, ProblemInput, Relation, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{
    Case, EquationOutcome, PointValue, RootValue, SolutionSet, normalize_set, value_expression,
};
use crate::core::representation::transform::ProofLogBuilder;

/// The shifted problem, the shift s and the original polynomial P.
pub struct ShiftPlan {
    /// Q(t) = 0.
    pub sub: RelationProblem,
    /// The shift.
    pub s: ExprId,
    /// P.
    pub p: ExprId,
}

fn constant(m: &MPoly) -> bool {
    m.terms.keys().all(|k| exps(k).iter().all(|e| *e == 0))
}

/// The shifted problem when the test applies and leaves at most one parameter (decided by exact cells) (`shiftPlan`).
pub fn shift_plan(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<ShiftPlan>> {
    if problem.targets.len() != 1
        || problem.parameters.len() < 2
        || problem.relations.len() != 1
        || problem.relations[0].op != Op::Eq
        || !problem.conditions.is_empty()
        || !problem.formulas.is_empty()
        || !problem.generators.is_empty()
        || !problem.constraints.is_empty()
    {
        return Ok(None);
    }
    let x = problem.targets[0].clone();
    let p = store.sub(problem.relations[0].lhs, problem.relations[0].rhs)?;
    let vars: Vec<String> = std::iter::once(x.clone())
        .chain(problem.parameters.iter().cloned())
        .collect();
    let Some(f) = fraction_of(store, p, &vars)? else {
        return Ok(None);
    };
    if !constant(&f.den) {
        return Ok(None);
    }
    let c = coefficients_in(&f.num, 0);
    let n = c.len() as isize - 1;
    if n < 3 {
        return Ok(None);
    }
    let n = n as usize;
    if c[n].terms.is_empty() || !constant(&c[n]) || c[n - 1].terms.is_empty() {
        return Ok(None);
    }
    // s = aₙ₋₁/(n·aₙ), a polynomial in the parameters (aₙ is a nonzero rational).
    let an = constant_value(&mut store.ctx, &c[n])?;
    let r = rational(&mut store.ctx, an.den.clone(), &an.num * &BigInt::from(n as u64))?;
    let k = store.number(r)?;
    let e = to_expression(store, &c[n - 1])?;
    let s = store.mul(&[k, e])?;
    let sym = store.symbol(&x)?;
    let moved = store.sub(sym, s)?;
    let mut env = BTreeMap::new();
    env.insert(x.clone(), moved);
    let substituted = store.substitute(p, &env)?;
    let Some(shifted) = fraction_of(store, substituted, &vars)? else {
        return Ok(None);
    };
    let lhs = to_expression(store, &shifted.num)?;
    let rhs = store.integer(BigInt::ZERO)?;
    let sub = relation_problem(
        store,
        ProblemInput::new(
            problem.domain,
            vec![Relation { op: Op::Eq, lhs, rhs }],
            problem.targets.clone(),
        ),
    )?;
    Ok(if sub.parameters.len() <= 1 {
        Some(ShiftPlan { sub, s, p })
    } else {
        None
    })
}

/// The problem decided through its shift, or `None` (`decideShifted`).
pub fn decide_shifted(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide: &mut dyn FnMut(&mut ExpressionStore, &RelationProblem) -> Res<EquationOutcome>,
) -> Res<Option<EquationOutcome>> {
    let Some(plan) = shift_plan(store, problem)? else {
        return Ok(None);
    };
    let out = decide(store, &plan.sub)?;
    let proof = Box::new(ProofLogBuilder::new(problem).build());
    let set = match out {
        EquationOutcome::Empty { .. } => return Ok(Some(EquationOutcome::Empty { proof })),
        EquationOutcome::Solved { set, .. } => set,
        _ => return Ok(None),
    };
    let x = &problem.targets[0];
    let mapped = map_set(store, &set, &mut |store, v| back(store, v, plan.s, plan.p, x))?;
    Ok(match mapped {
        Some(m) => Some(EquationOutcome::Solved {
            set: normalize_set(store, &m, problem.domain)?,
            proof,
        }),
        None => None,
    })
}

fn back(store: &mut ExpressionStore, v: &PointValue, s: ExprId, p: ExprId, x: &str) -> Res<Option<PointValue>> {
    if let PointValue::Root(r) = v {
        return Ok(if r.variable == x {
            Some(PointValue::Root(Box::new(RootValue {
                poly: p,
                variable: x.to_string(),
                index: r.index,
                lo: None,
                hi: None,
            })))
        } else {
            None
        });
    }
    let id = match v {
        PointValue::Expression(id) => *id,
        _ => value_expression(store, v)?,
    };
    Ok(Some(PointValue::Expression(store.sub(id, s)?)))
}

type MapValue<'a> = dyn FnMut(&mut ExpressionStore, &PointValue) -> Res<Option<PointValue>> + 'a;

fn map_set(store: &mut ExpressionStore, set: &SolutionSet, f: &mut MapValue) -> Res<Option<SolutionSet>> {
    match set {
        SolutionSet::Finite { variables, points } => {
            let mut out = Vec::with_capacity(points.len());
            let mut all = true;
            for p in points {
                let mut q = Vec::with_capacity(p.len());
                for v in p {
                    match f(store, v)? {
                        Some(w) => q.push(w),
                        None => all = false,
                    }
                }
                out.push(q);
            }
            Ok(all.then(|| SolutionSet::Finite {
                variables: variables.clone(),
                points: out,
            }))
        }
        SolutionSet::CaseTree(cases) => {
            let mut out = Vec::with_capacity(cases.len());
            let mut all = true;
            for k in cases {
                match map_set(store, &k.set, f)? {
                    Some(set) => out.push(Case {
                        conditions: k.conditions.clone(),
                        set,
                    }),
                    None => all = false,
                }
            }
            Ok(all.then_some(SolutionSet::CaseTree(out)))
        }
        _ => Ok(None),
    }
}
