// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(i64, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|&(k, p)| Term {
        powers: p.into(),
        coefficient: Rational::integer(BigInt::from(k)),
    });
    r.make(c, terms.collect()).unwrap()
}

#[test]
fn truncated_products_and_inverses() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    let a = mv(c, &r, &[(1, &[1, 0, 0]), (2, &[0, 1, 0]), (3, &[0, 1, 1])]);
    let b = mv(c, &r, &[(1, &[0, 0, 0]), (-1, &[0, 0, 1]), (5, &[2, 2, 0])]);
    let full = r.mul(c, &a, &b).unwrap();
    for sigma in 0..6 {
        assert_eq!(
            mul_trunc(c, &r, &a, &b, sigma).unwrap(),
            truncate(c, &r, &full, sigma).unwrap()
        );
    }
    // (1 + z + 2w)^{-1} to precision 5.
    let s = mv(c, &r, &[(1, &[0, 0, 0]), (1, &[0, 1, 0]), (2, &[0, 0, 1])]);
    let inv = inverse(c, &r, &s, 5).unwrap();
    assert_eq!(mul_trunc(c, &r, &s, &inv, 5).unwrap(), r.one());
    assert!(inv.terms().iter().all(|t| inner_degree(t) < 5));
    let no_constant = mv(c, &r, &[(1, &[0, 1, 0])]);
    assert_eq!(inverse(c, &r, &no_constant, 3).unwrap_err().code, Code::InvalidInput);
    assert_eq!(derivative(c, &r, &a, 2).unwrap(), mv(c, &r, &[(3, &[0, 1, 0])]));
}

#[test]
fn hensel_lifting_recovers_the_factors() {
    let (c, r) = (&mut ctx(), MvRing::new(RationalField, 3));
    let q = PolyRing::new(RationalField, "y").unwrap();
    // (x − z + w)(x^2 + 1 + z^2 w): the seeds x and x^2 + 1 lift to the factors exactly past their inner degree.
    let f1 = mv(c, &r, &[(1, &[1, 0, 0]), (-1, &[0, 1, 0]), (1, &[0, 0, 1])]);
    let f2 = mv(c, &r, &[(1, &[2, 0, 0]), (1, &[0, 0, 0]), (1, &[0, 2, 1])]);
    let target = r.mul(c, &f1, &f2).unwrap();
    let seeds = [
        q.x(c).unwrap(),
        q.make(c, [1, 0, 1].map(|v| Rational::integer(BigInt::from(v))).into())
            .unwrap(),
    ];
    let lifted = hensel(c, &r, &target, &seeds, 4).unwrap();
    assert_eq!(lifted, [f1.clone(), f2.clone()]);
    // At a lower precision the lifts agree with the factors modulo that precision.
    let low = hensel(c, &r, &target, &seeds, 2).unwrap();
    assert_eq!(low[1], truncate(c, &r, &f2, 2).unwrap());
    let product = mul_trunc(c, &r, &low[0], &low[1], 2).unwrap();
    assert_eq!(product, truncate(c, &r, &target, 2).unwrap());
    // Seeds that are not coprime are refused.
    let x = q.x(c).unwrap();
    assert_eq!(
        hensel(c, &r, &target, &[x.clone(), x], 2).unwrap_err().code,
        Code::VerificationFailed
    );
}
