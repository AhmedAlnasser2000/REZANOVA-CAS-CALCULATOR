// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact linear algebra over ℚ (port of `algebra/linear.ts`): fraction-free (Bareiss) elimination after clearing
//! each row's denominators, solutions with their particular part and nullspace basis, inconsistency witnesses, and
//! determinants. Every returned object is checked against the system before return.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iexact, igcd, imul, isub};
use crate::core::algebra::rational::{
    Rational, r_add, r_divide, r_equal, r_from_integer, r_is_zero, r_multiply, r_negate, rational,
};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A matrix of rationals, by rows.
pub type RationalMatrix = Vec<Vec<Rational>>;

/// The solution of `A·x = b`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinearSolution {
    /// Solvable: `x = particular + Σ cₖ·nullspaceₖ`.
    Consistent {
        /// The rank of `A`.
        rank: usize,
        /// The pivot columns, ascending.
        pivots: Vec<usize>,
        /// One solution.
        particular: Vec<Rational>,
        /// A basis of the nullspace, one vector per free column (that column 1, the other free columns 0).
        nullspace: Vec<Vec<Rational>>,
    },
    /// Unsolvable: `y·A = 0` while `y·b ≠ 0`.
    Inconsistent {
        /// The rank of `A`.
        rank: usize,
        /// The witness `y`.
        witness: Vec<Rational>,
    },
}

fn shape(ctx: &mut Ctx, a: &[Vec<Rational>], columns: Option<usize>) -> Res<(usize, usize)> {
    let rows = a.len();
    let cols = if rows > 0 { a[0].len() } else { columns.unwrap_or(0) };
    demand(
        columns.is_none() || columns == Some(cols),
        Code::InvalidInput,
        "column count mismatch",
    )?;
    for row in a {
        demand(row.len() == cols, Code::InvalidInput, "ragged matrix")?;
        for _ in row {
            ctx.tick(1)?;
        }
    }
    ctx.allocate((rows * cols) as u64)?;
    Ok((rows, cols))
}

/// A rational row scaled to integers by its denominators' lcm, and that lcm.
fn integer_row(ctx: &mut Ctx, row: &[Rational]) -> Res<(Vec<BigInt>, BigInt)> {
    let mut lcm = BigInt::ONE;
    for v in row {
        let p = imul(ctx, &lcm, &v.den)?;
        let g = igcd(ctx, &lcm, &v.den)?;
        lcm = iexact(ctx, &p, &g)?;
    }
    let mut values = Vec::with_capacity(row.len());
    for v in row {
        let k = iexact(ctx, &lcm, &v.den)?;
        values.push(imul(ctx, &v.num, &k)?);
    }
    Ok((values, lcm))
}

/// Fraction-free (Bareiss) row echelon form in place: the pivot columns and the sign of the row permutation.
fn bareiss(ctx: &mut Ctx, m: &mut [Vec<BigInt>], cols: usize, pivot_columns: usize) -> Res<(Vec<usize>, BigInt)> {
    let rows = m.len();
    let mut pivots = Vec::new();
    let (mut prev, mut sign, mut r) = (BigInt::ONE, BigInt::ONE, 0usize);
    let mut c = 0;
    while c < pivot_columns && r < rows {
        let mut i = r;
        while i < rows && m[i][c].is_zero() {
            ctx.tick(1)?;
            i += 1;
        }
        if i == rows {
            c += 1;
            continue;
        }
        if i != r {
            m.swap(i, r);
            sign = -&sign;
        }
        for k in r + 1..rows {
            for j in c + 1..cols {
                let x = imul(ctx, &m[r][c], &m[k][j])?;
                let y = imul(ctx, &m[k][c], &m[r][j])?;
                let d = isub(ctx, &x, &y)?;
                m[k][j] = iexact(ctx, &d, &prev)?;
            }
            m[k][c] = BigInt::ZERO;
        }
        prev = m[r][c].clone();
        pivots.push(c);
        r += 1;
        c += 1;
    }
    Ok((pivots, sign))
}

fn dot(ctx: &mut Ctx, row: &[Rational], x: &[Rational]) -> Res<Rational> {
    let mut acc = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    for (v, xj) in row.iter().zip(x) {
        let p = r_multiply(ctx, v, xj)?;
        acc = r_add(ctx, &acc, &p)?;
    }
    Ok(acc)
}

fn multiply(ctx: &mut Ctx, a: &[Vec<Rational>], x: &[Rational]) -> Res<Vec<Rational>> {
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        out.push(dot(ctx, row, x)?);
    }
    Ok(out)
}

/// Solves `A·x = b` over ℚ; `columns` is needed only for a matrix with no rows. Checked before return.
pub fn solve_linear(ctx: &mut Ctx, a: &[Vec<Rational>], b: &[Rational], columns: Option<usize>) -> Res<LinearSolution> {
    let (rows, cols) = shape(ctx, a, columns)?;
    demand(b.len() == rows, Code::InvalidInput, "right-hand side length")?;
    for _ in b {
        ctx.tick(1)?;
    }
    let mut m = Vec::with_capacity(rows);
    for (i, row) in a.iter().enumerate() {
        let mut full = row.clone();
        full.push(b[i].clone());
        m.push(integer_row(ctx, &full)?.0);
    }
    let (pivots, _) = bareiss(ctx, &mut m, cols + 1, cols + 1)?;
    let rank = pivots.iter().filter(|&&c| c < cols).count();
    if pivots.contains(&cols) {
        let witness = inconsistency_witness(ctx, a, b, cols)?;
        let result = LinearSolution::Inconsistent { rank, witness };
        verify_linear(ctx, a, b, &result, Some(cols))?;
        return Ok(result);
    }
    let free: Vec<usize> = (0..cols).filter(|j| !pivots.contains(j)).collect();
    let back_solve =
        |ctx: &mut Ctx, rhs: &dyn Fn(&mut Ctx, usize) -> Res<Rational>, fixed: Option<usize>| -> Res<Vec<Rational>> {
            let mut x = Vec::with_capacity(cols);
            for j in 0..cols {
                x.push(if fixed == Some(j) {
                    rational(ctx, BigInt::ONE, BigInt::ONE)?
                } else {
                    rational(ctx, BigInt::ZERO, BigInt::ONE)?
                });
            }
            for r in (0..pivots.len()).rev() {
                let c = pivots[r];
                let mut acc = rhs(ctx, r)?;
                for j in c + 1..cols {
                    if !m[r][j].is_zero() {
                        let mj = r_from_integer(ctx, &m[r][j])?;
                        let p = r_multiply(ctx, &mj, &x[j])?;
                        let np = r_negate(ctx, &p)?;
                        acc = r_add(ctx, &acc, &np)?;
                    }
                }
                let mc = r_from_integer(ctx, &m[r][c])?;
                x[c] = r_divide(ctx, &acc, &mc)?;
            }
            Ok(x)
        };
    let particular = back_solve(ctx, &|ctx, r| r_from_integer(ctx, &m[r][cols]), None)?;
    let mut nullspace = Vec::with_capacity(free.len());
    for &f in &free {
        nullspace.push(back_solve(
            ctx,
            &|ctx, _| rational(ctx, BigInt::ZERO, BigInt::ONE),
            Some(f),
        )?);
    }
    let result = LinearSolution::Consistent {
        rank,
        pivots,
        particular,
        nullspace,
    };
    verify_linear(ctx, a, b, &result, Some(cols))?;
    Ok(result)
}

fn inconsistency_witness(ctx: &mut Ctx, a: &[Vec<Rational>], b: &[Rational], cols: usize) -> Res<Vec<Rational>> {
    let rows = a.len();
    let transpose: Vec<Vec<Rational>> = (0..cols)
        .map(|j| a.iter().map(|row| row[j].clone()).collect())
        .collect();
    let mut zeros = Vec::with_capacity(cols);
    for _ in 0..cols {
        zeros.push(rational(ctx, BigInt::ZERO, BigInt::ONE)?);
    }
    let left = solve_linear(ctx, &transpose, &zeros, Some(rows))?;
    let LinearSolution::Consistent { nullspace, .. } = left else {
        return Err(crate::core::execution::EqError {
            code: Code::VerificationFailed,
            reason: "homogeneous system must be consistent",
        });
    };
    for y in nullspace {
        let yb = dot(ctx, &y, b)?;
        if !r_is_zero(ctx, &yb)? {
            return Ok(y);
        }
    }
    Err(crate::core::execution::EqError {
        code: Code::VerificationFailed,
        reason: "no inconsistency witness",
    })
}

/// Checks a solution object against the original system.
pub fn verify_linear(
    ctx: &mut Ctx,
    a: &[Vec<Rational>],
    b: &[Rational],
    s: &LinearSolution,
    columns: Option<usize>,
) -> Res<()> {
    let cols = if a.is_empty() { columns.unwrap_or(0) } else { a[0].len() };
    match s {
        LinearSolution::Inconsistent { witness, .. } => {
            for j in 0..cols {
                let mut acc = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
                for (i, row) in a.iter().enumerate() {
                    let p = r_multiply(ctx, &witness[i], &row[j])?;
                    acc = r_add(ctx, &acc, &p)?;
                }
                demand(
                    r_is_zero(ctx, &acc)?,
                    Code::VerificationFailed,
                    "witness does not annihilate A",
                )?;
            }
            let yb = dot(ctx, witness, b)?;
            demand(
                !r_is_zero(ctx, &yb)?,
                Code::VerificationFailed,
                "witness does not separate b",
            )
        }
        LinearSolution::Consistent {
            rank,
            pivots,
            particular,
            nullspace,
        } => {
            let ax = multiply(ctx, a, particular)?;
            for (v, bi) in ax.iter().zip(b) {
                demand(r_equal(ctx, v, bi)?, Code::VerificationFailed, "particular residual")?;
            }
            demand(
                nullspace.len() == cols - rank,
                Code::VerificationFailed,
                "nullspace dimension",
            )?;
            let free: Vec<usize> = (0..cols).filter(|j| !pivots.contains(j)).collect();
            for (k, v) in nullspace.iter().enumerate() {
                for x in multiply(ctx, a, v)? {
                    demand(r_is_zero(ctx, &x)?, Code::VerificationFailed, "nullspace residual")?;
                }
                for (l, &f) in free.iter().enumerate() {
                    let expected = rational(ctx, BigInt::from(u64::from(l == k)), BigInt::ONE)?;
                    demand(
                        r_equal(ctx, &v[f], &expected)?,
                        Code::VerificationFailed,
                        "nullspace basis shape",
                    )?;
                }
            }
            Ok(())
        }
    }
}

/// The determinant over ℚ by Bareiss elimination after clearing row denominators.
pub fn determinant(ctx: &mut Ctx, a: &[Vec<Rational>]) -> Res<Rational> {
    let (rows, cols) = shape(ctx, a, None)?;
    demand(rows == cols, Code::InvalidInput, "determinant needs a square matrix")?;
    if rows == 0 {
        return rational(ctx, BigInt::ONE, BigInt::ONE);
    }
    let mut scaled = Vec::with_capacity(rows);
    for row in a {
        scaled.push(integer_row(ctx, row)?);
    }
    let mut m: Vec<Vec<BigInt>> = scaled.iter().map(|(v, _)| v.clone()).collect();
    let (pivots, sign) = bareiss(ctx, &mut m, cols, cols)?;
    if pivots.len() < rows {
        return rational(ctx, BigInt::ZERO, BigInt::ONE);
    }
    let mut factor = BigInt::ONE;
    for (_, f) in &scaled {
        factor = imul(ctx, &factor, f)?;
    }
    let n = imul(ctx, &sign, &m[rows - 1][cols - 1])?;
    rational(ctx, n, factor)
}
