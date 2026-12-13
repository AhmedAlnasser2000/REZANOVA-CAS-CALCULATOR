// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::{Field, RationalField};
use crate::poly::PolyRing;
use crate::rational_function::FractionField;

fn setup() -> (Ctx, Qx) {
    (
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        }),
        FractionField::new(PolyRing::new(RationalField, "x").unwrap()),
    )
}

/// An element of Q(x), built with its own context so it can sit inside other calls.
fn qx(k: &Qx, n: &[i64], d: &[i64]) -> QxElement {
    let c = &mut Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    });
    let p = |c: &mut Ctx, v: &[i64]| {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, n), p(c, d));
    k.make(c, &n, &d).unwrap()
}

fn admit(c: &mut Ctx, k: &Qx, a: &QxElement) -> LogarithmicField {
    build_logarithm(c, k, "t", a).unwrap().unwrap()
}

#[test]
fn witnesses_and_rules() {
    let (mut c, k) = setup();
    // log x: the zero of x, residue +1; t′ = 1/x.
    let log = admit(&mut c, &k, &qx(&k, &[0, 1], &[1]));
    assert_eq!(log.admission.side, ResidueSide::Numerator);
    assert_eq!(log.admission.residue, BigInt::from(1u64));
    assert_eq!(log.field.rule, Rule::Logarithmic(qx(&k, &[1], &[0, 1])));
    // log(3/x²): the numerator is constant, so the witness is the double pole, residue −2; t′ = −2/x.
    let log = admit(&mut c, &k, &qx(&k, &[3], &[0, 0, 1]));
    assert_eq!(log.admission.side, ResidueSide::Denominator);
    assert_eq!(log.admission.residue, BigInt::from(-2i64));
    assert_eq!(log.field.rule, Rule::Logarithmic(qx(&k, &[-2], &[0, 1])));
    assert_eq!(log.field.log_derivative().unwrap(), &qx(&k, &[-2], &[0, 1]));
    assert!(log.field.rate().is_err() && !log.field.is_exponential());
    // log((x−1)²·(x+2)/(x²+1)): the numerator's first square-free component is x + 2, of multiplicity 1.
    let num = [2, -3, 0, 1]; // (x − 1)²·(x + 2) = x³ − 3x + 2
    let log = admit(&mut c, &k, &qx(&k, &num, &[1, 0, 1]));
    assert_eq!(log.admission.residue, BigInt::from(1u64));
    assert_eq!(
        log.admission.conditions[1],
        qx(&k, &[1, 0, 1], &[1]).numerator().clone()
    );
}

#[test]
fn constants_are_refused_and_zero_is_invalid() {
    let (mut c, k) = setup();
    assert_eq!(
        build_logarithm(&mut c, &k, "t", &qx(&k, &[5], &[1])).unwrap(),
        Err(Refused::ConstantExtension)
    );
    assert_eq!(
        build_logarithm(&mut c, &k, "t", &qx(&k, &[], &[1])).unwrap_err().code,
        Code::InvalidInput
    );
}

#[test]
fn the_derivation_differentiates_powers_of_the_logarithm() {
    let (mut c, k) = setup();
    let log = admit(&mut c, &k, &qx(&k, &[0, 1], &[1]));
    let f = &log.field;
    let t = log.generator(&mut c).unwrap();
    // D(t²) = 2t/x and D(x·t) = t + 1.
    let t2 = f.mul(&mut c, &t, &t).unwrap();
    let two_over_x = f.embed(&mut c, qx(&k, &[2], &[0, 1])).unwrap();
    let expected = f.mul(&mut c, &two_over_x, &t).unwrap();
    assert_eq!(f.derive(&mut c, &t2).unwrap(), expected);
    let x = f.embed(&mut c, qx(&k, &[0, 1], &[1])).unwrap();
    let xt = f.mul(&mut c, &x, &t).unwrap();
    let one = f.one();
    assert_eq!(f.derive(&mut c, &xt).unwrap(), f.add(&mut c, &t, &one).unwrap());
    // D(1/t) = −1/(x·t²).
    let inverse = f.inverse(&mut c, &t).unwrap();
    let xt2 = f.mul(&mut c, &x, &t2).unwrap();
    let minus = f.inverse(&mut c, &xt2).unwrap();
    assert_eq!(f.derive(&mut c, &inverse).unwrap(), f.neg(&mut c, &minus).unwrap());
}

#[test]
fn the_checker_rejects_tampered_admissions() {
    let (mut c, k) = setup();
    let log = admit(&mut c, &k, &qx(&k, &[0, 0, 1], &[1, 1]));
    check_logarithm(&mut c, &k, &log.field, &log.admission).unwrap();
    let mut wrong = log.admission.clone();
    wrong.residue = BigInt::from(1u64);
    assert!(check_logarithm(&mut c, &k, &log.field, &wrong).is_err());
    let mut wrong = log.admission.clone();
    wrong.side = ResidueSide::Denominator;
    assert!(check_logarithm(&mut c, &k, &log.field, &wrong).is_err());
    let mut wrong = log.admission.clone();
    wrong.conditions.swap(0, 1);
    assert!(check_logarithm(&mut c, &k, &log.field, &wrong).is_err());
    let other = Monomial::logarithmic(k.clone(), "t", qx(&k, &[1], &[0, 1])).unwrap();
    assert!(check_logarithm(&mut c, &k, &other, &log.admission).is_err());
    let exponential = Monomial::exponential(k.clone(), "t", log.admission.derivative.clone()).unwrap();
    assert!(check_logarithm(&mut c, &k, &exponential, &log.admission).is_err());
}
