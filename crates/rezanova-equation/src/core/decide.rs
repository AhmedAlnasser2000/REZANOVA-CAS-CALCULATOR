// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The router (port of `core/decide.ts`, W0C-1 PORT2b–PORT4): route a problem to the slice that owns it, in
//! TypeScript's order and with its own checks, and verify an outcome by the verifier of the slice that owns it.
//! Problems whose target appears inside exp, log, Lambert W or an exponent, inside an absolute value or a radical
//! (real only), or inside trig and inverse trig go to the closed-form engine; ℝ with the constant i is decided over ℂ
//! and intersected with ℝ; real polynomial problems in several unknowns with orders or ∨ go to cylindrical
//! decomposition; other formulas by disjuncts; several unknowns to the systems solver; parameters to the parameters
//! gate; everything else starts at the polynomial slice, which names the owning gate when it cannot decide.

use crate::core::cad::solve::{decide_by_cad, routes_to_cad};
use crate::core::cad::verify::verify_cad_outcome;
use crate::core::decision::solve::decide_polynomial_problem;
use crate::core::decision::verify::verify_outcome as verify_polynomial_outcome;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::generators::solve::decide_generator_problem;
use crate::core::generators::verify::verify_generator_outcome;
use crate::core::logic::decide::{decide_formulas, verify_formula_outcome};
use crate::core::parameters::beside_constants::decide_beside_constants;
use crate::core::parameters::constants::{
    decide_constant_problem, has_transcendental_constants, problem_roots, verify_constant_outcome,
};
use crate::core::parameters::solve::decide_parametric_problem;
use crate::core::parameters::verify::verify_parametric_outcome;
use crate::core::parameters::verify_beside_constants::verify_beside_constants;
use crate::core::periodic::complex_verify::verify_complex_outcome;
use crate::core::real_restriction::{decide_real_restriction, verify_real_restriction};
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, resource_outcome};
use crate::core::systems::solve::decide_system;
use crate::core::systems::verify::verify_system_outcome;
use crate::core::unfold::{Verdict, check, unknown_in_functions};

/// The route a problem takes, named as `tools/equation-port/responses.ts` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// ℝ with the constant i: decided over ℂ, then intersected with ℝ.
    RealRestriction,
    /// Cylindrical algebraic decomposition.
    Cad,
    /// Rows with ∧, ∨, ¬, ∀ or ∃.
    Formulas,
    /// An absolute value or radical of the target over ℂ: refused.
    ComplexConstraint,
    /// Several unknowns.
    System,
    /// Parameters.
    Parametric,
    /// The target inside exp, log, Lambert W, trig, an exponent, an absolute value or a radical.
    ClosedForm,
    /// Transcendental constants among the coefficients.
    Constants,
    /// The polynomial slice.
    Polynomial,
}

impl Route {
    /// The route's name in the vectors.
    pub fn name(self) -> &'static str {
        match self {
            Route::RealRestriction => "real-restriction",
            Route::Cad => "cad",
            Route::Formulas => "formulas",
            Route::ComplexConstraint => "complex-constraint",
            Route::System => "system",
            Route::Parametric => "parametric",
            Route::ClosedForm => "closed-form",
            Route::Constants => "constants",
            Route::Polynomial => "polynomial",
        }
    }
}

/// The complex refusal's reason.
pub const COMPLEX_CONSTRAINT: &str = "absolute values and radicals of the target are decided over the reals only";

/// `someNode`: whether any node under the relations and conditions passes `test` for the first target.
fn some_node(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    mut test: impl FnMut(&mut ExpressionStore, ExprId, &str) -> Res<bool>,
) -> Res<bool> {
    let Some(x) = problem.targets.first() else {
        return Ok(false);
    };
    for n in store.postorder(&problem_roots(problem))? {
        if test(store, n, x)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn mentions(store: &mut ExpressionStore, id: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.iter().any(|s| s == x))
}

/// The constant i in a problem (with a target).
fn has_imaginary_unit(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    some_node(store, problem, |s, n, _| {
        Ok(matches!(s.node(n), Node::Constant(Constant::I)))
    })
}

/// The target inside exp, log, Lambert W, trig or inverse trig, or in an exponent.
pub fn has_transcendental_kernels(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    some_node(store, problem, |s, n, x| match s.node(n).clone() {
        Node::Apply { func, arg } if func != Func::Abs => mentions(s, arg, x),
        Node::Pow { exponent, .. } => mentions(s, exponent, x),
        _ => Ok(false),
    })
}

/// The target inside an absolute value or a non-integer rational power.
pub fn has_constraint_kernels(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    some_node(store, problem, |s, n, x| match s.node(n).clone() {
        Node::Apply { func: Func::Abs, arg } => mentions(s, arg, x),
        Node::Pow { base, exponent } => {
            if !mentions(s, base, x)? {
                return Ok(false);
            }
            Ok(s.number_value(exponent).is_some_and(|e| !e.den.is_one()))
        }
        _ => Ok(false),
    })
}

fn closed_form(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    Ok(has_transcendental_kernels(store, problem)? || has_constraint_kernels(store, problem)?)
}

/// The route `decideEquation` takes, evaluating TypeScript's checks in its order (they may build store nodes, so
/// the order is kept even where the answer does not depend on it).
pub fn route_of(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Route> {
    if problem.domain == Domain::Real && has_imaginary_unit(store, problem)? {
        return Ok(Route::RealRestriction);
    }
    if routes_to_cad(store, problem)? {
        return Ok(Route::Cad);
    }
    if !problem.formulas.is_empty() {
        return Ok(Route::Formulas);
    }
    if problem.domain == Domain::Complex && has_constraint_kernels(store, problem)? {
        return Ok(Route::ComplexConstraint);
    }
    if problem.targets.len() > 1 {
        return Ok(Route::System);
    }
    if !problem.parameters.is_empty() {
        return Ok(Route::Parametric);
    }
    if closed_form(store, problem)? {
        return Ok(Route::ClosedForm);
    }
    Ok(if has_transcendental_constants(store, problem)? {
        Route::Constants
    } else {
        Route::Polynomial
    })
}

/// `decideEquation`: a typed stop raised while routing (before a slice's own handler) is still the typed `resource`
/// outcome.
pub fn decide_equation(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    route(store, problem).or_else(resource_outcome)
}

fn route(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let outcome = by_route(store, problem)?;
    // W3a task 4: a refused problem with constants beside its letters is decided with the constants as letters.
    if matches!(outcome, EquationOutcome::IncompleteImplementation(_))
        && let Some(found) = decide_beside_constants(store, problem)?
    {
        return Ok(found);
    }
    Ok(outcome)
}

fn by_route(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let mut decide = decide_equation;
    match route_of(store, problem)? {
        // Real mode restricts the unknown, not the constants: decided over ℂ, then intersected with ℝ.
        Route::RealRestriction => decide_real_restriction(store, problem, &mut decide),
        // Real polynomial problems in several unknowns with orders or ∨ (EQUATION-SEMIALGEBRAIC1).
        Route::Cad => decide_by_cad(store, problem),
        // Other rows with ∧, ∨, ¬, ∀ or ∃: by disjuncts.
        Route::Formulas => decide_formulas(store, problem, &mut decide),
        Route::ComplexConstraint => Ok(EquationOutcome::Unsupported(COMPLEX_CONSTRAINT.to_string())),
        Route::System => decide_system(store, problem),
        Route::Parametric => decide_parametric_problem(store, problem),
        Route::ClosedForm => decide_generator_problem(store, problem),
        Route::Constants => decide_constant_problem(store, problem),
        Route::Polynomial => decide_polynomial_problem(store, problem),
    }
}

/// Whether an answer is right, and what that rests on. The verifier of the slice that owns the problem goes first; it
/// also checks the record of the steps. Where the unknown stands inside a function or a root, and where that verifier
/// only tested the answer, the checker then unfolds the problem itself (EQUATION-TIDY2 part 3), so that the solver's
/// method does not vouch for itself. A difference shown there at exact values refutes the answer.
pub fn verify_equation_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    let found = verify_by_route(store, problem, outcome)?;
    if found != Evidence::Tested && !unknown_in_functions(store, problem)? {
        return Ok(found);
    }
    joined(found, check(store, problem, outcome)?)
}

/// What the route's verifier found, with the verdict of the unfolding beside it.
fn joined(found: Evidence, unfolded: Verdict) -> Res<Evidence> {
    match unfolded {
        Verdict::Proven => Ok(Evidence::Proven),
        Verdict::Open(_) => Ok(found),
        Verdict::Wrong(reason) => Err(EqError {
            code: Code::VerificationFailed,
            reason,
        }),
    }
}

/// `verifyEquationOutcome`: the verifier of the slice that owns the problem, chosen by TypeScript's checks in its
/// order.
fn verify_by_route(store: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome) -> Res<Evidence> {
    if let EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } = outcome
        && proof.beside_constants
    {
        return verify_beside_constants(store, problem, outcome);
    }
    let mut decide = decide_equation;
    let mut verify = verify_equation_outcome;
    if problem.domain == Domain::Real && has_imaginary_unit(store, problem)? {
        return verify_real_restriction(store, problem, outcome, &mut decide, &mut verify);
    }
    if routes_to_cad(store, problem)? {
        return verify_cad_outcome(store, problem, outcome);
    }
    if !problem.formulas.is_empty() {
        return verify_formula_outcome(store, problem, outcome, &mut decide, &mut verify);
    }
    if problem.targets.len() > 1 {
        return verify_system_outcome(store, problem, outcome);
    }
    if !problem.parameters.is_empty() {
        return verify_parametric_outcome(store, problem, outcome);
    }
    let closed = closed_form(store, problem)?;
    if !closed && has_transcendental_constants(store, problem)? {
        return verify_constant_outcome(store, problem, outcome);
    }
    if !closed {
        return verify_polynomial_outcome(store, problem, outcome);
    }
    if problem.domain == Domain::Complex {
        return verify_complex_outcome(store, problem, outcome);
    }
    verify_generator_outcome(store, problem, outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A difference that the unfolding shows refutes an answer that the route's verifier let pass.
    #[test]
    fn the_unfolding_has_the_last_word() {
        for found in [Evidence::Tested, Evidence::Proven] {
            assert_eq!(joined(found, Verdict::Proven).unwrap(), Evidence::Proven);
            assert_eq!(joined(found, Verdict::Open("not in the table")).unwrap(), found);
            let e = joined(found, Verdict::Wrong("a value is missing")).unwrap_err();
            assert_eq!((e.code, e.reason), (Code::VerificationFailed, "a value is missing"));
        }
    }
}
