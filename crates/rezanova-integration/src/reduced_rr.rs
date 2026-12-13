// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L10 (PORT4 G3): Riemann–Roch spaces of divisors on a reduced curve and principality (port of
//! `core/reduced-riemann-roch.ts`).
//!
//! L(D) is Hess's space ([`crate::fq_hess`]) of two lattices: on each chart, the product over the chart's places of
//! P^{−coefficient}, in the algebra's coordinates. A degree-zero D is principal iff L(−D) ≠ 0, and then its first
//! basis vector is the witness, as in TypeScript.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::Matrix;
use crate::execution::{Ctx, Res};
use crate::fq_hess::{HessSpace, solve_hess};
use crate::fq_lattice::{FqFraction, FqLattice, lattice};
use crate::integer::ineg;
use crate::reduced_curve::{CurveIdeal, CurveValue, CurveView, ideal_basis, multiply_ideals, power_ideal, unit_ideal};
use crate::reduced_divisor::{Divisor, scale_divisor};

/// One chart's lattice of a divisor (TypeScript's `ReducedDivisorLattice`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DivisorLattice {
    /// The product of the chart's place ideals to the negated coefficients.
    pub ideal: CurveIdeal,
    /// Its lattice in the algebra's coordinates.
    pub lattice: FqLattice,
}

fn chart_lattice(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor, infinity: bool) -> Res<DivisorLattice> {
    let order = curve.order(infinity);
    let mut ideal = unit_ideal(ctx, &curve.algebra, order)?;
    for e in &divisor.entries {
        if e.place.infinity != infinity {
            continue;
        }
        let exponent = ineg(ctx, &e.coefficient)?;
        let power = power_ideal(ctx, &curve.algebra, order, &e.place.ideal, &exponent)?;
        ideal = multiply_ideals(ctx, &curve.algebra, order, &ideal, &power)?;
        ctx.allocate(3)?;
    }
    let rows = ideal_basis(ctx, order, &ideal)?;
    let lattice = lattice(ctx, &order.field, &rows, curve.algebra.dimension)?;
    Ok(DivisorLattice { ideal, lattice })
}

/// L(D) (TypeScript's `ReducedRiemannRoch`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RiemannRoch {
    /// The finite chart's lattice.
    pub finite: DivisorLattice,
    /// The infinity chart's lattice.
    pub infinity: DivisorLattice,
    /// Hess's space.
    pub hess: HessSpace,
    /// The basis as values of the algebra.
    pub basis: Vec<CurveValue>,
}

/// L(D) (TypeScript's `solveReducedRiemannRoch`).
pub fn riemann_roch(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor) -> Res<RiemannRoch> {
    let finite = chart_lattice(ctx, curve, divisor, false)?;
    let infinity = chart_lattice(ctx, curve, divisor, true)?;
    let hess = solve_hess(
        ctx,
        &curve.finite.field,
        &finite.lattice,
        &curve.infinity.field,
        &infinity.lattice,
    )?;
    let basis = values(ctx, curve, &hess.basis)?;
    Ok(RiemannRoch {
        finite,
        infinity,
        hess,
        basis,
    })
}

/// Rows of fractions in x as values of the algebra.
pub fn values(ctx: &mut Ctx, curve: &CurveView, rows: &Matrix<FqFraction>) -> Res<Vec<CurveValue>> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(curve.algebra.make(ctx, row.clone())?);
    }
    Ok(out)
}

/// TypeScript's `ReducedPrincipality`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Principality {
    /// deg D ≠ 0.
    NonzeroDegree,
    /// L(−D) = 0.
    ZeroSpace(Box<RiemannRoch>),
    /// D = div(witness), witness the first basis vector of L(−D).
    Principal {
        /// L(−D).
        space: Box<RiemannRoch>,
        /// The function.
        witness: CurveValue,
    },
}

/// Whether D is principal (TypeScript's `decideReducedPrincipality`).
pub fn principality(ctx: &mut Ctx, curve: &CurveView, divisor: &Divisor) -> Res<Principality> {
    if !divisor.degree.is_zero() {
        return Ok(Principality::NonzeroDegree);
    }
    let negative = scale_divisor(ctx, curve, divisor, &BigInt::from(-1))?;
    let space = riemann_roch(ctx, curve, &negative)?;
    Ok(match space.basis.first().cloned() {
        Some(witness) => Principality::Principal {
            space: Box::new(space),
            witness,
        },
        None => Principality::ZeroSpace(Box::new(space)),
    })
}

use alloc::boxed::Box;

#[cfg(test)]
mod tests;
