// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use crate::alg_place::{decompose_places, evaluate_integral};
use crate::field::Field;
use alloc::vec;

#[test]
fn polynomial_orders() {
    let c = &mut ctx();
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let r = s.scalar.ring.clone();
    let (one, zero) = (s.c.one(), s.c.zero());
    let x = r.x(c).unwrap();
    let x_plus = r.make(c, vec![one.clone(), one.clone()]).unwrap();
    // x²(x + 1): order 2 at x, 1 at x + 1.
    let p = r
        .make(c, vec![zero.clone(), zero.clone(), one.clone(), one.clone()])
        .unwrap();
    let at_x = polynomial_order(c, &r, &p, &x).unwrap();
    assert_eq!((at_x.order(), at_x.last.clone()), (2, x_plus.clone()));
    verify_polynomial_order(c, &r, &p, &x, &at_x).unwrap();
    assert_eq!(polynomial_order(c, &r, &p, &x_plus).unwrap().order(), 1);
    // A "prime" that is not one: x³ at x² leaves x, not prime to x².
    let x2 = r.make(c, vec![zero.clone(), zero.clone(), one.clone()]).unwrap();
    let x3 = r
        .make(c, vec![zero.clone(), zero.clone(), zero.clone(), one.clone()])
        .unwrap();
    let e = polynomial_order(c, &r, &x3, &x2).unwrap_err();
    assert_eq!(e.reason, "valuation exact terminal coprimality");
    let e = polynomial_order(c, &r, &r.zero(), &x).unwrap_err();
    assert_eq!(e.reason, "finite polynomial order");
    // A forged quotient is refused.
    let mut forged = at_x.clone();
    forged.quotients[0] = x2.clone();
    assert!(verify_polynomial_order(c, &r, &p, &x, &forged).is_err());
}

#[test]
fn valuations_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly.clone())).unwrap();
    let y = s.owner.generator(c).unwrap();
    let one = s.owner.one();
    let y_minus = s.owner.sub(c, &y, &one).unwrap();
    let at_x = decompose_places(c, &s, orders, &x_poly, false).unwrap();
    for place in &at_x.places {
        let vx = valuation(c, &s, &curve, place, &x).unwrap();
        assert_eq!(vx.value, 1);
        verify_valuation(c, &s, &curve, place, &x, &vx).unwrap();
        // y − 1 vanishes (to order one) only where y = 1.
        let field = place.residue.field(3).unwrap();
        let y_is_one = evaluate_integral(c, &s, &curve, place, &y).unwrap() == field.one();
        let v = valuation(c, &s, &curve, place, &y_minus).unwrap();
        assert_eq!(v.value, if y_is_one { 1 } else { 0 });
        verify_valuation(c, &s, &curve, place, &y_minus, &v).unwrap();
        let inverse = s.owner.inverse(c, &x).unwrap();
        assert_eq!(valuation(c, &s, &curve, place, &inverse).unwrap().value, -1);
    }
    // At infinity: v(x) = −2, v(y) = −3.
    let u = s.chart.ring.x(c).unwrap();
    let at_infinity = decompose_places(c, &s, orders, &u, true).unwrap();
    let place = &at_infinity.places[0];
    assert_eq!(valuation(c, &s, &curve, place, &x).unwrap().value, -2);
    let vy = valuation(c, &s, &curve, place, &y).unwrap();
    assert_eq!(vy.value, -3);
    verify_valuation(c, &s, &curve, place, &y, &vy).unwrap();
    // Zero has no valuation; a forged value is refused.
    let e = valuation(c, &s, &curve, place, &s.owner.zero()).unwrap_err();
    assert_eq!(e.reason, "zero has no finite valuation");
    let mut forged = vy.clone();
    forged.value = -2;
    assert!(verify_valuation(c, &s, &curve, place, &y, &forged).is_err());
}
