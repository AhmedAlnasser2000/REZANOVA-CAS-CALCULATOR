// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: the large path (more primes with degree sets, deflation, the singleton sweep, then Zassenhaus or van Hoeij)
//! gives the same factorization as today's path, and the cache reads a repeated factorization back for less work.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::lll::tests::TEST_WORK;
use crate::core::algebra::van_hoeij::LllKind;
use crate::core::execution::Ctx;

/// A finite budget, so a broken reduction or recombination that never ends stops (and fails) instead of hanging.
fn ctx() -> Ctx {
    Ctx::new(TEST_WORK, u64::MAX / 4)
}

fn q(c: &mut Ctx, v: &[i64]) -> Vec<Rational> {
    v.iter()
        .map(|&x| rational(c, BigInt::from(x), BigInt::ONE).unwrap())
        .collect()
}

fn mul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// Polynomials whose factorizations exercise every branch of the large path.
fn cases() -> Vec<Vec<i64>> {
    let mut x60 = vec![0i64; 61];
    x60[0] = -1;
    x60[60] = 1;
    let mut x24 = vec![0i64; 25];
    x24[0] = -1;
    x24[24] = 1;
    vec![
        x60,
        x24,
        // Deflatable: x⁸ − 16 = (x² − 2)(x² + 2)(x⁴ + 4) has only even exponents.
        vec![-16, 0, 0, 0, 0, 0, 0, 0, 1],
        // Linear factors next to an irreducible quartic, non-monic.
        mul(&mul(&[1, 2], &[-3, 5]), &[7, 0, -10, 0, 3]),
        // A repeated factor: the square-free decomposition comes first.
        mul(&mul(&[1, 1, 1], &[1, 1, 1]), &[-2, 0, 0, 1]),
        // Irreducible of degree 12 with several modular factors.
        vec![1, 0, 0, 0, 0, 0, -1, 0, 0, 0, 0, 0, 1],
    ]
}

#[test]
fn the_large_path_agrees_with_todays_path() {
    for poly in cases() {
        let mut today = ctx();
        let a = q(&mut today, &poly);
        let want = factor_q(&mut today, &a).unwrap();
        for lll in [LllKind::Integral, LllKind::Float] {
            for threshold in [1usize, 2, 4] {
                let mut c = ctx();
                c.set_factoring(Factoring {
                    threshold,
                    lll,
                    ..Factoring::default()
                });
                let a = q(&mut c, &poly);
                let mut got = factor_q(&mut c, &a).unwrap();
                let mut expected = want.clone();
                got.factors.sort();
                expected.factors.sort();
                assert_eq!(got, expected, "{poly:?} at threshold {threshold} with {lll:?}");
            }
        }
    }
}

#[test]
fn a_repeated_factorization_is_read_back() {
    let mut c = ctx();
    let poly = cases().remove(0);
    let a = q(&mut c, &poly);
    let first_start = c.usage().0;
    let first = factor_q(&mut c, &a).unwrap();
    let first_work = c.usage().0 - first_start;
    let second_start = c.usage().0;
    let second = factor_q(&mut c, &a).unwrap();
    let second_work = c.usage().0 - second_start;
    assert_eq!(first, second);
    assert_eq!(
        second_work,
        1 + a.len() as u64,
        "a cache hit costs one unit per coefficient and one more"
    );
    assert!(first_work > second_work);
}

fn over_q(c: &mut Ctx, p: &[BigInt]) -> Vec<Rational> {
    p.iter().map(|x| rational(c, x.clone(), BigInt::ONE).unwrap()).collect()
}

/// EQUATION-TIDY2 part 5: a factor is irreducible, so the run knows its own factorization already.
#[test]
fn a_factor_is_remembered_as_irreducible() {
    let mut c = ctx();
    let poly = cases().remove(0);
    let a = q(&mut c, &poly);
    let found = factor_q(&mut c, &a).unwrap().factors;
    assert!(!found.is_empty());
    for (factor, _) in found {
        let own = over_q(&mut c, &factor);
        let start = c.usage().0;
        let again = factor_q(&mut c, &own).unwrap();
        assert_eq!(
            c.usage().0 - start,
            1 + own.len() as u64,
            "read back, not factored: {factor:?}"
        );
        assert_eq!(again.factors, vec![(factor.clone(), 1)]);
        assert!(again.unit.num.is_one() && again.unit.den.is_one());
        // The same factorization as without the memory.
        let mut fresh = ctx();
        let own = over_q(&mut fresh, &factor);
        assert_eq!(factor_q(&mut fresh, &own).unwrap(), again);
    }
}
