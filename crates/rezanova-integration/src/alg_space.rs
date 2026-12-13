// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L13 (PORT4 G8): the constants of a function field as the functions regular on both charts (port of
//! `core/algebraic-constant-space.ts`).
//!
//! Both maximal orders are written in the presentation's power basis of θ (the finite chart's generator is dθ, the
//! infinity chart's d(1/u)·θ with u = 1/x, its coordinates moved back by x → 1/u). With T the transition matrix
//! (finite⁻¹·infinity), a function Σ aᵢ(x)·ωᵢ of the finite order is integral at infinity exactly when its coordinates
//! T⁻¹·a, moved to u, are polynomials in u. Row i's entries bound deg aᵢ by the largest degree of a row entry of T
//! (TypeScript's `degreeBounds`), so the aᵢ's coefficients up to that bound are the unknowns of one linear system over
//! Q: every remainder modulo a column's common denominator must vanish. Its nullspace (reduced row echelon, free
//! coordinates one) is the constant space L(0) = K°, the exact constant field (Hess 2002; Trager 1984, ch. 3).
//!
//! The solve is compared by its unique results (owner decision, 2026-12-11), inverses by value.

use alloc::vec::Vec;

use crate::alg_matrix::{Matrix, multiply};
use crate::alg_model::{
    Denominators, IntegralModel, denominators, qx_parts, qx_poly, qx_ring, reciprocal, verify_denominators,
};
use crate::alg_order::{Order, check_inverse, checked_inverse};
use crate::algebraic::{Alg, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Poly, divide, exact_divide};
use crate::rational::Rational;
use crate::tower::Element;

/// The constant space's record (TypeScript's `AlgebraicConstantSpace`).
#[derive(Clone, Debug)]
pub struct ConstantSpace {
    /// The finite order's basis in the presentation.
    pub finite_matrix: Matrix<Element>,
    /// Its inverse.
    pub finite_inverse: Matrix<Element>,
    /// T = finite⁻¹ · infinity.
    pub transition: Matrix<Element>,
    /// T⁻¹.
    pub transition_inverse: Matrix<Element>,
    /// The degree bound of each coordinate (−1: the coordinate is zero).
    pub degrees: Vec<i64>,
    /// Each column's common denominator.
    pub denominators: Vec<Denominators>,
    /// The system's solution.
    pub elimination: LinearSolution<Rational>,
    /// Each nullspace vector as polynomial coordinates in the finite order.
    pub vectors: Vec<Vec<Poly<Rational>>>,
    /// The constants' basis, in the presentation.
    pub basis: Vec<Alg<Element>>,
}

/// An order's basis in the presentation's power basis (TypeScript's `commonOrderMatrix`): row i scaled by the model's
/// scale to the i-th power, the infinity chart's values moved by x → 1/u.
pub fn common_order_matrix(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    model: &IntegralModel,
    order: &Order,
) -> Res<Matrix<Element>> {
    let f = presentation.base();
    let local = qx_poly(ctx, model.base(), &model.denominators.common)?;
    let scale = if model.infinity {
        reciprocal(ctx, f, &local)?
    } else {
        local
    };
    let n = order.basis.len();
    ctx.allocate((n * n) as u64)?;
    let mut power = f.one();
    let mut out = Vec::with_capacity(n);
    for (i, row) in order.basis.iter().enumerate() {
        let mut moved = Vec::with_capacity(row.len());
        for v in row {
            let v = if model.infinity {
                reciprocal(ctx, f, v)?
            } else {
                v.clone()
            };
            moved.push(f.mul(ctx, &v, &power)?);
        }
        out.push(moved);
        if i + 1 < n {
            power = f.mul(ctx, &power, &scale)?;
        }
    }
    Ok(out)
}

fn degree_bounds(ctx: &mut Ctx, f: &RationalFunctions, transition: &Matrix<Element>) -> Res<Vec<i64>> {
    ctx.allocate(transition.len() as u64)?;
    let mut out = Vec::with_capacity(transition.len());
    for row in transition {
        let mut bound = -1i64;
        for a in row {
            let (n, d) = qx_parts(ctx, f, a)?;
            if !n.is_zero() {
                bound = bound.max(n.degree() as i64 - d.degree() as i64);
            }
        }
        out.push(bound);
    }
    Ok(out)
}

fn infinity_columns(
    ctx: &mut Ctx,
    f: &RationalFunctions,
    infinity: &IntegralModel,
    inverse: &Matrix<Element>,
    degrees: &[i64],
) -> Res<Matrix<Element>> {
    let u = infinity.base();
    let n = inverse.len();
    let count: i64 = degrees.iter().map(|d| d + 1).sum();
    ctx.allocate(n as u64 * count.max(0) as u64)?;
    let x = f.tower().generator(ctx, 1)?;
    let mut rows: Matrix<Element> = (0..n).map(|_| Vec::new()).collect();
    for (i, &d) in degrees.iter().enumerate() {
        let mut power = f.one();
        for k in 0..=d {
            for (j, row) in rows.iter_mut().enumerate() {
                let v = f.mul(ctx, &inverse[j][i], &power)?;
                row.push(reciprocal(ctx, u, &v)?);
            }
            if k < d {
                power = f.mul(ctx, &power, &x)?;
            }
        }
    }
    Ok(rows)
}

fn column_denominators(ctx: &mut Ctx, u: &RationalFunctions, row: &[Element]) -> Res<Vec<Poly<Rational>>> {
    row.iter().map(|c| qx_parts(ctx, u, c).map(|p| p.1)).collect()
}

fn intersection_system(
    ctx: &mut Ctx,
    u: &RationalFunctions,
    columns: &Matrix<Element>,
    dens: &[Denominators],
    count: usize,
) -> Res<LinearSystem<Rational>> {
    let r = qx_ring()?;
    demand(
        dens.len() == columns.len(),
        Code::VerificationFailed,
        "intersection denominator coverage",
    )?;
    ctx.allocate((columns.len() * count) as u64)?;
    let mut matrix = Vec::new();
    for (row, den) in columns.iter().zip(dens) {
        let parts = column_denominators(ctx, u, row)?;
        verify_denominators(ctx, &parts, den)?;
        let d = &den.common;
        let mut remainders = Vec::with_capacity(row.len());
        for c in row {
            let (num, cd) = qx_parts(ctx, u, c)?;
            let q = exact_divide(ctx, &r, d, &cd)?;
            let p = r.mul(ctx, &num, &q)?;
            remainders.push(divide(ctx, &r, &p, d)?.remainder);
        }
        let degree = d.degree().max(0) as usize;
        ctx.allocate((degree * count) as u64)?;
        for k in 0..degree {
            matrix.push(
                remainders
                    .iter()
                    .map(|p| p.coefficient(k).cloned().unwrap_or_else(Rational::zero))
                    .collect(),
            );
        }
    }
    let rows = matrix.len();
    Ok(LinearSystem {
        columns: count,
        matrix,
        rhs: alloc::vec![Rational::zero(); rows],
    })
}

fn intersection_vectors(
    ctx: &mut Ctx,
    degrees: &[i64],
    elimination: &LinearSolution<Rational>,
) -> Res<Vec<Vec<Poly<Rational>>>> {
    let Outcome::Consistent { nullspace, .. } = &elimination.outcome else {
        return fail(Code::VerificationFailed, "homogeneous order intersection");
    };
    let r = qx_ring()?;
    ctx.allocate((nullspace.len() * degrees.len()) as u64)?;
    let mut out = Vec::with_capacity(nullspace.len());
    for vector in nullspace {
        let mut offset = 0usize;
        let mut polys = Vec::with_capacity(degrees.len());
        for &d in degrees {
            let len = (d + 1).max(0) as usize;
            polys.push(r.make(ctx, vector[offset..offset + len].to_vec())?);
            offset += len;
        }
        out.push(polys);
    }
    Ok(out)
}

fn intersection_basis(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    matrix: &Matrix<Element>,
    vectors: &[Vec<Poly<Rational>>],
) -> Res<Vec<Alg<Element>>> {
    let f = presentation.base();
    let k = presentation.top();
    let mut out = Vec::with_capacity(vectors.len());
    for vector in vectors {
        let values = vector.iter().map(|p| qx_poly(ctx, f, p)).collect::<Res<Vec<_>>>()?;
        let mut coefficients = Vec::with_capacity(matrix.len());
        for row in matrix {
            let mut sum = f.zero();
            for (a, b) in row.iter().zip(&values) {
                if f.is_zero(a) || f.is_zero(b) {
                    continue;
                }
                let t = f.mul(ctx, a, b)?;
                sum = f.add(ctx, &sum, &t)?;
            }
            coefficients.push(sum);
        }
        out.push(k.native(ctx, &coefficients)?);
    }
    Ok(out)
}

fn count_of(degrees: &[i64]) -> usize {
    degrees.iter().map(|d| (d + 1).max(0) as usize).sum()
}

/// The constant space of a function field from its two maximal orders (TypeScript's `algebraicConstantSpaceWithin`).
pub fn constant_space(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    finite: &IntegralModel,
    finite_order: &Order,
    infinity: &IntegralModel,
    infinity_order: &Order,
) -> Res<ConstantSpace> {
    let f = presentation.base();
    let n = finite_order.basis.len();
    let finite_matrix = common_order_matrix(ctx, presentation, finite, finite_order)?;
    let infinity_matrix = common_order_matrix(ctx, presentation, infinity, infinity_order)?;
    let (finite_inverse, _) = checked_inverse(ctx, f, &finite_matrix, "finite order correspondence")?;
    let transition = multiply(ctx, f, &finite_inverse, &infinity_matrix, n)?;
    let (transition_inverse, _) = checked_inverse(ctx, f, &transition, "infinity order correspondence")?;
    let degrees = degree_bounds(ctx, f, &transition)?;
    let columns = infinity_columns(ctx, f, infinity, &transition_inverse, &degrees)?;
    let u = infinity.base();
    let mut dens = Vec::with_capacity(columns.len());
    for row in &columns {
        let parts = column_denominators(ctx, u, row)?;
        dens.push(denominators(ctx, &parts)?);
    }
    let count = count_of(&degrees);
    let system = intersection_system(ctx, u, &columns, &dens, count)?;
    let elimination = solve_linear_system(ctx, &RationalField, &system)?;
    let vectors = intersection_vectors(ctx, &degrees, &elimination)?;
    let basis = intersection_basis(ctx, presentation, &finite_matrix, &vectors)?;
    Ok(ConstantSpace {
        finite_matrix,
        finite_inverse,
        transition,
        transition_inverse,
        degrees,
        denominators: dens,
        elimination,
        vectors,
        basis,
    })
}

/// Checks a constant space (TypeScript's `verifyAlgebraicConstantSpaceWithin`).
pub fn verify_constant_space(
    ctx: &mut Ctx,
    presentation: &AlgebraicTower<RationalFunctions>,
    finite: &IntegralModel,
    finite_order: &Order,
    infinity: &IntegralModel,
    infinity_order: &Order,
    proof: &ConstantSpace,
) -> Res<()> {
    let f = presentation.base();
    let n = finite_order.basis.len();
    let finite_matrix = common_order_matrix(ctx, presentation, finite, finite_order)?;
    let infinity_matrix = common_order_matrix(ctx, presentation, infinity, infinity_order)?;
    demand(
        proof.finite_matrix == finite_matrix,
        Code::VerificationFailed,
        "finite order correspondence",
    )?;
    check_inverse(ctx, f, &finite_matrix, &proof.finite_inverse)?;
    let transition = multiply(ctx, f, &proof.finite_inverse, &infinity_matrix, n)?;
    demand(
        proof.transition == transition,
        Code::VerificationFailed,
        "infinity order correspondence",
    )?;
    check_inverse(ctx, f, &transition, &proof.transition_inverse)?;
    let degrees = degree_bounds(ctx, f, &transition)?;
    demand(
        proof.degrees.len() == n && proof.degrees == degrees,
        Code::VerificationFailed,
        "complete infinity coefficient bounds",
    )?;
    let columns = infinity_columns(ctx, f, infinity, &proof.transition_inverse, &degrees)?;
    let count = count_of(&degrees);
    let system = intersection_system(ctx, infinity.base(), &columns, &proof.denominators, count)?;
    verify_linear_solution(ctx, &RationalField, &system, &proof.elimination)?;
    let vectors = intersection_vectors(ctx, &degrees, &proof.elimination)?;
    let basis = intersection_basis(ctx, presentation, &finite_matrix, &vectors)?;
    demand(
        proof.vectors == vectors && proof.basis.len() == basis.len(),
        Code::VerificationFailed,
        "intersection kernel mapping",
    )?;
    demand(
        proof.basis == basis,
        Code::VerificationFailed,
        "constant-space correspondence",
    )
}

#[cfg(test)]
mod tests;
