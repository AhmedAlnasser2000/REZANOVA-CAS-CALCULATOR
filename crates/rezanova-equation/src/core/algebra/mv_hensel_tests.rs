// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: multivariate Hensel lifting with known leading coefficients recovers factors known by construction.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::hensel::lift_exponent;
use crate::core::algebra::multivariate::tests::poly;
use crate::core::algebra::multivariate::{divisor_bound, eval_point, product};
use crate::core::algebra::recursive::lc as lead;
use crate::core::execution::Ctx;

fn factors(c: &mut Ctx) -> Vec<RPoly> {
    vec![
        // (x₁ + 1)x₃² + x₂x₃ + 3
        poly(
            c,
            3,
            &[(1, &[1, 0, 2]), (1, &[0, 0, 2]), (1, &[0, 1, 1]), (3, &[0, 0, 0])],
        ),
        // (x₂ − 2)x₃ + x₁x₂ + 5
        poly(
            c,
            3,
            &[(1, &[0, 1, 1]), (-2, &[0, 0, 1]), (1, &[1, 1, 0]), (5, &[0, 0, 0])],
        ),
        // x₃ + x₁ − x₂ + 7
        poly(
            c,
            3,
            &[(1, &[0, 0, 1]), (1, &[1, 0, 0]), (-1, &[0, 1, 0]), (7, &[0, 0, 0])],
        ),
    ]
}

fn run(base: &[usize], lift_vars: &[usize]) {
    let mut c = Ctx::unbounded();
    let g = factors(&mut c);
    let f = product(&mut c, &g, 3).unwrap();
    let zero_lift: Vec<(usize, BigInt)> = lift_vars.iter().map(|v| (*v, BigInt::ZERO)).collect();
    let zero_all: Vec<(usize, BigInt)> = [base, lift_vars].concat().iter().map(|v| (*v, BigInt::ZERO)).collect();
    let images: Vec<RPoly> = g
        .iter()
        .map(|x| eval_point(&mut c, x, 3, &zero_lift).unwrap())
        .collect();
    let uni: Vec<RPoly> = g.iter().map(|x| eval_point(&mut c, x, 3, &zero_all).unwrap()).collect();
    let lcs: Vec<RPoly> = g.iter().map(|x| RPoly::List(vec![lead(x)])).collect();
    let p = 1_000_003u64;
    let bound = divisor_bound(&mut c, &f, 3).unwrap();
    let k = lift_exponent(&mut c, p, &(&bound + &bound)).unwrap();
    let md = Modulus::new(&mut c, p, k, &uni, 3).unwrap();
    let got = lift(&mut c, &md, &f, &images, &lcs, base, lift_vars)
        .unwrap()
        .expect("lifted");
    assert_eq!(got, g);
}

#[test]
fn lifting_from_univariate_images_recovers_the_factors() {
    run(&[], &[1, 2]);
    run(&[], &[2, 1]);
}

#[test]
fn lifting_from_bivariate_images_recovers_the_factors() {
    run(&[2], &[1]);
}

#[test]
fn a_wrong_leading_coefficient_fails() {
    let mut c = Ctx::unbounded();
    let g = factors(&mut c);
    let f = product(&mut c, &g, 3).unwrap();
    let zero_lift = vec![(1, BigInt::ZERO), (2, BigInt::ZERO)];
    let images: Vec<RPoly> = g
        .iter()
        .map(|x| eval_point(&mut c, x, 3, &zero_lift).unwrap())
        .collect();
    let uni = images.clone();
    // The first factor's true leading coefficient x₁ + 1 replaced by 1 (equal at the point).
    let mut lcs: Vec<RPoly> = g.iter().map(|x| RPoly::List(vec![lead(x)])).collect();
    lcs[0] = poly(&mut c, 3, &[(1, &[0, 0, 0])]);
    let p = 1_000_003u64;
    let md = Modulus::new(&mut c, p, 3, &uni, 3).unwrap();
    assert!(lift(&mut c, &md, &f, &images, &lcs, &[], &[1, 2]).unwrap().is_none());
}
