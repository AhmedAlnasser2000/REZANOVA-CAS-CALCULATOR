// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Certified isolated zeros: the TypeScript suite's cases (`isolated.test.ts`). Its wire round trip is not here: the
//! expression wire (`representation/wire.ts`) carries problems between TypeScript workers and is not ported.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, Ctx};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExpressionStore, Node};
use crate::core::representation::real_order::real_sign;

use super::isolated::{certify_isolated, isolate_zero};

fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::new(20_000_000_000, 1_000_000_000_000))
}

fn q(s: &mut ExpressionStore, n: i64, d: i64) -> Rational {
    rational(&mut s.ctx, BigInt::from(n), BigInt::from(d)).unwrap()
}

fn as_f64(r: &Rational) -> f64 {
    r.num.to_f64() / r.den.to_f64()
}

#[test]
fn certifies_isolates_and_encloses_the_zero_of_cos_x_minus_x() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let c = s.cos(x).unwrap();
    let f = s.sub(c, x).unwrap();
    let (lo, hi) = (q(&mut s, 0, 1), q(&mut s, 1, 1));
    assert_eq!(certify_isolated(&mut s, f, "x", &lo, &hi).unwrap(), 1);
    let (a, b) = (s.integer(0).unwrap(), s.integer(1).unwrap());
    let z = isolate_zero(&mut s, f, "x", a, b, 1).unwrap();
    assert!(matches!(s.node(z), Node::Isolated { .. }));
    let Enclosed::Bounds(e) = enclose(&mut s, z, 64).unwrap() else {
        panic!("no enclosure")
    };
    let reference = 0.7390851332151606_f64;
    assert!((as_f64(&e.lo) - reference).abs() < 1e-15);
    assert!((as_f64(&e.hi) - reference).abs() < 1e-15);
    // Exact comparisons, including with closed forms near the zero.
    let f34 = s.fraction(3, 4).unwrap();
    let d = s.sub(z, f34).unwrap();
    assert_eq!(real_sign(&mut s, d).unwrap(), -1);
    let f739 = s.fraction(739, 1000).unwrap();
    let d = s.sub(z, f739).unwrap();
    assert_eq!(real_sign(&mut s, d).unwrap(), 1);
    let m2 = s.integer(-2).unwrap();
    let m = s.mul(&[m2, z]).unwrap();
    let m1 = s.integer(-1).unwrap();
    let d = s.sub(m, m1).unwrap();
    assert_eq!(real_sign(&mut s, d).unwrap(), -1);
}

#[test]
fn finds_an_exact_rational_zero_instead_of_a_numeric_one() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let two = s.integer(2).unwrap();
    let tx = s.mul(&[two, x]).unwrap();
    let one = s.integer(1).unwrap();
    let f = s.sub(tx, one).unwrap();
    // 2x − 1 = 0 between 0 and 1: the first inner point is 1/2.
    let (a, b) = (s.integer(0).unwrap(), s.integer(1).unwrap());
    let z = isolate_zero(&mut s, f, "x", a, b, -1).unwrap();
    let half = q(&mut s, 1, 2);
    assert_eq!(s.number_value(z), Some(&half));
}

#[test]
fn rejects_intervals_without_a_sign_change_with_two_zeros_or_where_undefined() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let rejects = |s: &mut ExpressionStore, f, lo: Rational, hi: Rational, reason: &str| {
        let e = certify_isolated(s, f, "x", &lo, &hi).expect_err("refuted");
        assert_eq!(e.code, Code::VerificationFailed);
        assert!(e.reason.contains(reason), "{} (expected {reason})", e.reason);
    };
    let c = s.cos(x).unwrap();
    let f = s.sub(c, x).unwrap();
    let (lo, hi) = (q(&mut s, 0, 1), q(&mut s, 1, 2));
    rejects(&mut s, f, lo, hi, "no sign change");
    // sin x − x/2 has three zeros in [−3, 3]: the end signs differ, but it is not monotone.
    let sn = s.sin(x).unwrap();
    let two = s.integer(2).unwrap();
    let h = s.div(x, two).unwrap();
    let g = s.sub(sn, h).unwrap();
    let (lo, hi) = (q(&mut s, -3, 1), q(&mut s, 3, 1));
    rejects(&mut s, g, lo, hi, "monotone");
    let l = s.log(x).unwrap();
    let one = s.integer(1).unwrap();
    let k = s.sub(l, one).unwrap();
    let (lo, hi) = (q(&mut s, -1, 1), q(&mut s, 3, 1));
    rejects(&mut s, k, lo, hi, "not defined");
    let (lo, hi) = (q(&mut s, 1, 1), q(&mut s, 0, 1));
    rejects(&mut s, f, lo, hi, "lo < hi");
}
