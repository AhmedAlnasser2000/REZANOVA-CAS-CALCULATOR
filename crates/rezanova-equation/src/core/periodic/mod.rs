// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The periodic layer (mirrors `core/periodic/`): the rectangular parts of complex closed forms (W0C-1 PORT2b), and
//! the periodic and complex families with their rules, inversion and verifiers (W0C-1 PORT3).

pub mod complex;
pub mod complex_rules;
pub mod complex_verify;
pub mod complex_zeros;
pub mod decide;
pub mod families;
pub mod inversion;
pub mod normal_form;
pub mod rectangular;
pub mod repeats;

#[cfg(test)]
mod complex_tests;
#[cfg(test)]
mod complex_verify_tests;
#[cfg(test)]
mod substrate_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod verify_tests;
