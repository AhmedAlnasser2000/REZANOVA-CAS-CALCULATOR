// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: lattice reduction over the integers and van Hoeij's knapsack recombination (PORT3 G1b), for univariate
//! factorization over Q with more than 10 modular factors, as FLINT does (Hart, van Hoeij and Novocin, ISSAC 2011).
//!
//! The recombination follows Belabas, van Hoeij, Klüners and Steel (J. Théor. Nombres Bordeaux 21, 2009, Sec. 5):
//! the logarithmic derivatives Φ(f_j) = f·f_j′/f_j of the lifted factors, reduced modulo p^a and rounded by p^{b_k}
//! in each coefficient k, form a knapsack lattice in which every true factor g gives a vector of norm at most
//! B′ = √(r + N(r + 2)²/4) (Lemma 5.2, with |Φ(g)_k| ≤ N·C(N − 1, k)·‖f‖₂, Lemma 5.1). After reduction, every such
//! vector lies in the span of the rows before the last Gram–Schmidt norm above B′ (Lemma 5.3), so the projections of
//! those rows contain the true 0-1 vectors; when they reduce to a 0-1 partition whose products divide f, the factors
//! are the irreducible ones (Lemma 3.4).
//!
//! The reduction is the integral LLL of Cohen (A Course in Computational Algebraic Number Theory, Alg. 2.6.7; the
//! integer Gram–Schmidt of Thiemann et al., J. Autom. Reasoning 64, 2020, Sec. 5), with δ = 3/4, carrying the
//! transformation and its inverse. The certificate is the reduced basis R with integer matrices U and V such that
//! Λ = U·R and R = V·Λ (Thiemann et al., Sec. 7): a verifier checks the two products, the exact Gram–Schmidt norms,
//! and the rank of the kept projections, without reducing anything.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::integer::{iadd, iexact, imul, isub};

/// An integer matrix, by rows.
pub type Matrix = Vec<Vec<BigInt>>;

fn dot(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<BigInt> {
    let mut sum = BigInt::ZERO;
    for (x, y) in a.iter().zip(b) {
        let t = imul(ctx, x, y)?;
        sum = iadd(ctx, &sum, &t)?;
    }
    Ok(sum)
}

/// `row_k − q·row_l`.
fn subtract_row(ctx: &mut Ctx, rows: &mut [Vec<BigInt>], k: usize, l: usize, q: &BigInt) -> Res<()> {
    for j in 0..rows[k].len() {
        let t = imul(ctx, q, &rows[l][j])?;
        rows[k][j] = isub(ctx, &rows[k][j], &t)?;
    }
    Ok(())
}

/// The nearest integer to n/d for d > 0 (halves rounded up): ⌊(2n + d) / 2d⌋.
pub fn round_div(ctx: &mut Ctx, n: &BigInt, d: &BigInt) -> Res<BigInt> {
    let two_n = imul(ctx, n, &BigInt::from(2))?;
    let top = iadd(ctx, &two_n, d)?;
    let bottom = imul(ctx, d, &BigInt::from(2))?;
    ctx.charge(rezanova_bigint::cost::div_rem(&top, &bottom))?;
    Ok(top.div_rem_floor(&bottom).0)
}

/// The integer Gram–Schmidt data of a basis: `d[i]` is the Gram determinant of the first i rows (`d[0] = 1`), and
/// `lambda[i][j] = d[j + 1]·μ_{i,j}` for j < i, all integers. ‖b*_i‖² = `d[i + 1] / d[i]`. Fails on dependent rows.
pub fn gram_schmidt(ctx: &mut Ctx, rows: &[Vec<BigInt>]) -> Res<(Vec<BigInt>, Vec<Vec<BigInt>>)> {
    let n = rows.len();
    let mut d = vec![BigInt::ONE; n + 1];
    let mut lambda = vec![vec![BigInt::ZERO; n]; n];
    for k in 0..n {
        extend(ctx, rows, &mut d, &mut lambda, k)?;
    }
    Ok((d, lambda))
}

/// Cohen's incremental Gram–Schmidt step for row k (Alg. 2.6.7, step 2), 0-based: d[k + 1] and lambda[k][..k].
fn extend(ctx: &mut Ctx, b: &[Vec<BigInt>], d: &mut [BigInt], lambda: &mut [Vec<BigInt>], k: usize) -> Res<()> {
    for j in 0..=k {
        ctx.tick(1)?;
        let mut u = dot(ctx, &b[k], &b[j])?;
        for i in 0..j {
            let a = imul(ctx, &d[i + 1], &u)?;
            let c = imul(ctx, &lambda[k][i], &lambda[j][i])?;
            let num = isub(ctx, &a, &c)?;
            u = iexact(ctx, &num, &d[i])?;
        }
        if j < k {
            lambda[k][j] = u;
        } else {
            demand(!u.is_zero(), Code::InvalidInput, "dependent lattice rows")?;
            d[k + 1] = u;
        }
    }
    Ok(())
}

/// An LLL-reduced basis (δ = 3/4) of the lattice spanned by independent integer rows, with V and U such that
/// `reduced = V·rows` and `rows = U·reduced`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reduction {
    /// The reduced basis R.
    pub reduced: Matrix,
    /// V: R = V·Λ.
    pub forward: Matrix,
    /// U: Λ = U·R.
    pub backward: Matrix,
}

fn identity(n: usize) -> Matrix {
    (0..n)
        .map(|i| {
            (0..n)
                .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                .collect()
        })
        .collect()
}

/// Cohen's integral LLL (Alg. 2.6.7) on 0-based rows, tracking V (row operations) and U (inverse column operations).
pub fn lll(ctx: &mut Ctx, rows: &[Vec<BigInt>]) -> Res<Reduction> {
    let n = rows.len();
    let mut b = rows.to_vec();
    let (mut v, mut u) = (identity(n), identity(n));
    if n == 0 {
        return Ok(Reduction {
            reduced: b,
            forward: v,
            backward: u,
        });
    }
    let mut d = vec![BigInt::ONE; n + 1];
    let mut lambda = vec![vec![BigInt::ZERO; n]; n];
    extend(ctx, &b, &mut d, &mut lambda, 0)?;
    let (mut k, mut kmax) = (1usize, 0usize);
    while k < n {
        ctx.tick(1)?;
        if k > kmax {
            kmax = k;
            extend(ctx, &b, &mut d, &mut lambda, k)?;
        }
        reduce(ctx, &mut b, &mut v, &mut u, &d, &mut lambda, k, k - 1)?;
        // Lovász: 4·d_{k+1}·d_{k−1} < 3·d_k² − 4·λ²  → swap (0-based: rows k − 1, k).
        let left = imul(ctx, &d[k + 1], &d[k - 1])?;
        let left = imul(ctx, &left, &BigInt::from(4))?;
        let dk2 = imul(ctx, &d[k], &d[k])?;
        let three = imul(ctx, &dk2, &BigInt::from(3))?;
        let l2 = imul(ctx, &lambda[k][k - 1], &lambda[k][k - 1])?;
        let four = imul(ctx, &l2, &BigInt::from(4))?;
        let right = isub(ctx, &three, &four)?;
        if left < right {
            swap(ctx, &mut b, &mut v, &mut u, &mut d, &mut lambda, k, kmax)?;
            k = k.saturating_sub(1).max(1);
        } else {
            for l in (0..k - 1).rev() {
                reduce(ctx, &mut b, &mut v, &mut u, &d, &mut lambda, k, l)?;
            }
            k += 1;
        }
    }
    Ok(Reduction {
        reduced: b,
        forward: v,
        backward: u,
    })
}

/// REDI(k, l): size-reduce row k by row l.
#[allow(clippy::too_many_arguments)]
fn reduce(
    ctx: &mut Ctx,
    b: &mut [Vec<BigInt>],
    v: &mut [Vec<BigInt>],
    u: &mut [Vec<BigInt>],
    d: &[BigInt],
    lambda: &mut [Vec<BigInt>],
    k: usize,
    l: usize,
) -> Res<()> {
    let twice = imul(ctx, &lambda[k][l], &BigInt::from(2))?;
    if twice.abs() <= d[l + 1] {
        return Ok(());
    }
    let q = round_div(ctx, &lambda[k][l], &d[l + 1])?;
    subtract_row(ctx, b, k, l, &q)?;
    subtract_row(ctx, v, k, l, &q)?;
    // U ← U·(I + q·e_k e_lᵀ): column l += q·column k.
    for row in u.iter_mut() {
        let t = imul(ctx, &q, &row[k])?;
        row[l] = iadd(ctx, &row[l], &t)?;
    }
    let t = imul(ctx, &q, &d[l + 1])?;
    lambda[k][l] = isub(ctx, &lambda[k][l], &t)?;
    for i in 0..l {
        let t = imul(ctx, &q, &lambda[l][i])?;
        lambda[k][i] = isub(ctx, &lambda[k][i], &t)?;
    }
    Ok(())
}

/// SWAPI(k): exchange rows k − 1 and k and update the Gram–Schmidt data exactly.
#[allow(clippy::too_many_arguments)]
fn swap(
    ctx: &mut Ctx,
    b: &mut [Vec<BigInt>],
    v: &mut [Vec<BigInt>],
    u: &mut [Vec<BigInt>],
    d: &mut [BigInt],
    lambda: &mut [Vec<BigInt>],
    k: usize,
    kmax: usize,
) -> Res<()> {
    b.swap(k, k - 1);
    v.swap(k, k - 1);
    for row in u.iter_mut() {
        row.swap(k, k - 1);
    }
    for j in 0..k - 1 {
        let t = core::mem::replace(&mut lambda[k][j], BigInt::ZERO);
        lambda[k][j] = core::mem::replace(&mut lambda[k - 1][j], t);
    }
    let l = lambda[k][k - 1].clone();
    let a = imul(ctx, &d[k - 1], &d[k + 1])?;
    let l2 = imul(ctx, &l, &l)?;
    let sum = iadd(ctx, &a, &l2)?;
    let big = iexact(ctx, &sum, &d[k])?;
    for row in lambda.iter_mut().take(kmax + 1).skip(k + 1) {
        let t = row[k].clone();
        let x = imul(ctx, &d[k + 1], &row[k - 1])?;
        let y = imul(ctx, &l, &t)?;
        let num = isub(ctx, &x, &y)?;
        row[k] = iexact(ctx, &num, &d[k])?;
        let x = imul(ctx, &big, &t)?;
        let y = imul(ctx, &l, &row[k])?;
        let num = iadd(ctx, &x, &y)?;
        row[k - 1] = iexact(ctx, &num, &d[k + 1])?;
    }
    d[k] = big;
    Ok(())
}

/// `a·b` for integer matrices (a: m×n, b: n×p).
pub fn multiply(ctx: &mut Ctx, a: &[Vec<BigInt>], b: &[Vec<BigInt>]) -> Res<Matrix> {
    let columns = b.first().map_or(0, Vec::len);
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        demand(
            row.len() == b.len(),
            Code::VerificationFailed,
            "matrix product dimensions",
        )?;
        let mut r = vec![BigInt::ZERO; columns];
        for (x, brow) in row.iter().zip(b) {
            if x.is_zero() {
                continue;
            }
            demand(
                brow.len() == columns,
                Code::VerificationFailed,
                "matrix product dimensions",
            )?;
            for (j, y) in brow.iter().enumerate() {
                let t = imul(ctx, x, y)?;
                r[j] = iadd(ctx, &r[j], &t)?;
            }
        }
        out.push(r);
    }
    Ok(out)
}

/// Checks a reduction certificate: R = V·Λ and Λ = U·R (so R is a basis of the same lattice).
pub fn verify_same_lattice(ctx: &mut Ctx, rows: &[Vec<BigInt>], r: &Reduction) -> Res<()> {
    demand(
        r.reduced.len() == rows.len(),
        Code::VerificationFailed,
        "reduced basis size",
    )?;
    if multiply(ctx, &r.forward, rows)? != r.reduced || multiply(ctx, &r.backward, &r.reduced)? != rows {
        return fail(Code::VerificationFailed, "reduction transformation");
    }
    Ok(())
}

#[cfg(test)]
mod tests;
