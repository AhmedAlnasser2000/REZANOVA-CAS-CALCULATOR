// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decide a system (port of `core/systems/solve.ts`, W0C-1 PORT4): several target variables, over ℝ or ℂ, possibly
//! with parameters. Equations and ≠ conditions only (orders inside a system are semialgebraic), except range rows on
//! single targets in systems with kernels, which bound the certified numeric search (EQUATION-CERTIFIED-NUMERICS1 PR
//! B). Linear systems are decided by fraction-free Gauss–Jordan elimination with case splits on parameter pivots; the
//! answer is a point, a parametric set in the free targets, or ∅, per case. A nonlinear system with parameters over ℝ
//! goes to the decomposition, with the parameters as its outer levels (W3a task 1).

use crate::core::cad::cases::decide_parameters_by_cad;
use crate::core::cad::solve::cad_applies;
use crate::core::decide::decide_equation;
use crate::core::decision::rational_form::owners;
use crate::core::execution::Res;
use crate::core::numeric::systems::system_ranges;
use crate::core::parameters::constants::problem_roots;
use crate::core::parameters::solve::{case_outcome, simplify_cases};
use crate::core::parameters::specialize::parametric_atoms;
use crate::core::parameters::tree::SEMIALGEBRAIC;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{ConditionKind, Op, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, resource_outcome};
use crate::core::systems::eliminate::decide_by_elimination;
use crate::core::systems::linear::{decide_linear, is_linear};
use crate::core::systems::linear_unknowns::decide_by_linear_unknowns;
use crate::core::systems::polynomial::{SystemClaims, SystemResult, decide_polynomial_system};
use crate::core::systems::symmetric::decide_by_symmetry;

fn incomplete(reason: String) -> EquationOutcome {
    EquationOutcome::IncompleteImplementation(reason)
}

fn orders(problem: &RelationProblem) -> bool {
    problem
        .conditions
        .iter()
        .any(|c| matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative))
}

/// The systems slice (`decideSystem`).
pub fn decide_system(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    system(store, problem).or_else(resource_outcome)
}

fn system(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if problem.targets.len() < 2 {
        return Ok(EquationOutcome::Unsupported(
            "a system needs several targets".to_string(),
        ));
    }
    if !problem.generators.is_empty() || !problem.constraints.is_empty() {
        return Ok(incomplete(
            "generator and constraint tables belong to other slices".to_string(),
        ));
    }
    let semialgebraic = || incomplete(format!("{SEMIALGEBRAIC}: inequalities in a system"));
    if targets_in_kernel(store, problem)? && problem.parameters.is_empty() {
        // Range rows (constant bounds on one target) bound a system with kernels; other inequalities are semialgebraic.
        let ranges = system_ranges(store, &problem.relations, &problem.targets)?;
        if ranges.other.iter().any(|r| r.op != Op::Ne) || orders(problem) {
            return Ok(semialgebraic());
        }
        if !problem.conditions.is_empty() || !ranges.other.is_empty() {
            return Ok(incomplete(format!(
                "{}: conditions in a system with kernels (follow-up ledger)",
                owners::SYSTEMS
            )));
        }
        let mut one = |s: &mut ExpressionStore, p: &RelationProblem| decide_equation(s, p);
        return Ok(
            match decide_by_elimination(store, problem, &mut one, &ranges.ranges, &ranges.rows)? {
                SystemResult::Refused(r) => incomplete(r),
                SystemResult::Cases(cases) => case_outcome(store, problem, &cases)?,
            },
        );
    }
    if problem.relations.iter().any(|r| !r.op.is_equality()) || orders(problem) {
        return Ok(semialgebraic());
    }
    if targets_in_kernel(store, problem)? {
        return Ok(incomplete(format!(
            "{}: kernels of the targets with parameters in a system (follow-up ledger)",
            owners::SYSTEMS
        )));
    }
    let (vars, atoms) = match parametric_atoms(store, problem)? {
        Err(r) => return Ok(incomplete(format!("{}: {}", r.owner, r.detail))),
        Ok(a) => a,
    };
    let n = problem.targets.len();
    if !atoms.iter().filter(|a| a.op == Op::Eq).all(|a| is_linear(a, n)) {
        if !problem.parameters.is_empty() {
            // W3a task 1: over ℝ the decomposition decides it, with the parameters as its outer levels. Only problems
            // refused here take it, so the answers of linear systems with parameters stay as they are.
            if cad_applies(store, problem)? {
                // W3a task 2: symmetric unknowns, then linear unknowns; what they cannot carry through is decided
                // whole.
                if let Some(outcome) = decide_by_symmetry(store, problem)? {
                    return Ok(outcome);
                }
                if let Some(outcome) = decide_by_linear_unknowns(store, problem)? {
                    return Ok(outcome);
                }
                let mut outcome = decide_parameters_by_cad(store, problem)?;
                if let EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } = &mut outcome {
                    proof.by_cad = true;
                }
                return Ok(outcome);
            }
            return Ok(incomplete(format!(
                "{}: a nonlinear system with parameters (follow-up ledger)",
                owners::SYSTEMS
            )));
        }
        let (result, claims) = decide_polynomial_system(store, problem, &atoms)?;
        return Ok(match result {
            SystemResult::Refused(r) => incomplete(r),
            SystemResult::Cases(cases) => with_claim(case_outcome(store, problem, &cases)?, claims),
        });
    }
    let cases = decide_linear(store, problem, &vars, &atoms)?;
    let cases = if problem.parameters.is_empty() {
        cases
    } else {
        simplify_cases(store, &cases)?
    };
    case_outcome(store, problem, &cases)
}

/// Whether some target occurs inside a function, a non-integer power, or an exponent (`targetsInKernel`).
pub fn targets_in_kernel(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    let xs = &problem.targets;
    let has = |store: &mut ExpressionStore, id: ExprId| -> Res<bool> {
        Ok(store.free_symbols(&[id])?.iter().any(|v| xs.contains(v)))
    };
    for n in store.postorder(&problem_roots(problem))? {
        let found = match store.node(n).clone() {
            Node::Apply { arg, .. } => has(store, arg)?,
            Node::Pow { base, exponent } => {
                let e = store.number_value(exponent).cloned();
                has(store, exponent)? || (has(store, base)? && e.is_none_or(|e| !e.den.is_one()))
            }
            _ => false,
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

/// W2e steps 2 and 3 (decisions 79, 85): the zero-dimensional route's proven representation and the recipe of the
/// certified basis, kept with the outcome for the verifier (in memory only).
fn with_claim(mut outcome: EquationOutcome, claims: SystemClaims) -> EquationOutcome {
    if let EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } = &mut outcome {
        proof.rur = claims.rur.map(std::sync::Arc::new);
        proof.recipe = claims.recipe.map(std::sync::Arc::new);
        proof.split = claims.split.map(std::sync::Arc::new);
    }
    outcome
}
