// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exact integral LLL, checked from scratch: an exact rational Gram–Schmidt of the output confirms size
//! reduction, Lovász's condition and the stored Gram determinants. The transform maps the input to the output and has
//! determinant ±1, so the lattice is the same.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::rational::{
    Rational, r_abs, r_add, r_compare, r_divide, r_from_integer, r_multiply, r_subtract, rational,
};
use crate::core::execution::{Code, Ctx};

/// The work budget of these tests: far above what any of them needs, so only a run that never ends reaches it.
pub(crate) const TEST_WORK: u64 = 2_000_000_000;

/// A finite budget, so a broken reduction or recombination that never ends stops (and fails) instead of hanging.
pub(crate) fn ctx() -> Ctx {
    Ctx::new(TEST_WORK, u64::MAX / 4)
}

pub(crate) fn int(v: i64) -> BigInt {
    BigInt::from(v)
}

pub(crate) fn rows(v: &[&[i64]]) -> Vec<Vec<BigInt>> {
    v.iter().map(|r| r.iter().map(|&x| int(x)).collect()).collect()
}

fn q(c: &mut Ctx, n: &BigInt) -> Rational {
    r_from_integer(c, n).unwrap()
}

fn qdot(c: &mut Ctx, a: &[Rational], b: &[Rational]) -> Rational {
    let mut s = q(c, &BigInt::ZERO);
    for (x, y) in a.iter().zip(b) {
        let p = r_multiply(c, x, y).unwrap();
        s = r_add(c, &s, &p).unwrap();
    }
    s
}

/// Exact Gram–Schmidt: `(μ, ‖bᵢ*‖²)`.
pub(crate) fn gram_schmidt(c: &mut Ctx, b: &[Vec<BigInt>]) -> (Vec<Vec<Rational>>, Vec<Rational>) {
    let n = b.len();
    let bq: Vec<Vec<Rational>> = b.iter().map(|r| r.iter().map(|x| q(c, x)).collect()).collect();
    let mut star: Vec<Vec<Rational>> = Vec::new();
    let mut norms: Vec<Rational> = Vec::new();
    let mut mu = vec![vec![q(c, &BigInt::ZERO); n]; n];
    for i in 0..n {
        let mut v = bq[i].clone();
        for j in 0..i {
            let dot = qdot(c, &bq[i], &star[j]);
            let m = r_divide(c, &dot, &norms[j]).unwrap();
            for (vk, sk) in v.iter_mut().zip(&star[j]) {
                let t = r_multiply(c, &m, sk).unwrap();
                *vk = r_subtract(c, vk, &t).unwrap();
            }
            mu[i][j] = m;
        }
        norms.push(qdot(c, &v, &v));
        star.push(v);
    }
    (mu, norms)
}

/// The determinant by fraction-free elimination (Bareiss).
pub(crate) fn det(m: &[Vec<BigInt>]) -> BigInt {
    let n = m.len();
    let mut a = m.to_vec();
    let mut sign = 1;
    let mut prev = BigInt::ONE;
    for k in 0..n {
        if a[k][k].is_zero() {
            let Some(p) = (k + 1..n).find(|&i| !a[i][k].is_zero()) else {
                return BigInt::ZERO;
            };
            a.swap(k, p);
            sign = -sign;
        }
        for i in k + 1..n {
            for j in k + 1..n {
                let x = &(&a[i][j] * &a[k][k]) - &(&a[i][k] * &a[k][j]);
                a[i][j] = x.div_rem_trunc(&prev).0;
            }
        }
        prev = a[k][k].clone();
    }
    if sign < 0 {
        -&a[n - 1][n - 1]
    } else {
        a[n - 1][n - 1].clone()
    }
}

fn check(input: Vec<Vec<BigInt>>, delta: (u64, u64)) -> Reduced {
    let mut c = ctx();
    let out = lll_integral(&mut c, input.clone(), delta, true).unwrap();
    let n = input.len();
    let (mu, norms) = gram_schmidt(&mut c, &out.basis);
    let half = rational(&mut c, int(1), int(2)).unwrap();
    let dq = rational(&mut c, int(delta.0 as i64), int(delta.1 as i64)).unwrap();
    for i in 0..n {
        // The stored Gram determinants give the exact squared Gram–Schmidt norms.
        let stored = rational(&mut c, out.d[i + 1].clone(), out.d[i].clone()).unwrap();
        assert_eq!(
            r_compare(&mut c, &stored, &norms[i]).unwrap(),
            Ordering::Equal,
            "d at {i}"
        );
        for (j, m) in mu[i].iter().enumerate().take(i) {
            let a = r_abs(&mut c, m).unwrap();
            assert_ne!(
                r_compare(&mut c, &a, &half).unwrap(),
                Ordering::Greater,
                "size at ({i}, {j})"
            );
        }
        if i > 0 {
            let m2 = r_multiply(&mut c, &mu[i][i - 1], &mu[i][i - 1]).unwrap();
            let f = r_subtract(&mut c, &dq, &m2).unwrap();
            let rhs = r_multiply(&mut c, &f, &norms[i - 1]).unwrap();
            assert_ne!(
                r_compare(&mut c, &norms[i], &rhs).unwrap(),
                Ordering::Less,
                "Lovász at {i}"
            );
        }
    }
    // The same lattice: reduced = U·input with det U = ±1.
    let u = out.transform.clone().expect("a transform");
    for (i, row) in out.basis.iter().enumerate() {
        for (col, want) in row.iter().enumerate() {
            let mut s = BigInt::ZERO;
            for (k, input_row) in input.iter().enumerate() {
                s = &s + &(&u[i][k] * &input_row[col]);
            }
            assert_eq!(&s, want, "U·input at ({i}, {col})");
        }
    }
    assert_eq!(det(&u).abs(), BigInt::ONE, "U is unimodular");
    out
}

/// A deterministic pseudo-random sequence (a linear congruential generator).
pub(crate) fn lcg(seed: &mut u64) -> i64 {
    *seed = seed
        .wrapping_mul(6_364_136_223_846_793_005)
        .wrapping_add(1_442_695_040_888_963_407);
    ((*seed >> 33) as i64 % 2_000_001) - 1_000_000
}

#[test]
fn a_small_basis_is_reduced() {
    let out = check(rows(&[&[1, 1, 1], &[-1, 0, 2], &[3, 5, 6]]), (3, 4));
    // The lattice has determinant 3 (|det| of the input); the reduced vectors are short.
    assert_eq!(out.d[3], int(9));
    assert!(out.basis.iter().all(|r| r.iter().all(|x| x.abs() <= int(2))));
}

#[test]
fn seeded_bases_are_reduced_with_both_deltas() {
    let mut seed = 20_261_211;
    for n in 2..=9 {
        let m = n + 1;
        let mut basis: Vec<Vec<BigInt>> = (0..n).map(|_| (0..m).map(|_| int(lcg(&mut seed))).collect()).collect();
        // Make the rows independent for certain: add a large multiple of the identity.
        for (i, row) in basis.iter_mut().enumerate() {
            row[i] = &row[i] + &int(1 << 40);
        }
        check(basis.clone(), (3, 4));
        check(basis, (99, 100));
    }
}

#[test]
fn a_knapsack_lattice_finds_the_planted_subset() {
    // Rows eᵢ ⊕ (N·aᵢ) and 0 ⊕ (N·s), with s the sum of a planted subset: the short vector (±1 on the subset,
    // 0 elsewhere, 0 in the last column) lies in the lattice, and LLL finds a vector of that shape.
    let a = [
        1_000_003i64,
        2_000_029,
        3_000_073,
        5_000_111,
        7_000_157,
        11_000_213,
        13_000_251,
        17_000_293,
    ];
    let planted = [0usize, 2, 5, 7];
    let s: i64 = planted.iter().map(|&i| a[i]).sum();
    let big = int(1 << 30);
    let n = a.len();
    let mut basis = Vec::new();
    for (i, &ai) in a.iter().enumerate() {
        let mut r = vec![BigInt::ZERO; n + 1];
        r[i] = int(1);
        r[n] = &big * &int(ai);
        basis.push(r);
    }
    let mut last = vec![BigInt::ZERO; n + 1];
    last[n] = &big * &int(s);
    basis.push(last);
    let out = check(basis, (99, 100));
    let found = out.basis.iter().any(|r| {
        r[n].is_zero()
            && (0..n).all(|i| {
                let want = if planted.contains(&i) { 1 } else { 0 };
                r[i].abs() == int(want)
            })
    });
    assert!(found, "the planted subset's vector appears in the reduced basis");
}

#[test]
fn dependent_vectors_are_refused() {
    let mut c = ctx();
    let e = lll_integral(&mut c, rows(&[&[1, 2, 3], &[2, 4, 6]]), (3, 4), false).unwrap_err();
    assert_eq!(e.code, Code::InvalidInput);
}

#[test]
fn delta_outside_the_range_is_refused() {
    let mut c = ctx();
    assert!(lll_integral(&mut c, rows(&[&[1, 0]]), (1, 4), false).is_err());
    assert!(lll_integral(&mut c, rows(&[&[1, 0]]), (1, 1), false).is_err());
}
