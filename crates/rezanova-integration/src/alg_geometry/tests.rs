// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;

fn genus_of(relation: &[&[i64]]) -> i64 {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    verify_curve_geometry(c, &s, &curve, &geometry).unwrap();
    let g = geometry.canonical.genus;
    assert_eq!(geometry.canonical.canonical.degree, 2 * g - 2);
    // The adopted checks: the genus from the discriminants, Hess's weight identity, ℓ(W) = g, and Riemann's theorem
    // ℓ(D) = deg D − g + 1 when deg D > 2g − 2 (D a multiple of a place at infinity).
    check_canonical_genus(&s, &curve, &geometry.canonical).unwrap();
    alg_rr::check_weight_identity(&s, &curve, &geometry.global_functions).unwrap();
    let canonical = alg_rr::riemann_roch(c, &s, &curve, &geometry.canonical.canonical).unwrap();
    alg_rr::check_weight_identity(&s, &curve, &canonical).unwrap();
    assert_eq!(canonical.dimension as i64, g, "ℓ(W) = g");
    let place = geometry.canonical.infinity.places[0].clone();
    let d = alg_divisor::construct_divisor(
        c,
        &s,
        &[DivisorEntry {
            place,
            coefficient: 2 * g.max(1),
        }],
    )
    .unwrap();
    assert!(d.degree > 2 * g - 2);
    let space = alg_rr::riemann_roch(c, &s, &curve, &d).unwrap();
    alg_rr::check_weight_identity(&s, &curve, &space).unwrap();
    assert_eq!(space.dimension as i64, d.degree - g + 1, "Riemann's theorem");
    g
}

#[test]
fn genus_by_the_canonical_divisor() {
    // y² = x (0), y² = x³ − x + 1 (1), y² = x⁵ − x + 1 (2), y⁴ = 2x² over Q(√2) (0), y² = x⁶ + x³ + 1 (2).
    assert_eq!(genus_of(&[&[0, -1], &[], &[1]]), 0);
    assert_eq!(genus_of(&[&[-1, 1, 0, -1], &[], &[1]]), 1);
    assert_eq!(genus_of(&[&[-1, 1, 0, 0, 0, -1], &[], &[1]]), 2);
    assert_eq!(genus_of(&[&[0, 0, -2], &[], &[], &[], &[1]]), 0);
    assert_eq!(genus_of(&[&[-1, 0, 0, -1, 0, 0, -1], &[], &[1]]), 2);
}

#[test]
fn factored_functions() {
    let c = &mut ctx();
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly)).unwrap();
    let y = s.owner.generator(c).unwrap();
    let two = s.c.add(c, &s.c.one(), &s.c.one()).unwrap();
    let input = [(x.clone(), 2), (y.clone(), -1)];
    let f = factored_function(c, &s, &curve, &two, &input).unwrap();
    verify_factored_function(c, &s, &curve, &two, &input, &f).unwrap();
    // 2x²/y, and its divisor is its principal divisor.
    let value = expand_factored(c, &s, &f).unwrap();
    let x2 = s.owner.mul(c, &x, &x).unwrap();
    let two_native = s.owner.add(c, &s.owner.one(), &s.owner.one()).unwrap();
    let numerator = s.owner.mul(c, &two_native, &x2).unwrap();
    let inverse = s.owner.inverse(c, &y).unwrap();
    assert_eq!(value, s.owner.mul(c, &numerator, &inverse).unwrap());
    let direct = alg_divisor::principal_divisor(c, &s, &curve, &value).unwrap();
    assert!(alg_divisor::equal_divisors(c, &s, &direct.divisor, &f.divisor).unwrap());
    let e = factored_function(c, &s, &curve, &s.c.zero(), &input).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::DivisionByZero, "factored function constant unit")
    );
}
