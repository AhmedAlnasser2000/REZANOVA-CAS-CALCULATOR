// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L38 tests: x/y on y² = x³ + 1 (a second-kind differential: a double pole at infinity that no function removes) and
//! the holomorphy of dx/y.

use super::*;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_infinity::reducer;
use crate::alg_order::tests::ctx;
use crate::field::IntegralDomain;
use rezanova_bigint::BigInt;

fn px(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Alg<Element> {
    let mut out = Vec::new();
    for &v in cs {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    let p = s.chart.ring.make(c, out).unwrap();
    poly_native(c, s, &p).unwrap()
}

#[test]
fn second_kind_differential_is_obstructed_at_infinity() {
    let c = &mut ctx();
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let r = reducer(c, &s, &curve, &geometry).unwrap();
    let y = s.owner.generator(c).unwrap();
    let x = px(c, &s, &[0, 1]);
    let h = s.owner.exact_divide(c, &x, &y).unwrap();
    let decision = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
    let Decision::Infinity(reduction) = &decision.decision else {
        panic!("{:?}", decision.kind());
    };
    let o = certify_obstruction(c, &s, &curve, reduction, &r.normal).unwrap();
    verify_obstruction(c, &s, &curve, &h, &o).unwrap();
    // A forged witness, or the certificate for another integrand, is refused.
    let mut forged = o.clone();
    forged.witness.iter_mut().for_each(|w| *w = s.c.zero());
    assert!(verify_obstruction(c, &s, &curve, &h, &forged).is_err());
    let other = s.owner.exact_divide(c, &s.owner.one(), &y).unwrap();
    assert!(verify_obstruction(c, &s, &curve, &other, &o).is_err());
    // dx/y is holomorphic, x·dx/y is not.
    assert!(holomorphic(c, &s, &curve, &other).unwrap());
    assert!(!holomorphic(c, &s, &curve, &h).unwrap());
}
