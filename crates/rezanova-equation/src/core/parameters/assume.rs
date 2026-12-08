//! Assumptions (port of `core/parameters/assume.ts`, **partial**, W0C-1 PORT2b): only [`assumptions_satisfiable`]
//! with no assumptions, the path every run without an assumption row takes while its rows are read. The rest of the
//! file (applying assumptions, their satisfiability, parameter samples with conditions) is PORT4's; with assumptions
//! the run is not ported yet.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::decision::real_set::{Piece, pieces, sorted_distinct};
use crate::core::execution::{Code, EqError, Res};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Domain, Relation, RelationProblem};

/// Whether the assumptions can all hold. With none, TypeScript samples the empty condition set once (one open
/// piece over ℝ, the rational 0 over ℂ), which holds; the sample is built in the store as TypeScript builds it.
pub fn assumptions_satisfiable(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
) -> Res<bool> {
    if !assumptions.is_empty() {
        return Err(EqError {
            code: Code::NotPorted,
            reason: "assumptions",
        });
    }
    // The loop over the parameters the assumptions name (none), then `satisfiable` of the closed conditions (none).
    store.free_symbols(&[])?;
    store.free_symbols(&[])?;
    let samples = match problem.domain {
        Domain::Real => {
            let distinct = sorted_distinct(store, &[])?;
            let mut out = Vec::new();
            for piece in pieces(store, &distinct)? {
                if let Piece::Open(sample) = piece {
                    out.push(store.number(sample)?);
                }
            }
            out
        }
        Domain::Complex => {
            let t = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
            vec![store.number(t)?]
        }
    };
    Ok(!samples.is_empty())
}
