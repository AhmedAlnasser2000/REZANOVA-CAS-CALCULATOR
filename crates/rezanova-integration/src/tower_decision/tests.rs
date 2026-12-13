// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::log_admission::build_logarithm;
use crate::rational::Rational;
use crate::tower_admission::{Admission, FirstLevel, admit_recursive, admit_structured};
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(log x), by G2b's first-level admission.
fn log_x(c: &mut Ctx) -> CertifiedTower {
    let q = qx().unwrap();
    let x = q.ring.make(c, vec![Rational::zero(), Rational::one()]).unwrap();
    let x = q.make(c, &x, &q.ring.one()).unwrap();
    let Ok(field) = build_logarithm(c, &q, "t1", &x).unwrap() else {
        panic!("log x is admitted")
    };
    CertifiedTower::first_level(c, FirstLevel::Logarithmic(field.admission)).unwrap()
}

/// The tower extended by e^a (structured admission).
fn exp_of(c: &mut Ctx, t: &CertifiedTower, a: Element) -> CertifiedTower {
    match admit_structured(c, t, Construction::Exponential(a)).unwrap() {
        Admission::Admitted(next, _) => next,
        Admission::Dependent(..) => panic!("admitted"),
    }
}

fn decide(c: &mut Ctx, t: &CertifiedTower, f: &Element) -> (DecisionKind, Option<ObstructionKind>) {
    let d = integrate_transcendental(c, t, f).unwrap();
    let top = d.top().unwrap();
    (top.kind, top.obstruction.as_ref().map(|o| o.kind))
}

#[test]
fn logarithmic_integrals() {
    let mut c = ctx();
    let l = log_x(&mut c);
    let t = l.tower().clone();
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // log(x)/x, log x and 1/(x·log x) (with log log x) are elementary; 1/log x is li(x), not.
    let f = t.div(&mut c, 2, &g, &x2).unwrap();
    assert_eq!(decide(&mut c, &l, &f), (DecisionKind::Elementary, None));
    assert_eq!(decide(&mut c, &l, &g), (DecisionKind::Elementary, None));
    let xg = t.mul(&mut c, 2, &x2, &g).unwrap();
    let f = t.inverse(&mut c, 2, &xg).unwrap();
    let d = integrate_transcendental(&mut c, &l, &f).unwrap();
    assert_eq!(d.top().unwrap().primitive.as_ref().unwrap().terms.len(), 1);
    let f = t.inverse(&mut c, 2, &g).unwrap();
    assert_eq!(
        decide(&mut c, &l, &f),
        (DecisionKind::NonElementary, Some(ObstructionKind::NormalResidue))
    );
    // ∫ log x reached Q(x): two levels.
    assert_eq!(integrate_transcendental(&mut c, &l, &g).unwrap().levels.len(), 2);
}

#[test]
fn exponential_integrals_and_a_parent_obstruction() {
    let mut c = ctx();
    let base = CertifiedTower::rational_functions();
    let x = base.tower().generator(&mut c, 1).unwrap();
    let e = exp_of(&mut c, &base, x.clone());
    let t = e.tower().clone();
    let theta = t.generator(&mut c, 2).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // x·e^x is elementary; e^x/x is Ei, not.
    let f = t.mul(&mut c, 2, &x2, &theta).unwrap();
    assert_eq!(decide(&mut c, &e, &f), (DecisionKind::Elementary, None));
    let f = t.div(&mut c, 2, &theta, &x2).unwrap();
    assert_eq!(
        decide(&mut c, &e, &f),
        (DecisionKind::NonElementary, Some(ObstructionKind::ExponentialComponent))
    );
    // e^(x^2) is erf-like, not elementary.
    let xx = base.tower().mul(&mut c, 1, &x, &x).unwrap();
    let e2 = exp_of(&mut c, &base, xx);
    let g = e2.tower().generator(&mut c, 2).unwrap();
    assert_eq!(decide(&mut c, &e2, &g).0, DecisionKind::NonElementary);
    // Over Q(x)(log x)(e^x), 1/log x is the remainder below: a parent-decision obstruction.
    let l = log_x(&mut c);
    let lx = l.tower().generator(&mut c, 1).unwrap();
    let lx = l.tower().embed(&mut c, 1, 2, &lx).unwrap();
    let le = exp_of(&mut c, &l, lx);
    let t = le.tower().clone();
    let g = t.generator(&mut c, 2).unwrap();
    let inv = t.inverse(&mut c, 2, &g).unwrap();
    let f = t.embed(&mut c, 2, 3, &inv).unwrap();
    let d = integrate_transcendental(&mut c, &le, &f).unwrap();
    assert_eq!(
        d.top().unwrap().obstruction.as_ref().unwrap().kind,
        ObstructionKind::ParentDecision
    );
    assert_eq!(
        d.levels[1].obstruction.as_ref().unwrap().kind,
        ObstructionKind::NormalResidue
    );
}

#[test]
fn a_tower_with_an_integrand_level_is_unsupported() {
    let mut c = ctx();
    let base = CertifiedTower::rational_functions();
    let x = base.tower().generator(&mut c, 1).unwrap();
    let inv = base.tower().inverse(&mut c, 1, &x).unwrap();
    let two = base
        .tower()
        .rational(&mut c, 1, &Rational::integer(BigInt::from(2)))
        .unwrap();
    let integrand = base.tower().mul(&mut c, 1, &two, &inv).unwrap();
    let Admission::Admitted(p, _) = admit_recursive(&mut c, &base, Construction::Primitive(integrand)).unwrap() else {
        panic!("2/x has no primitive in Q(x)")
    };
    let g = p.tower().generator(&mut c, 2).unwrap();
    // TypeScript's `UnsupportedTranscendentalTower` is a domain mismatch (found by G6's records).
    assert_eq!(
        integrate_transcendental(&mut c, &p, &g).unwrap_err().code,
        Code::DomainMismatch
    );
}
