// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L11 (PORT4 G8): orders of an integral model (port of `core/algebraic-order.ts`).
//!
//! An order is given by a basis matrix B over the model's base (column j holds the j-th basis element's coordinates in
//! the power basis of β). Its record is TypeScript's: B and B⁻¹; for each basis element e_j the matrix of
//! multiplication by e_j (entry (i, k) the i-th coordinate of e_k·e_j, checked polynomial: the order is closed under
//! multiplication); the traces Tr(e_j) (the diagonal sums, checked against Newton's power sums of the model's
//! relation); the trace matrix Tr(e_i·e_j); its inverse; and the discriminant det(Tr(e_i·e_j)), checked polynomial.
//! Inverses and determinants come from one Gauss–Jordan pass each ([`crate::alg_matrix::invert_determinant`]); they are
//! unique, so they are TypeScript's (inverses are compared by value, as in G2b and G4).

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::{Matrix, invert_determinant, multiply};
use crate::alg_model::{IntegralModel, polynomial_scalar, qx_poly, qx_ring};
use crate::algebraic::{Alg, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::Poly;
use crate::poly_module::PolyMatrix;
use crate::rational::Rational;
use crate::tower::Element;

/// An order of an integral model with its tables (TypeScript's `AlgebraicOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    /// B: column j holds e_j's coordinates in the power basis.
    pub basis: Matrix<Element>,
    /// B⁻¹.
    pub inverse: Matrix<Element>,
    /// For each j, the matrix of multiplication by e_j: entry (i, k) is the i-th coordinate of e_k·e_j.
    pub multiplication: Vec<PolyMatrix<Rational>>,
    /// Tr(e_j).
    pub traces: Vec<Poly<Rational>>,
    /// Tr(e_i·e_j).
    pub trace_matrix: PolyMatrix<Rational>,
    /// The trace matrix's inverse.
    pub trace_inverse: Matrix<Element>,
    /// det(Tr(e_i·e_j)).
    pub discriminant: Poly<Rational>,
}

/// The element whose power-basis coordinates are column j of `basis` (TypeScript's `orderColumn`).
pub fn order_column(ctx: &mut Ctx, model: &IntegralModel, basis: &Matrix<Element>, j: usize) -> Res<Alg<Element>> {
    ctx.allocate(basis.len() as u64)?;
    let column: Vec<Element> = basis.iter().map(|row| row[j].clone()).collect();
    model.field.top().native(ctx, &column)
}

/// The coordinates of `value` in an order whose basis has the inverse `inverse` (TypeScript's `orderCoordinates`).
pub fn order_coordinates(
    ctx: &mut Ctx,
    model: &IntegralModel,
    inverse: &Matrix<Element>,
    value: &Alg<Element>,
) -> Res<Vec<Element>> {
    let k = model.field.top();
    let f = model.base();
    let power = k.coordinates(ctx, value)?;
    let n = inverse.len();
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for row in inverse {
        demand(row.len() == n, Code::VerificationFailed, "order inverse dimensions")?;
        let mut sum = f.zero();
        for (a, b) in row.iter().zip(&power) {
            if f.is_zero(a) || f.is_zero(b) {
                continue;
            }
            let t = f.mul(ctx, a, b)?;
            sum = f.add(ctx, &sum, &t)?;
        }
        out.push(sum);
    }
    Ok(out)
}

/// Tr(value) from the power sums of the model's relation (Newton's identities; TypeScript's `newtonTrace`).
fn newton_trace(ctx: &mut Ctx, model: &IntegralModel, sums: &[Element], value: &Alg<Element>) -> Res<Element> {
    let f = model.base();
    let coefficients = model.field.top().coordinates(ctx, value)?;
    let mut out = f.zero();
    for (c, s) in coefficients.iter().zip(sums) {
        let t = f.mul(ctx, c, s)?;
        out = f.add(ctx, &out, &t)?;
    }
    Ok(out)
}

/// The power sums s₀, …, s_{n−1} of the model's monic relation.
fn power_sums(ctx: &mut Ctx, model: &IntegralModel) -> Res<Vec<Element>> {
    let f = model.base();
    let m = model.modulus()?;
    let n = m.len() - 1;
    ctx.allocate(n as u64)?;
    let mut sums = Vec::with_capacity(n);
    sums.push(f.of_integer(ctx, &BigInt::from(n as u64))?);
    for k in 1..n {
        let kk = f.of_integer(ctx, &BigInt::from(k as u64))?;
        let mut sum = f.mul(ctx, &kk, &m[n - k])?;
        for j in 1..k {
            let t = f.mul(ctx, &m[n - j], &sums[k - j])?;
            sum = f.add(ctx, &sum, &t)?;
        }
        sums.push(f.neg(ctx, &sum)?);
    }
    Ok(sums)
}

/// The multiplication tables, traces and trace matrix (TypeScript's `orderTables`).
#[allow(clippy::type_complexity)]
fn order_tables(
    ctx: &mut Ctx,
    model: &IntegralModel,
    basis: &Matrix<Element>,
    inverse: &Matrix<Element>,
) -> Res<(Vec<PolyMatrix<Rational>>, Vec<Poly<Rational>>, PolyMatrix<Rational>)> {
    let f = model.base();
    let k = model.field.top();
    let r = qx_ring()?;
    let n = basis.len();
    ctx.allocate((n * n * n + n * n + 2 * n) as u64)?;
    let elements = (0..n)
        .map(|i| order_column(ctx, model, basis, i))
        .collect::<Res<Vec<_>>>()?;
    let mut multiplication = Vec::with_capacity(n);
    for b in &elements {
        let mut columns = Vec::with_capacity(n);
        for a in &elements {
            let product = k.mul(ctx, a, b)?;
            columns.push(order_coordinates(ctx, model, inverse, &product)?);
        }
        let mut matrix = Vec::with_capacity(n);
        for i in 0..n {
            let row = columns
                .iter()
                .map(|c| polynomial_scalar(ctx, f, &c[i]))
                .collect::<Res<Vec<_>>>()?;
            matrix.push(row);
        }
        multiplication.push(matrix);
    }
    let sums = power_sums(ctx, model)?;
    let mut traces = Vec::with_capacity(n);
    for (j, e) in elements.iter().enumerate() {
        let mut trace = r.zero();
        for (i, row) in multiplication[j].iter().enumerate() {
            trace = r.add(ctx, &trace, &row[i])?;
        }
        let expected = newton_trace(ctx, model, &sums, e)?;
        let got = qx_poly(ctx, f, &trace)?;
        demand(
            got == expected,
            Code::VerificationFailed,
            "order independent Newton trace",
        )?;
        traces.push(trace);
    }
    let mut trace_matrix = Vec::with_capacity(n);
    for i in 0..n {
        let mut row = Vec::with_capacity(n);
        for m in &multiplication {
            let mut sum = r.zero();
            for (mk, t) in m.iter().zip(&traces) {
                let c = &mk[i];
                if c.is_zero() || t.is_zero() {
                    continue;
                }
                let p = r.mul(ctx, c, t)?;
                sum = r.add(ctx, &sum, &p)?;
            }
            row.push(sum);
        }
        trace_matrix.push(row);
    }
    Ok((multiplication, traces, trace_matrix))
}

/// A polynomial matrix as a matrix over the model's base.
pub fn base_matrix(ctx: &mut Ctx, f: &RationalFunctions, m: &PolyMatrix<Rational>) -> Res<Matrix<Element>> {
    m.iter()
        .map(|row| row.iter().map(|p| qx_poly(ctx, f, p)).collect::<Res<Vec<_>>>())
        .collect()
}

/// The inverse of `matrix` (checked A·A⁻¹ = I) and its determinant, or TypeScript's refusal with `reason`.
pub fn checked_inverse(
    ctx: &mut Ctx,
    f: &RationalFunctions,
    matrix: &Matrix<Element>,
    reason: &'static str,
) -> Res<(Matrix<Element>, Element)> {
    let Some((inverse, determinant)) = invert_determinant(ctx, f, matrix)? else {
        return fail(Code::VerificationFailed, reason);
    };
    check_inverse(ctx, f, matrix, &inverse)?;
    Ok((inverse, determinant))
}

/// A·A⁻¹ = I exactly (TypeScript's `verifyExactMatrixInverse`).
pub fn check_inverse(
    ctx: &mut Ctx,
    f: &RationalFunctions,
    matrix: &Matrix<Element>,
    inverse: &Matrix<Element>,
) -> Res<()> {
    let n = matrix.len();
    demand(
        inverse.len() == n && inverse.iter().all(|row| row.len() == n),
        Code::VerificationFailed,
        "matrix inverse coverage",
    )?;
    let product = multiply(ctx, f, matrix, inverse, n)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { f.one() } else { f.zero() };
            demand(*v == expected, Code::VerificationFailed, "inverse identity")?;
        }
    }
    Ok(())
}

/// The order with basis `basis` and its tables (TypeScript's `constructAlgebraicOrderWithin`).
pub fn construct_order(ctx: &mut Ctx, model: &IntegralModel, basis: Matrix<Element>) -> Res<Order> {
    let f = model.base();
    let n = model.degree()?;
    demand(
        basis.len() == n && basis.iter().all(|row| row.len() == n),
        Code::InvalidInput,
        "full order basis",
    )?;
    let (inverse, _) = checked_inverse(ctx, f, &basis, "order basis independence")?;
    let (multiplication, traces, trace_matrix) = order_tables(ctx, model, &basis, &inverse)?;
    let gram = base_matrix(ctx, f, &trace_matrix)?;
    let (trace_inverse, determinant) = checked_inverse(ctx, f, &gram, "nondegenerate trace form")?;
    let discriminant = polynomial_scalar(ctx, f, &determinant)?;
    Ok(Order {
        basis,
        inverse,
        multiplication,
        traces,
        trace_matrix,
        trace_inverse,
        discriminant,
    })
}

/// Checks an order's record (TypeScript's `verifyAlgebraicOrderWithin`): the inverse, the polynomial coordinates of 1,
/// the tables recomputed, the trace inverse and the discriminant.
pub fn verify_order(ctx: &mut Ctx, model: &IntegralModel, order: &Order) -> Res<()> {
    let f = model.base();
    let n = model.degree()?;
    demand(
        order.basis.len() == n && order.basis.iter().all(|row| row.len() == n),
        Code::VerificationFailed,
        "order basis coverage",
    )?;
    check_inverse(ctx, f, &order.basis, &order.inverse)?;
    let one = model.field.top().one();
    for v in order_coordinates(ctx, model, &order.inverse, &one)? {
        polynomial_scalar(ctx, f, &v)?;
    }
    let (multiplication, traces, trace_matrix) = order_tables(ctx, model, &order.basis, &order.inverse)?;
    demand(
        multiplication == order.multiplication && traces == order.traces,
        Code::VerificationFailed,
        "order multiplication/trace identities",
    )?;
    demand(
        trace_matrix == order.trace_matrix,
        Code::VerificationFailed,
        "order trace matrix",
    )?;
    let gram = base_matrix(ctx, f, &trace_matrix)?;
    check_inverse(ctx, f, &gram, &order.trace_inverse)?;
    let Some((_, determinant)) = invert_determinant(ctx, f, &gram)? else {
        return fail(Code::VerificationFailed, "order trace discriminant");
    };
    demand(
        polynomial_scalar(ctx, f, &determinant)? == order.discriminant,
        Code::VerificationFailed,
        "order trace discriminant",
    )
}

#[cfg(test)]
pub(crate) mod tests;
