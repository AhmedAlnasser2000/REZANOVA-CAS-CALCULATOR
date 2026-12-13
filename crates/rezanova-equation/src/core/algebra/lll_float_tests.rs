// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L², checked from scratch as the exact LLL is: an exact rational Gram–Schmidt of the output confirms
//! (0.99, 0.51)-reduction; the transform maps the input to the output with determinant ±1. Both LLLs reach bases of
//! the same lattice.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::lll::lll_integral;
use crate::core::algebra::lll::tests::{ctx, det, gram_schmidt, int, lcg, rows};
use crate::core::algebra::rational::{r_abs, r_compare, r_multiply, r_subtract, rational};

fn check(input: Vec<Vec<BigInt>>) -> FloatReduced {
    let mut c = ctx();
    let out = lll_float(&mut c, input.clone(), true).unwrap();
    let n = input.len();
    let (mu, norms) = gram_schmidt(&mut c, &out.basis);
    let eta = rational(&mut c, int(51), int(100)).unwrap();
    let delta = rational(&mut c, int(99), int(100)).unwrap();
    for i in 0..n {
        for (j, m) in mu[i].iter().enumerate().take(i) {
            let a = r_abs(&mut c, m).unwrap();
            assert_ne!(
                r_compare(&mut c, &a, &eta).unwrap(),
                Ordering::Greater,
                "size at ({i}, {j})"
            );
        }
        if i > 0 {
            let m2 = r_multiply(&mut c, &mu[i][i - 1], &mu[i][i - 1]).unwrap();
            let f = r_subtract(&mut c, &delta, &m2).unwrap();
            let rhs = r_multiply(&mut c, &f, &norms[i - 1]).unwrap();
            assert_ne!(
                r_compare(&mut c, &norms[i], &rhs).unwrap(),
                Ordering::Less,
                "Lovász at {i}"
            );
        }
    }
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

#[test]
fn a_small_basis_is_reduced() {
    let out = check(rows(&[&[1, 1, 1], &[-1, 0, 2], &[3, 5, 6]]));
    assert!(out.basis.iter().all(|r| r.iter().all(|x| x.abs() <= int(2))));
}

#[test]
fn seeded_bases_are_reduced_and_match_the_exact_lattice() {
    let mut seed = 77_001;
    for n in [2usize, 3, 5, 8, 12, 20] {
        let m = n + 2;
        let mut basis: Vec<Vec<BigInt>> = (0..n).map(|_| (0..m).map(|_| int(lcg(&mut seed))).collect()).collect();
        for (i, row) in basis.iter_mut().enumerate() {
            row[i] = &row[i] + &int(1 << 40);
        }
        let out = check(basis.clone());
        // The same lattice as the exact LLL's: equal Gram determinants.
        let mut c = ctx();
        let exact = lll_integral(&mut c, basis, (99, 100), false).unwrap();
        let mut c2 = ctx();
        let again = lll_integral(&mut c2, out.basis, (99, 100), false).unwrap();
        assert_eq!(exact.d[n], again.d[n], "the lattice's determinant at n = {n}");
    }
}

#[test]
fn a_knapsack_lattice_finds_the_planted_subset() {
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
    let planted = [1usize, 3, 4];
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
    let out = check(basis);
    let found = out
        .basis
        .iter()
        .any(|r| r[n].is_zero() && (0..n).all(|i| r[i].abs() == int(if planted.contains(&i) { 1 } else { 0 })));
    assert!(found, "the planted subset's vector appears in the reduced basis");
}

/// A larger knapsack lattice: 24 weights of about 120 bits, where Gram–Schmidt cancels enough that L² needs its full
/// precision (W2a's mutation check: at 16 bits this fails, at 8 bits it stops on the budget).
#[test]
fn a_larger_knapsack_lattice_is_reduced() {
    let mut seed = 424_242;
    let n = 24;
    let mut a = Vec::with_capacity(n);
    for _ in 0..n {
        let mut w = BigInt::ONE;
        for _ in 0..6 {
            w = &(&w * &int(1 << 20)) + &int(lcg(&mut seed).abs() + 1);
        }
        a.push(w);
    }
    let target = &(&a[2] + &a[5]) + &(&a[11] + &a[17]);
    let mut basis = Vec::new();
    for (i, ai) in a.iter().enumerate() {
        let mut r = vec![BigInt::ZERO; n + 1];
        r[i] = int(1);
        r[n] = ai.clone();
        basis.push(r);
    }
    let mut last = vec![BigInt::ZERO; n + 1];
    last[n] = target;
    basis.push(last);
    check(basis);
}

#[test]
fn the_precision_grows_with_the_dimension() {
    assert_eq!(precision_for(10), 84);
    assert_eq!(precision_for(70), 204);
}

#[test]
fn dependent_vectors_are_refused() {
    let mut c = ctx();
    assert!(lll_float(&mut c, rows(&[&[1, 2, 3], &[2, 4, 6]]), false).is_err());
}
