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

/// A polynomial from `(coefficient, exponents)` pairs.
fn mv(c: &mut Ctx, r: &MvRing<RationalField>, terms: &[(i64, &[u64])]) -> Mv<Rational> {
    let terms = terms.iter().map(|&(k, p)| Term {
        powers: p.into(),
        coefficient: Rational::integer(BigInt::from(k)),
    });
    r.make(c, terms.collect()).unwrap()
}

#[test]
fn canonical_terms_and_arithmetic() {
    let (mut c, r) = (ctx(), MvRing::new(RationalField, 2));
    let c = &mut c;
    // y^2 + 3xy − y^2 + x → 3xy + x, in descending lexicographic order.
    let a = mv(c, &r, &[(1, &[0, 2]), (3, &[1, 1]), (-1, &[0, 2]), (1, &[1, 0])]);
    let powers: Vec<&[u64]> = a.terms().iter().map(|t| &t.powers[..]).collect();
    assert_eq!(powers, [&[1, 1][..], &[1, 0][..]]);
    let b = mv(c, &r, &[(1, &[1, 0]), (-1, &[0, 1])]);
    let ab = r.mul(c, &a, &b).unwrap();
    assert_eq!(r.exact_divide(c, &ab, &b).unwrap(), a);
    let sum = r.add(c, &ab, &b).unwrap();
    assert_eq!(r.exact_divide(c, &sum, &a).unwrap_err().code, Code::NonexactDivision);
    let back = r.sub(c, &sum, &b).unwrap();
    assert_eq!(back, ab);
    assert_eq!(
        r.make(
            c,
            [Term {
                powers: [1].into(),
                coefficient: Rational::one()
            }]
            .into()
        )
        .unwrap_err()
        .code,
        Code::InvalidInput
    );
}

#[test]
fn gcd_is_monic_and_divides() {
    let (mut c, r) = (ctx(), MvRing::new(RationalField, 3));
    let c = &mut c;
    // g = 2xy − z + 1, a = g · (x + z^2), b = g · (3y − 1): the GCD is g / 2.
    let g = mv(c, &r, &[(2, &[1, 1, 0]), (-1, &[0, 0, 1]), (1, &[0, 0, 0])]);
    let p = mv(c, &r, &[(1, &[1, 0, 0]), (1, &[0, 0, 2])]);
    let q = mv(c, &r, &[(3, &[0, 1, 0]), (-1, &[0, 0, 0])]);
    let (a, b) = (r.mul(c, &g, &p).unwrap(), r.mul(c, &g, &q).unwrap());
    let result = mv_gcd(c, &r, &a, &b).unwrap();
    assert_eq!(result.gcd, r.monic(c, &g).unwrap());
    assert_eq!(r.mul(c, &result.gcd, &result.left).unwrap(), a);
    assert_eq!(r.mul(c, &result.gcd, &result.right).unwrap(), b);
    // Coprime inputs, scalars, zero.
    let coprime = mv_gcd(c, &r, &p, &q).unwrap();
    assert_eq!(coprime.gcd, r.one());
    let five = mv(c, &r, &[(5, &[0, 0, 0])]);
    assert_eq!(mv_gcd(c, &r, &a, &five).unwrap().gcd, r.one());
    let zero = r.zero();
    let with_zero = mv_gcd(c, &r, &zero, &b).unwrap();
    assert_eq!(with_zero.gcd, r.monic(c, &b).unwrap());
    assert_eq!(
        mv_gcd(c, &r, &zero, &zero).unwrap(),
        MvGcd {
            gcd: r.zero(),
            left: r.zero(),
            right: r.zero()
        }
    );
}

#[test]
fn gcd_on_seeded_products() {
    let (mut c, r) = (ctx(), MvRing::new(RationalField, 2));
    let c = &mut c;
    let mut seed: u64 = 20_261_203;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % (1 << 32);
        seed
    };
    for _ in 0..12 {
        let mut random = |c: &mut Ctx| {
            let terms: Vec<Term<Rational>> = (0..3)
                .map(|_| Term {
                    powers: [next() % 3, next() % 3].into(),
                    coefficient: Rational::integer(BigInt::from((next() % 7) as i64 - 3)),
                })
                .collect();
            r.make(c, terms).unwrap()
        };
        let (g, p, q) = (random(c), random(c), random(c));
        if g.is_zero() || p.is_zero() || q.is_zero() {
            continue;
        }
        let (a, b) = (r.mul(c, &g, &p).unwrap(), r.mul(c, &g, &q).unwrap());
        let result = mv_gcd(c, &r, &a, &b).unwrap();
        // g divides the GCD, and the cofactors are coprime.
        r.exact_divide(c, &result.gcd, &g).unwrap();
        assert_eq!(mv_gcd(c, &r, &result.left, &result.right).unwrap().gcd, r.one());
        assert_eq!(result.gcd.terms()[0].coefficient, Rational::one());
    }
}
