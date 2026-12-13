// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::admission::Qx;
use crate::execution::Limits;
use crate::field::{Field, RationalField};
use crate::log_admission::build_logarithm;
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::rational_function::FractionField;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn qx(k: &Qx, n: &[i64], d: &[i64]) -> QxElement {
    let c = &mut ctx();
    let p = |c: &mut Ctx, v: &[i64]| {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, n), p(c, d));
    k.make(c, &n, &d).unwrap()
}

/// Q(x)(t) for t = log x, and the polynomial Σ cs_i·t^i.
fn setup() -> (Qx, FirstField) {
    let k: Qx = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    let x = qx(&k, &[0, 1], &[1]);
    let log = build_logarithm(&mut ctx(), &k, "t", &x).unwrap().unwrap();
    (k, log.field)
}

fn poly(f: &FirstField, cs: Vec<QxElement>) -> FirstElement {
    let c = &mut ctx();
    let p = f.ring().make(c, cs).unwrap();
    f.make(c, &p, &f.ring().one()).unwrap()
}

#[test]
fn integrates_powers_of_the_logarithm() {
    let (k, f) = setup();
    let c = &mut ctx();
    // ∫ log x = x·log x − x: the step corrects by x·t and leaves −1.
    let input = poly(&f, alloc::vec![k.zero(), k.one()]);
    let r = reduce_polynomial(c, &f, &input).unwrap();
    assert_eq!((r.steps.len(), r.failure), (1, None));
    assert_eq!(r.field_part, poly(&f, alloc::vec![k.zero(), qx(&k, &[0, 1], &[1])]));
    assert_eq!(r.remainder, Some(qx(&k, &[-1], &[1])));
    check_polynomial(c, &f, &r).unwrap();
    // ∫ log x / x = (log x)²/2: c = −1 keeps the top constant, and nothing remains.
    let input = poly(&f, alloc::vec![k.zero(), qx(&k, &[1], &[0, 1])]);
    let r = reduce_polynomial(c, &f, &input).unwrap();
    assert_eq!(
        r.field_part,
        poly(&f, alloc::vec![k.zero(), k.zero(), qx(&k, &[1], &[2])])
    );
    assert_eq!(r.remainder, Some(k.zero()));
    check_polynomial(c, &f, &r).unwrap();
    // ∫ x·(log x)²: two steps.
    let input = poly(&f, alloc::vec![k.zero(), k.zero(), qx(&k, &[0, 1], &[1])]);
    let r = reduce_polynomial(c, &f, &input).unwrap();
    assert_eq!(r.steps.len(), 2);
    check_polynomial(c, &f, &r).unwrap();
}

#[test]
fn a_dilogarithm_is_the_obstruction() {
    let (k, f) = setup();
    let c = &mut ctx();
    // log x / (x + 1): 1/(x + 1) + c/x has no antiderivative in Q(x) for any c.
    let input = poly(&f, alloc::vec![k.zero(), qx(&k, &[1], &[1, 1])]);
    let r = reduce_polynomial(c, &f, &input).unwrap();
    assert_eq!((r.steps.len(), r.failure, r.remainder.is_none()), (1, Some(0), true));
    check_polynomial(c, &f, &r).unwrap();
    // A failure claimed for a step that succeeds is refused, and so is a tampered correction.
    let ok = reduce_polynomial(c, &f, &poly(&f, alloc::vec![k.zero(), k.one()])).unwrap();
    let mut wrong = ok.clone();
    wrong.steps[0].correction = None;
    wrong.steps[0].next = None;
    (wrong.failure, wrong.remainder) = (Some(0), None);
    assert!(check_polynomial(c, &f, &wrong).is_err());
    let mut wrong = ok.clone();
    wrong.remainder = Some(k.zero());
    assert!(check_polynomial(c, &f, &wrong).is_err());
}

#[test]
fn polynomials_only() {
    let (k, f) = setup();
    let c = &mut ctx();
    let t = f.generator(c).unwrap();
    let inverse = f.inverse(c, &t).unwrap();
    assert_eq!(
        reduce_polynomial(c, &f, &inverse).unwrap_err().code,
        Code::VerificationFailed
    );
    let exponential = crate::differential::Monomial::exponential(k.clone(), "t", k.one()).unwrap();
    assert_eq!(
        reduce_polynomial(c, &exponential, &t).unwrap_err().code,
        Code::DomainMismatch
    );
}
