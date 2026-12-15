// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L37 tests: certificates for both charts of several curves, including the outside review's example where one
//! block's residue ranks differ (y⁴ − 2xy² + 2x² − x: rank 1 modulo x, 2 modulo x − 1), and forged copies refused.

use super::*;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;

/// Certifies and checks both charts; returns the finite chart's block count and certificate.
fn both_charts(relation: &[&[i64]]) -> (usize, usize) {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let mut counts = [0usize; 2];
    for (i, order) in [&curve.finite, &curve.infinity].into_iter().enumerate() {
        let proof = certify_maximality(c, &s, order).unwrap();
        verify_maximality(c, &s, order, &proof).unwrap();
        counts[i] = proof.blocks.len();
        // A forged left inverse or radical is refused.
        if let Some(b) = proof.blocks.first() {
            let mut forged = proof.clone();
            forged.blocks[0].left_inverse[0][0] = s.chart_of(order.infinity).ring.zero();
            forged.blocks[0].left_inverse[0][1] = s.chart_of(order.infinity).ring.zero();
            let lost = forged.blocks[0].left_inverse != b.left_inverse;
            assert!(!lost || verify_maximality(c, &s, order, &forged).is_err());
            let mut forged = proof.clone();
            forged.blocks.pop();
            assert!(verify_maximality(c, &s, order, &forged).is_err());
        }
    }
    (counts[0], counts[1])
}

#[test]
fn review_example_splits_its_block() {
    // y⁴ − 2xy² + 2x² − x: disc 256x³(x − 1)²(2x − 1), the power basis maximal.
    let (finite, _) = both_charts(&[&[0, -1, 2], &[], &[0, -2], &[], &[1]]);
    assert_eq!(finite, 2);
}

#[test]
fn elliptic_and_singular_models() {
    // y² = x³ + 1: squarefree discriminant at the finite chart; at infinity disc(O_∞) = u (one ramified place).
    assert_eq!(both_charts(&[&[-1, 0, 0, -1], &[], &[1]]), (0, 0));
    // y² = x²(x + 1) (a node at 0): G8's maximal order holds y/x, its discriminant 4(x + 1) is squarefree.
    assert_eq!(both_charts(&[&[0, 0, -1, -1], &[], &[1]]).0, 0);
    // y³ = x² (a cusp) and y⁴ = x³ + x: totally ramified places, repeated primes in the discriminants.
    let cusp = both_charts(&[&[0, 0, -1], &[], &[], &[1]]);
    let quartic = both_charts(&[&[0, -1, 0, -1], &[], &[], &[], &[1]]);
    assert!(cusp.0 + cusp.1 + quartic.0 + quartic.1 >= 1, "{cusp:?} {quartic:?}");
}
