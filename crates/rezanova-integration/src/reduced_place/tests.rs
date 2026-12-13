// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::reduced_curve::fixture::{ctx, poly, view};

#[test]
fn places_over_infinity_zero_and_one() {
    let mut c = ctx();
    let v = view(&mut c);
    let u = v.infinity.field.ring.x(&mut c).unwrap();
    let at_infinity = decompose_places(&mut c, &v, &u, true).unwrap();
    assert_eq!(at_infinity.places.len(), 1);
    assert_eq!(
        (at_infinity.places[0].ramification, at_infinity.places[0].residue_degree),
        (2, 1)
    );
    // Over x = 0, y² = 3 has no root in F_7: one place of degree two.
    let x = v.finite.field.ring.x(&mut c).unwrap();
    let zero = decompose_places(&mut c, &v, &x, false).unwrap();
    assert_eq!(zero.places.len(), 1);
    assert_eq!((zero.places[0].ramification, zero.places[0].degree), (1, 2));
    // Over x = 1, y² = 4: two rational places.
    let p = poly(&mut c, &v.finite.field.ring, &[6, 1]);
    let one = decompose_places(&mut c, &v, &p, false).unwrap();
    assert_eq!(one.places.len(), 2);
    assert!(one.places.iter().all(|place| place.degree == 1));
    assert!(!equal_places(&mut c, &v, &one.places[0], &one.places[1]).unwrap());
    assert!(equal_places(&mut c, &v, &one.places[0], &one.places[0]).unwrap());
    // A forged decomposition (a place dropped) is refused.
    let mut forged = one.clone();
    forged.places.pop();
    assert!(verify_decomposition(&mut c, &v, &p, false, &forged).is_err());
}
