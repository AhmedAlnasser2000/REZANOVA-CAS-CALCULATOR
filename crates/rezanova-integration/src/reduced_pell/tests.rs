// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the two-infinity Pell order: the TypeScript test's case (y² = x⁴ + 1, its unit x² + y of degree
//! two), the doubled divisor, forged evidence refused, and the orders against the balanced bridge and G3's
//! independent divisor-order search.
use super::*;
use crate::reduced_class::{FactoredValue, divisor_order};
use crate::reduced_curve::fixture::ctx;
use crate::reduced_divisor::scale_divisor;
use crate::reduced_hyper::reduced_balanced_order;
use crate::reduced_hyper::tests::{divisor, over, places, principal_witness};

#[test]
fn the_fundamental_unit_gives_order_two() {
    let c = &mut ctx();
    let model = over(c, 3, &[1, 0, 0, 0, 1]);
    let curve = &model.view;
    let at = places(c, curve, &[0, 1], true);
    let d = divisor(c, curve, &[(at[0].clone(), 1), (at[1].clone(), -1)]);
    let proof = infinity_pell_order(c, &model, &d).unwrap();
    assert_eq!(proof.order, BigInt::from(2));
    assert_eq!(proof.pell.least_degree, Some(BigInt::from(2)));
    assert_eq!(proof.exclusions.len(), 1);
    let witness = [FactoredValue {
        value: proof.argument.clone(),
        exponent: proof.exponent.clone(),
    }];
    principal_witness(c, curve, &witness, &d, &proof.order);
    let doubled = scale_divisor(c, curve, &d, &BigInt::from(-2)).unwrap();
    let second = infinity_pell_order(c, &model, &doubled).unwrap();
    assert_eq!(second.order, BigInt::from(1));
    assert!(second.exclusions.is_empty());
    verify_infinity_pell_order(c, &model, &doubled, &second).unwrap();
    let mut forged = Vec::new();
    let mut x = proof.clone();
    x.order = BigInt::from(1);
    forged.push(x);
    let mut x = proof.clone();
    x.exponent = -x.exponent.clone();
    forged.push(x);
    let mut x = proof.clone();
    x.exclusions.clear();
    forged.push(x);
    let mut x = proof.clone();
    x.presentation.polynomial = proof.pell.polynomial_part.clone();
    forged.push(x);
    let mut x = proof.clone();
    x.coefficient = -x.coefficient.clone();
    forged.push(x);
    let mut x = proof.clone();
    x.bound.upper = crate::integer::iadd(c, &x.bound.upper, &BigInt::from(1)).unwrap();
    forged.push(x);
    let mut x = proof.clone();
    x.positive_residue = x.positive.residue.zero();
    forged.push(x);
    for x in &forged {
        assert_eq!(
            verify_infinity_pell_order(c, &model, &d, x).unwrap_err().code,
            Code::VerificationFailed
        );
    }
}

/// The Pell order, the balanced bridge and G3's search agree on c·(∞⁺ − ∞⁻) for several split curves.
#[test]
fn pell_orders_agree_with_the_balanced_bridge_and_the_divisor_order_search() {
    let c = &mut ctx();
    for (p, h, k) in [
        (5u64, &[1i64, 0, 0, 0, 1][..], 1i64),
        (7, &[1, 0, 0, 0, 1], 3),
        (7, &[0, -16, 33, -12, 6, 4, 1], 1),
        (11, &[0, -16, 33, -12, 6, 4, 1], 2),
        (13, &[3, 1, 0, 2, 1], 1),
    ] {
        let model = over(c, p, h);
        let curve = &model.view;
        let at = places(c, curve, &[0, 1], true);
        let d = divisor(c, curve, &[(at[0].clone(), k), (at[1].clone(), -k)]);
        let pell = infinity_pell_order(c, &model, &d).unwrap();
        let balanced = reduced_balanced_order(c, &model, &d).unwrap();
        assert_eq!(pell.order, balanced.order, "p = {p}, h = {h:?}");
        assert_eq!(
            divisor_order(c, curve, &d).unwrap().order,
            pell.order,
            "p = {p}, h = {h:?}"
        );
    }
}
