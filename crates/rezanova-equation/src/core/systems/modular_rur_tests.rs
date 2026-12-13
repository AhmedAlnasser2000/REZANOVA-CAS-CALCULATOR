// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 2: the modular helpers against values worked by hand.

use rezanova_bigint::BigInt;

use super::{Rebuild, minimal_polynomial, mqrr, newton};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::Ctx;
use crate::core::test_support::TEST_BUDGET;

fn ctx() -> Ctx {
    Ctx::new(TEST_BUDGET, TEST_BUDGET)
}

fn neg(x: u64, p: u64) -> u64 {
    (p - x % p) % p
}

#[test]
fn newton_gives_the_characteristic_polynomial_from_power_sums() {
    // Roots 1, 2, 2, 3: power sums 4, 8, 18, 44, 114; (X−1)(X−2)²(X−3) = X⁴ − 8X³ + 23X² − 28X + 12.
    let mut c = ctx();
    let p = word_prime(&mut c, 0).unwrap().unwrap();
    let a = newton(&mut c, &[4, 8, 18, 44, 114], 4, p).unwrap();
    assert_eq!(a, vec![12, neg(28, p), 23, neg(8, p), 1]);
}

#[test]
fn berlekamp_massey_gives_the_square_free_part_from_power_sums() {
    // The same roots: the power sums recur by (X−1)(X−2)(X−3) = X³ − 6X² + 11X − 6, the repeated root once.
    let mut c = ctx();
    let p = word_prime(&mut c, 0).unwrap().unwrap();
    let sums: Vec<u64> = (0..8u32).map(|k| 1 + 2 * 2u64.pow(k) + 3u64.pow(k)).collect();
    let m = minimal_polynomial(&mut c, &sums, p).unwrap();
    assert_eq!(m, vec![neg(6, p), 11, neg(6, p), 1]);
}

#[test]
fn maximal_quotient_reconstruction_finds_small_fractions_and_refuses_large_ones() {
    let mut c = ctx();
    let mut m = BigInt::ONE;
    for i in 0..3 {
        m = &m * &BigInt::from(word_prime(&mut c, i).unwrap().unwrap());
    }
    let image = |c: &mut Ctx, n: i64, d: i64| -> BigInt {
        // n·d⁻¹ mod m, by the extended Euclidean algorithm on (d, m).
        let (g, s, _) = crate::core::algebra::integer::iextgcd(c, &BigInt::from(d), &m).unwrap();
        assert!(g.is_one());
        let x = &(&BigInt::from(n) * &s) % &m;
        if x.is_negative() { &x + &m } else { x }
    };
    let u = image(&mut c, 3, 7);
    assert_eq!(mqrr(&mut c, &u, &m).unwrap(), Some((BigInt::from(3), BigInt::from(7))));
    let u = image(&mut c, -5, 1);
    assert_eq!(mqrr(&mut c, &u, &m).unwrap(), Some((BigInt::from(-5), BigInt::ONE)));
    assert_eq!(
        mqrr(&mut c, &BigInt::ZERO, &m).unwrap(),
        Some((BigInt::ZERO, BigInt::ONE))
    );
    // Numerator and denominator of 40 bits each do not fit a modulus of about 78 bits.
    let big = (1i64 << 40) + 1;
    let u = image(&mut c, big, big - 2);
    assert_eq!(mqrr(&mut c, &u, &m).unwrap(), None);
}

#[test]
fn a_rebuilt_polynomial_is_kept_only_once_a_further_prime_agrees() {
    let mut c = ctx();
    let values: Vec<Rational> = [(3, 7), (-5, 1), (0, 1), (1, 1_000_003)]
        .iter()
        .map(|(n, d)| rational(&mut c, BigInt::from(*n), BigInt::from(*d)).unwrap())
        .collect();
    let mut r = Rebuild::new();
    let mut i = 0;
    while !r.agreed {
        let p = word_prime(&mut c, i).unwrap().unwrap();
        i += 1;
        let image: Vec<u64> = values
            .iter()
            .map(|x| super::residue(&mut c, x, p).unwrap().unwrap())
            .collect();
        r.take(&mut c, &image, p).unwrap();
        assert!(i < 10, "no agreement after {i} primes");
    }
    assert_eq!(r.candidate.as_deref(), Some(&values[..]));
    // The agreeing prime is not combined: the modulus holds one prime fewer than were read.
    assert!(i >= 2);
}
