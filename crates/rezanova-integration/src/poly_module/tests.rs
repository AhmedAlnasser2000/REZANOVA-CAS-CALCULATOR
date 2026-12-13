// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's `polynomial-module.test.ts` cases.
use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, cs: &[i64]) -> Poly<Rational> {
    r.make(c, cs.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
        .unwrap()
}

#[test]
fn seeded_unimodular_hermite_forms() {
    for seed in 0..5 {
        let c = &mut ctx();
        let r = PolyRing::new(RationalField, "x").unwrap();
        let a = vec![
            vec![p(c, &r, &[seed, 1]), p(c, &r, &[1])],
            vec![p(c, &r, &[1, 2, 1]), p(c, &r, &[seed + 2, 1])],
            vec![p(c, &r, &[0]), p(c, &r, &[0])],
        ];
        let proof = module_hermite(c, &r, &a, 2, None).unwrap();
        verify_module_hermite(&mut ctx(), &r, &a, 2, &proof).unwrap();
        assert_eq!(proof.pivots, vec![0, 1]);
        assert!(module_coordinates(c, &r, &proof, &a[0]).unwrap().is_some());
        let mut bad = proof.clone();
        bad.transformation.remove(0);
        assert!(verify_module_hermite(&mut ctx(), &r, &a, 2, &bad).is_err());
    }
}

#[test]
fn saturation_and_kernel_directions() {
    let c = &mut ctx();
    let r = PolyRing::new(RationalField, "x").unwrap();
    let x = p(c, &r, &[0, 1]);
    let x2 = r.mul(c, &x, &x).unwrap();
    let input = vec![vec![x.clone()], vec![x2], vec![r.zero()]];
    let proof = module_hermite(c, &r, &input, 1, None).unwrap();
    assert_eq!(proof.pivots.len(), 1);
    assert!(module_coordinates(c, &r, &proof, &[r.one()]).unwrap().is_none());
    for v in &proof.transformation[1..] {
        let mut sum = r.zero();
        for (i, entry) in v.iter().enumerate() {
            let t = r.mul(c, entry, &input[i][0]).unwrap();
            sum = r.add(c, &sum, &t).unwrap();
        }
        assert!(sum.is_zero());
    }
}

#[test]
fn zero_rows_and_zero_columns() {
    let c = &mut ctx();
    let r = PolyRing::new(RationalField, "x").unwrap();
    assert!(module_hermite(c, &r, &vec![], 3, None).unwrap().pivots.is_empty());
    let empty = module_hermite(c, &r, &vec![vec![], vec![]], 0, None).unwrap();
    assert_eq!((empty.transformation.len(), empty.pivots.len()), (2, 0));
}
