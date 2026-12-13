// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use alloc::vec;

#[test]
fn ideals_of_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1, whose finite order has the basis 1, y.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let f = &s.scalar;
    let one = f.one();
    let zero = f.zero();
    assert_eq!(
        curve.finite.lattice.basis,
        [[one.clone(), zero.clone()], [zero.clone(), one.clone()]]
    );
    let x = f.from_poly(f.ring.x(c).unwrap());
    let unit = unit_ideal(c, &s, orders, false).unwrap();
    verify_ideal(c, &s, orders, &unit).unwrap();
    // P = (x, y − 1) at the point (0, 1).
    let minus = f.neg(c, &one).unwrap();
    let p = construct_ideal(
        c,
        &s,
        orders,
        false,
        &vec![vec![x.clone(), zero.clone()], vec![minus, one.clone()]],
    )
    .unwrap();
    assert!(!equal_ideals(c, &s, &p, &unit).unwrap());
    let inverse = invert_ideal(c, &s, orders, &p).unwrap();
    verify_inverse(c, &s, orders, &p, &inverse).unwrap();
    assert!(equal_ideals(c, &s, &inverse.product.result, &unit).unwrap());
    let product = multiply_ideals(c, &s, orders, &p, &unit).unwrap();
    verify_product(c, &s, orders, &p, &unit, &product).unwrap();
    assert!(equal_ideals(c, &s, &product.result, &p).unwrap());
    let meet = intersect_ideals(c, &s, orders, &p, &unit).unwrap();
    verify_intersection(c, &s, &p, &unit, &meet).unwrap();
    assert!(equal_ideals(c, &s, &meet.result, &p).unwrap());
    // (x)·O ⊂ P, and the lattice x·1, y is not an ideal (y² = x³ − x + 1 ∉ (x)).
    let principal = construct_ideal(
        c,
        &s,
        orders,
        false,
        &vec![vec![x.clone(), zero.clone()], vec![zero.clone(), x.clone()]],
    )
    .unwrap();
    let meet = intersect_ideals(c, &s, orders, &principal, &p).unwrap();
    assert!(equal_ideals(c, &s, &meet.result, &principal).unwrap());
    let refused = construct_ideal(c, &s, orders, false, &vec![vec![x, zero.clone()], vec![zero, one]]);
    assert_eq!(refused.unwrap_err().reason, "fractional lattice is not an order ideal");
}
