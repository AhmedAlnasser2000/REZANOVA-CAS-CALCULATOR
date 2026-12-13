// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: factoring over a number field K = ℚ(θ) (`docs/architecture/equation/w2-spec.md` §5): the square-free
//! decomposition in K[y], then each square-free part by the method the context's [`Factoring`] names. Both
//! methods give the same factors; which runs changes speed only (user decision 11: both kept by measurement).
//!
//! [`Factoring`]: crate::core::algebra::factor::Factoring

use crate::core::algebra::domain::QQ;
use crate::core::algebra::number_field::{K, KPoly, NumberField};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::relative_van_hoeij::relative_van_hoeij;
use crate::core::algebra::trager::trager;
use crate::core::execution::{Code, Ctx, Res, demand};

/// How a square-free polynomial over a number field is factored (W2b).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NfMethod {
    /// Trager's norm method (`trager.rs`).
    Trager,
    /// Belabas's relative van Hoeij (`relative_van_hoeij.rs`).
    RelativeVanHoeij,
}

/// The factorization of f ≠ 0 over K into monic irreducible factors with multiplicities, f = lc(f)·∏ gᵢ^eᵢ,
/// checked exactly.
pub fn factor_over_k(ctx: &mut Ctx, k: &NumberField, f: &[K]) -> Res<Vec<(KPoly, usize)>> {
    let method = ctx.factoring().nf;
    let monic = k.monic_poly(ctx, f)?;
    let mut out = Vec::new();
    for (part, multiplicity) in k.square_free(ctx, &monic)? {
        let factors = match method {
            NfMethod::Trager => trager(ctx, k, &part)?,
            NfMethod::RelativeVanHoeij => relative_van_hoeij(ctx, k, &part)?,
        };
        for g in factors {
            out.push((g, multiplicity));
        }
    }
    let mut product = vec![poly::one::<QQ>(ctx)?];
    for (g, e) in &out {
        for _ in 0..*e {
            product = k.mul_poly(ctx, &product, g)?;
        }
    }
    demand(
        product == monic,
        Code::VerificationFailed,
        "the factorization over K multiplies back",
    )?;
    Ok(out)
}

#[cfg(test)]
#[path = "number_field_tests.rs"]
mod tests;
