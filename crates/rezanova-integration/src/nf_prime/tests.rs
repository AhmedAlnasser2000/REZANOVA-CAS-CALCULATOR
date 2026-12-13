// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::field::Field;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

/// Q(√2)(√3), the second level assumed irreducible (G2b proves it).
fn two_levels(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    let relation = {
        let k = t.top();
        let minus_three = k.of_integer(c, &BigInt::from(-3)).unwrap();
        t.ring(1, "b")
            .unwrap()
            .make(c, vec![minus_three, k.zero(), k.one()])
            .unwrap()
    };
    t.extend_assumed(c, "b", relation).unwrap();
    t
}

#[test]
fn the_prime_sequence_and_the_primality_test() {
    let c = &mut ctx();
    let mut primes = Primes::new();
    let first: Vec<u64> = (0..3).map(|_| primes.next_prime(c).unwrap()).collect();
    assert_eq!(first, vec![2147483647, 2147483629, 2147483587]);
    assert!(is_word_prime(4294967291) && !is_word_prime(4294967295) && !is_word_prime(3215031751));
    assert!(is_word_prime(2) && is_word_prime(61) && !is_word_prime(1) && !is_word_prime(25326001));
}

#[test]
fn tensor_coordinates_round_trip() {
    let c = &mut ctx();
    let t = two_levels(c);
    let k = t.top();
    let alpha = t.field(1).unwrap().generator(c).unwrap();
    let a = k.embed(c, alpha).unwrap();
    let b = k.generator(c).unwrap();
    let ab = k.mul(c, &a, &b).unwrap();
    let third = Rational::new(c, &BigInt::from(1), &BigInt::from(3)).unwrap();
    let third = k.rational(c, &third).unwrap();
    let x = k.add(c, &ab, &third).unwrap();
    let cs = coordinates(&k, &x).unwrap();
    assert_eq!(cs.len(), 4);
    assert_eq!(from_coordinates(c, &k, &cs).unwrap(), x);
}

#[test]
fn the_one_extension_ring_agrees_with_exact_arithmetic() {
    let c = &mut ctx();
    let t = two_levels(c);
    let k = t.top();
    let image = PrimeImage::new(c, &k, 2147483647).unwrap().unwrap();
    assert_eq!((image.degree, image.modulus.len(), image.trial), (4, 5, 1));
    let alpha = t.field(1).unwrap().generator(c).unwrap();
    let a = k.embed(c, alpha).unwrap();
    let b = k.generator(c).unwrap();
    let three = k.of_integer(c, &BigInt::from(3)).unwrap();
    let x = k.add(c, &a, &three).unwrap();
    let y = k.sub(c, &b, &a).unwrap();
    let map = |c: &mut Ctx, e: &Alg<Rational>| image.element(c, &coordinates(&k, e).unwrap()).unwrap().unwrap();
    let (ix, iy) = (map(c, &x), map(c, &y));
    let product = k.mul(c, &x, &y).unwrap();
    assert_eq!(image.mul(&ix, &iy), map(c, &product));
    let inverse = k.inverse(c, &y).unwrap();
    assert_eq!(image.inv(&iy).unwrap(), map(c, &inverse));
    assert_eq!(image.to_tensor(&image.from_tensor(&[1, 2, 3, 4])), vec![1, 2, 3, 4]);
    let same = PrimeImage::with_trial(c, &k, 2147483647, 1).unwrap().unwrap();
    assert_eq!(same.modulus, image.modulus);
}

#[test]
fn a_single_extension_needs_no_primitive_element_and_zero_divisors_are_refused() {
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    let k = t.top();
    // 7 = 3² − 2: z² − 2 splits modulo 7, so z − 3 is a zero divisor there.
    let image = PrimeImage::new(c, &k, 7).unwrap().unwrap();
    assert_eq!((image.modulus.clone(), image.trial), (vec![5, 0, 1], 0));
    assert_eq!(image.inv(&[4, 1]), None);
    assert_eq!(image.inv(&[0, 0]), None);
    let inverse = image.inv(&[1, 1]).unwrap();
    assert_eq!(image.mul(&inverse, &[1, 1]), vec![1, 0]);
}

#[test]
fn a_prime_dividing_a_denominator_has_no_image() {
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let half = Alg::Base(Rational::new(c, &BigInt::from(1), &BigInt::from(2)).unwrap());
    let relation = t.ring(0, "a").unwrap().make(c, vec![half, q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    assert!(PrimeImage::new(c, &t.top(), 2).unwrap().is_none());
    assert!(PrimeImage::new(c, &t.top(), 3).unwrap().is_some());
}
