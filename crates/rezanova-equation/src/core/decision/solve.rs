// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decide a univariate polynomial or rational problem over ℝ or ℂ (port of `decision/solve.ts`): an exact solution
//! set or a proven empty set, both with a replayable proof log; otherwise an honest refusal naming the gate that owns
//! the problem.

use crate::core::execution::Res;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::RelationProblem;
use crate::core::representation::solution_set::{EquationOutcome, normalize_set, resource_outcome};
use crate::core::representation::transform::{MoveToZero, ProofLogBuilder, TransformRule};

use super::rational_form::owners;
use super::rules::{NaturalDomain, ToPolynomial};
use super::univariate::{LeafDecision, decide_leaf};

/// Rules in order; the natural domain is recorded on the input and again after rewriting.
static PIPELINE: [&dyn TransformRule; 4] = [&NaturalDomain, &MoveToZero, &NaturalDomain, &ToPolynomial];

/// The final state of the slice's rewriting, with the steps that reached it.
pub fn rewrite(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<(ProofLogBuilder, RelationProblem)> {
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

/// The outcome of a univariate polynomial or rational problem. Only a resource stop is turned into an outcome; any
/// other error is passed on (TypeScript rethrows it).
pub fn decide_polynomial_problem(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    match decide(store, problem) {
        Ok(o) => Ok(o),
        Err(e) => resource_outcome(e),
    }
}

fn decide(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    if problem.targets.is_empty() {
        return Ok(EquationOutcome::Unsupported("no target variable".into()));
    }
    if problem.targets.len() > 1 {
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
            "generator and constraint tables belong to later slices".into(),
        ));
    }
    let first = decide_leaf(store, problem)?;
    if let LeafDecision::Refused { .. } = first {
        return Ok(refusal(first));
    }
    let (log, leaf) = rewrite(store, problem)?;
    let decision = decide_leaf(store, &leaf)?;
    let set = match decision {
        LeafDecision::Refused { .. } => return Ok(refusal(decision)),
        LeafDecision::Empty => None,
        LeafDecision::Set(set) => Some(set),
    };
    let proof = Box::new(log.build());
    Ok(match set {
        None => EquationOutcome::Empty { proof },
        Some(set) => EquationOutcome::Solved {
            set: normalize_set(store, &set, problem.domain)?,
            proof,
        },
    })
}

fn refusal(d: LeafDecision) -> EquationOutcome {
    let LeafDecision::Refused { refusal, unsupported } = d else {
        unreachable!("a refusal")
    };
    let reason = format!("{}: {}", refusal.owner, refusal.detail);
    if unsupported {
        EquationOutcome::Unsupported(reason)
    } else {
        EquationOutcome::IncompleteImplementation(reason)
    }
}
