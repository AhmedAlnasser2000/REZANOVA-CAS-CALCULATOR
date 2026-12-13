// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified numerics (mirrors `core/numeric/`): isolated real zeros with their certificates and the exclusion cover
//! of answers that carry them (W0C-1 PORT3); certified solutions of square systems, the Krawczyk test, interval
//! boxes, HC4 contraction, exact zero tests by identity and the cover of certified system answers (PORT4).

pub mod contract;
pub mod cover;
pub mod cover_box;
pub mod floats;
pub mod identity;
pub mod interval;
pub mod isolated;
pub mod krawczyk;
pub mod systems;

#[cfg(test)]
mod contract_tests;
#[cfg(test)]
mod systems_tests;
#[cfg(test)]
mod tests;
