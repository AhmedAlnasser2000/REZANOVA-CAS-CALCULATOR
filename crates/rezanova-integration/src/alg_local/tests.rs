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

#[test]
fn local_parameters_and_expansions_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = orders_of(&curve);
    let x_poly = s.scalar.ring.x(c).unwrap();
    let u = s.chart.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly.clone())).unwrap();
    let y = s.owner.generator(c).unwrap();
    let over_x = decompose_places(c, &s, orders, &x_poly, false).unwrap();
    let infinity = decompose_places(c, &s, orders, &u, true).unwrap().places[0].clone();
    let place = over_x.places[0].clone();
    // A parameter of order one; the covered uniformizer is x itself where e = 1, the parameter at infinity (e = 2).
    let parameter = local_parameter(c, &s, &curve, &place).unwrap();
    assert_eq!(parameter.valuation.value, 1);
    verify_local_parameter(c, &s, &curve, &place, &parameter).unwrap();
    let covered = covered_uniformizer(c, &s, &curve, &place).unwrap();
    assert!(matches!(&covered, CoveredUniformizer::BasePrime { value } if *value == x));
    verify_covered_uniformizer(c, &s, &curve, &place, &covered).unwrap();
    let covered = covered_uniformizer(c, &s, &curve, &infinity).unwrap();
    assert!(matches!(covered, CoveredUniformizer::IdealBasis { .. }));
    verify_covered_uniformizer(c, &s, &curve, &infinity, &covered).unwrap();
    // y's expansion at P to precision 3: the first digit is y's residue, the error of order ≥ 3.
    let expansion = expand(c, &s, &curve, &place, &y, 3).unwrap();
    assert_eq!(expansion.digits.len(), 3);
    assert_eq!(
        expansion.digits[0],
        evaluate_integral(c, &s, &curve, &place, &y).unwrap()
    );
    assert!(expansion.error.as_ref().is_none_or(|e| e.value >= 3));
    verify_expansion(c, &s, &curve, &place, &y, 3, &expansion).unwrap();
    // 1/x is regular at infinity (order 2): its first two digits vanish.
    let inverse = Field::inverse(&s.owner, c, &x).unwrap();
    let at_infinity = expand(c, &s, &curve, &infinity, &inverse, 3).unwrap();
    let field = infinity.residue.field(3).unwrap();
    assert!(field.is_zero(&at_infinity.digits[0]) && field.is_zero(&at_infinity.digits[1]));
    assert!(!field.is_zero(&at_infinity.digits[2]));
    verify_expansion(c, &s, &curve, &infinity, &inverse, 3, &at_infinity).unwrap();
    // 1/x has a pole at P; a forged digit is refused.
    let e = expand(c, &s, &curve, &place, &inverse, 2).unwrap_err();
    assert_eq!(e.reason, "local expansion requires a regular function");
    let mut forged = expansion.clone();
    forged.digits[0] = field.zero();
    assert!(verify_expansion(c, &s, &curve, &place, &y, 3, &forged).is_err());
}
