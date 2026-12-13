// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::reduced_curve::fixture::{ctx, view};

#[test]
fn the_orders_tables_and_discriminants() {
    let mut c = ctx();
    let v = view(&mut c);
    // disc of 1, y is 4(x³ + 3); at infinity 4u(1 + 3u³).
    assert_eq!(v.finite.discriminant.degree(), 3);
    assert_eq!(v.infinity.discriminant.degree(), 4);
    assert_eq!(v.genus, 1);
    // y · y = x³ + 3 in the finite basis.
    assert_eq!(v.finite.multiplication[1][0][1].degree(), 3);
}

#[test]
fn ideals_invert_to_the_unit_product() {
    let mut c = ctx();
    let v = view(&mut c);
    let a = &v.algebra;
    let f = &v.finite.field;
    let x1 = crate::reduced_curve::fixture::poly(&mut c, &f.ring, &[6, 1]);
    let x1 = scalar_of(&mut c, &v, &x1);
    let minus_two = f.of_integer(&mut c, &BigInt::from(-2)).unwrap();
    // The ideal (x − 1, y − 2) of the point (1, 2), and its inverse. (x, y) is not an ideal here: y² = x³ + 3.
    let xp = f.ring.x(&mut c).unwrap();
    let xs = scalar_of(&mut c, &v, &xp);
    let bad = vec![vec![xs, f.zero()], vec![f.zero(), f.one()]];
    assert!(construct_ideal(&mut c, a, &v.finite, &bad).is_err());
    let rows = vec![vec![x1, f.zero()], vec![minus_two, f.one()]];
    let ideal = construct_ideal(&mut c, a, &v.finite, &rows).unwrap();
    let inverse = invert_ideal(&mut c, a, &v.finite, &ideal).unwrap();
    let unit = unit_ideal(&mut c, a, &v.finite).unwrap();
    assert!(equal_ideals(&mut c, &v.finite, &inverse.product, &unit).unwrap());
    let square = power_ideal(&mut c, a, &v.finite, &ideal, &BigInt::from(2)).unwrap();
    let product = multiply_ideals(&mut c, a, &v.finite, &ideal, &ideal).unwrap();
    assert!(equal_ideals(&mut c, &v.finite, &square, &product).unwrap());
    let back = power_ideal(&mut c, a, &v.finite, &square, &BigInt::from(-1)).unwrap();
    let inverse_square = multiply_ideals(&mut c, a, &v.finite, &inverse.result, &inverse.result).unwrap();
    assert!(equal_ideals(&mut c, &v.finite, &back, &inverse_square).unwrap());
}

fn scalar_of(c: &mut Ctx, v: &CurveView, p: &Poly<FqE>) -> FqFraction {
    let one = v.finite.field.ring.one();
    v.finite.field.make(c, p, &one).unwrap()
}
