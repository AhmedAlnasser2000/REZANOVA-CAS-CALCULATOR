// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The X1b referee (X1 specification §1, the user's decision of 2026-12-12): BPR's signed subresultants over Z from the
//! hybrid Bézout matrix (Diaz-Toca and González-Vega 2002, Def. 5.1; Abdeljaoued, Diaz-Toca and González-Vega 2009,
//! Def. 2.2 and Thm 2.3) with one fraction-free (Bareiss) elimination, and, to check the referee itself on small cases,
//! the definitions from Sylvester submatrices (BPR, Notation 8.29). Nothing here uses the `exact` module.
//!
//! With `H = J·Hbez(P, Q)` (the rows of Hbez reversed), `deg P = n > deg Q = m`, the minor of `H` on the first `n − i` rows,
//! the first `n − i − 1` columns and column `n − i − 1 + t` is the coefficient of `x^{i−t}` in `sResP_i` (checked by
//! computation on 215 pairs before this code, `x1-checks/hbez_check.py`). Bareiss's elimination without pivoting leaves,
//! after `k` steps, the minors on the first `k + 1` rows in row `k`, so one pass gives the chain down to the first zero
//! pivot; past it each coefficient is its own determinant.

use rezanova_bigint::BigInt;

fn zero() -> BigInt {
    BigInt::ZERO
}

/// Coefficients highest first.
fn high(a: &[BigInt]) -> Vec<BigInt> {
    a.iter().rev().cloned().collect()
}

/// Lowest first, trimmed.
fn low(mut a: Vec<BigInt>) -> Vec<BigInt> {
    a.reverse();
    while a.last().is_some_and(BigInt::is_zero) {
        a.pop();
    }
    a
}

/// The determinant over Z by Bareiss's elimination with row exchanges.
pub fn det(mut m: Vec<Vec<BigInt>>) -> BigInt {
    let n = m.len();
    if n == 0 {
        return BigInt::ONE;
    }
    let (mut sign, mut prev) = (false, BigInt::ONE);
    for k in 0..n - 1 {
        if m[k][k].is_zero() {
            let Some(r) = (k + 1..n).find(|&r| !m[r][k].is_zero()) else {
                return zero();
            };
            m.swap(k, r);
            sign = !sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                let v = &m[i][j] * &m[k][k] - &m[i][k] * &m[k][j];
                m[i][j] = v.div_exact(&prev).expect("Bareiss divides exactly");
            }
        }
        prev = m[k][k].clone();
    }
    let d = m[n - 1][n - 1].clone();
    if sign { -d } else { d }
}

fn polmul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut r = vec![zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] = &r[i + j] + &(x * y);
        }
    }
    r
}

/// `Hbez(P, Q)`, `P = p0..pn`, `Q = q0..qm` highest first, `m ≤ n`: an `n × n` matrix.
fn hbez(p: &[BigInt], q: &[BigInt]) -> Vec<Vec<BigInt>> {
    let (n, m) = (p.len() - 1, q.len() - 1);
    // a polynomial (highest first) as the coefficients of x^{n−1} … x^0
    let row = |c: Vec<BigInt>| -> Vec<BigInt> {
        let d = c.len() - 1;
        let mut out = vec![zero(); n];
        for (a, v) in c.into_iter().enumerate() {
            let e = d - a;
            if !v.is_zero() {
                assert!(e < n);
                out[n - 1 - e] = v;
            }
        }
        out
    };
    let mut h = Vec::with_capacity(n);
    for i in 1..=m {
        let mut qa: Vec<BigInt> = q[m - i + 1..=m].to_vec();
        qa.extend((0..n - m).map(|_| zero()));
        let a = polmul(&p[..=m - i], &qa);
        let b = polmul(&p[m - i + 1..=n], &q[..=m - i]);
        let l = a.len().max(b.len());
        let pad = |v: Vec<BigInt>| -> Vec<BigInt> {
            let mut w = vec![zero(); l - v.len()];
            w.extend(v);
            w
        };
        let (a, b) = (pad(a), pad(b));
        h.push(row(a.iter().zip(&b).map(|(x, y)| x - y).collect()));
    }
    for i in m + 1..=n {
        let mut c = q.to_vec();
        c.extend((0..n - i).map(|_| zero()));
        h.push(row(c));
    }
    h
}

/// The minors of `h` on the first `r` rows, the first `r − 1` columns and each column `c ≥ r − 1`, from one fraction-free
/// elimination of those rows with row exchanges: after `r − 1` steps the last row holds them (Bareiss's minor property),
/// up to the sign of the exchanges; all are zero when the first `r − 1` columns of those rows are dependent.
fn minors(h: &[Vec<BigInt>], r: usize) -> Vec<BigInt> {
    let mut m: Vec<Vec<BigInt>> = h[..r].to_vec();
    let cols = m[0].len();
    let (mut sign, mut prev) = (false, BigInt::ONE);
    for k in 0..r - 1 {
        if m[k][k].is_zero() {
            let Some(i) = (k + 1..r).find(|&i| !m[i][k].is_zero()) else {
                return vec![zero(); cols - (r - 1)];
            };
            m.swap(k, i);
            sign = !sign;
        }
        for i in k + 1..r {
            for j in k + 1..cols {
                let v = &m[i][j] * &m[k][k] - &m[i][k] * &m[k][j];
                m[i][j] = v.div_exact(&prev).expect("Bareiss divides exactly");
            }
        }
        prev = m[k][k].clone();
    }
    m[r - 1][r - 1..]
        .iter()
        .map(|v| if sign { -v } else { v.clone() })
        .collect()
}

/// BPR's signed subresultants `sResP_j(P, Q)`, `j = 0 ..= m`, lowest first, for `deg P = n > deg Q = m ≥ 1` (the input
/// lowest first): the referee.
pub fn signed_chain(a: &[BigInt], b: &[BigInt]) -> Vec<Vec<BigInt>> {
    let (p, q) = (high(a), high(b));
    let (n, m) = (p.len() - 1, q.len() - 1);
    assert!(1 <= m && m < n);
    let mut h = hbez(&p, &q);
    h.reverse();
    // one Bareiss pass: rows[k] after k steps, until the first zero pivot
    let mut mm = h.clone();
    let mut rows = vec![mm[0].clone()];
    let mut prev = BigInt::ONE;
    for k in 0..n - 1 {
        if mm[k][k].is_zero() {
            break;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                let v = &mm[i][j] * &mm[k][k] - &mm[i][k] * &mm[k][j];
                mm[i][j] = v.div_exact(&prev).expect("Bareiss divides exactly");
            }
        }
        prev = mm[k][k].clone();
        rows.push(mm[k + 1].clone());
    }
    (0..=m)
        .map(|i| {
            let k = n - i - 1;
            let coeffs: Vec<BigInt> = if k < rows.len() {
                rows[k][k..n].to_vec()
            } else {
                minors(&h, n - i)
            };
            low(coeffs)
        })
        .collect()
}

/// The rows `x^s·c` (`c` highest first) for `s` in `shifts`, as rows of `cols` columns (`x^{cols−1}` first).
fn shifted(c: &[BigInt], shifts: impl Iterator<Item = usize>, cols: usize) -> Vec<Vec<BigInt>> {
    shifts
        .map(|s| {
            let d = c.len() - 1;
            let mut r = vec![zero(); cols];
            for (a, v) in c.iter().enumerate() {
                r[cols - 1 - (d - a + s)] = v.clone();
            }
            r
        })
        .collect()
}

/// `sResP_j` by BPR's definition (rows `x^{q−j−1}P … P, Q … x^{p−j−1}Q`, the determinantal polynomial), lowest first.
pub fn signed_subresultant_by_definition(a: &[BigInt], b: &[BigInt], j: usize) -> Vec<BigInt> {
    let (p, q) = (high(a), high(b));
    let (dp, dq) = (p.len() - 1, q.len() - 1);
    let cols = dp + dq - j;
    let mut rows = shifted(&p, (0..dq - j).rev(), cols);
    rows.extend(shifted(&q, 0..dp - j, cols));
    let r = rows.len();
    let coeffs: Vec<BigInt> = (0..=j)
        .map(|k| {
            det(rows
                .iter()
                .map(|row| {
                    row[..r - 1]
                        .iter()
                        .chain(core::iter::once(&row[r - 1 + k]))
                        .cloned()
                        .collect()
                })
                .collect())
        })
        .collect();
    low(coeffs)
}

/// `Res(A, B)` from the Sylvester matrix over Z, any degrees (zero when either is zero), the input lowest first.
pub fn resultant_by_definition(a: &[BigInt], b: &[BigInt]) -> BigInt {
    if a.is_empty() || b.is_empty() {
        return zero();
    }
    let (p, q) = (high(a), high(b));
    let (m, n) = (p.len() - 1, q.len() - 1);
    let cols = m + n;
    let mut rows = shifted(&p, (0..n).rev(), cols);
    rows.extend(shifted(&q, (0..m).rev(), cols));
    det(rows)
}
