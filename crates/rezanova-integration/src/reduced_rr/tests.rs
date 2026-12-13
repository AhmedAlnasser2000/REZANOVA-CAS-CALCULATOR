// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::field::Ring;
use crate::reduced_curve::fixture::{ctx, view};
use crate::reduced_divisor::{DivisorEntry, construct_divisor, principal_divisor};
use crate::reduced_place::decompose_places;
use alloc::rc::Rc;
use alloc::vec;

#[test]
fn riemann_roch_dimensions_and_principality() {
    let mut c = ctx();
    let v = view(&mut c);
    let u = v.infinity.field.ring.x(&mut c).unwrap();
    let infinity = Rc::new(decompose_places(&mut c, &v, &u, true).unwrap().places.remove(0));
    for (k, dimension) in [(0i64, 1usize), (1, 1), (2, 2), (3, 3)] {
        let d = construct_divisor(
            &mut c,
            &v,
            &[DivisorEntry {
                place: infinity.clone(),
                coefficient: BigInt::from(k),
            }],
        )
        .unwrap();
        assert_eq!(riemann_roch(&mut c, &v, &d).unwrap().basis.len(), dimension, "L({k}P∞)");
    }
    let x = v.finite.field.ring.x(&mut c).unwrap();
    let one = v.finite.field.ring.one();
    let xf = v.finite.field.make(&mut c, &x, &one).unwrap();
    let value = v.algebra.from_scalar(&mut c, xf).unwrap();
    let d = principal_divisor(&mut c, &v, &value).unwrap();
    assert!(matches!(
        principality(&mut c, &v, &d).unwrap(),
        Principality::Principal { .. }
    ));
    let nonzero = construct_divisor(
        &mut c,
        &v,
        &[DivisorEntry {
            place: infinity,
            coefficient: BigInt::from(1),
        }],
    )
    .unwrap();
    assert_eq!(principality(&mut c, &v, &nonzero).unwrap(), Principality::NonzeroDegree);
    let _ = vec![0];
}
