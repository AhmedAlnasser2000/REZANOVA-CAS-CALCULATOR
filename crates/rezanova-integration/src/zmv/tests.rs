// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::multivariate::{MvRing, mv_gcd};
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn z(c: &mut Ctx, r: &ZRing, terms: &[(i64, &[u64])]) -> ZPoly {
    let ts = terms
        .iter()
        .map(|(k, p)| Term {
            powers: p.to_vec(),
            coefficient: BigInt::from(*k),
        })
        .collect();
    r.make(c, ts).unwrap()
}

/// The monic image over Q, for comparison with PORT1's `mv_gcd`.
fn to_q(c: &mut Ctx, r: &ZRing, p: &ZPoly) -> crate::multivariate::Mv<Rational> {
    let q = MvRing::new(RationalField, r.arity);
    let ts = p
        .terms()
        .iter()
        .map(|t| Term {
            powers: t.powers.clone(),
            coefficient: Rational::integer(t.coefficient.clone()),
        })
        .collect();
    let m = q.make(c, ts).unwrap();
    q.monic(c, &m).unwrap()
}

#[test]
fn arithmetic_and_exact_division() {
    let mut c = ctx();
    let r = ZRing::new(2);
    let (x, y) = (z(&mut c, &r, &[(1, &[1, 0])]), z(&mut c, &r, &[(1, &[0, 1])]));
    let s = r.add(&mut c, &x, &y).unwrap();
    let d = r.sub(&mut c, &x, &y).unwrap();
    let p = r.mul(&mut c, &s, &d).unwrap();
    assert_eq!(p, z(&mut c, &r, &[(1, &[2, 0]), (-1, &[0, 2])]));
    assert_eq!(r.divide(&mut c, &p, &s).unwrap(), Some(d.clone()));
    let x1 = r.add(&mut c, &x, &r.one()).unwrap();
    assert_eq!(r.divide(&mut c, &p, &x1).unwrap(), None);
    // 2x + 4y over 4: inexact over Z.
    let q = z(&mut c, &r, &[(2, &[1, 0]), (4, &[0, 1])]);
    assert_eq!(r.divide(&mut c, &q, &r.constant(BigInt::from(4))).unwrap(), None);
    let nq = r.neg(&mut c, &q).unwrap();
    let expected = z(&mut c, &r, &[(1, &[1, 0]), (2, &[0, 1])]);
    assert_eq!(r.primitive(&mut c, &nq).unwrap(), (BigInt::from(-2), expected));
}

#[test]
fn monomial_contents_and_integer_contents() {
    let mut c = ctx();
    let r = ZRing::new(2);
    let a = z(&mut c, &r, &[(6, &[2, 1])]);
    let b = z(&mut c, &r, &[(4, &[1, 3]), (8, &[2, 3])]);
    assert_eq!(zgcd(&mut c, &r, &a, &b).unwrap(), z(&mut c, &r, &[(2, &[1, 1])]));
}

#[test]
fn agrees_with_mv_gcd_on_seeded_products() {
    let mut seed = 20261205u64;
    let mut next = |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % m
    };
    let mut c = ctx();
    for arity in [1usize, 2, 3, 4] {
        let r = ZRing::new(arity);
        let q = MvRing::new(RationalField, arity);
        for _ in 0..25 {
            let mut random = |terms: usize| {
                let ts: Vec<Term<BigInt>> = (0..terms)
                    .map(|_| Term {
                        powers: (0..arity).map(|_| next(3)).collect(),
                        coefficient: BigInt::from(next(7) as i64 - 3),
                    })
                    .collect();
                ts
            };
            let (g, a1, b1) = (random(3), random(3), random(2));
            let mut cc = ctx();
            let g = r.make(&mut cc, g).unwrap();
            let (a1, b1) = (r.make(&mut cc, a1).unwrap(), r.make(&mut cc, b1).unwrap());
            let a = r.mul(&mut c, &g, &a1).unwrap();
            let b = r.mul(&mut c, &g, &b1).unwrap();
            let (qa, qb) = (to_q(&mut c, &r, &a), to_q(&mut c, &r, &b));
            if a.is_zero() || b.is_zero() {
                continue;
            }
            let expected = mv_gcd(&mut c, &q, &qa, &qb).unwrap().gcd;
            let got = zgcd(&mut c, &r, &a, &b).unwrap();
            assert_eq!(to_q(&mut c, &r, &got), expected, "arity {arity}");
            assert!(r.divide(&mut c, &a, &got).unwrap().is_some() && r.divide(&mut c, &b, &got).unwrap().is_some());
        }
    }
}

#[test]
fn forty_variables_without_recursion() {
    let mut c = ctx();
    let n = 40;
    let r = ZRing::new(n);
    let unit = |i: usize| -> Vec<u64> { (0..n).map(|j| u64::from(i == j)).collect() };
    let sum: Vec<(i64, Vec<u64>)> = (0..n).map(|i| (1, unit(i))).collect();
    let sum = r
        .make(
            &mut c,
            sum.iter()
                .map(|(k, p)| Term {
                    powers: p.clone(),
                    coefficient: BigInt::from(*k),
                })
                .collect(),
        )
        .unwrap();
    let y0 = r
        .make(
            &mut c,
            vec![Term {
                powers: unit(0),
                coefficient: BigInt::ONE,
            }],
        )
        .unwrap();
    let yn = r
        .make(
            &mut c,
            vec![Term {
                powers: unit(n - 1),
                coefficient: BigInt::ONE,
            }],
        )
        .unwrap();
    let f1 = r.add(&mut c, &y0, &r.one()).unwrap();
    let f2 = r.add(&mut c, &yn, &r.constant(BigInt::from(2))).unwrap();
    let a = r.mul(&mut c, &sum, &f1).unwrap();
    let b = r.mul(&mut c, &sum, &f2).unwrap();
    assert_eq!(zgcd(&mut c, &r, &a, &b).unwrap(), sum);
    // Coprime: the probe answers at once.
    assert_eq!(zgcd(&mut c, &r, &f1, &f2).unwrap(), r.one());
}
