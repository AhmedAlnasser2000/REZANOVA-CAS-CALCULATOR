// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decision 31): factoring over a field with algebraic levels over the symbolic constants. This is the
//! engine's entry to efactor; alg_factor, its frozen wire and the levels' Trager evidence are untouched.
//!
//! 1. Yun's square-free decomposition over K with G2a's certificate ([`crate::sc_coprime`]): f = scalar·Π aₗ^l, with
//!    one coprimality witness for Π aₗ and its derivative.
//! 2. Each part aₗ is linear, or factored by efactor ([`crate::ef_factor`]). When efactor cannot conclude, Trager's
//!    norms ([`crate::alg_factor::factor`]) factor it.
//! 3. The factors are the parts' factors in order, each with its part's multiplicity.
//!
//! The checker replays Yun's certificate and each part's certificate, and demands the listed factors be exactly the
//! parts' factors. The parts are square-free and pairwise coprime with distinct multiplicities, and each part's
//! factors are its monic irreducible factors, so this is f's factorization.

use alloc::vec::Vec;

use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower};
use crate::ef_factor::{EfFactorization, efactor, verify_efactor};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::poly::{Poly, monic};
use crate::sc_coprime::{SquareFreeDecomposition, square_free_decomposition, verify_square_free_decomposition};
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

type P = Poly<Alg<Element>>;

/// How one square-free part is factored.
#[derive(Clone, Debug)]
pub enum PartEvidence {
    /// A linear part, irreducible.
    Linear,
    /// efactor's factorization and certificate.
    Efactor(EfFactorization),
    /// Trager's norms, where efactor did not conclude.
    Norms(Factorization<SymbolicConstants>),
}

/// The factorization of a nonzero polynomial over a field with algebraic levels over the constants: f = unit·Π gᵢ^mᵢ.
#[derive(Clone, Debug)]
pub struct ConstantsFactorization {
    /// f's leading coefficient.
    pub unit: Alg<Element>,
    /// The monic irreducible factors with their multiplicities, part by part.
    pub factors: Vec<(P, u64)>,
    /// Yun's certified square-free decomposition.
    pub square_free: SquareFreeDecomposition,
    /// One per square-free part, in order.
    pub parts: Vec<PartEvidence>,
}

#[cfg(test)]
extern crate std;

#[cfg(test)]
std::thread_local! {
    /// Every part through Trager's norms (tests only, per test thread).
    pub(crate) static FORCE_NORMS: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// The factorization of a nonzero f over the field of height h ≥ 1 of a tower over the symbolic constants; `None`
/// for zero.
pub fn factor_over_constants(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<SymbolicConstants>,
    h: usize,
    f: &P,
) -> Res<Option<ConstantsFactorization>> {
    ctx.producer("factor_over_constants")?;
    demand(
        h >= 1,
        Code::InvalidInput,
        "a field with algebraic levels over the constants",
    )?;
    let ring = tower.ring(h, "x")?;
    if f.is_zero() {
        return Ok(None);
    }
    let unit = ring.leading(f)?;
    let square_free = square_free_decomposition(ctx, &ring, f)?;
    let mut factors = Vec::new();
    let mut parts = Vec::with_capacity(square_free.factors.len());
    for part in &square_free.factors {
        let a = &part.factor;
        if a.degree() == 1 {
            factors.push((monic(ctx, &ring, a)?, part.multiplicity));
            parts.push(PartEvidence::Linear);
            continue;
        }
        #[cfg(test)]
        let try_efactor = !FORCE_NORMS.with(core::cell::Cell::get);
        #[cfg(not(test))]
        let try_efactor = true;
        if try_efactor && let Some(found) = efactor(ctx, tower, h, a)? {
            for g in &found.factors {
                factors.push((g.clone(), part.multiplicity));
            }
            parts.push(PartEvidence::Efactor(found));
            continue;
        }
        let Some(norms) = factor(ctx, tower, h, a)? else {
            return fail(Code::VerificationFailed, "a nonzero square-free part");
        };
        for (g, _) in &norms.factors {
            factors.push((g.clone(), part.multiplicity));
        }
        parts.push(PartEvidence::Norms(norms));
    }
    Ok(Some(ConstantsFactorization {
        unit,
        factors,
        square_free,
        parts,
    }))
}

/// Checks a [`ConstantsFactorization`] of f over the field k (height ≥ 1, over the constants) without producers.
pub fn verify_over_constants(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, SymbolicConstants>,
    f: &P,
    result: &ConstantsFactorization,
) -> Res<()> {
    demand(
        k.h >= 1,
        Code::VerificationFailed,
        "a field with algebraic levels over the constants",
    )?;
    let ring = k.tower.ring(k.h, "x")?;
    demand(
        !f.is_zero() && ring.leading(f)? == result.unit && result.square_free.scalar == result.unit,
        Code::VerificationFailed,
        "the factorization's unit",
    )?;
    verify_square_free_decomposition(ctx, &ring, f, &result.square_free)?;
    demand(
        result.parts.len() == result.square_free.factors.len(),
        Code::VerificationFailed,
        "one certificate per square-free part",
    )?;
    let mut expected = Vec::with_capacity(result.factors.len());
    for (part, evidence) in result.square_free.factors.iter().zip(&result.parts) {
        let a = &part.factor;
        match evidence {
            PartEvidence::Linear => {
                demand(a.degree() == 1, Code::VerificationFailed, "a linear part")?;
                expected.push((monic(ctx, &ring, a)?, part.multiplicity));
            }
            PartEvidence::Efactor(found) => {
                verify_efactor(ctx, k, a, found)?;
                for g in &found.factors {
                    expected.push((g.clone(), part.multiplicity));
                }
            }
            PartEvidence::Norms(norms) => {
                verify_factorization(ctx, k.tower, k.h, a, norms)?;
                demand(
                    norms.factors.iter().all(|(_, m)| *m == 1),
                    Code::VerificationFailed,
                    "a square-free part's factors",
                )?;
                for (g, _) in &norms.factors {
                    expected.push((g.clone(), part.multiplicity));
                }
            }
        }
    }
    demand(
        expected == result.factors,
        Code::VerificationFailed,
        "the parts' factors",
    )
}

#[cfg(test)]
mod tests;
