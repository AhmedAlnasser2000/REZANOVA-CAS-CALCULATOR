// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The closed-form route over ℝ (port of `generators/solve.ts`): the rewriting pipeline with its proof log, and the
//! decision of its leaf. Complex problems go to the complex families of slice 4.

use crate::core::decision::rational_form::owners;
use crate::core::decision::rules::NaturalDomain;
use crate::core::execution::Res;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, normalize_set, resource_outcome};
use crate::core::representation::transform::{MoveToZero, ProofLogBuilder, TransformRule};

use super::closed_form_set::{ClosedDecision, decide_closed_form};
use super::normal_form::{LogDomain, RealPowerNormalForm};
use crate::core::constraints::normal_form::RadicalDomain;
use crate::core::periodic::complex::decide_complex_problem;
use crate::core::periodic::normal_form::TrigDomain;

/// Kernel domains, real normal form, kernel domains again (new logs), radical and trig domains, denominators, zero
/// form.
static PIPELINE: [&dyn TransformRule; 7] = [
    &LogDomain,
    &RealPowerNormalForm,
    &LogDomain,
    &RadicalDomain,
    &TrigDomain,
    &NaturalDomain,
    &MoveToZero,
];

/// Rules whose application means a state is not yet final (also the rules a generator proof replays).
pub static FINAL_FORM_RULES: [&dyn TransformRule; 6] = [
    &LogDomain,
    &RealPowerNormalForm,
    &RadicalDomain,
    &TrigDomain,
    &NaturalDomain,
    &MoveToZero,
];

/// The pipeline's log and its leaf.
pub fn rewrite_generators(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
) -> Res<(ProofLogBuilder, RelationProblem)> {
    let mut log = ProofLogBuilder::new(problem);
    let mut state = problem.clone();
    for rule in PIPELINE {
        let Some(step) = rule.apply(store, &state)? else {
            continue;
        };
        let next = step.outputs[0].clone();
        log.append(step)?;
        state = next;
    }
    Ok((log, state))
}

/// Decide a problem in one target whose relations involve exp, log, powers with the target in the exponent, Lambert
/// W, absolute values, radicals or trig: an exact set (closed forms) or a proven empty set with a replayable proof
/// log, otherwise an honest refusal naming the gate that owns the problem. Complex problems go to the complex
/// families of slice 4.
pub fn decide_generator_problem(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    decide(store, problem).or_else(resource_outcome)
}

fn decide(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if problem.targets.len() != 1 {
        return Ok(EquationOutcome::IncompleteImplementation(format!(
            "{}: several target variables",
            owners::SYSTEMS
        )));
    }
    if !problem.parameters.is_empty() {
        return Ok(EquationOutcome::IncompleteImplementation(format!(
            "{}: parameters {}",
            owners::PARAMETERS,
            problem.parameters.join(", ")
        )));
    }
    if !problem.generators.is_empty() || !problem.constraints.is_empty() {
        return Ok(EquationOutcome::IncompleteImplementation(
            "generator and constraint tables are filled by this slice, not given".to_string(),
        ));
    }
    if problem.domain != Domain::Real {
        return decide_complex_problem(store, problem);
    }
    let (log, leaf) = rewrite_generators(store, problem)?;
    let set = match decide_closed_form(store, &leaf)? {
        ClosedDecision::Refused(r) => {
            return Ok(EquationOutcome::IncompleteImplementation(format!(
                "{}: {}",
                r.owner, r.detail
            )));
        }
        ClosedDecision::Empty => {
            return Ok(EquationOutcome::Empty {
                proof: Box::new(log.build()),
            });
        }
        ClosedDecision::Set(set) => set,
    };
    let proof = log.build();
    Ok(EquationOutcome::Solved {
        set: normalize_set(store, &set, Domain::Real)?,
        proof: Box::new(proof),
    })
}
