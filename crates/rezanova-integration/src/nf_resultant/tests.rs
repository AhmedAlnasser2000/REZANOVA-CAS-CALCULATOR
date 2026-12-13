// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::field::RationalField;
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 44,
        allocation: 1 << 44,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

/// The Sylvester determinant by cofactor expansion over the field (small matrices only), as an independent reference.
fn sylvester(c: &mut Ctx, r: &NumberFieldRing<'_>, a: &Poly<Alg<Rational>>, b: &Poly<Alg<Rational>>) -> Alg<Rational> {
    let k = r.base;
    let (m, n) = (a.degree() as usize, b.degree() as usize);
    let size = m + n;
    let mut rows = Vec::new();
    for (p, count) in [(a, n), (b, m)] {
        for shift in 0..count {
            let mut row = vec![k.zero(); size];
            for (i, coefficient) in p.coefficients().iter().enumerate() {
                row[size - 1 - (i + shift)] = coefficient.clone();
            }
            rows.push(row);
        }
    }
    det(c, &k, rows)
}

fn det(
    c: &mut Ctx,
    k: &crate::algebraic::AlgebraicField<'_, RationalField>,
    rows: Vec<Vec<Alg<Rational>>>,
) -> Alg<Rational> {
    let n = rows.len();
    if n == 1 {
        return rows[0][0].clone();
    }
    let mut total = k.zero();
    for j in 0..n {
        if k.is_zero(&rows[0][j]) {
            continue;
        }
        let minor: Vec<Vec<_>> = rows[1..]
            .iter()
            .map(|row| [&row[..j], &row[j + 1..]].concat())
            .collect();
        let sub = det(c, k, minor);
        let term = k.mul(c, &rows[0][j], &sub).unwrap();
        total = if j % 2 == 0 {
            k.add(c, &total, &term).unwrap()
        } else {
            k.sub(c, &total, &term).unwrap()
        };
    }
    total
}

fn checked(
    c: &mut Ctx,
    r: &NumberFieldRing<'_>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> NumberFieldResultant {
    let proof = number_field_resultant(c, r, a, b).unwrap();
    assert_eq!(proof.resultant, sylvester(c, r, a, b));
    proof
}

#[test]
fn resultants_over_q_match_the_sylvester_determinant() {
    let c = &mut ctx();
    let t = AlgebraicTower::new(RationalField);
    let r = t.ring(0, "x").unwrap();
    let a = r.make(c, vec![q(3), q(-1), q(0), q(2)]).unwrap();
    let b = r.make(c, vec![q(-5), q(4), q(7)]).unwrap();
    checked(c, &r, &a, &b);
    checked(c, &r, &b, &a);
    // A common factor (x − 1): the resultant is zero.
    let f = r.make(c, vec![q(-1), q(1)]).unwrap();
    let fa = r.mul(c, &f, &a).unwrap();
    let fb = r.mul(c, &f, &b).unwrap();
    assert_eq!(checked(c, &r, &fa, &fb).resultant, q(0));
}

#[test]
fn resultants_over_a_quadratic_field() {
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    let k = t.top();
    let r = t.ring(1, "x").unwrap();
    let s = k.generator(c).unwrap();
    let e = |c: &mut Ctx, n: i64| k.of_integer(c, &BigInt::from(n)).unwrap();
    let two_s = k.add(c, &s, &s).unwrap();
    let (three, minus_one, five) = (e(c, 3), e(c, -1), e(c, 5));
    let a = r
        .make(c, vec![s.clone(), three, minus_one.clone(), five.clone()])
        .unwrap();
    let b = r.make(c, vec![two_s, minus_one, five]).unwrap();
    checked(c, &r, &a, &b);
}

#[test]
fn boundary_cases_and_tampering() {
    let c = &mut ctx();
    let t = AlgebraicTower::new(RationalField);
    let r = t.ring(0, "x").unwrap();
    let a = r.make(c, vec![q(1), q(2), q(3)]).unwrap();
    let constant = r.make(c, vec![q(5)]).unwrap();
    let both = number_field_resultant(c, &r, &a, &constant).unwrap();
    assert_eq!(
        (both.resultant.clone(), both.proof.clone()),
        (q(25), ResultantProof::Boundary)
    );
    assert_eq!(number_field_resultant(c, &r, &r.zero(), &a).unwrap().resultant, q(0));
    let b = r.make(c, vec![q(-4), q(1)]).unwrap();
    let mut proof = number_field_resultant(c, &r, &a, &b).unwrap();
    proof.resultant = q(1);
    assert_eq!(
        verify_number_field_resultant(c, &r, &a, &b, &proof).unwrap_err().reason,
        "exact resultant value"
    );
}
