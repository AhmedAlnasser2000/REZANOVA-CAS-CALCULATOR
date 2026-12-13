// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_model::{qx_poly, qx_ring};
use crate::alg_order::tests::{ctx, radical};

/// Q(x)(y) with the monic relation Σ cᵢ(x)·yⁱ, each cᵢ given by its integer coefficients in x.
fn curve(c: &mut Ctx, relation: &[&[i64]]) -> AlgebraicTower<RationalFunctions> {
    let base = RationalFunctions::new(c).unwrap();
    let r = qx_ring().unwrap();
    let coefficients = relation
        .iter()
        .map(|p| {
            let poly = r
                .make(c, p.iter().map(|&v| Rational::integer(BigInt::from(v))).collect())
                .unwrap();
            Alg::Base(qx_poly(c, &base, &poly).unwrap())
        })
        .collect();
    let mut t = AlgebraicTower::new(base);
    let relation = t.ring(0, "y").unwrap().make(c, coefficients).unwrap();
    t.extend(c, "y", relation).unwrap();
    t
}

fn degree(f: &ConstantField) -> usize {
    f.number_field.top().degree().unwrap()
}

#[test]
fn the_constant_fields_of_typescripts_three_curves() {
    let c = &mut ctx();
    for (p, k) in [(&[0i64, 1][..], 1usize), (&[0, 0, 2][..], 2), (&[0, 0, 0, 1][..], 1)] {
        let owner = radical(c, 2, p);
        let f = certify_constant_field(c, &owner, 1, Scope::Outside).unwrap();
        verify_constant_field(c, &owner, 1, &f).unwrap();
        assert_eq!(degree(&f), k, "{p:?}");
        let base = f.parent.as_ref().unwrap();
        assert_eq!(degree(base), 1);
        assert_eq!(f.parent_coordinates.len(), 1);
    }
}

#[test]
fn trager_and_the_biquadratic_constant_fields() {
    let c = &mut ctx();
    // y⁴ − 2x²: Q(√2) (Trager 1984, ch. 3).
    let owner = curve(c, &[&[0, 0, -2], &[], &[], &[], &[1]]);
    let f = certify_constant_field(c, &owner, 1, Scope::Outside).unwrap();
    verify_constant_field(c, &owner, 1, &f).unwrap();
    assert_eq!(degree(&f), 2);
    // y⁴ − 10x²y² + x⁴: Q(√2, √3), degree four.
    let owner = curve(c, &[&[0, 0, 0, 0, 1], &[], &[0, 0, -10], &[], &[1]]);
    let f = certify_constant_field(c, &owner, 1, Scope::Outside).unwrap();
    verify_constant_field(c, &owner, 1, &f).unwrap();
    assert_eq!(degree(&f), 4);
    let mut forged = f.clone();
    forged.combination[1] = BigInt::from(7u64);
    assert!(verify_constant_field(c, &owner, 1, &forged).is_err());
}
