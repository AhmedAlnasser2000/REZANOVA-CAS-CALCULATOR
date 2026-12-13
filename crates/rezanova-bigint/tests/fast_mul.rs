// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The fast multiplication tiers (W0A-3 BIGINT2 part 2a) through the public API: every tier forced at the top of a
//! product against the schoolbook basecase, at each crossover and one digit either side and across the shapes the
//! dispatcher distinguishes; the dispatcher itself on the same inputs; squaring; signs; algebraic identities; and the
//! transform's sizes checked against the tier below it. Run for 64-bit and 32-bit (`limb32`) digits. Toom-4 (W0A-7
//! BIGINT3) is checked at its crossovers, or at fixed sizes where it is never chosen.

mod common;

use common::{Mix, around, around_or, operand};
use rezanova_bigint::BigInt;
use rezanova_bigint::tiers::{self, Tier, threshold};

fn reference(a: &BigInt, b: &BigInt) -> BigInt {
    tiers::mul_with(Tier::Basecase, a, b).expect("the basecase takes every shape")
}

#[test]
fn every_tier_matches_the_basecase_at_the_lower_crossovers() {
    let mut g = Mix::new(201);
    let names = [
        "MUL_KARATSUBA",
        "MUL_BLOCK",
        "MUL_TOOM3",
        "MUL_TOOM32",
        "MUL_TOOM42",
        "MUL_TOOM4",
    ];
    for name in names {
        let sizes = if name == "MUL_TOOM4" {
            around_or(name, 401)
        } else {
            around(name)
        };
        for bn in sizes.into_iter().filter(|&n| n <= 2600) {
            for ratio in [1.0, 4.0 / 3.0, 1.5, 1.75, 2.0, 2.5, 3.0, 10.0] {
                let an = ((bn as f64) * ratio).round() as usize;
                // The schoolbook reference runs unoptimized here: keep each point to at most 3.5M digit products.
                if an * bn > 3_500_000 {
                    continue;
                }
                for style in 0..5 {
                    let a = operand(&mut g, an, style);
                    let b = operand(&mut g, bn, style + 2);
                    let want = reference(&a, &b);
                    assert_eq!(&a * &b, want, "dispatcher {an}x{bn} style {style}");
                    for tier in tiers::ALL {
                        if tier == Tier::Ntt && an > 3000 {
                            continue;
                        }
                        if let Some(got) = tiers::mul_with(tier, &a, &b) {
                            assert_eq!(got, want, "{tier:?} {an}x{bn} style {style}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn squaring_tiers_match_the_basecase() {
    let mut g = Mix::new(202);
    for name in ["SQR_KARATSUBA", "SQR_TOOM3", "SQR_TOOM4"] {
        let sizes = if name == "SQR_TOOM4" {
            around_or(name, 401)
        } else {
            around(name)
        };
        for n in sizes.into_iter().filter(|&n| n <= 2600) {
            for style in 0..5 {
                let a = operand(&mut g, n, style);
                let want = reference(&a, &a.clone());
                assert_eq!(a.square(), want, "square {n} style {style}");
                for tier in [Tier::Basecase, Tier::Karatsuba, Tier::Toom3, Tier::Toom4, Tier::Ntt] {
                    if let Some(got) = tiers::sqr_with(tier, &a) {
                        assert_eq!(got, want, "{tier:?} square {n} style {style}");
                    }
                }
            }
        }
    }
}

#[test]
fn signs_follow_the_operands() {
    let mut g = Mix::new(203);
    let n = threshold("MUL_KARATSUBA") + 5;
    let (a, b) = (operand(&mut g, n, 0), operand(&mut g, n, 2));
    let p = &a * &b;
    assert_eq!(&(-&a) * &b, -&p);
    assert_eq!(&a * &(-&b), -&p);
    assert_eq!(&(-&a) * &(-&b), p);
    assert_eq!((-&a).square(), a.square());
    assert_eq!(&a * &BigInt::ZERO, BigInt::ZERO);
}

/// Operands of tens of thousands of digits: run optimized (`test:rust-core` runs this file with `--release`).
#[test]
#[cfg_attr(debug_assertions, ignore = "slow unoptimized; test:rust-core runs it with --release")]
fn identities_hold_across_the_transform_crossover() {
    let mut g = Mix::new(204);
    for name in ["MUL_NTT", "SQR_NTT"] {
        // Where the transform is never chosen, it is still checked against Toom-3 at a size past the measured range.
        let n = threshold(name);
        let n = if n == usize::MAX { 30_000 } else { n };
        for size in [n - 1, n + 1] {
            let a = operand(&mut g, size, 0);
            let b = operand(&mut g, size, 2);
            let c = operand(&mut g, size / 3 + 1, 4);
            // (a + b)² = a² + 2ab + b² and a(b + c) = ab + ac, on both sides of the crossover.
            let s = &a + &b;
            let lhs = s.square();
            let rhs = &(&a.square() + &(&a * &b).shl(1)) + &b.square();
            assert_eq!(lhs, rhs, "{name} {size}");
            assert_eq!(&a * &(&b + &c), &(&a * &b) + &(&a * &c), "{name} {size}");
            // The transform agrees with the tiers below it.
            let below = tiers::mul_with(Tier::Toom3, &a, &b).expect("toom3 shape");
            assert_eq!(
                tiers::mul_with(Tier::Toom4, &a, &b).as_ref(),
                Some(&below),
                "{name} {size} toom4"
            );
            assert_eq!(
                tiers::sqr_with(Tier::Toom4, &a),
                Some(a.square()),
                "{name} {size} toom4 square"
            );
            assert_eq!(tiers::mul_with(Tier::Ntt, &a, &b), Some(below), "{name} {size}");
        }
    }
}

#[test]
fn unsuitable_shapes_are_refused_not_miscomputed() {
    let mut g = Mix::new(205);
    let (a, b) = (operand(&mut g, 40, 0), operand(&mut g, 4, 0));
    assert_eq!(tiers::mul_with(Tier::Karatsuba, &a, &b), None);
    assert_eq!(tiers::mul_with(Tier::Toom3, &a, &b), None);
    assert_eq!(tiers::mul_with(Tier::Block, &a, &b), Some(&a * &b));
    assert_eq!(tiers::sqr_with(Tier::Toom3, &BigInt::from(5)), None);
    assert_eq!(tiers::mul_with(Tier::Toom4, &a, &b), None);
    let (c, d) = (operand(&mut g, 40, 0), operand(&mut g, 30, 0));
    assert_eq!(
        tiers::mul_with(Tier::Toom4, &c, &d),
        None,
        "the top piece of 30 digits would be empty"
    );
}
