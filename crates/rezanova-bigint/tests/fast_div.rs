// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The division tiers (W0A-3 BIGINT2 part 2b) through the public API: Knuth, Burnikel–Ziegler and the Newton
//! reciprocal forced at the top against each other and against `q·b + r = a, 0 ≤ r < b`, at each crossover and one
//! digit either side, for quotients from one digit to several times the divisor; the dispatcher on the same inputs
//! with every sign; and divisors with zero digits at the bottom. Large sizes run optimized (`test:rust-core` runs
//! this file with `--release`). Run for 64-bit and 32-bit (`limb32`) digits.

mod common;

use common::{Mix, around_or, operand};
use rezanova_bigint::BigInt;
use rezanova_bigint::tiers::{self, DivTier, threshold};

/// Checks every tier and the dispatcher on `a ≥ 0`, `b > 0`.
fn check(a: &BigInt, b: &BigInt, what: &str) {
    let want = tiers::div_with(DivTier::Knuth, a, b).expect("nonzero divisor");
    let (q, r) = &want;
    assert_eq!(&(q * b) + r, *a, "q·b + r = a: {what}");
    assert!(!r.is_negative() && r < b, "0 ≤ r < b: {what}");
    for tier in tiers::DIV_ALL {
        assert_eq!(tiers::div_with(tier, a, b).as_ref(), Some(&want), "{tier:?} {what}");
    }
    for (sa, sb) in [(false, false), (true, false), (false, true), (true, true)] {
        let (x, y) = (if sa { -a } else { a.clone() }, if sb { -b } else { b.clone() });
        let (tq, tr) = x.checked_div_rem_trunc(&y).expect("nonzero divisor");
        let sq = if sa != sb { -q } else { q.clone() };
        let sr = if sa { -r } else { r.clone() };
        assert_eq!((tq, tr), (sq.clone(), sr), "truncated, signs {sa} {sb}: {what}");
        // The exact x/y against q: the sign of (x − q·y)/y.
        let below = (&x - &(&sq * &y)).cmp(&BigInt::ZERO);
        let order = if sb { below.reverse() } else { below };
        assert_eq!(
            x.checked_div_trunc_cmp(&y),
            Some((sq, order)),
            "with its comparison, signs {sa} {sb}: {what}"
        );
    }
}

fn sweep(name: &str, fallback: usize, max_digits: usize, seed: u64) {
    let mut g = Mix::new(seed);
    for bn in around_or(name, fallback) {
        for qn in [1, 2, bn / 2 + 1, bn, 2 * bn + 1, 5 * bn] {
            if bn + qn > max_digits {
                continue;
            }
            for style in 0..5 {
                let a = operand(&mut g, bn + qn, style);
                let b = operand(&mut g, bn, style + 3);
                check(&a, &b, &format!("{name}: {}/{bn} digits, style {style}", bn + qn));
            }
        }
    }
}

#[test]
fn every_tier_agrees_at_the_burnikel_ziegler_crossover() {
    sweep("DIV_BZ", 100, if cfg!(debug_assertions) { 1200 } else { 100_000 }, 301);
}

/// Divisors of thousands of digits: run optimized. Where Newton is never chosen, every tier is still checked at
/// 3000-digit divisors.
#[test]
#[cfg_attr(debug_assertions, ignore = "slow unoptimized; test:rust-core runs it with --release")]
fn every_tier_agrees_at_the_newton_crossover() {
    sweep("DIV_NEWTON", 3000, 40_000, 302);
}

#[test]
fn divisors_with_zero_digits_at_the_bottom() {
    let mut g = Mix::new(303);
    let bits = threshold("DIGIT_BITS") as u64;
    let n = threshold("DIV_BZ") + 7;
    for zeros in [1u64, 3, 40] {
        for (an, bn) in [(3 * n, n), (2 * n, n / 2), (n + 2, 2)] {
            for style in 0..5 {
                let a = operand(&mut g, an, style);
                let b = operand(&mut g, bn, style + 1).shl(zeros * bits);
                check(&a, &b, &format!("{zeros} zero digits, {an}/{bn} digits, style {style}"));
                // Also a dividend sharing the divisor's zero digits: the remainder keeps the low digits.
                let a = a.shl(zeros * bits / 2);
                check(&a, &b, &format!("{zeros} zero digits, shifted dividend, style {style}"));
            }
        }
    }
}

#[test]
fn exact_and_nearly_exact_quotients() {
    let mut g = Mix::new(304);
    for bn in around_or("DIV_BZ", 100) {
        let b = operand(&mut g, bn, 0);
        let q = operand(&mut g, bn + 3, 2);
        let a = &q * &b;
        check(&a, &b, "exact");
        check(&(&a - &BigInt::ONE), &b, "one below a multiple");
        check(&(&a + &(&b - &BigInt::ONE)), &b, "largest remainder");
        assert_eq!(a.div_exact(&b), Some(q));
    }
}
