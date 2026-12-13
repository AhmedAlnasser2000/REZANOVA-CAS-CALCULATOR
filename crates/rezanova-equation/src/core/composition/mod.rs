// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Composition (mirrors `core/composition/`, W0C-1 PORT3): certified ranges, derivatives, and the composite
//! families of the closed-form routes.

pub mod derivative;
pub mod families;
pub mod injective;
pub mod limits;
pub mod range;
pub mod zeros;

#[cfg(test)]
mod decide_tests;
#[cfg(test)]
mod depth_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;
