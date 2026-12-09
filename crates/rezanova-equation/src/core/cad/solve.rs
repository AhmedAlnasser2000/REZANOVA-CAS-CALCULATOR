//! Deciding by cylindrical algebraic decomposition (port of `core/cad/solve.ts`, **partial**, W0C-1 PORT2b): only
//! the first guard of [`routes_to_cad`]. Where it passes, the route depends on `cadProblem` and `treeRefuses`
//! (PORT4), so the run is not ported yet.

use crate::core::execution::{Code, EqError, Res};
use crate::core::representation::formula::has_quantifier;
use crate::core::representation::relation::{Domain, RelationProblem};

/// `routesToCad`: `false` when `cadApplies` fails before `cadProblem` (not real; one unknown, no quantifier and no
/// parameter; generators or constraints present), otherwise "not ported yet".
pub fn routes_to_cad(problem: &RelationProblem) -> Res<bool> {
    let quantified = problem.formulas.iter().any(has_quantifier);
    let guard = problem.domain == Domain::Real
        && (problem.targets.len() >= 2 || quantified || !problem.parameters.is_empty())
        && problem.generators.is_empty()
        && problem.constraints.is_empty();
    if !guard {
        return Ok(false);
    }
    Err(EqError {
        code: Code::NotPorted,
        reason: "the CAD check",
    })
}
