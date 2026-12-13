// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::reduced_curve::fixture::{ctx, view};
use alloc::vec;

#[test]
fn the_divisor_of_x() {
    let mut c = ctx();
    let v = view(&mut c);
    let x = v.finite.field.ring.x(&mut c).unwrap();
    let one = v.finite.field.ring.one();
    let xf = v.finite.field.make(&mut c, &x, &one).unwrap();
    let value = v.algebra.from_scalar(&mut c, xf).unwrap();
    // div x = P₀ − 2P∞, P₀ the degree-two place over x = 0.
    let d = principal_divisor(&mut c, &v, &value).unwrap();
    let mut found: Vec<(bool, u64, i64)> = d
        .entries
        .iter()
        .map(|e| (e.place.infinity, e.place.degree, e.coefficient.to_i64().unwrap()))
        .collect();
    found.sort();
    assert_eq!(found, vec![(false, 2, 1), (true, 1, -2)]);
    assert!(d.degree.is_zero());
}
