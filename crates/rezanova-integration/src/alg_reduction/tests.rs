// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_ideal::Orders;
use crate::alg_order::tests::ctx;
use crate::alg_place::decompose_places;

#[test]
fn good_reduction_of_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1: discriminant −23, bad at 2 and 23; the search starts at n + 1 = 3, which is good.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let reduction = find_good_reduction(c, &s, &curve, None, &[], &mut |_, _| Ok(())).unwrap();
    assert_eq!(
        (reduction.number.prime.characteristic(), reduction.model.view.genus),
        (3, 1)
    );
    verify_good_reduction(c, &s, &curve, &reduction).unwrap();
    // 3 excluded: 5; 3 and 5 excluded: 7; an accept hook's rejection moves on too.
    let r5 = find_good_reduction(c, &s, &curve, Some(3), &[], &mut |_, _| Ok(())).unwrap();
    assert_eq!(r5.number.prime.characteristic(), 5);
    let r7 = find_good_reduction(c, &s, &curve, Some(3), &[5], &mut |_, _| Ok(())).unwrap();
    assert_eq!(r7.number.prime.characteristic(), 7);
    let mut seen = 0;
    let picky = find_good_reduction(c, &s, &curve, None, &[], &mut |_, r| {
        seen += 1;
        if r.number.prime.characteristic() < 7 {
            fail(Code::Rejected, "not yet")
        } else {
            Ok(())
        }
    })
    .unwrap();
    assert_eq!((picky.number.prime.characteristic(), seen), (7, 3));
    // A place's integral model: its Hermite basis reduces to the expected reduced ideal.
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let x_poly = s.scalar.ring.x(c).unwrap();
    let place = decompose_places(c, &s, orders, &x_poly, false).unwrap().places[0].clone();
    let order = reduction.model.view.order(false);
    let rows = reduce_rows(c, &s, &reduction.number, &order.field, &place.ideal.lattice.basis).unwrap();
    let expected = reduced_curve::construct_ideal(c, &reduction.model.view.algebra, order, &rows).unwrap();
    let model = place_integral_model(c, &s, &reduction, &place, &expected).unwrap();
    assert!(model.indices.is_none());
    verify_place_integral_model(c, &s, &reduction, &place, &expected, &model).unwrap();
}
