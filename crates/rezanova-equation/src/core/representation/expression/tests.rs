// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of the expression store.

use super::*;

fn store() -> ExpressionStore {
    ExpressionStore::new(Ctx::unbounded())
}

#[test]
fn interns_and_orders_by_digest() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let y = s.symbol("y").unwrap();
    let a = s.add(&[x, y]).unwrap();
    let b = s.add(&[y, x]).unwrap();
    assert_eq!(a, b);
    let two = s.integer(2).unwrap();
    let xx = s.add(&[x, x]).unwrap();
    assert_eq!(xx, s.mul(&[two, x]).unwrap());
    assert_eq!(s.free_symbols(&[a]).unwrap(), vec!["x", "y"]);
}

#[test]
fn folds_numbers_and_keeps_domains() {
    let mut s = store();
    let x = s.symbol("x").unwrap();
    let m1 = s.integer(-1).unwrap();
    let inv = s.pow(x, m1).unwrap();
    let zero = s.integer(0).unwrap();
    let z = s.mul(&[zero, inv]).unwrap();
    // 0·x⁻¹ stays: x⁻¹ is not total.
    assert!(matches!(s.node(z), Node::Mul(_)));
    let i = s.imaginary_unit().unwrap();
    let ii = s.mul(&[i, i]).unwrap();
    assert_eq!(s.number_value(ii).map(|v| v.num.clone()), Some(BigInt::from(-1)));
    let pi = s.pi().unwrap();
    let half = s.fraction(1, 6).unwrap();
    let angle = s.mul(&[half, pi]).unwrap();
    let sin = s.sin(angle).unwrap();
    assert_eq!(s.number_value(sin).map(rat_text), Some("1/2".to_string()));
    let eight = s.integer(8).unwrap();
    let l8 = s.log(eight).unwrap();
    let two = s.integer(2).unwrap();
    let l2 = s.log(two).unwrap();
    let ratio = s.div(l8, l2).unwrap();
    assert_eq!(s.number_value(ratio).map(rat_text), Some("3/1".to_string()));
}
