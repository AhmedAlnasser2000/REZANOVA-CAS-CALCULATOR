// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Cylindrical algebraic decomposition (mirrors `core/cad/`): the speed spike's resultants and signs, PORT2a's recursive
//! polynomials, and PORT4's projection, lifting, regions, parameter cases, quantifiers and verifier.

pub mod answer_polys;
pub mod atoms;
pub mod cases;
pub mod conditions;
pub mod decompose;
pub mod derivatives;
pub mod feasible;
pub mod fiber;
pub mod field_roots;
pub mod homogeneous;
pub mod letter_order;
pub mod locate;
pub mod projection;
pub mod prove_region;
pub mod recursive;
pub mod region;
pub mod sign;
pub mod solve;
pub mod verify;

#[cfg(test)]
mod leaf_tests;
#[cfg(test)]
mod region_proof_tests;
#[cfg(test)]
mod suite_tests;

/// W2d: the decomposition's settings (`docs/architecture/equation/w2-spec.md` §7). Each new path stays a setting,
/// with the earlier one kept for measurement; the defaults are the user's decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CadSettings {
    /// The verifier's second decomposition: the legal order other than the solver's with the least sotd (true,
    /// decisions 39 and 40), or the free names reversed (false, before W2d).
    pub ranked_orders: bool,
    /// The verifier refines on a cache of its own (true), or shares the solver's (false, before W2d).
    pub separate_caches: bool,
    /// Known zeros (spec §7.2.2): an atom divided by a basis element whose root the sample is, or one nullified over
    /// the parent cell, is zero there without a sign evaluation (true), or every sign is evaluated (false, before W2d).
    pub known_zeros: bool,
    /// Bound levels lift their sectors (rational samples) before their sections (true), or in order (false, before
    /// W2d); spec §7.2.3.
    pub sectors_first: bool,
    /// Bound levels lift their sectors only when the full-dimensional cells decide the formula (true), or every
    /// cell (false, before W2d); spec §7.2.3.
    pub sectors_only: bool,
    /// Where bound levels lift sectors only over a sample with one algebraic coordinate θ, the fibres' roots are
    /// isolated over ℚ(θ) directly, with no norm (true), or as every other fibre (false, before W2d); spec §7.2.1.
    pub field_sectors: bool,
    /// The verifier's second decomposition lifts sectors only, stopping at the first deciding cell, where the
    /// solver's would (true, decision 51), or every cell of a bound level (false, before decision 51); spec §7.2.3.
    pub verifier_sectors: bool,
    /// The solver's decompositions split a problem homogeneous in bound variables of its innermost block on the
    /// outermost of them (true), or decompose it as given (false); spec §7.2.4, decisions 42 and 52. Off by default
    /// (decision 52): on case 8, the only such case measured, the split's v = 0 cases made the run stop. The
    /// verifier's second decomposition never splits.
    pub homogeneity: bool,
    /// Fibres over two or more algebraic coordinates take their norm over the sample's tower of section polynomials
    /// where that predicts a smaller degree (true), or always over the coordinates' minimal polynomials (false,
    /// before W2d); spec §7.2.6, decision 46.
    pub tower: bool,
    /// An atom's sign at an algebraic sample that 64-bit enclosures leave open is tested for zero exactly (true), or
    /// refined to Liouville's bound (false, before W2d); spec §7.2.2, decision 53.
    pub exact_zeros: bool,
}

impl Default for CadSettings {
    fn default() -> CadSettings {
        #[cfg(feature = "profile")]
        if let Some(c) = crate::core::profile::cad_override() {
            return c;
        }
        CadSettings {
            ranked_orders: true,
            separate_caches: true,
            known_zeros: true,
            sectors_first: true,
            sectors_only: true,
            field_sectors: true,
            verifier_sectors: true,
            homogeneity: false,
            tower: true,
            exact_zeros: true,
        }
    }
}
