// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k() -> Qx {
    Qx::new(crate::poly::PolyRing::new(RationalField, "x").unwrap())
}

fn int(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// The element num/den of Q(x) from integer coefficients, low to high.
fn qx(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let n = k.ring.make(c, num.iter().map(|&v| int(v)).collect()).unwrap();
    let d = k.ring.make(c, den.iter().map(|&v| int(v)).collect()).unwrap();
    k.make(c, &n, &d).unwrap()
}

#[test]
fn constants_that_make_a_rational_integral() {
    let (c, k) = (&mut ctx(), k());
    // f = 1/x + 1/x², w = 1/x: c = −1 leaves 1/x², whose antiderivative is −1/x.
    let f = qx(c, &k, &[1, 1], &[0, 0, 1]);
    let w = qx(c, &k, &[1], &[0, 1]);
    let l = solve_limited(c, &k, &f, core::slice::from_ref(&w)).unwrap();
    let (p, d) = l.family.as_ref().unwrap();
    assert_eq!(p.coefficients, [int(-1)]);
    assert_eq!(p.primitive, qx(c, &k, &[-1], &[0, 1]));
    assert!(d.is_empty());
    check_limited(c, &k, &f, core::slice::from_ref(&w), &l).unwrap();
    // 1/(x + 1) cannot be cancelled by 1/x.
    let g = qx(c, &k, &[1], &[1, 1]);
    assert!(
        solve_limited(c, &k, &g, core::slice::from_ref(&w))
            .unwrap()
            .family
            .is_none()
    );
    // w and 2w: one direction (2, −1) with primitive 0, and f = 3w has the particular (−3, 0).
    let f = qx(c, &k, &[3], &[0, 1]);
    let w2 = qx(c, &k, &[2], &[0, 1]);
    let l = solve_limited(c, &k, &f, &[w.clone(), w2.clone()]).unwrap();
    let (p, d) = l.family.as_ref().unwrap();
    assert_eq!(p.coefficients, [int(-3), int(0)]);
    assert_eq!(d.len(), 1);
    check_limited(c, &k, &f, &[w, w2], &l).unwrap();
}

#[test]
fn limited_families_and_their_absence_check_without_producers() {
    let (c, k) = (&mut ctx(), k());
    let w = qx(c, &k, &[1], &[0, 1]);
    let w2 = qx(c, &k, &[2], &[0, 1]);
    let cases = alloc::vec![
        (qx(c, &k, &[1, 1], &[0, 0, 1]), alloc::vec![w.clone()]),
        (qx(c, &k, &[1], &[1, 1]), alloc::vec![w.clone()]),
        (qx(c, &k, &[3], &[0, 1]), alloc::vec![w.clone(), w2.clone()]),
        (qx(c, &k, &[1, 0, 2], &[1, 0, 1]), alloc::vec![]),
    ];
    let solved: Vec<Limited> = cases.iter().map(|(f, g)| solve_limited(c, &k, f, g).unwrap()).collect();
    assert!(solved[1].family.is_none());
    c.forbid_producers();
    for ((f, g), e) in cases.iter().zip(&solved) {
        verify_limited(c, &k, f, g, e).unwrap();
    }
    let (f, g) = &cases[1];
    let mut bad = solved[1].clone();
    bad.family = solved[0].family.clone();
    assert!(verify_limited(c, &k, f, g, &bad).is_err());
    let mut bad = solved[1].clone();
    bad.reductions[0].1 = k.zero();
    assert!(verify_limited(c, &k, f, g, &bad).is_err());
    let mut bad = solved[1].clone();
    bad.denominator = k.ring.one();
    assert!(verify_limited(c, &k, f, g, &bad).is_err());
    assert!(solve_limited(c, &k, f, g).is_err());
}
