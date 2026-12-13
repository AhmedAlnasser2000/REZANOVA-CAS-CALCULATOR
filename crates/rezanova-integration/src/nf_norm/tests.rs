// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::RationalFunctions;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::nf_resultant::{
    direct_resultant, number_field_resultant, schoolbook, verify_number_field_resultant, verify_resultant,
};
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

fn sqrt2(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    t
}

#[test]
fn norms_over_a_quadratic_number_field() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let k = t.top();
    let r = t.ring(1, "y").unwrap();
    let a = k.generator(c).unwrap();
    let minus_a = k.neg(c, &a).unwrap();
    let below = t.ring(0, "y").unwrap();
    // N(y − √2) = y² − 2.
    let f = r.make(c, vec![minus_a, k.one()]).unwrap();
    let norm = produce_norm(c, &t, 1, &f, &mut |c, r, a, b| number_field_resultant(c, r, a, b)).unwrap();
    assert_eq!(norm.value, below.make(c, vec![q(-2), q(0), q(1)]).unwrap());
    verify_norm(c, &t, 1, &f, &norm, &mut |c, r, a, b, p| {
        verify_number_field_resultant(c, r, a, b, p)
    })
    .unwrap();
    // N(y² + √2·y + 1) = y⁴ + 1.
    let g = r.make(c, vec![k.one(), a, k.one()]).unwrap();
    let norm = produce_norm(c, &t, 1, &g, &mut |c, r, a, b| number_field_resultant(c, r, a, b)).unwrap();
    assert_eq!(norm.value, below.make(c, vec![q(1), q(0), q(0), q(0), q(1)]).unwrap());
    let mut tampered = norm.clone();
    tampered.value = below.make(c, vec![q(2), q(0), q(0), q(0), q(1)]).unwrap();
    assert!(
        verify_norm(c, &t, 1, &g, &tampered, &mut |c, r, a, b, p| {
            verify_number_field_resultant(c, r, a, b, p)
        })
        .is_err()
    );
}

#[test]
fn norms_over_an_extension_of_q_x() {
    let c = &mut ctx();
    let base = RationalFunctions::new(c).unwrap();
    let x = base.tower().generator(c, 1).unwrap();
    let minus_x = base.neg(c, &x).unwrap();
    let mut t = AlgebraicTower::new(base.clone());
    let relation = t
        .ring(0, "a")
        .unwrap()
        .make(
            c,
            vec![
                Alg::Base(minus_x.clone()),
                Alg::Base(base.zero()),
                Alg::Base(base.one()),
            ],
        )
        .unwrap();
    t.extend(c, "a", relation).unwrap();
    let k = t.top();
    let a = k.generator(c).unwrap();
    let minus_a = k.neg(c, &a).unwrap();
    let f = t.ring(1, "y").unwrap().make(c, vec![minus_a, k.one()]).unwrap();
    let norm = produce_norm(c, &t, 1, &f, &mut |c, r, a, b| direct_resultant(c, r, a, b)).unwrap();
    // N(y − √x) = y² − x.
    let expected = t
        .ring(0, "y")
        .unwrap()
        .make(
            c,
            vec![Alg::Base(minus_x), Alg::Base(base.zero()), Alg::Base(base.one())],
        )
        .unwrap();
    assert_eq!(norm.value, expected);
    verify_norm(c, &t, 1, &f, &norm, &mut |c, r, a, b, p| {
        verify_resultant(c, r, a, b, p, &mut schoolbook(r))
    })
    .unwrap();
}

#[test]
fn the_point_sequence_is_typescripts() {
    let got: Vec<BigInt> = (0..5).map(point).collect();
    assert_eq!(
        got,
        vec![
            BigInt::from(0),
            BigInt::from(1),
            BigInt::from(-1),
            BigInt::from(2),
            BigInt::from(-2)
        ]
    );
}
