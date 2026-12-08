//! Transcendental constants (port of `core/parameters/constants.ts`, **partial**, W0C-1 PORT2b): only
//! [`has_transcendental_constants`], which the router asks before the polynomial route and its verifier asks again.
//! The constants slice itself (`decideConstantProblem`, `verifyConstantOutcome`) is PORT3's.

use crate::core::execution::Res;
use crate::core::representation::evaluate::{Evaluation, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::RelationProblem;

/// A number-only leaf of the coefficient arithmetic: a constant, a function application, an algebraic number, or a
/// power whose exponent is not an integer.
fn is_atom(store: &mut ExpressionStore, n: ExprId) -> Res<bool> {
    if !store.free_symbols(&[n])?.is_empty() {
        return Ok(false);
    }
    let exponent = match store.node(n) {
        Node::Constant(_) | Node::Apply { .. } | Node::Algebraic { .. } => return Ok(true),
        Node::Pow { exponent, .. } => *exponent,
        _ => return Ok(false),
    };
    let integral = store.number_value(exponent).is_some_and(|e| e.den.is_one());
    Ok(!integral || !store.free_symbols(&[exponent])?.is_empty())
}

/// The roots TypeScript walks: both sides of every relation, then every condition's expressions.
pub fn problem_roots(problem: &RelationProblem) -> Vec<ExprId> {
    let mut roots: Vec<ExprId> = problem.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    roots.extend(problem.conditions.iter().flat_map(|c| c.exprs()));
    roots
}

/// Whether a problem without parameters has a transcendental number among its coefficients.
pub fn has_transcendental_constants(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    for n in store.postorder(&problem_roots(problem))? {
        if is_atom(store, n)?
            && matches!(
                evaluate_exact(store, n, problem.domain)?,
                Evaluation::NotExact(NotExactReason::Transcendental, _)
            )
        {
            return Ok(true);
        }
    }
    Ok(false)
}
