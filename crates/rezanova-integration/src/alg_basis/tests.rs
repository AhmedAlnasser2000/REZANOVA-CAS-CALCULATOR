// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_model::{integral_model, verify_integral_model};
use crate::alg_order::tests::{ctx, poly, radical};
use crate::nf_present::present;

fn closure(c: &mut Ctx, n: usize, p: &[i64], infinity: bool) -> (IntegralModel, IntegralBasis) {
    let owner = radical(c, n, p);
    let presentation = present(c, &owner, 1).unwrap();
    let model = integral_model(c, &presentation.field, infinity).unwrap();
    verify_integral_model(c, &presentation.field, infinity, &model).unwrap();
    let proof = integral_basis(c, &model, Scope::Outside).unwrap();
    verify_integral_basis(c, &model, &proof).unwrap();
    (model, proof)
}

/// A curve y² = p(x), its finite and infinity maximal discriminants, and the rounds on each chart.
type Case = (&'static [i64], &'static [i64], &'static [i64], usize, usize);

#[test]
fn round_two_on_typescripts_three_curves() {
    let c = &mut ctx();
    // (curve, finite maximal discriminant, infinity maximal discriminant, rounds on each chart)
    let cases: [Case; 3] = [
        (&[0, 1], &[0, 4], &[0, 4], 1, 1),
        (&[0, 0, 2], &[8], &[8], 2, 2),
        (&[0, 0, 0, 1], &[0, 4], &[0, 4], 2, 2),
    ];
    for (p, finite, infinity, rf, ri) in cases {
        let (_, a) = closure(c, 2, p, false);
        assert_eq!(a.maximal.discriminant, poly(c, finite), "finite {p:?}");
        assert_eq!(a.rounds.len(), rf, "finite rounds {p:?}");
        let (_, b) = closure(c, 2, p, true);
        assert_eq!(b.maximal.discriminant, poly(c, infinity), "infinity {p:?}");
        assert_eq!(b.rounds.len(), ri, "infinity rounds {p:?}");
    }
}

#[test]
fn a_repeated_round_is_refused() {
    let c = &mut ctx();
    let (model, mut proof) = closure(c, 2, &[0, 0, 0, 1], false);
    let last = proof.rounds.last().unwrap().clone();
    proof.rounds.push(last);
    let e = verify_integral_basis(c, &model, &proof).unwrap_err();
    assert_eq!(e.reason, "incomplete terminal maximality");
}
