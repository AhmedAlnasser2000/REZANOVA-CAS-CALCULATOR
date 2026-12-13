// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT4 G2b): small exact matrices over a field (port of `core/algebraic-matrix.ts`; owner decision, 2026-12-09:
//! Gauss–Jordan over the field, checked exactly).
//!
//! The inverse solves A·x = e_j column by column with TypeScript's elimination ([`crate::linear`]); it is unique, so
//! it is TypeScript's. It is checked by A·A⁻¹ = I exactly. Where TypeScript finds no inverse, Rust also returns a
//! nonzero kernel vector v with A·v = 0, checked exactly (a Rust-only certificate of singularity). The determinant
//! follows from the first column's elimination record (TypeScript's `determinantFromInverse`); it is unique too.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Field;
use crate::linear::{LinearSolution, LinearSystem, Outcome, RowOperation, solve_linear_system};

/// A matrix as its rows.
pub type Matrix<E> = Vec<Vec<E>>;

/// Fails unless every row has `columns` entries.
fn shape<E>(m: &Matrix<E>, columns: usize, reason: &str) -> Res<()> {
    demand(
        m.iter().all(|row| row.len() == columns),
        Code::VerificationFailed,
        reason,
    )
}

/// The transpose of a matrix with `columns` columns (TypeScript's `transposeExactMatrix`).
pub fn transpose<E: Clone>(ctx: &mut Ctx, rows: &Matrix<E>, columns: usize) -> Res<Matrix<E>> {
    ctx.allocate((rows.len() * columns + rows.len() + columns) as u64)?;
    shape(rows, columns, "matrix transpose dimensions")?;
    Ok((0..columns)
        .map(|j| rows.iter().map(|row| row[j].clone()).collect())
        .collect())
}

/// a·b for b with `columns` columns (TypeScript's `multiplyExactMatrices`).
#[allow(
    clippy::needless_range_loop,
    reason = "the column index walks b's rows, as TypeScript's loop does"
)]
pub fn multiply<F: Field>(
    ctx: &mut Ctx,
    f: &F,
    a: &Matrix<F::E>,
    b: &Matrix<F::E>,
    columns: usize,
) -> Res<Matrix<F::E>> {
    ctx.allocate((a.len() * columns + a.len() + columns) as u64)?;
    shape(a, b.len(), "matrix product dimensions")?;
    shape(b, columns, "matrix product row")?;
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        let mut r = Vec::with_capacity(columns);
        for j in 0..columns {
            let mut sum = f.zero();
            for (k, x) in row.iter().enumerate() {
                ctx.tick(1)?;
                let t = f.mul(ctx, x, &b[k][j])?;
                sum = f.add(ctx, &sum, &t)?;
            }
            r.push(sum);
        }
        out.push(r);
    }
    Ok(out)
}

/// A square matrix's inverse, or its singularity.
#[derive(Clone, Debug, PartialEq)]
pub enum Inversion<E> {
    /// A⁻¹, with the first column's elimination record (for the determinant).
    Inverse {
        /// A⁻¹.
        inverse: Matrix<E>,
        /// The first column's solution.
        first: Box<LinearSolution<E>>,
    },
    /// No inverse: a nonzero v with A·v = 0 (TypeScript returns no inverse and no certificate).
    Singular {
        /// v.
        kernel: Vec<E>,
    },
}

fn unit<F: Field>(f: &F, n: usize, j: usize) -> Vec<F::E> {
    (0..n).map(|i| if i == j { f.one() } else { f.zero() }).collect()
}

/// A nonzero kernel vector of a square matrix from an elimination that found rank below n.
fn kernel<F: Field>(ctx: &mut Ctx, f: &F, matrix: &Matrix<F::E>) -> Res<Vec<F::E>> {
    let n = matrix.len();
    let system = LinearSystem {
        columns: n,
        matrix: matrix.clone(),
        rhs: vec![f.zero(); n],
    };
    let solution = solve_linear_system(ctx, f, &system)?;
    match solution.outcome {
        Outcome::Consistent { nullspace, .. } if !nullspace.is_empty() => Ok(nullspace[0].clone()),
        _ => crate::execution::fail(Code::VerificationFailed, "singular matrix kernel"),
    }
}

/// A⁻¹ by one Gauss–Jordan pass on [A | I] (PORT4 G4), or `None` when A is singular. TypeScript's elimination picks
/// each pivot as the first nonzero entry of the column among the rows not yet used, from A's entries alone, so its
/// row operations are the same for every right-hand side: one pass gives the inverse its n column solves give (the
/// inverse is unique in any case), with n times fewer eliminations.
pub fn invert_once<F: Field>(ctx: &mut Ctx, f: &F, matrix: &Matrix<F::E>) -> Res<Option<Matrix<F::E>>> {
    Ok(invert_determinant(ctx, f, matrix)?.map(|(inverse, _)| inverse))
}

/// A matrix's inverse and its determinant.
pub type InverseDeterminant<E> = (Matrix<E>, E);

/// The inverse and the determinant from the same pass (PORT4 G8): det A is the product of the pivots, negated once per
/// swap; both are unique, so they are TypeScript's inverse and `determinantFromInverse`. `None` when A is singular.
pub fn invert_determinant<F: Field>(
    ctx: &mut Ctx,
    f: &F,
    matrix: &Matrix<F::E>,
) -> Res<Option<InverseDeterminant<F::E>>> {
    let n = matrix.len();
    let mut determinant = f.one();
    ctx.allocate((2 * n * n + 2 * n) as u64)?;
    shape(matrix, n, "inverse square matrix")?;
    let mut rows: Vec<Vec<F::E>> = matrix
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let mut r = row.clone();
            r.extend((0..n).map(|j| if i == j { f.one() } else { f.zero() }));
            r
        })
        .collect();
    for j in 0..n {
        ctx.tick(1)?;
        let Some(pivot) = (j..n).find(|&i| !f.is_zero(&rows[i][j])) else {
            return Ok(None);
        };
        if pivot != j {
            rows.swap(j, pivot);
            determinant = f.neg(ctx, &determinant)?;
        }
        determinant = f.mul(ctx, &determinant, &rows[j][j])?;
        let scale = f.inverse(ctx, &rows[j][j])?;
        for x in rows[j][j..].iter_mut() {
            *x = f.mul(ctx, x, &scale)?;
        }
        let pivot_row = rows[j].clone();
        for (i, row) in rows.iter_mut().enumerate() {
            if i == j || f.is_zero(&row[j]) {
                continue;
            }
            let factor = row[j].clone();
            for (x, p) in row[j..].iter_mut().zip(&pivot_row[j..]) {
                ctx.tick(1)?;
                let t = f.mul(ctx, &factor, p)?;
                *x = f.sub(ctx, x, &t)?;
            }
        }
    }
    Ok(Some((
        rows.into_iter().map(|mut r| r.split_off(n)).collect(),
        determinant,
    )))
}

/// The inverse of a square matrix, or a kernel vector (TypeScript's `invertExactMatrix`, whose `null` is
/// [`Inversion::Singular`]); checked before it is returned.
pub fn invert<F: Field>(ctx: &mut Ctx, f: &F, matrix: &Matrix<F::E>) -> Res<Inversion<F::E>> {
    let n = matrix.len();
    ctx.allocate((n * n + 2 * n) as u64)?;
    demand(
        matrix.iter().all(|row| row.len() == n),
        Code::InvalidInput,
        "inverse square matrix",
    )?;
    let mut columns = Vec::with_capacity(n);
    let mut first = None;
    for j in 0..n {
        let system = LinearSystem {
            columns: n,
            matrix: matrix.clone(),
            rhs: unit(f, n, j),
        };
        let solution = solve_linear_system(ctx, f, &system)?;
        let rank = solution.pivots.len();
        let particular = match &solution.outcome {
            Outcome::Consistent { particular, .. } if rank == n => particular.clone(),
            _ => {
                let kernel = kernel(ctx, f, matrix)?;
                let out = Inversion::Singular { kernel };
                verify(ctx, f, matrix, &out)?;
                return Ok(out);
            }
        };
        columns.push(particular);
        if j == 0 {
            first = Some(Box::new(solution));
        }
    }
    let inverse = transpose(ctx, &columns, n)?;
    let out = match first {
        Some(first) => Inversion::Inverse { inverse, first },
        None => Inversion::Inverse {
            inverse,
            first: Box::new(LinearSolution {
                operations: Vec::new(),
                reduced: Vec::new(),
                pivots: Vec::new(),
                outcome: Outcome::Consistent {
                    particular: Vec::new(),
                    nullspace: Vec::new(),
                },
            }),
        },
    };
    verify(ctx, f, matrix, &out)?;
    Ok(out)
}

/// Checks an inversion exactly: A·A⁻¹ = I, or A·v = 0 with v ≠ 0.
pub fn verify<F: Field>(ctx: &mut Ctx, f: &F, matrix: &Matrix<F::E>, out: &Inversion<F::E>) -> Res<()> {
    let n = matrix.len();
    match out {
        Inversion::Inverse { inverse, .. } => {
            demand(inverse.len() == n, Code::VerificationFailed, "matrix inverse coverage")?;
            let product = multiply(ctx, f, matrix, inverse, n)?;
            for (i, row) in product.iter().enumerate() {
                demand(*row == unit(f, n, i), Code::VerificationFailed, "inverse identity")?;
            }
            Ok(())
        }
        Inversion::Singular { kernel } => {
            demand(
                kernel.len() == n && kernel.iter().any(|v| !f.is_zero(v)),
                Code::VerificationFailed,
                "nonzero kernel vector",
            )?;
            let column: Matrix<F::E> = kernel.iter().map(|v| vec![v.clone()]).collect();
            let product = multiply(ctx, f, matrix, &column, 1)?;
            demand(
                product.iter().all(|row| f.is_zero(&row[0])),
                Code::VerificationFailed,
                "singular kernel identity",
            )
        }
    }
}

/// det A from the first column's elimination record (TypeScript's `determinantFromInverse`): each swap negates, each
/// scaling by c divides by c, starting from 1 (the record reduces A to the identity).
pub fn determinant<F: Field>(ctx: &mut Ctx, f: &F, n: usize, first: &LinearSolution<F::E>) -> Res<F::E> {
    let mut value = f.of_integer(ctx, &BigInt::ONE)?;
    if n == 0 {
        return Ok(value);
    }
    for op in &first.operations {
        match op {
            RowOperation::Swap { .. } => value = f.neg(ctx, &value)?,
            RowOperation::Scale { factor, .. } => value = f.exact_divide(ctx, &value, factor)?,
            RowOperation::Add { .. } => {}
        }
    }
    Ok(value)
}

#[cfg(test)]
mod tests;
