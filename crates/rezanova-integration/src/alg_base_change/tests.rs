// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use crate::alg_residue::residue_algebra;
use crate::field::RationalField;
use rezanova_bigint::BigInt;

fn gaussian(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let one = Alg::Base(Rational::one());
    let zero = Alg::Base(Rational::zero());
    let relation = t
        .ring(0, "gamma")
        .unwrap()
        .make(c, alloc::vec![one.clone(), zero, one])
        .unwrap();
    t.extend(c, "gamma", relation).unwrap();
    t
}

#[test]
fn y2_x3_minus_x_from_q_to_q_i() {
    let c = &mut ctx();
    // y² = x³ − x over Q, moved to Q(i).
    let t = tower(c, &[&[0, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let qi = gaussian(c);
    let image = qi.top().one();
    let change = base_change(c, &s, &curve, &qi, &image).unwrap();
    verify_base_change(c, &s, &curve, &qi, &image, &change).unwrap();
    // A forged image of K's generators is refused.
    let mut forged = change.clone();
    forged.basis_images.swap(0, 1);
    assert!(verify_base_change(c, &s, &curve, &qi, &image, &forged).is_err());
    // Over Q, x² + 1 has two places of degree two; over Q(i), x − i has two of degree one.
    let r = &s.scalar.ring;
    let one = s.c.one();
    let p = r.make(c, alloc::vec![one.clone(), s.c.zero(), one]).unwrap();
    let a = residue_algebra(c, &s, &curve.finite, &p).unwrap();
    assert_eq!(
        a.factorization
            .factors
            .iter()
            .map(|(q, m)| (q.degree(), *m))
            .collect::<Vec<_>>(),
        [(1, 1), (1, 1)]
    );
    let target = change.setting(Scope::Outside).unwrap();
    let i = target.c.generator(c).unwrap();
    let minus_i = target.c.neg(c, &i).unwrap();
    let q = target
        .scalar
        .ring
        .make(c, alloc::vec![minus_i, target.c.one()])
        .unwrap();
    let b = residue_algebra(c, &target, &change.finite, &q).unwrap();
    assert_eq!(
        b.factorization
            .factors
            .iter()
            .map(|(q, m)| (q.degree(), *m))
            .collect::<Vec<_>>(),
        [(1, 1), (1, 1)]
    );
    let _ = BigInt::from(0u64);
}
