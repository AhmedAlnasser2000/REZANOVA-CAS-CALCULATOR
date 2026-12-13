// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Deciding by cylindrical algebraic decomposition (port of `core/cad/solve.ts`; PORT2b ported the first guard, W0C-1
//! PORT4 the rest): real polynomial problems in several unknowns with inequalities or ∨ are decided by a cylindrical
//! algebraic decomposition in the order of the unknowns, so the answer reads as cells of the first unknown, then of the
//! second over each of them, and so on. Quantified rows are decided by quantifier elimination: the free unknowns are
//! the outer levels and the answer is the region where the quantified rows hold, or True/False when every name is
//! quantified. ℂ and non-polynomial rows are not this route's.

use crate::core::cad::atoms::cad_problem;
use crate::core::cad::cases::decide_parameters_by_cad;
use crate::core::cad::decompose::decompose;
use crate::core::cad::region::region_set;
use crate::core::execution::{Res, measured};
use crate::core::parameters::exclusions::exclusions_apply;
use crate::core::parameters::mpoly::degree_in;
use crate::core::parameters::outer_power::outer_power_plan;
use crate::core::parameters::product::{factor_problem, product_factors};
use crate::core::parameters::shift::shift_plan;
use crate::core::parameters::specialize::parametric_atoms;
use crate::core::parameters::tree::SEMIALGEBRAIC;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::formula::has_quantifier;
use crate::core::representation::relation::{ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, SolutionSet, resource_outcome};
use crate::core::representation::transform::ProofLogBuilder;

/// Whether the problem is real, polynomial and in several names (`cadApplies`).
pub fn cad_applies(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    // Quantified rows in any number of free unknowns, including none (a decided statement).
    let quantified = problem.formulas.iter().any(has_quantifier);
    if !(problem.domain == Domain::Real
        && (problem.targets.len() >= 2 || quantified || !problem.parameters.is_empty())
        && problem.generators.is_empty()
        && problem.constraints.is_empty())
    {
        return Ok(false);
    }
    let mut names = problem.parameters.clone();
    names.extend(problem.targets.iter().cloned());
    Ok(cad_problem(store, problem, &names)?.is_some())
}

/// One unknown with several parameters where the sign-condition tree refuses: several relations in it, or degree ≥ 3
/// (`treeRefuses`).
fn tree_refuses(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    if problem.targets.len() != 1 || problem.parameters.len() < 2 || outer_power_plan(store, problem)?.is_some() {
        return Ok(false);
    }
    // A product whose factors the parameters slice decides is split there (factor first, before anything expands it).
    if let Some(factors) = product_factors(store, problem)? {
        for f in factors {
            let fp = factor_problem(store, problem, f)?;
            if tree_refuses(store, &fp)? {
                return Ok(true);
            }
        }
        return Ok(false);
    }
    if shift_plan(store, problem)?.is_some() {
        return Ok(false);
    }
    let Ok((_, atoms)) = parametric_atoms(store, problem)? else {
        return Ok(false);
    };
    if exclusions_apply(&atoms) {
        return Ok(false);
    }
    let in_x: Vec<_> = atoms.iter().filter(|a| degree_in(&a.poly, 0) > 0).collect();
    Ok(in_x.len() > 1 || in_x.iter().any(|a| degree_in(&a.poly, 0) >= 3))
}

/// The problems this route owns: ∨, ∧ and ¬ rows in several unknowns, and systems with orders (`routesToCad`). The
/// decision and the verifier route by this same predicate.
pub fn routes_to_cad(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    if !cad_applies(store, problem)? {
        return Ok(false);
    }
    let quantified = problem.formulas.iter().any(has_quantifier);
    let orders = problem.relations.iter().any(|r| matches!(r.op, Op::Lt | Op::Le))
        || problem
            .conditions
            .iter()
            .any(|c| matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative));
    // With parameters: what the parameters slice and the systems slice refuse.
    if !problem.parameters.is_empty() {
        return Ok(quantified
            || (problem.targets.len() >= 2 && (orders || !problem.formulas.is_empty()))
            || tree_refuses(store, problem)?);
    }
    Ok(if problem.targets.len() >= 2 || quantified {
        !problem.formulas.is_empty() || orders
    } else {
        false
    })
}

/// The CAD route (`decideByCad`).
pub fn decide_by_cad(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if !problem.parameters.is_empty() {
        return decide_parameters_by_cad(store, problem);
    }
    by_cad(store, problem).or_else(resource_outcome)
}

fn by_cad(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let Some(p) = cad_problem(store, problem, &problem.targets)? else {
        return Ok(EquationOutcome::IncompleteImplementation(format!(
            "{SEMIALGEBRAIC}: not a polynomial problem"
        )));
    };
    let d = decompose(store, &p, false)?;
    let proof = Box::new(ProofLogBuilder::new(problem).build());
    // Every name quantified: the statement's truth value.
    if d.free == 0 {
        return Ok(EquationOutcome::Solved {
            set: SolutionSet::Truth(d.root.truth == Some(true)),
            proof,
        });
    }
    Ok(
        match measured!("cad_region", store.ctx, region_set(store, &d, &problem.targets))? {
            Some(set) => EquationOutcome::Solved { set, proof },
            None => EquationOutcome::Empty { proof },
        },
    )
}
