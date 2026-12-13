// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Constraints (mirrors `core/constraints/`, W0C-1 PORT3): radicals and absolute values of the target, by radical
//! towers and their elimination norm, the radical chain, and piecewise splitting.

pub mod elimination;
pub mod normal_form;
pub mod piecewise;
pub mod radical_chain;
pub mod radicals;
pub mod tower;

#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;
