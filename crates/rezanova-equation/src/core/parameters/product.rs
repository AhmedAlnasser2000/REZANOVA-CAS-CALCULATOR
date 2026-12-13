// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The zero-product split (port of `core/parameters/product.ts`, W0C-1 PORT4; factor first): P = ∏ Fᵢ = 0 with every
//! Fᵢ a polynomial in the target and the parameters (defined everywhere) holds exactly when some Fᵢ = 0, so each
//! factor is decided on its own and the cases combine as a product: conditions concatenated, finite sets united. `None`
//! when the equation is not such a product, when a factor is free of the target, or when a factor's outcome is not a
//! finite set or a case tree of finite sets.

use rezanova_bigint::BigInt;

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::algebra::multivariate::{degree_in, present};
use crate::core::cad::recursive::{from_mpoly, to_expression};
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{exps, fraction_of};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, Op, ProblemInput, Relation, RelationProblem, relation_problem};
use crate::core::representation::solution_set::{EquationOutcome, Point, SolutionSet, finite_set};

/// A decision procedure for a relation problem.
pub type Decide<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem) -> Res<EquationOutcome> + 'a;

/// The factors of a zero product in the target, or `None` (`productFactors`).
pub fn product_factors(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<Vec<ExprId>>> {
    if problem.targets.len() != 1
        || problem.relations.len() != 1
        || problem.relations[0].op != Op::Eq
        || !problem.conditions.is_empty()
        || !problem.formulas.is_empty()
        || !problem.generators.is_empty()
        || !problem.constraints.is_empty()
    {
        return Ok(None);
    }
    let x = &problem.targets[0];
    let Relation { lhs, rhs, .. } = problem.relations[0];
    let zero = |s: &ExpressionStore, e: ExprId| s.number_value(e).is_some_and(|v| v.num.is_zero());
    let side = if zero(store, rhs) {
        Some(lhs)
    } else if zero(store, lhs) {
        Some(rhs)
    } else {
        None
    };
    let mut vars = vec![x.clone()];
    vars.extend(problem.parameters.iter().cloned());
    #[cfg(feature = "profile")]
    if let Some(s) = side
        && !matches!(store.node(s), Node::Mul(_))
        && vars.len() >= 2
    {
        profile_side(store, s, &vars);
    }
    let Some(Node::Mul(args)) = side.map(|s| store.node(s).clone()) else {
        return match side {
            Some(s) if vars.len() >= 2 => factored_side(store, s, &vars),
            _ => Ok(None),
        };
    };
    let mut factors = Vec::new();
    for raw in args {
        // A power of a factor vanishes with the factor; a number factor never vanishes.
        let base = match store.node(raw).clone() {
            Node::Pow { base, exponent }
                if store
                    .number_value(exponent)
                    .is_some_and(|e| e.num > BigInt::ZERO && e.den.is_one()) =>
            {
                base
            }
            _ => raw,
        };
        if store.number_value(base).is_some() {
            continue;
        }
        if !store.free_symbols(&[base])?.contains(x) || !polynomial(store, base, &vars)? {
            return Ok(None);
        }
        factors.push(base);
    }
    Ok(if factors.len() >= 2 { Some(factors) } else { None })
}

/// W2c: a side not written as a product, factored as a polynomial in the target and the parameters
/// (`docs/architecture/equation/w2-spec.md` §6.2.5). Its distinct irreducible factors when there are two or more and
/// each has positive degree in the target; `None` when a factor is free of the target (a content in the parameters,
/// refused as for a written product), past the cap, or when the side is not a polynomial in two or more variables.
fn factored_side(store: &mut ExpressionStore, side: ExprId, vars: &[String]) -> Res<Option<Vec<ExprId>>> {
    let Some(f) = fraction_of(store, side, vars)? else {
        return Ok(None);
    };
    if !f.den.terms.keys().all(|k| exps(k).iter().all(|d| *d == 0)) {
        return Ok(None);
    }
    let n = vars.len();
    let levels: Vec<usize> = (1..=n).collect();
    let r = from_mpoly(&mut store.ctx, &f.num, &levels, n)?;
    if present(&r, n).len() < 2 || degree_in(&r, n, 1) <= 0 {
        return Ok(None);
    }
    let Some(fz) = factor_capped(&mut store.ctx, &r, n)? else {
        return Ok(None);
    };
    if fz.factors.len() < 2 || fz.factors.iter().any(|(g, _)| degree_in(g, n, 1) <= 0) {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(fz.factors.len());
    for (g, _) in &fz.factors {
        out.push(to_expression(store, g, n, vars)?);
    }
    Ok(Some(out))
}

/// W2c's profile: a side not written as a product, read as a polynomial in the target and the parameters on a
/// separate context (the run's own context and work are put back untouched; reading adds no nodes).
#[cfg(feature = "profile")]
fn profile_side(store: &mut ExpressionStore, side: ExprId, vars: &[String]) {
    let own = std::mem::replace(
        &mut store.ctx,
        crate::core::execution::Ctx::new(u64::MAX / 4, u64::MAX / 4),
    );
    crate::core::profile::observe(true);
    let read = fraction_of(store, side, vars);
    crate::core::profile::observe(false);
    store.ctx = own;
    let Ok(Some(f)) = read else { return };
    if !f.den.terms.keys().all(|k| exps(k).iter().all(|d| *d == 0)) {
        return;
    }
    let mut terms = Vec::new();
    for (k, q) in f.num.terms.iter() {
        let e: Vec<usize> = exps(k).iter().map(|&d| d.max(0) as usize).collect();
        terms.push((e, q.clone()));
    }
    if terms.iter().any(|(e, _)| e[0] > 0) {
        crate::core::profile::shape("product", 0, &terms);
    }
}

fn polynomial(store: &mut ExpressionStore, e: ExprId, vars: &[String]) -> Res<bool> {
    Ok(fraction_of(store, e, vars)?.is_some_and(|f| f.den.terms.keys().all(|k| exps(k).iter().all(|d| *d == 0))))
}

/// The product's cases, each factor decided on its own (`decideProduct`).
pub fn decide_product(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide: &mut Decide,
) -> Res<Option<Vec<ParamCase>>> {
    let Some(factors) = product_factors(store, problem)? else {
        return Ok(None);
    };
    let mut combined: Vec<(Vec<Condition>, Vec<Point>)> = vec![(Vec::new(), Vec::new())];
    for f in factors {
        let fp = factor_problem(store, problem, f)?;
        let out = decide(store, &fp)?;
        let Some(cases) = cases_of(&out) else {
            return Ok(None);
        };
        let mut next = Vec::with_capacity(combined.len() * cases.len());
        for (ac, ap) in &combined {
            for (bc, bp) in &cases {
                let mut c = ac.clone();
                c.extend(bc.iter().copied());
                let mut p = ap.clone();
                p.extend(bp.iter().cloned());
                next.push((c, p));
            }
        }
        combined = next;
        store.ctx.allocate(combined.len() as u64)?;
    }
    let mut out = Vec::with_capacity(combined.len());
    for (conditions, points) in combined {
        out.push(ParamCase {
            conditions,
            set: finite_set(&problem.targets, points)?,
        });
    }
    Ok(Some(out))
}

/// The problem F = 0 for one factor, in the same domain and target (`factorProblem`).
pub fn factor_problem(store: &mut ExpressionStore, problem: &RelationProblem, f: ExprId) -> Res<RelationProblem> {
    let zero = store.integer(BigInt::ZERO)?;
    relation_problem(
        store,
        ProblemInput::new(
            problem.domain,
            vec![Relation {
                op: Op::Eq,
                lhs: f,
                rhs: zero,
            }],
            problem.targets.clone(),
        ),
    )
}

/// An outcome as cases of finite sets, or `None` (`casesOf`).
pub fn cases_of(out: &EquationOutcome) -> Option<Vec<(Vec<Condition>, Vec<Point>)>> {
    match out {
        EquationOutcome::Empty { .. } => Some(vec![(Vec::new(), Vec::new())]),
        EquationOutcome::Solved { set, .. } => match set {
            SolutionSet::Finite { points, .. } => Some(vec![(Vec::new(), points.clone())]),
            SolutionSet::CaseTree(cases) => cases
                .iter()
                .map(|c| match &c.set {
                    SolutionSet::Finite { points, .. } => Some((c.conditions.clone(), points.clone())),
                    _ => None,
                })
                .collect(),
            _ => None,
        },
        _ => None,
    }
}
