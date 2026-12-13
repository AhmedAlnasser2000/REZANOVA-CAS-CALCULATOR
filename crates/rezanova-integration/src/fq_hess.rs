// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G3): Riemann–Roch spaces over a finite field by Hess's lattice reduction (port of
//! `core/positive-hess.ts`, the shared algorithm of [`crate::alg_hess`] with G3's lattice rules; owner decisions, 2026-12-09: TypeScript's reduction steps repeated exactly, a certificate
//! checker without replay).
//!
//! Hess ("Computing Riemann–Roch spaces in algebraic function fields and related topics", J. Symbolic Comput. 33,
//! 2002): the finite lattice's basis is reduced at infinity by elementary row operations until the leading vectors
//! of its rows at u = 0 (coordinates in the infinity lattice) are independent; then the space is spanned by x^j·row_i
//! for 0 ≤ j ≤ −w_i, w_i the rows' weights. The reduced basis is not canonical, so the producer repeats TypeScript's
//! step choice (the first nullspace vector of the leading matrix, the active row of largest weight); only the
//! changed row's profile is recomputed after a step, which gives the same steps.
//!
//! The checker does not replay the steps (the outside review's guardrails): it verifies reduced = T·B with T and
//! T⁻¹ polynomial and T·T⁻¹ = I (the same F_q[x]-module), recomputes every row's weight and leading vector against
//! the infinity lattice and checks the leading matrix's inverse (the basis is reduced), and checks the listed space.

use crate::alg_hess;
use crate::execution::{Code, Ctx, Res, demand};
use crate::fq::FqE;
use crate::fq_lattice::{FqFrac, FqLattice, Positive};

/// A Riemann–Roch space with its reduced basis (TypeScript's `PositiveHessSpace`).
pub type HessSpace = alg_hess::HessSpace<FqE>;

/// The Riemann–Roch space of a finite and an infinity lattice (TypeScript's `solvePositiveHessSpace`), checked.
pub fn solve_hess(ctx: &mut Ctx, f: &FqFrac, finite: &FqLattice, g: &FqFrac, infinity: &FqLattice) -> Res<HessSpace> {
    ctx.producer("solve_hess")?;
    demand(
        g.ring.base == f.ring.base,
        Code::DomainMismatch,
        "Hess chart constants/dimension",
    )?;
    alg_hess::solve_hess(ctx, &Positive, f, finite, g, infinity)
}

/// The certificate check: reduced = T·B with T·T⁻¹ = I over F_q[x], the weights and leading vectors recomputed
/// against the infinity lattice with an invertible leading matrix, and the space listed from them.
pub fn verify_hess(
    ctx: &mut Ctx,
    f: &FqFrac,
    finite: &FqLattice,
    g: &FqFrac,
    infinity: &FqLattice,
    proof: &HessSpace,
) -> Res<()> {
    alg_hess::verify_hess(ctx, &Positive, f, finite, g, infinity, proof)
}

#[cfg(test)]
mod tests;
