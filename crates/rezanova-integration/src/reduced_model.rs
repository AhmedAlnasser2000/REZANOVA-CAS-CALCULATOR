// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L8 (PORT4 G3): the proper smooth model of a reduced curve (port of `core/reduced-model.ts`).
//!
//! Both chart orders maximal ([`crate::reduced_normality`]), the relation separable, the charts glued by Laurent
//! transitions (each entry's denominator a monomial), the global functions exactly the constants (Hess's space of
//! the two orders has dimension one: geometric connectedness) and the genus from both discriminants,
//! 2g − 2 = deg disc_finite + ord_{u=0} disc_infinity − 2n (tame ramification). A failed hypothesis rejects the
//! reduction as TypeScript does.

use alloc::vec::Vec;

use crate::alg_matrix::Matrix;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::fq::{Fq, FqE};
use crate::fq_hess::{HessSpace, solve_hess, verify_hess};
use crate::fq_lattice::{FqFrac, FqFraction, coordinates, reciprocal};
use crate::fq_poly::{positive_bezout, verify_positive_bezout};
use crate::poly::{Bezout, Poly};
use crate::reduced_curve::{CurveAlgebra, CurveOrder, CurveView, verify_order};
use crate::reduced_normality::{Maximality, verify_maximality};

/// The model's evidence (TypeScript's `ReducedCurveModel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveModel {
    /// The curve: algebra, both orders and the genus.
    pub view: CurveView,
    /// The finite order's maximality.
    pub finite_maximality: Maximality,
    /// The infinity order's maximality.
    pub infinity_maximality: Maximality,
    /// gcd(m, m′) = 1.
    pub separability: Bezout<FqFraction>,
    /// The infinity basis in the finite coordinates.
    pub to_finite: Matrix<FqFraction>,
    /// The finite basis in the infinity coordinates.
    pub to_infinity: Matrix<FqFraction>,
    /// Hess's space of the two orders: the global functions.
    pub global_functions: HessSpace,
}

fn at_zero(p: &Poly<FqE>, f: &Fq) -> Res<usize> {
    demand(!p.is_zero(), Code::VerificationFailed, "nonzero reduced discriminant")?;
    Ok(p.coefficients().iter().position(|c| !f.is_zero(c)).unwrap_or(0))
}

fn laurent(v: &FqFraction, f: &Fq) -> bool {
    v.denominator().coefficients().iter().filter(|c| !f.is_zero(c)).count() == 1
}

fn transition(ctx: &mut Ctx, from: &CurveOrder, to: &CurveOrder, target: &FqFrac) -> Res<Matrix<FqFraction>> {
    let mut out = Vec::with_capacity(from.lattice.basis.len());
    for row in &from.lattice.basis {
        let mut vector = Vec::with_capacity(row.len());
        for v in row {
            vector.push(reciprocal(ctx, target, v)?);
        }
        out.push(coordinates(ctx, target, &to.lattice, &vector)?);
    }
    Ok(out)
}

/// The chart transitions (TypeScript's `reducedChartTransitions`).
pub fn chart_transitions(
    ctx: &mut Ctx,
    finite: &CurveOrder,
    infinity: &CurveOrder,
) -> Res<(Matrix<FqFraction>, Matrix<FqFraction>)> {
    let to_finite = transition(ctx, infinity, finite, &finite.field)?;
    let to_infinity = transition(ctx, finite, infinity, &infinity.field)?;
    Ok((to_finite, to_infinity))
}

fn genus(ctx: &mut Ctx, algebra: &CurveAlgebra, finite: &CurveOrder, infinity: &CurveOrder) -> Res<Option<u64>> {
    let _ = ctx;
    let ramification =
        finite.discriminant.degree() as i64 + at_zero(&infinity.discriminant, &algebra.constants)? as i64;
    let twice = ramification + 2 - 2 * algebra.dimension as i64;
    Ok(if twice >= 0 && twice % 2 == 0 {
        Some(twice as u64 / 2)
    } else {
        None
    })
}

/// The model of a curve whose orders were proven maximal (TypeScript's `constructReducedCurveModel`), checked.
pub fn construct_model(
    ctx: &mut Ctx,
    algebra: &CurveAlgebra,
    finite: &CurveOrder,
    infinity: &CurveOrder,
    finite_maximality: Maximality,
    infinity_maximality: Maximality,
) -> Res<CurveModel> {
    let derivative = algebra.ring.derivative(ctx, &algebra.relation)?;
    let separability = positive_bezout(ctx, &algebra.ring, &algebra.relation, &derivative)?;
    let (to_finite, to_infinity) = chart_transitions(ctx, finite, infinity)?;
    let global_functions = solve_hess(ctx, &finite.field, &finite.lattice, &infinity.field, &infinity.lattice)?;
    let Some(g) = genus(ctx, algebra, finite, infinity)? else {
        return crate::execution::fail(Code::Rejected, "reduced genus parity");
    };
    demand(
        global_functions.basis.len() == 1,
        Code::Rejected,
        "reduced geometric connectedness",
    )?;
    let proof = CurveModel {
        view: CurveView {
            algebra: algebra.clone(),
            finite: finite.clone(),
            infinity: infinity.clone(),
            genus: g,
        },
        finite_maximality,
        infinity_maximality,
        separability,
        to_finite,
        to_infinity,
        global_functions,
    };
    verify_model(ctx, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyReducedCurveModel`: tameness, both orders, separability, both maximality proofs, Laurent
/// transitions, Hess's space of dimension one, and the genus identity.
pub fn verify_model(ctx: &mut Ctx, proof: &CurveModel) -> Res<()> {
    let v = &proof.view;
    let algebra = &v.algebra;
    demand(
        algebra.characteristic() > algebra.dimension as u64,
        Code::VerificationFailed,
        "tame curve characteristic",
    )?;
    verify_order(ctx, algebra, false, &v.finite.lattice.input, &v.finite)?;
    verify_order(ctx, algebra, true, &v.infinity.lattice.input, &v.infinity)?;
    let derivative = algebra.ring.derivative(ctx, &algebra.relation)?;
    verify_positive_bezout(ctx, &algebra.ring, &algebra.relation, &derivative, &proof.separability)?;
    demand(
        proof.separability.gcd == algebra.ring.one(),
        Code::VerificationFailed,
        "reduced curve separability",
    )?;
    verify_maximality(ctx, algebra, &v.finite, &proof.finite_maximality)?;
    verify_maximality(ctx, algebra, &v.infinity, &proof.infinity_maximality)?;
    let (to_finite, to_infinity) = chart_transitions(ctx, &v.finite, &v.infinity)?;
    let c = &algebra.constants;
    for (actual, expected) in [(&proof.to_finite, &to_finite), (&proof.to_infinity, &to_infinity)] {
        demand(
            actual == expected && actual.iter().all(|row| row.iter().all(|x| laurent(x, c))),
            Code::VerificationFailed,
            "reduced complete Laurent chart gluing",
        )?;
    }
    verify_hess(
        ctx,
        &v.finite.field,
        &v.finite.lattice,
        &v.infinity.field,
        &v.infinity.lattice,
        &proof.global_functions,
    )?;
    demand(
        proof.global_functions.basis.len() == 1,
        Code::VerificationFailed,
        "complete reduced global functions equal geometric constants",
    )?;
    let g = genus(ctx, algebra, &v.finite, &v.infinity)?;
    demand(
        g == Some(v.genus),
        Code::VerificationFailed,
        "reduced tame canonical genus",
    )
}

#[cfg(test)]
mod tests;
