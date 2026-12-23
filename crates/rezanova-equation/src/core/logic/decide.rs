// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Rows with ∧, ∨ and ¬ (port of `core/logic/decide.ts`, W0C-1 PORT4; EQUATION-SEMIALGEBRAIC1). A formula without
//! quantifiers is the union of the conjunctions of its disjunctive form: each conjunction, together with the problem's
//! plain rows, is an ordinary problem decided by its own slice, and the answer is the union of their sets (normalized:
//! intervals joined, points merged). Nothing partial: any disjunct that is not decided (a refusal or a typed stop) is
//! the whole problem's outcome. Quantified rows go to cylindrical algebraic decomposition (`cad/solve.rs`) when they
//! are real and polynomial.

use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::tree::SEMIALGEBRAIC;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::formula::{disjunctive_form, has_quantifier};
use crate::core::representation::relation::{RelationProblem, with_changes};
use crate::core::representation::solution_set::{
    EquationOutcome, SolutionSet, assert_outcome, finite_set, normalize_set, set_key, union_set,
};
use crate::core::representation::transform::ProofLogBuilder;

/// A slice's decision.
pub type Decide<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem) -> Res<EquationOutcome> + 'a;
/// A slice's verifier.
pub type Verify<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem, &EquationOutcome) -> Res<Evidence> + 'a;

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

/// The problem's disjuncts as ordinary problems, plain rows plus one conjunction each (`disjunctProblems`).
pub fn disjunct_problems(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Vec<RelationProblem>> {
    let forms = disjunctive_form(store, &problem.formulas)?;
    let mut out = Vec::with_capacity(forms.len());
    for d in forms {
        out.push(with_changes(store, problem, |input| {
            input.relations.extend(d);
            input.formulas.clear();
        })?);
    }
    Ok(out)
}

fn union_of(store: &mut ExpressionStore, mut sets: Vec<SolutionSet>, problem: &RelationProblem) -> Res<SolutionSet> {
    let set = if sets.len() == 1 {
        sets.remove(0)
    } else {
        union_set(sets)?
    };
    normalize_set(store, &set, problem.domain)
}

/// Formulas by their disjuncts (`decideFormulas`).
pub fn decide_formulas(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide: &mut Decide,
) -> Res<EquationOutcome> {
    if problem.formulas.iter().any(has_quantifier) {
        return Ok(EquationOutcome::IncompleteImplementation(format!(
            "{SEMIALGEBRAIC}: quantifiers (∀, ∃) are decided over the reals for polynomial rows without parameters"
        )));
    }
    let mut sets = Vec::new();
    for sub in disjunct_problems(store, problem)? {
        store.ctx.tick(1)?;
        match decide(store, &sub)? {
            EquationOutcome::Empty { .. } => {}
            EquationOutcome::Solved { set, .. } => sets.push(set),
            other => return Ok(other),
        }
    }
    let proof = Box::new(ProofLogBuilder::new(problem).build());
    if sets.is_empty() {
        return Ok(EquationOutcome::Empty { proof });
    }
    let set = union_of(store, sets, problem)?;
    Ok(match set {
        SolutionSet::Finite { ref points, .. } if points.is_empty() => EquationOutcome::Empty { proof },
        _ => EquationOutcome::Solved { set, proof },
    })
}

/// Evidence (`verifyFormulaOutcome`): every disjunct is decided again and its outcome verified by its own slice's
/// verifier; the claimed answer must be the union of those (as a normalized set).
pub fn verify_formula_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    decide: &mut Decide,
    verify: &mut Verify,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let proof = match outcome {
        EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } => proof,
        _ => return Ok(Evidence::Proven),
    };
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    let mut sets = Vec::new();
    let mut evidence = Evidence::Proven;
    for sub in disjunct_problems(store, problem)? {
        let o = decide(store, &sub)?;
        if !matches!(o, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
            return no_method("one of the parts joined by “or” could not be decided a second time");
        }
        evidence = evidence.and(verify(store, &sub, &o)?);
        if let EquationOutcome::Solved { set, .. } = o {
            sets.push(set);
        }
    }
    let expected = if sets.is_empty() {
        finite_set(&problem.targets, Vec::new())?
    } else {
        union_of(store, sets, problem)?
    };
    let claimed = match outcome {
        EquationOutcome::Solved { set, .. } => normalize_set(store, set, problem.domain)?,
        _ => finite_set(&problem.targets, Vec::new())?,
    };
    if set_key(store, &claimed)? != set_key(store, &expected)? {
        return fail("the answer differs from the union of its disjuncts");
    }
    Ok(evidence)
}
