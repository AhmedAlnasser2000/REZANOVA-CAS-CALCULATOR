// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: Lecerf 2010 modulo a word prime, on polynomials whose factorizations are known by construction.

use super::*;
use crate::core::algebra::multivariate::product;
use crate::core::algebra::multivariate::tests::poly;
use crate::core::execution::Ctx;

fn ctx() -> Ctx {
    Ctx::new(20_000_000_000, u64::MAX / 4)
}

fn check(parts: &[RPoly], expect: usize) {
    let mut c = ctx();
    let f = product(&mut c, parts, 2).unwrap();
    let f = positive(&mut c, &f, 2).unwrap();
    let got = lecerf_factor(&mut c, &f).unwrap();
    assert_eq!(got.len(), expect, "factor count for {}", f.tree_json());
    let back = product(&mut c, &got, 2).unwrap();
    assert_eq!(positive(&mut c, &back, 2).unwrap(), f);
}

#[test]
fn products_split_into_their_factors() {
    let mut c = ctx();
    // (y² − x)(y + x² + 1)
    let a = poly(&mut c, 2, &[(1, &[0, 2]), (-1, &[1, 0])]);
    let b = poly(&mut c, 2, &[(1, &[0, 1]), (1, &[2, 0]), (1, &[0, 0])]);
    check(&[a.clone(), b.clone()], 2);
    // (y − x)(y + x)(y³ + x³ + 1)
    let u = poly(&mut c, 2, &[(1, &[0, 1]), (-1, &[1, 0])]);
    let v = poly(&mut c, 2, &[(1, &[0, 1]), (1, &[1, 0])]);
    let w = poly(&mut c, 2, &[(1, &[0, 3]), (1, &[3, 0]), (1, &[0, 0])]);
    check(&[u, v, w], 3);
    // F(0, y) = y²(y − 1) is not square-free, so a shift is needed: (y² − x)(y − x − 1).
    let s = poly(&mut c, 2, &[(1, &[0, 1]), (-1, &[1, 0]), (-1, &[0, 0])]);
    check(&[a, s], 2);
}

#[test]
fn x_plus_y_to_the_fifth_minus_one_splits_once() {
    let mut c = ctx();
    // (x + y)⁵ − 1 = (x + y − 1)·Φ₅(x + y)
    let t = poly(&mut c, 2, &[(1, &[1, 0]), (1, &[0, 1])]);
    let t5 = crate::core::algebra::recursive::power(&mut c, &t, 5, 2).unwrap();
    let one = poly(&mut c, 2, &[(1, &[0, 0])]);
    let f = crate::core::algebra::recursive::subtract(&mut c, &t5, &one, 2).unwrap();
    let got = lecerf_factor(&mut c, &f).unwrap();
    assert_eq!(got.len(), 2);
}

#[test]
fn irreducible_polynomials_stay_whole() {
    let mut c = ctx();
    // Fibre (y² − 2)(y² − 3) at x = 0, but y⁴ − 5y² + 6 + x is irreducible: the kernel has dimension 1.
    let f = poly(&mut c, 2, &[(1, &[0, 4]), (-5, &[0, 2]), (6, &[0, 0]), (1, &[1, 0])]);
    assert_eq!(lecerf_factor(&mut c, &f).unwrap(), vec![f.clone()]);
    // Gao's (y² − x)² − 2(x + 1)²: irreducible over ℚ, two factors over ℚ(√2).
    let g = poly(
        &mut c,
        2,
        &[
            (1, &[0, 4]),
            (-2, &[1, 2]),
            (1, &[2, 0]),
            (-2, &[2, 0]),
            (-4, &[1, 0]),
            (-2, &[0, 0]),
        ],
    );
    assert_eq!(lecerf_factor(&mut c, &g).unwrap().len(), 1);
    // y⁴ + 4x⁴ + 1 is absolutely irreducible.
    let h = poly(&mut c, 2, &[(1, &[0, 4]), (4, &[4, 0]), (1, &[0, 0])]);
    assert_eq!(lecerf_factor(&mut c, &h).unwrap().len(), 1);
}

#[test]
fn many_fibre_factors_recombine() {
    let mut c = ctx();
    // ∏ₖ₌₁⁶ (y − k) + x·(y³ + 1): six linear fibre factors, irreducible (linear in x with coprime coefficients).
    let mut w = poly(&mut c, 2, &[(1, &[0, 0])]);
    for k in 1..=6 {
        let l = poly(&mut c, 2, &[(1, &[0, 1]), (-k, &[0, 0])]);
        w = crate::core::algebra::recursive::multiply(&mut c, &w, &l, 2).unwrap();
    }
    let x_part = poly(&mut c, 2, &[(1, &[1, 3]), (1, &[1, 0])]);
    let f = crate::core::algebra::recursive::add(&mut c, &w, &x_part, 2).unwrap();
    assert_eq!(lecerf_factor(&mut c, &f).unwrap().len(), 1);
    // (y⁴ − 5y² + 6 + x)(y − x): fibre y(y² − 2)(y² − 3), three factors recombined into two.
    let a = poly(&mut c, 2, &[(1, &[0, 4]), (-5, &[0, 2]), (6, &[0, 0]), (1, &[1, 0])]);
    let b = poly(&mut c, 2, &[(1, &[0, 1]), (-1, &[1, 0])]);
    check(&[a, b], 2);
}
