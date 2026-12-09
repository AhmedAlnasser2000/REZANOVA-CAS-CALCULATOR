//! Cylindrical algebraic decomposition (mirrors `core/cad/`): the speed spike's resultants and signs, PORT2a's recursive
//! polynomials, and PORT4's projection, lifting, regions, parameter cases, quantifiers and verifier.

pub mod atoms;
pub mod cases;
pub mod decompose;
pub mod feasible;
pub mod fiber;
pub mod locate;
pub mod projection;
pub mod recursive;
pub mod region;
pub mod sign;
pub mod solve;
pub mod verify;

#[cfg(test)]
mod leaf_tests;
#[cfg(test)]
mod suite_tests;
