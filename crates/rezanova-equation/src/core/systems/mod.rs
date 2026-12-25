// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Systems of equations (mirrors `core/systems/`): the speed spike's Gröbner bases, and PORT4's linear, polynomial and
//! eliminating solvers with their verifiers.

pub mod comprehensive;
pub mod cover;
pub mod decompose;
pub mod eliminate;
pub mod gated;
pub mod groebner;
pub mod linear;
pub mod linear_unknowns;
pub mod modular_rur;
pub mod monomial;
pub mod odd_root;
pub mod polynomial;
pub mod positive;
pub mod rur_check;
pub mod signature;
pub mod solve;
pub mod symmetric;
pub mod verify;
pub mod verify_nonlinear;
pub mod verify_split;
pub mod verify_unequal;
pub mod verify_zero_dim;
pub mod zero_dim;

#[cfg(test)]
mod tests;
