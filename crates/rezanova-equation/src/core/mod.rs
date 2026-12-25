// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The solver's core, mirroring `src/lib/symbolic-engine/equation/core/`.

pub mod algebra;
pub mod algebraic;
pub mod cad;
pub mod composition;
pub mod constraints;
pub mod decide;
pub mod decision;
pub mod evidence;
pub mod execution;
pub mod float;
pub mod generators;
pub mod insertion;
pub mod js_sort;
#[cfg(test)]
mod leaf_cases;
#[cfg(test)]
mod leaf_cases4;
pub mod logic;
pub mod numeric;
pub mod parameters;
pub mod periodic;
#[cfg(feature = "profile")]
pub mod profile;
pub mod real_restriction;
pub mod representation;
#[cfg(test)]
mod review_tests;
pub mod systems;
#[cfg(test)]
pub(crate) mod test_support;
pub mod tidy;
pub mod unfold;
