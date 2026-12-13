// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The multiprecision float and its intervals, checked against exact rationals.

use std::cmp::Ordering;

use rezanova_bigint::{BigInt, Round};

use super::*;
use crate::core::algebra::rational::{Rational, r_compare, r_dyadic, r_from_integer};
use crate::core::execution::Ctx;

/// A rounded binary operation.
type Op = fn(&mut Ctx, &Float, &Float, u64, Round) -> Res<Float>;

fn ctx() -> Ctx {
    Ctx::new(u64::MAX / 4, u64::MAX / 4)
}

fn f(m: i64, e: i64) -> Float {
    Float { m: BigInt::from(m), e }
}

/// The exact value of a float.
fn exact(ctx: &mut Ctx, x: &Float) -> Rational {
    if x.e >= 0 {
        r_from_integer(ctx, &x.m.shl(x.e as u64)).unwrap()
    } else {
        r_dyadic(ctx, &x.m, x.e.unsigned_abs()).unwrap()
    }
}

fn le(ctx: &mut Ctx, a: &Rational, b: &Rational) -> bool {
    r_compare(ctx, a, b).unwrap() != Ordering::Greater
}

/// Operands with mixed signs, sizes and exponents.
fn samples() -> Vec<Float> {
    vec![
        f(1, 0),
        f(-1, 0),
        f(3, -1),
        f(-7, 5),
        f(12345, -20),
        f(-987_654_321, 3),
        f(1, 200),
        f(-1, -200),
        f(0x7fff_ffff, -31),
        f(5, 0),
        Float {
            m: BigInt::from(3).pow(80),
            e: -40,
        },
        Float {
            m: -BigInt::from(7).pow(50),
            e: 17,
        },
    ]
}

#[test]
fn exact_operations_within_the_precision_are_exact() {
    let mut c = ctx();
    let s = add(&mut c, &f(3, 0), &f(5, 2), 64, Round::Nearest).unwrap();
    assert_eq!(cmp(&mut c, &s, &f(23, 0)).unwrap(), Ordering::Equal);
    let p = mul(&mut c, &f(-3, 4), &f(5, -2), 64, Round::Nearest).unwrap();
    assert_eq!(cmp(&mut c, &p, &f(-60, 0)).unwrap(), Ordering::Equal);
    let q = div(&mut c, &f(21, 0), &f(-7, 0), 64, Round::Nearest).unwrap();
    assert_eq!(cmp(&mut c, &q, &f(-3, 0)).unwrap(), Ordering::Equal);
}

#[test]
fn directed_rounding_brackets_the_exact_value() {
    let mut c = ctx();
    let xs = samples();
    for prec in [4u64, 11, 53, 120] {
        for a in &xs {
            for b in &xs {
                let (ea, eb) = (exact(&mut c, a), exact(&mut c, b));
                let checks: [(Op, Rational); 3] = [
                    (add, crate::core::algebra::rational::r_add(&mut c, &ea, &eb).unwrap()),
                    (
                        sub,
                        crate::core::algebra::rational::r_subtract(&mut c, &ea, &eb).unwrap(),
                    ),
                    (
                        mul,
                        crate::core::algebra::rational::r_multiply(&mut c, &ea, &eb).unwrap(),
                    ),
                ];
                for (op, want) in checks {
                    let lo = op(&mut c, a, b, prec, Round::Down).unwrap();
                    let hi = op(&mut c, a, b, prec, Round::Up).unwrap();
                    let (lo, hi) = (exact(&mut c, &lo), exact(&mut c, &hi));
                    assert!(
                        le(&mut c, &lo, &want) && le(&mut c, &want, &hi),
                        "{a:?} {b:?} at {prec}"
                    );
                }
                let want = crate::core::algebra::rational::r_divide(&mut c, &ea, &eb).unwrap();
                let lo = div(&mut c, a, b, prec, Round::Down).unwrap();
                let hi = div(&mut c, a, b, prec, Round::Up).unwrap();
                let (lo, hi) = (exact(&mut c, &lo), exact(&mut c, &hi));
                assert!(
                    le(&mut c, &lo, &want) && le(&mut c, &want, &hi),
                    "{a:?} / {b:?} at {prec}"
                );
            }
        }
    }
}

#[test]
fn results_keep_the_precision() {
    let mut c = ctx();
    for a in samples() {
        for b in samples() {
            for dir in [Round::Down, Round::Up, Round::Nearest] {
                let p = mul(&mut c, &a, &b, 20, dir).unwrap();
                assert!(p.m.bit_len() <= 21, "{p:?}");
                let q = div(&mut c, &a, &b, 20, dir).unwrap();
                assert!(q.m.bit_len() <= 21, "{q:?}");
            }
        }
    }
}

#[test]
fn a_far_smaller_operand_still_rounds_the_right_way() {
    let mut c = ctx();
    let big = f(1, 300);
    let tiny = f(1, 0);
    let up = add(&mut c, &big, &tiny, 10, Round::Up).unwrap();
    assert_eq!(cmp(&mut c, &up, &big).unwrap(), Ordering::Greater);
    let down = add(&mut c, &big, &tiny, 10, Round::Down).unwrap();
    assert_eq!(cmp(&mut c, &down, &big).unwrap(), Ordering::Equal);
    let down = sub(&mut c, &big, &tiny, 10, Round::Down).unwrap();
    assert_eq!(cmp(&mut c, &down, &big).unwrap(), Ordering::Less);
    let near = add(&mut c, &big, &tiny, 10, Round::Nearest).unwrap();
    assert_eq!(cmp(&mut c, &near, &big).unwrap(), Ordering::Equal);
}

#[test]
fn one_third_is_bracketed_and_rounded_to_nearest() {
    let mut c = ctx();
    let (one, three) = (BigInt::from(1), BigInt::from(3));
    let lo = from_ratio(&mut c, &one, &three, 8, Round::Down).unwrap();
    let hi = from_ratio(&mut c, &one, &three, 8, Round::Up).unwrap();
    // 1/3 = 0.0101010101…₂: eight significant bits end at 2^−9, so 170/512 < 1/3 < 171/512, and 171/512 is the
    // nearer (1/1536 away, against 2/1536).
    assert_eq!(cmp(&mut c, &lo, &f(170, -9)).unwrap(), Ordering::Equal);
    assert_eq!(cmp(&mut c, &hi, &f(171, -9)).unwrap(), Ordering::Equal);
    let near = from_ratio(&mut c, &one, &three, 8, Round::Nearest).unwrap();
    assert_eq!(cmp(&mut c, &near, &f(171, -9)).unwrap(), Ordering::Equal);
}

#[test]
fn rounding_to_an_integer_ties_to_even() {
    let mut c = ctx();
    let cases = [
        (f(5, -1), 2),
        (f(7, -1), 4),
        (f(-5, -1), -2),
        (f(3, -2), 1),
        (f(1, -9), 0),
        (f(-3, 2), -12),
    ];
    for (x, want) in cases {
        assert_eq!(round_to_integer(&mut c, &x).unwrap(), BigInt::from(want), "{x:?}");
    }
}

#[test]
fn balls_contain_the_exact_results() {
    let mut c = ctx();
    let xs = samples();
    for a in &xs {
        for b in &xs {
            let (ba, bb) = (Ball::exact(a.clone()), Ball::exact(b.clone()));
            let (ea, eb) = (exact(&mut c, a), exact(&mut c, b));
            let m = ball_mul(&mut c, &ba, &bb, 12).unwrap();
            let want = crate::core::algebra::rational::r_multiply(&mut c, &ea, &eb).unwrap();
            let (lo, hi) = (exact(&mut c, &m.lo), exact(&mut c, &m.hi));
            assert!(le(&mut c, &lo, &want) && le(&mut c, &want, &hi));
            let s = ball_sub(&mut c, &ba, &bb, 12).unwrap();
            let want = crate::core::algebra::rational::r_subtract(&mut c, &ea, &eb).unwrap();
            let (lo, hi) = (exact(&mut c, &s.lo), exact(&mut c, &s.hi));
            assert!(le(&mut c, &lo, &want) && le(&mut c, &want, &hi));
            let q = ball_div(&mut c, &ba, &bb, 12).unwrap().expect("b is nonzero");
            let want = crate::core::algebra::rational::r_divide(&mut c, &ea, &eb).unwrap();
            let (lo, hi) = (exact(&mut c, &q.lo), exact(&mut c, &q.hi));
            assert!(le(&mut c, &lo, &want) && le(&mut c, &want, &hi));
        }
    }
    let straddles = Ball {
        lo: f(-1, 0),
        hi: f(1, 0),
    };
    assert!(
        ball_div(&mut c, &Ball::int(&BigInt::ONE), &straddles, 12)
            .unwrap()
            .is_none()
    );
}
