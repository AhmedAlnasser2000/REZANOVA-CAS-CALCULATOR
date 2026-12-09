//! The router (port of `core/decide.ts`, W0C-1 PORT2b and PORT3): route a problem to the slice that owns it, in
//! TypeScript's order and with its own checks. It answers the complex refusal of an absolute value or radical of the
//! target, the polynomial slice (PORT2a), and the closed-form and constants routes (PORT3). Every other route is the
//! typed "not ported yet" ([`Code::NotPorted`], its reason naming the route), and so is the CAD check that the CAD
//! route needs.

use crate::core::cad::solve::routes_to_cad;
use crate::core::decision::solve::decide_polynomial_problem;
use crate::core::decision::verify::verify_outcome as verify_polynomial_outcome;
use crate::core::execution::{Code, EqError, Res};
use crate::core::generators::solve::decide_generator_problem;
use crate::core::generators::verify::verify_generator_outcome;
use crate::core::parameters::constants::{
    decide_constant_problem, has_transcendental_constants, problem_roots, verify_constant_outcome,
};
use crate::core::periodic::complex_verify::verify_complex_outcome;
use crate::core::representation::expression::{Constant, ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{Domain, RelationProblem};
use crate::core::representation::solution_set::{EquationOutcome, assert_outcome, resource_outcome};

/// The route a problem takes, named as `tools/equation-port/responses.ts` names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// ℝ with the constant i: decided over ℂ, then intersected with ℝ.
    RealRestriction,
    /// Cylindrical algebraic decomposition.
    Cad,
    /// Its route depends on the CAD check, which is not ported yet (CAD, systems, parameters or formulas).
    NeedsCadCheck,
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
            Route::NeedsCadCheck => "needs the CAD check",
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
    match routes_to_cad(problem) {
        Ok(true) => return Ok(Route::Cad),
        Ok(false) => {}
        Err(e) if e.code == Code::NotPorted => return Ok(Route::NeedsCadCheck),
        Err(e) => return Err(e),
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

fn not_ported(route: Route) -> EqError {
    EqError {
        code: Code::NotPorted,
        reason: route.name(),
    }
}

/// `decideEquation`: a typed stop while routing is the `resource` outcome; a route not ported yet is the typed
/// error.
pub fn decide_equation(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<EquationOutcome> {
    let routed = match route_of(store, problem) {
        Ok(Route::ComplexConstraint) => Ok(EquationOutcome::Unsupported(COMPLEX_CONSTRAINT.to_string())),
        Ok(Route::Polynomial) => decide_polynomial_problem(store, problem),
        Ok(Route::ClosedForm) => decide_generator_problem(store, problem),
        Ok(Route::Constants) => decide_constant_problem(store, problem),
        Ok(other) => Err(not_ported(other)),
        Err(e) => Err(e),
    };
    routed.or_else(resource_outcome)
}

/// Every slice's verifier checks a non-answer's shape and stops there.
fn verify_elsewhere(outcome: &EquationOutcome, route: Route) -> Res<()> {
    assert_outcome(outcome)?;
    match outcome {
        EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. } => Err(not_ported(route)),
        _ => Ok(()),
    }
}

/// `verifyEquationOutcome`: the verifier of the slice that owns the problem, chosen by TypeScript's checks in its
/// order.
pub fn verify_equation_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<()> {
    if problem.domain == Domain::Real && has_imaginary_unit(store, problem)? {
        return Err(not_ported(Route::RealRestriction));
    }
    if routes_to_cad(problem)? {
        return Err(not_ported(Route::Cad));
    }
    if !problem.formulas.is_empty() {
        return Err(not_ported(Route::Formulas));
    }
    if problem.targets.len() > 1 {
        return verify_elsewhere(outcome, Route::System);
    }
    if !problem.parameters.is_empty() {
        return verify_elsewhere(outcome, Route::Parametric);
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
