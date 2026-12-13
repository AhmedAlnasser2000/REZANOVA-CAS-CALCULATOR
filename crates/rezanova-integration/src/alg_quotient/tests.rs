// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_base_change::base_change;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use crate::algebraic::AlgebraicTower;
use crate::field::RationalField;

#[test]
fn values_of_the_base_change_as_polynomials_in_i() {
    let c = &mut ctx();
    let t = tower(c, &[&[0, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let mut qi = AlgebraicTower::new(RationalField);
    let (one, zero) = (Alg::Base(Rational::one()), Alg::Base(Rational::zero()));
    let relation = qi
        .ring(0, "gamma")
        .unwrap()
        .make(c, alloc::vec![one.clone(), zero, one])
        .unwrap();
    qi.extend(c, "gamma", relation).unwrap();
    let image = qi.top().one();
    let change = base_change(c, &s, &curve, &qi, &image).unwrap();
    let target = change.setting(Scope::Outside).unwrap();
    let relative = relative_field(c, &s.c, &qi.top(), &change.embedding).unwrap();
    let p = QuotientParts {
        source: &s,
        curve: &curve,
        change: &change,
        target: &target,
        embedding: &change.embedding,
    };
    let q = constant_quotient(c, &p, &relative).unwrap();
    verify_constant_quotient(c, &p, &q).unwrap();
    // i·y in K′ is the polynomial y·β over K.
    let y = curve.coordinates.basis[1].clone();
    let y_moved = map_value(c, &p, &y).unwrap();
    let i = target.c.generator(c).unwrap();
    let k_i = target.scalar.from_coefficient(c, i).unwrap();
    let i_native = target.scalar_native(c, &k_i).unwrap();
    let iy = target.owner.mul(c, &i_native, &y_moved).unwrap();
    let converted = convert_value(c, &p, &q, &iy).unwrap();
    assert_eq!(converted.polynomial.coefficients(), [s.owner.zero(), y]);
}
