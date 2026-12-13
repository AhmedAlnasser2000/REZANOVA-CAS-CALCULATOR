// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::log_admission::build_logarithm;
use crate::tower_admission::{Admission, Construction, FirstLevel, admit_structured};
use crate::tower_decision::integrate_transcendental;
use crate::tower_relations::qx;
use alloc::vec;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// Q(x)(log x).
fn log_x(c: &mut Ctx) -> CertifiedTower {
    let q = qx().unwrap();
    let x = q.ring.make(c, vec![Rational::zero(), Rational::one()]).unwrap();
    let x = q.make(c, &x, &q.ring.one()).unwrap();
    let Ok(field) = build_logarithm(c, &q, "t1", &x).unwrap() else {
        panic!("log x is admitted")
    };
    CertifiedTower::first_level(c, FirstLevel::Logarithmic(field.admission)).unwrap()
}

fn exp_of(c: &mut Ctx, t: &CertifiedTower, a: Element) -> CertifiedTower {
    match admit_structured(c, t, Construction::Exponential(a)).unwrap() {
        Admission::Admitted(next, _) => next,
        Admission::Dependent(..) => panic!("admitted"),
    }
}

/// (tower, integrand) pairs covering every outcome.
fn cases(c: &mut Ctx) -> Vec<(CertifiedTower, Element)> {
    let mut out = Vec::new();
    let l = log_x(c);
    let t = l.tower().clone();
    let g = t.generator(c, 2).unwrap();
    let x = t.generator(c, 1).unwrap();
    let x2 = t.embed(c, 1, 2, &x).unwrap();
    let xg = t.mul(c, 2, &x2, &g).unwrap();
    // log(x)/x, log x, 1/(x·log x): elementary; 1/log x: normal residue; log(x)^2: elementary; x: rational.
    for f in [
        t.div(c, 2, &g, &x2).unwrap(),
        g.clone(),
        t.inverse(c, 2, &xg).unwrap(),
        t.inverse(c, 2, &g).unwrap(),
        t.mul(c, 2, &g, &g).unwrap(),
        x2.clone(),
    ] {
        out.push((l.clone(), f));
    }
    let base = CertifiedTower::rational_functions();
    let bx = base.tower().generator(c, 1).unwrap();
    let e = exp_of(c, &base, bx.clone());
    let et = e.tower().clone();
    let theta = et.generator(c, 2).unwrap();
    let ex = et.embed(c, 1, 2, &bx).unwrap();
    // x·e^x: elementary; e^x/x: exponential component.
    out.push((e.clone(), et.mul(c, 2, &ex, &theta).unwrap()));
    out.push((e.clone(), et.div(c, 2, &theta, &ex).unwrap()));
    // 1/log x under e^x: a parent decision; log(x)/x under e^x: elementary through the parent.
    let lx = l.tower().generator(c, 1).unwrap();
    let lx = l.tower().embed(c, 1, 2, &lx).unwrap();
    let le = exp_of(c, &l, lx);
    let lt = le.tower().clone();
    let lg = lt.generator(c, 2).unwrap();
    let inv = lt.inverse(c, 2, &lg).unwrap();
    out.push((le.clone(), lt.embed(c, 2, 3, &inv).unwrap()));
    let lxx = lt.embed(c, 1, 2, &x).unwrap();
    let ratio = lt.div(c, 2, &lg, &lxx).unwrap();
    out.push((le, lt.embed(c, 2, 3, &ratio).unwrap()));
    out
}

#[test]
fn decisions_and_compact_proofs_verify_without_producers() {
    let mut c = ctx();
    let mut decided = Vec::new();
    for (tower, f) in cases(&mut c) {
        let d = integrate_transcendental(&mut c, &tower, &f).unwrap();
        let compact = if d.top().unwrap().kind == DecisionKind::Elementary {
            (Some(compact_elementary(&mut c, &tower, &d).unwrap()), None)
        } else {
            (None, Some(compact_negative(&mut c, &tower, &d).unwrap()))
        };
        decided.push((tower, f, d, compact));
    }
    let kinds: Vec<DecisionKind> = decided.iter().map(|x| x.2.top().unwrap().kind).collect();
    assert!(kinds.contains(&DecisionKind::Elementary) && kinds.contains(&DecisionKind::NonElementary));
    c.forbid_producers();
    for (tower, f, d, (elementary, negative)) in &decided {
        verify_transcendental_decision(&mut c, tower, f, d).unwrap();
        if let Some(e) = elementary {
            verify_compact_elementary(&mut c, tower, f, e).unwrap();
        }
        if let Some(n) = negative {
            verify_transcendental_decision(&mut c, tower, f, n).unwrap();
        }
    }
    let (tower, f, ..) = &decided[0];
    assert!(integrate_transcendental(&mut c, tower, f).is_err());
}

#[test]
fn tampered_decisions_are_refused() {
    let mut c = ctx();
    let all = cases(&mut c);
    let decided: Vec<_> = all
        .iter()
        .map(|(t, f)| integrate_transcendental(&mut c, t, f).unwrap())
        .collect();
    c.forbid_producers();
    let refuse = |c: &mut Ctx, i: usize, change: &dyn Fn(&mut TranscendentalDecision)| {
        let mut bad = decided[i].clone();
        change(&mut bad);
        verify_transcendental_decision(c, &all[i].0, &all[i].1, &bad).is_err()
    };
    // An elementary answer's derivative, a claimed obstruction, a residue certificate, a Laurent correction, a parent.
    let two = all[0]
        .0
        .tower()
        .rational(&mut c, 2, &Rational::integer(rezanova_bigint::BigInt::from(2)))
        .unwrap();
    assert!(refuse(&mut c, 0, &|d| d.levels[0]
        .evidence
        .primitive
        .as_mut()
        .unwrap()
        .derivative = two.clone()));
    assert!(refuse(&mut c, 0, &|d| d.levels[0].kind = DecisionKind::NonElementary));
    // The chain of 1/log x is empty (A − z·D′ has degree 0 in t); its scalar and witness derivative carry the claim.
    let one = all[3].0.tower().one(1);
    assert!(refuse(&mut c, 3, &|d| d.levels[0]
        .evidence
        .chain
        .as_mut()
        .unwrap()
        .scalar = one.clone()));
    let zero = all[3].0.tower().zero(1);
    assert!(refuse(&mut c, 3, &|d| {
        let chain = d.levels[0].evidence.chain.as_mut().unwrap();
        let last = chain.coefficients.len() - 1;
        chain.coefficients[last].derivative = zero.clone();
    }));
    assert!(refuse(&mut c, 3, &|d| d.levels[0]
        .obstruction
        .as_mut()
        .unwrap()
        .index = Some(7)));
    assert!(refuse(&mut c, 6, &|d| {
        let l = d.levels[0].laurent.as_mut().unwrap();
        l.steps[0].correction = Some(l.remainder.clone());
    }));
    assert!(refuse(&mut c, 8, &|d| {
        d.levels.pop();
    }));
    let one2 = all[0].0.tower().one(2);
    assert!(refuse(&mut c, 0, &|d| d.levels[0].input = one2.clone()));
}
