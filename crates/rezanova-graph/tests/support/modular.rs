// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The X1a tests' references (X1 specification §2): arithmetic modulo a prime on plain residues through `u128`, direct
//! polynomial evaluation, and the subresultants by their determinant definitions (BPR, Notation 8.29), computed by
//! Gaussian elimination. Nothing here uses the `exact` module, so every check compares two independent computations.

use super::Rng;

/// `a·b mod m`.
pub fn mulm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 * b as u128) % m as u128) as u64
}

/// `a + b mod m` for `a, b < m`.
pub fn addm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 + b as u128) % m as u128) as u64
}

/// `a − b mod m` for `a, b < m`.
pub fn subm(a: u64, b: u64, m: u64) -> u64 {
    ((a as u128 + m as u128 - b as u128) % m as u128) as u64
}

/// `a^e mod m`.
pub fn powm(a: u64, mut e: u64, m: u64) -> u64 {
    let (mut r, mut b) = (1 % m, a % m);
    while e > 0 {
        if e & 1 == 1 {
            r = mulm(r, b, m);
        }
        b = mulm(b, b, m);
        e >>= 1;
    }
    r
}

/// `1/a mod m` by the extended Euclidean algorithm (`a` coprime to `m`).
pub fn invm(a: u64, m: u64) -> u64 {
    let (mut r0, mut r1) = (m as i128, (a % m) as i128);
    let (mut s0, mut s1) = (0i128, 1i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
    }
    assert_eq!(r0, 1, "{a} is not invertible modulo {m}");
    s0.rem_euclid(m as i128) as u64
}

/// Whether `n` is prime, by trial division.
pub fn prime_by_division(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2u64;
    while d * d <= n {
        if n.is_multiple_of(d) {
            return false;
        }
        d += 1;
    }
    true
}

/// `A(x)` for `A = Σ a_i x^i`, by Horner.
pub fn eval(a: &[u64], x: u64, m: u64) -> u64 {
    a.iter().rev().fold(0, |v, &c| addm(mulm(v, x, m), c, m))
}

/// Drops zero coefficients from the top.
pub fn trimmed(mut a: Vec<u64>) -> Vec<u64> {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

/// `a·b` (schoolbook), trimmed.
pub fn pmul(a: &[u64], b: &[u64], m: u64) -> Vec<u64> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut c = vec![0u64; a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            c[i + j] = addm(c[i + j], mulm(x, y, m), m);
        }
    }
    trimmed(c)
}

/// `a + b`, trimmed.
pub fn padd(a: &[u64], b: &[u64], m: u64) -> Vec<u64> {
    let n = a.len().max(b.len());
    trimmed(
        (0..n)
            .map(|i| addm(*a.get(i).unwrap_or(&0), *b.get(i).unwrap_or(&0), m))
            .collect(),
    )
}

/// A polynomial of exactly degree `d` with residues below `m` (nonzero leading coefficient).
pub fn poly(rng: &mut Rng, d: usize, m: u64) -> Vec<u64> {
    let mut a: Vec<u64> = (0..=d).map(|_| rng.below(m)).collect();
    a[d] = 1 + rng.below(m - 1);
    a
}

/// The determinant of a square matrix modulo the prime `m` (Gaussian elimination; the matrix is consumed).
pub fn det(mut a: Vec<Vec<u64>>, m: u64) -> u64 {
    let n = a.len();
    let mut d = 1u64;
    for c in 0..n {
        let Some(r) = (c..n).find(|&r| a[r][c] != 0) else {
            return 0;
        };
        if r != c {
            a.swap(r, c);
            d = subm(0, d, m);
        }
        d = mulm(d, a[c][c], m);
        let inv = invm(a[c][c], m);
        for r in c + 1..n {
            let k = mulm(a[r][c], inv, m);
            if k != 0 {
                for j in c..n {
                    let v = mulm(k, a[c][j], m);
                    a[r][j] = subm(a[r][j], v, m);
                }
            }
        }
    }
    d
}

/// The rows `x^k·a` for `k = hi, hi − 1, …, 0` (`hi + 1` rows, none when `hi` is negative), as vectors of `width`
/// columns from `x^{width−1}` down to `x^0`.
fn shifted_rows(a: &[u64], hi: isize, width: usize) -> Vec<Vec<u64>> {
    let mut rows = Vec::new();
    let mut k = hi;
    while k >= 0 {
        let mut row = vec![0u64; width];
        for (i, &c) in a.iter().enumerate() {
            row[width - 1 - (i + k as usize)] = c;
        }
        rows.push(row);
        k -= 1;
    }
    rows
}

/// `Res(A, B)` from the Sylvester matrix (rows `x^{n−1}A … A, x^{m−1}B … B`), for trimmed `A`, `B` of any degrees; zero
/// when either is zero.
pub fn resultant_det(a: &[u64], b: &[u64], m: u64) -> u64 {
    if a.is_empty() || b.is_empty() {
        return 0;
    }
    let (p, q) = (a.len() - 1, b.len() - 1);
    let w = p + q;
    let mut rows = shifted_rows(a, q as isize - 1, w);
    rows.extend(shifted_rows(b, p as isize - 1, w));
    det(rows, m)
}

/// The subresultant polynomials by their definition, `j = 0 ..= q`, for trimmed `P` (degree `p`) and `Q` (degree
/// `q < p`): `signed` gives BPR's `sResP_j` (rows `x^{q−j−1}P … P, Q … x^{p−j−1}Q`), otherwise the unsigned `S_j` (rows
/// `x^{q−j−1}P … P, x^{p−j−1}Q … Q`). The determinantal polynomial: one elimination over the first `r − 1` columns,
/// then the last row read in every remaining column.
pub fn subresultants_det(a: &[u64], b: &[u64], m: u64, signed: bool) -> Vec<Vec<u64>> {
    let (p, q) = (a.len() - 1, b.len() - 1);
    assert!(q < p);
    (0..=q)
        .map(|j| {
            let w = p + q - j;
            let mut rows = shifted_rows(a, q as isize - j as isize - 1, w);
            let mut qrows = shifted_rows(b, p as isize - j as isize - 1, w);
            if signed {
                qrows.reverse();
            }
            rows.extend(qrows);
            let r = rows.len(); // p + q − 2j
            determinantal(rows, r, w, j, m)
        })
        .collect()
}

/// The determinantal polynomial of `r` rows of width `w = r + j`: `Σ_{i ≤ j} det(first r − 1 columns, column of x^i)·x^i`.
fn determinantal(mut a: Vec<Vec<u64>>, r: usize, w: usize, j: usize, m: u64) -> Vec<u64> {
    let mut sign_scale = 1u64;
    for c in 0..r - 1 {
        let Some(piv) = (c..r).find(|&k| a[k][c] != 0) else {
            return Vec::new();
        };
        if piv != c {
            a.swap(piv, c);
            sign_scale = subm(0, sign_scale, m);
        }
        sign_scale = mulm(sign_scale, a[c][c], m);
        let inv = invm(a[c][c], m);
        for k in c + 1..r {
            let f = mulm(a[k][c], inv, m);
            if f != 0 {
                for col in c..w {
                    let v = mulm(f, a[c][col], m);
                    a[k][col] = subm(a[k][col], v, m);
                }
            }
        }
    }
    // det(first r − 1 columns, column of x^i) = sign_scale · a[r − 1][column of x^i]; x^i is column w − 1 − i.
    trimmed((0..=j).map(|i| mulm(sign_scale, a[r - 1][w - 1 - i], m)).collect())
}
