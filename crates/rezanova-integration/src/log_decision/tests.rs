// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::admission::{FirstField, Qx};
use crate::execution::Limits;
use crate::field::{Field, RationalField};
use crate::log_admission::build_logarithm;
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::rational_function::FractionField;
use rezanova_bigint::BigInt;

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

struct Setup {
    k: Qx,
    log: LogarithmicField,
    o: FormalDomain,
    t: FirstElement,
}

/// Q(x)(t) for t = log x.
fn setup() -> Setup {
    let k: Qx = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    let c = &mut ctx();
    let log = build_logarithm(c, &k, "t", &qx(&k, &[0, 1], &[1])).unwrap().unwrap();
    let t = log.generator(c).unwrap();
    let o = FormalDomain::new("x").unwrap();
    Setup { k, log, o, t }
}

fn f(s: &Setup) -> &FirstField {
    &s.log.field
}

fn embed(s: &Setup, e: QxElement) -> FirstElement {
    f(s).embed(&mut ctx(), e).unwrap()
}

fn decide(s: &Setup, input: &FirstElement) -> LogCandidate {
    let c = &mut ctx();
    let candidate = log_candidate(c, &s.o, &s.log, input).unwrap();
    check_log_candidate(c, &s.log, input, &candidate).unwrap();
    candidate
}

#[test]
fn elementary_integrals() {
    let s = setup();
    let c = &mut ctx();
    // ∫ log x = x·log x − x.
    let r = decide(&s, &s.t);
    assert_eq!(r.kind, LogKind::Elementary);
    let x = embed(&s, qx(&s.k, &[0, 1], &[1]));
    let xt = f(&s).mul(c, &x, &s.t).unwrap();
    assert_eq!(r.primitive.unwrap().field_part, f(&s).sub(c, &xt, &x).unwrap());
    // ∫ log x / x = (log x)²/2.
    let input = f(&s).mul(c, &s.t, &embed(&s, qx(&s.k, &[1], &[0, 1]))).unwrap();
    let r = decide(&s, &input);
    let t2 = f(&s).mul(c, &s.t, &s.t).unwrap();
    let half = embed(&s, qx(&s.k, &[1], &[2]));
    assert_eq!(r.primitive.unwrap().field_part, f(&s).mul(c, &half, &t2).unwrap());
    // ∫ 1/(x·log x) = log(log x): one log term with a residue 1.
    let xt = f(&s).mul(c, &x, &s.t).unwrap();
    let input = f(&s).inverse(c, &xt).unwrap();
    let r = decide(&s, &input);
    let p = r.primitive.unwrap();
    assert_eq!((p.terms.len(), f(&s).is_zero(&p.field_part)), (1, true));
    // ∫ 1/x = log x, from PORT1's decision, embedded.
    let r = decide(&s, &embed(&s, qx(&s.k, &[1], &[0, 1])));
    assert_eq!((r.kind, r.primitive.unwrap().terms.len()), (LogKind::Elementary, 1));
}

#[test]
fn the_two_obstructions() {
    let s = setup();
    let c = &mut ctx();
    // ∫ 1/log x is li(x): the residue x is not constant.
    let input = f(&s).inverse(c, &s.t).unwrap();
    let r = decide(&s, &input);
    assert_eq!((r.kind, r.remainder.is_none()), (LogKind::NonconstantResidue, true));
    // ∫ log x/(x + 1) is a dilogarithm: the polynomial part's top coefficient fails.
    let input = f(&s).mul(c, &s.t, &embed(&s, qx(&s.k, &[1], &[1, 1]))).unwrap();
    let r = decide(&s, &input);
    assert_eq!(r.kind, LogKind::PolynomialCoefficient);
    assert_eq!(r.remainder.unwrap().reduction.failure, Some(0));
}

#[test]
fn the_checker_rejects_tampered_candidates() {
    let s = setup();
    let c = &mut ctx();
    let good = decide(&s, &s.t);
    let mut wrong = good.clone();
    wrong.kind = LogKind::PolynomialCoefficient;
    assert!(check_log_candidate(c, &s.log, &s.t, &wrong).is_err());
    let mut wrong = good.clone();
    let p = wrong.primitive.as_mut().unwrap();
    p.field_part = f(&s).add(c, &p.field_part, &s.t).unwrap();
    assert!(check_log_candidate(c, &s.log, &s.t, &wrong).is_err());
    let mut wrong = good.clone();
    wrong.conditions.pop();
    assert!(check_log_candidate(c, &s.log, &s.t, &wrong).is_err());
    // A candidate for another integrand.
    let other = f(&s).add(c, &s.t, &f(&s).one()).unwrap();
    assert!(check_log_candidate(c, &s.log, &other, &good).is_err());
}

#[test]
fn every_outcome_verifies_without_producers() {
    let s = setup();
    let c = &mut ctx();
    // log x; 1/log x (a nonconstant residue); log(x)/x; log(x)²; log(x)/(x + 1) (a polynomial coefficient).
    let inverse = f(&s).inverse(c, &s.t).unwrap();
    let over_x = f(&s).mul(c, &s.t, &embed(&s, qx(&s.k, &[1], &[0, 1]))).unwrap();
    let square = f(&s).mul(c, &s.t, &s.t).unwrap();
    let dilog = f(&s).mul(c, &s.t, &embed(&s, qx(&s.k, &[1], &[1, 1]))).unwrap();
    let cases = alloc::vec![s.t.clone(), inverse, over_x, square, dilog];
    let decided: Vec<LogCandidate> = cases
        .iter()
        .map(|i| log_candidate(c, &s.o, &s.log, i).unwrap())
        .collect();
    assert!(decided.iter().any(|d| d.kind == LogKind::NonconstantResidue));
    assert!(decided.iter().any(|d| d.kind == LogKind::PolynomialCoefficient));
    c.forbid_producers();
    for (i, d) in cases.iter().zip(&decided) {
        verify_log_candidate(c, &s.log, i, d).unwrap();
    }
    let at = decided
        .iter()
        .position(|d| d.kind == LogKind::NonconstantResidue)
        .unwrap();
    let mut bad = decided[at].clone();
    bad.chain.as_mut().unwrap().scalar = s.k.one();
    if bad.chain != decided[at].chain {
        assert!(verify_log_candidate(c, &s.log, &cases[at], &bad).is_err());
    }
    let mut bad = decided[at].clone();
    bad.chain = None;
    assert!(verify_log_candidate(c, &s.log, &cases[at], &bad).is_err());
    // The dilogarithm's failing coefficient: its limited integration claimed solvable is refused.
    let at = decided
        .iter()
        .position(|d| d.kind == LogKind::PolynomialCoefficient)
        .unwrap();
    let mut bad = decided[at].clone();
    let step = &mut bad.remainder.as_mut().unwrap().reduction.steps[0];
    step.limited.denominator = s.k.ring.one();
    assert!(verify_log_candidate(c, &s.log, &cases[at], &bad).is_err());
}
