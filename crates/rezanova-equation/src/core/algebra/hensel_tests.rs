// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: lifting to any exponent `p^a` gives today's lift reduced modulo `p^a` (monic Hensel lifts of coprime factors
//! are unique), and today's moduli `p^(2^j)` are unchanged.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::finite_field::{fp_factor_square_free, fp_from_big, fp_monic};
use crate::core::algebra::lll::tests::TEST_WORK;
use crate::core::execution::Ctx;

/// A finite budget, so a broken reduction or recombination that never ends stops (and fails) instead of hanging.
fn ctx() -> Ctx {
    Ctx::new(TEST_WORK, u64::MAX / 4)
}

/// (x² − 2)(x² − 3)(x³ + 5x + 7)(2x² + x − 11), non-monic, split modulo 101 into several factors.
fn polynomial() -> Vec<BigInt> {
    let parts: [&[i64]; 4] = [&[-2, 0, 1], &[-3, 0, 1], &[7, 5, 0, 1], &[-11, 1, 2]];
    let mut f = vec![BigInt::ONE];
    for part in parts {
        let mut out = vec![BigInt::ZERO; f.len() + part.len() - 1];
        for (i, a) in f.iter().enumerate() {
            for (j, &b) in part.iter().enumerate() {
                out[i + j] = &out[i + j] + &(a * &BigInt::from(b));
            }
        }
        f = out;
    }
    f
}

#[test]
fn any_exponent_matches_the_power_of_two_lift_reduced() {
    let mut c = ctx();
    let f = polynomial();
    let p = 101;
    let raw = fp_from_big(&mut c, &f, p).unwrap();
    let monic = fp_monic(&mut c, &raw, p).unwrap();
    let modular = fp_factor_square_free(&mut c, &monic, p).unwrap();
    assert!(modular.len() >= 3, "the test needs several modular factors");
    let big = BigInt::from(p).pow(16);
    let reference = hensel_lift(&mut c, &f, &modular, p, &big).unwrap();
    for a in [1u64, 2, 3, 5, 7, 9, 13, 16] {
        let (lifted, m) = hensel_lift_exponent(&mut c, &f, &modular, p, a).unwrap();
        assert_eq!(m, BigInt::from(p).pow(a), "a = {a}");
        assert_eq!(lifted.len(), reference.len());
        for (x, y) in lifted.iter().zip(&reference) {
            let y = reduce(&mut c, y, &m).unwrap();
            assert_eq!(x, &y, "a = {a}");
        }
    }
}

#[test]
fn the_exponent_is_the_smallest_above_the_bound() {
    let mut c = ctx();
    let p = 7;
    for (bound, a) in [(0i64, 1u64), (6, 1), (7, 2), (48, 2), (49, 3), (342, 3), (343, 4)] {
        assert_eq!(
            lift_exponent(&mut c, p, &BigInt::from(bound)).unwrap(),
            a,
            "bound {bound}"
        );
    }
}
