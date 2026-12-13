// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The GCD tiers (W0A-3 BIGINT2 part 2b) through the public API: Euclid (step 1's reference), digit-level Lehmer and
//! the half-GCD, each forced at the top, return the same GCD and exactly the same Bézout pair as step 1's Euclid, at
//! each crossover and one digit either side, on random operands, operands with a large common factor, unbalanced
//! operands and consecutive Fibonacci numbers (the longest remainder sequences), with every sign; then the
//! dispatcher and modular inverses. Large sizes run optimized (`test:rust-core` runs this file with `--release`).
//! Run for 64-bit and 32-bit (`limb32`) digits.

mod common;

use common::{Mix, around_or, operand};
use rezanova_bigint::BigInt;
use rezanova_bigint::tiers::{self, GcdTier, threshold};

fn check(a: &BigInt, b: &BigInt, what: &str) {
    let want = tiers::ext_gcd_with(GcdTier::Euclid, a, b);
    let (g, s, t) = &want;
    assert_eq!(&(s * a) + &(t * b), *g, "Bézout: {what}");
    for tier in tiers::GCD_ALL {
        assert_eq!(tiers::gcd_with(tier, a, b), *g, "gcd {tier:?} {what}");
        assert_eq!(tiers::ext_gcd_with(tier, a, b), want, "ext_gcd {tier:?} {what}");
    }
    assert_eq!(a.gcd(b), *g, "gcd dispatcher {what}");
    assert_eq!(a.ext_gcd(b), want, "ext_gcd dispatcher {what}");
}

fn signed(x: &BigInt, neg: bool) -> BigInt {
    if neg { -x } else { x.clone() }
}

/// Consecutive Fibonacci numbers of at least `bits` bits.
fn fibonacci(bits: u64) -> (BigInt, BigInt) {
    let (mut x, mut y) = (BigInt::ONE, BigInt::ONE);
    while y.bit_len() < bits {
        let z = &x + &y;
        (x, y) = (y, z);
    }
    (y, x)
}

/// Where the half-GCD is never chosen, the tiers forced at the top are still checked at `fallback` digits.
fn sweep(name: &str, fallback: usize, seed: u64) {
    let mut g = Mix::new(seed);
    let bits = threshold("DIGIT_BITS") as u64;
    for n in around_or(name, fallback) {
        let common_factor = operand(&mut g, n / 3 + 1, 0);
        let shapes = [
            (operand(&mut g, n, 0), operand(&mut g, n, 2)),
            (operand(&mut g, n, 1), operand(&mut g, n, 4)),
            (operand(&mut g, n, 2), operand(&mut g, n / 2 + 1, 0)),
            (
                &operand(&mut g, n - n / 3, 0) * &common_factor,
                &operand(&mut g, n - n / 3, 2) * &common_factor,
            ),
            fibonacci(n as u64 * bits),
        ];
        for (i, (x, y)) in shapes.iter().enumerate() {
            let (na, nb) = (i % 2 == 1, i % 3 == 1);
            let (a, b) = (signed(x, na), signed(y, nb));
            check(&a, &b, &format!("{name} {n} digits, shape {i}"));
            check(&b, &a, &format!("{name} {n} digits, shape {i}, swapped"));
        }
    }
}

#[test]
#[cfg_attr(debug_assertions, ignore = "slow unoptimized; test:rust-core runs it with --release")]
fn every_tier_matches_euclid_at_the_gcd_crossover() {
    sweep("GCD_HGCD", 700, 401);
}

#[test]
#[cfg_attr(debug_assertions, ignore = "slow unoptimized; test:rust-core runs it with --release")]
fn every_tier_matches_euclid_at_the_extended_gcd_crossover() {
    sweep("GCDEXT_HGCD", 700, 402);
}

#[test]
fn small_and_degenerate_operands() {
    let mut g = Mix::new(403);
    let n = 24;
    let x = operand(&mut g, n, 0);
    let y = operand(&mut g, n, 2);
    let two = BigInt::from(2);
    let cases = [
        (BigInt::ZERO, BigInt::ZERO),
        (x.clone(), BigInt::ZERO),
        (BigInt::ZERO, -&x),
        (x.clone(), x.clone()),
        (x.clone(), -&x),
        (&x * &y, x.clone()),
        (x.clone(), &x * &two),
        (&x * &two, x.clone()),
        (BigInt::ONE.shl(64 * n as u64), BigInt::ONE.shl(32 * n as u64 + 7)),
        (&x + &BigInt::ONE, x.clone()),
        (x.clone(), BigInt::ONE),
        (BigInt::from(3), x.clone()),
    ];
    for (i, (a, b)) in cases.iter().enumerate() {
        check(a, b, &format!("case {i}"));
        check(b, a, &format!("case {i}, swapped"));
    }
}

#[test]
fn modular_inverses_match_the_reference() {
    let mut g = Mix::new(404);
    let n = threshold("GCDEXT_HGCD").min(400) + 3;
    for style in 0..5 {
        let m = operand(&mut g, n, style + 1);
        let m = if m.is_even() { &m + &BigInt::ONE } else { m };
        let a = signed(&operand(&mut g, n - 1, style), style % 2 == 0);
        let (g1, s, _) = tiers::ext_gcd_with(GcdTier::Euclid, &a.checked_rem_euclid(&m).unwrap(), &m);
        let want = if g1.is_one() { s.checked_rem_euclid(&m) } else { None };
        assert_eq!(a.mod_inverse(&m), want, "style {style}");
    }
}
