//! The parts of cylindrical algebraic decomposition ported so far (mirrors `core/cad/`; completed in PORT4): the speed
//! spike's, PORT2a's recursive polynomials, and PORT2b's first guard of the CAD route.

pub mod atoms;
pub mod decompose;
pub mod feasible;
pub mod fiber;
pub mod locate;
pub mod projection;
pub mod recursive;
pub mod region;
pub mod sign;
pub mod solve;

#[cfg(test)]
mod leaf_tests;
