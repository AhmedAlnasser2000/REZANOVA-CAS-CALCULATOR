// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent check of a slice-1 outcome against its problem (port of `decision/verify.ts`):
//! - the proof log replays (hashes, continuity, bookkeeping, measures, rule checkers);
//! - it has one leaf, already in final polynomial form;
//! - re-deciding that leaf gives the same canonical set (or empty);
//! - every finite point satisfies every atom of the leaf, exactly;
//! - every attached radical form evaluates exactly to its root.
//!
//! Refusal outcomes carry no certificate and are only shape-checked.
//!
//! Evidence: proven. The decision is an exact method over every value of the one unknown, run again on the leaf.

use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::prover::refute_at;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::RelationProblem;
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, PointValue, SolutionSet, assert_outcome, normalize_set, set_key, value_expression,
};
use crate::core::representation::transform::{MoveToZero, TransformRule, verify_proof_log};

use super::radical_forms::form_matches;
use super::rules::{NaturalDomain, POLYNOMIAL_RULES, ToPolynomial};
use super::univariate::{LeafDecision, decide_leaf, problem_atoms, satisfies_all};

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

/// Checks `outcome` against `problem`; a failure is `verification-failed` naming the broken property.
pub fn verify_outcome(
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
    let report = verify_proof_log(store, proof, &POLYNOMIAL_RULES)?;
    if report.leaves.len() != 1 {
        return fail("expected exactly one leaf");
    }
    let Some(leaf) = proof.states.get(&report.leaves[0]).cloned() else {
        return fail("leaf state missing");
    };
    let finals: [&dyn TransformRule; 3] = [&NaturalDomain, &MoveToZero, &ToPolynomial];
    for r in finals {
        if r.apply(store, &leaf)?.is_some() {
            return fail("leaf is not in final polynomial form");
        }
    }
    let decision = decide_leaf(store, &leaf)?;
    if let LeafDecision::Refused { .. } = decision {
        return no_method("a row could not be decided a second time");
    }
    let domain = problem.domain;
    let Some(set) = set else {
        if !matches!(decision, LeafDecision::Empty) {
            return fail("claimed empty, but the leaf has solutions");
        }
        return Ok(Evidence::Proven);
    };
    let LeafDecision::Set(derived) = decision else {
        return fail("the answer has solutions where the exact method finds none");
    };
    let claimed = normalize_set(store, set, domain)?;
    let claimed_key = set_key(store, &claimed)?;
    let derived = normalize_set(store, &derived, domain)?;
    if claimed_key != set_key(store, &derived)? {
        return fail("the answer differs from the one the exact method gives when it runs again");
    }
    if let SolutionSet::Finite { points, .. } = &claimed {
        let Ok(atoms) = problem_atoms(store, &leaf)? else {
            return no_method("a row could not be decided a second time");
        };
        for p in points {
            let v = match &p[0] {
                PointValue::Rational(r) => ExactValue::Rational(r.clone()),
                PointValue::Algebraic { root, .. } => ExactValue::Algebraic((**root).clone()),
                _ => return fail("a point of the answer does not satisfy the rows"),
            };
            if !satisfies_all(store, &atoms, &v, domain)? {
                let id = value_expression(store, &p[0])?;
                refute_at(store, &leaf.targets, &[id])?;
                return fail("a point of the answer does not satisfy the rows");
            }
        }
    }
    for v in values(set) {
        if let PointValue::Algebraic { root, form: Some(f) } = v
            && !form_matches(store, f, &root)?
        {
            return fail("radical form does not match its root");
        }
    }
    // One unknown without letters: the exact method covers every value, and every point was put back exactly.
    Ok(Evidence::Proven)
}

fn values(set: &SolutionSet) -> Vec<PointValue> {
    let ends = |e: &Endpoint| -> Vec<PointValue> {
        match e {
            Endpoint::Infinity(_) => Vec::new(),
            Endpoint::Value(v) => vec![v.clone()],
        }
    };
    match set {
        SolutionSet::Finite { points, .. } => points.iter().flatten().cloned().collect(),
        SolutionSet::Cofinite { except, .. } => except.iter().flatten().cloned().collect(),
        SolutionSet::Intervals { intervals, .. } => intervals
            .iter()
            .flat_map(|i| [ends(&i.lo), ends(&i.hi)].concat())
            .collect(),
        _ => Vec::new(),
    }
}
