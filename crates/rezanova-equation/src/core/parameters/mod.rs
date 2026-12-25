// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The parameters layer (port of `core/parameters/`): the sparse multivariate polynomials that the representation's
//! kernel identities use, and the parts of assumptions and constants the router and the row reading reach (PORT2b).
//! The parameters gate itself is PORT4's, the constants slice PORT3's.

pub mod assume;
pub mod beside_constants;
pub mod bivariate;
pub mod cells;
mod constant_letters;
pub mod constants;
pub mod cover_cases;
pub mod exclusions;
pub mod given;
pub mod kernels;
pub mod mpoly;
pub mod outer_power;
pub mod product;
pub mod prove_case;
mod prove_roots;
pub mod prover;
pub mod same_cases;
pub mod shift;
pub mod signs;
pub mod solve;
pub mod specialize;
pub mod surd;
pub mod tidy;
pub mod tree;
pub mod verify;
pub mod verify_beside_constants;

#[cfg(test)]
mod beside_constants_tests;
#[cfg(test)]
mod case_tests;
#[cfg(test)]
mod constants_tests;
#[cfg(test)]
mod prover_tests;
#[cfg(test)]
mod shift_tidy_tests;
#[cfg(test)]
mod suite_tests;
