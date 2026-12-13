// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The polynomial decision (port of `core/decision/`): a univariate polynomial or rational problem over ℝ or ℂ is
//! rewritten by checked transform rules into polynomial form and decided exactly, with a replayable proof log; the
//! verifier re-derives every outcome independently.

pub mod algebraic_coefficients;
pub mod number_field_zeros;
pub mod primitive_element;
pub mod radical_forms;
pub mod rational_form;
pub mod real_set;
pub mod rules;
pub mod solve;
pub mod univariate;
pub mod verify;

#[cfg(test)]
mod tests;
