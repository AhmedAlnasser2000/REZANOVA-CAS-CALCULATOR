// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of enclosures.

use super::*;

fn dec(ctx: &mut Ctx, b: &Bounds) -> (f64, f64) {
    let f = |ctx: &mut Ctx, r: &Rational| {
        let _ = ctx;
        r.num.to_f64() / r.den.to_f64()
    };
    (f(ctx, &b.lo), f(ctx, &b.hi))
}

#[test]
fn encloses_constants() {
    let mut ctx = Ctx::unbounded();
    let pi = pi_bounds(&mut ctx, 64).unwrap();
    let (lo, hi) = dec(&mut ctx, &pi);
    assert!(lo <= std::f64::consts::PI && std::f64::consts::PI <= hi && hi - lo < 1e-15);
    let one = int(&mut ctx, 1).unwrap();
    let e = exp_bounds(&mut ctx, &one, 64).unwrap();
    let (lo, hi) = dec(&mut ctx, &e);
    assert!(lo <= std::f64::consts::E && std::f64::consts::E <= hi);
    let two = int(&mut ctx, 2).unwrap();
    let l2 = log_bounds(&mut ctx, &two, 64).unwrap();
    let (lo, hi) = dec(&mut ctx, &l2);
    assert!(lo <= std::f64::consts::LN_2 && std::f64::consts::LN_2 <= hi);
    let s = sin_cos_bounds(&mut ctx, true, &one, 64).unwrap();
    let (lo, hi) = dec(&mut ctx, &s);
    assert!(lo <= 1f64.sin() && 1f64.sin() <= hi);
    let a = atan_bounds(&mut ctx, &one, 64).unwrap();
    let (lo, hi) = dec(&mut ctx, &a);
    assert!(lo <= std::f64::consts::FRAC_PI_4 && std::f64::consts::FRAC_PI_4 <= hi);
}

#[test]
fn encloses_expressions() {
    let mut s = ExpressionStore::new(Ctx::unbounded());
    let two = s.integer(2).unwrap();
    let r = s.sqrt(two).unwrap();
    let pi = s.pi().unwrap();
    let sum = s.add(&[r, pi]).unwrap();
    let Enclosed::Bounds(b) = enclose(&mut s, sum, 64).unwrap() else {
        panic!()
    };
    let v = 2f64.sqrt() + std::f64::consts::PI;
    let (lo, hi) = (
        b.lo.num.to_f64() / b.lo.den.to_f64(),
        b.hi.num.to_f64() / b.hi.den.to_f64(),
    );
    assert!(lo <= v && v <= hi);
    let x = s.symbol("x").unwrap();
    assert!(matches!(enclose(&mut s, x, 64).unwrap(), Enclosed::Unsupported(_)));
}
