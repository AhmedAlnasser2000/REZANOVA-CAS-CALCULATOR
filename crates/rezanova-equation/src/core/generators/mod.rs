// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Generators (mirrors `core/generators/`, W0C-1 PORT3): the closed-form real slice, with log-linear constants, the
//! real normal form, lattices of periodic families, Lambert W, inversion, the closed-form set and its verifier.

pub mod closed_form_set;
pub mod constants;
pub mod inversion;
pub mod lambert;
pub mod lattice;
pub mod normal_form;
pub mod samples;
pub mod solve;
pub mod verify;

#[cfg(test)]
mod substrate_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;
