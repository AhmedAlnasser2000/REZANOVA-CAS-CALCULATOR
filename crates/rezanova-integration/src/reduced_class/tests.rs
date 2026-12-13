// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::reduced_curve::fixture::{ctx, poly, view};

#[test]
fn a_rational_point_has_order_thirteen() {
    let mut c = ctx();
    let v = view(&mut c);
    // P = (1, ±2) and P∞: #E(F_7) = 13 is prime, so P − P∞ has order 13.
    let p = poly(&mut c, &v.finite.field.ring, &[6, 1]);
    let point = Rc::new(decompose_places(&mut c, &v, &p, false).unwrap().places.remove(0));
    let u = v.infinity.field.ring.x(&mut c).unwrap();
    let infinity = Rc::new(decompose_places(&mut c, &v, &u, true).unwrap().places.remove(0));
    let d = construct_divisor(
        &mut c,
        &v,
        &[
            DivisorEntry {
                place: point,
                coefficient: BigInt::from(1),
            },
            DivisorEntry {
                place: infinity,
                coefficient: BigInt::from(-1),
            },
        ],
    )
    .unwrap();
    let order = divisor_order(&mut c, &v, &d).unwrap();
    assert_eq!(order.order, BigInt::from(13u64));
    assert_eq!(order.bound.upper, BigInt::from(16u64));
    assert_eq!(order.factors, vec![(BigInt::from(13u64), BigInt::from(1u64))]);
}

#[test]
fn integer_helpers_and_their_checks() {
    let mut c = ctx();
    assert_eq!(
        factor_positive_integer(&mut c, &BigInt::from(360u64)).unwrap(),
        vec![
            (BigInt::from(2u64), BigInt::from(3u64)),
            (BigInt::from(3u64), BigInt::from(2u64)),
            (BigInt::from(5u64), BigInt::from(1u64))
        ]
    );
    assert!(verify_integer_factors(&mut c, &BigInt::from(6u64), &[(BigInt::from(6u64), BigInt::from(1u64))]).is_err());
    assert_eq!(ceil_sqrt(&mut c, &BigInt::from(10u64)).unwrap(), BigInt::from(4u64));
    assert_eq!(ceil_sqrt(&mut c, &BigInt::from(9u64)).unwrap(), BigInt::from(3u64));
    let bound = jacobian_bound(&mut c, &BigInt::from(3u64), 1).unwrap();
    let mut forged = bound.clone();
    forged.upper = BigInt::from(10u64);
    assert_eq!(
        verify_jacobian_bound(&mut c, &BigInt::from(3u64), &BigInt::from(1u64), &forged)
            .unwrap_err()
            .reason,
        "integer complete Hasse-Weil search range"
    );
}
