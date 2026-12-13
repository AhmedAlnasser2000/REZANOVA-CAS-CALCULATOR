// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::Ring;
use crate::log_admission::build_logarithm;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64) -> Element {
    t.rational(c, h, &Rational::integer(BigInt::from(n))).unwrap()
}

/// Q(x)(log x), by G2b's first-level admission.
fn log_x(c: &mut Ctx) -> CertifiedTower {
    let q = qx().unwrap();
    let x = q.ring.make(c, alloc::vec![Rational::zero(), Rational::one()]).unwrap();
    let x = q.make(c, &x, &q.ring.one()).unwrap();
    let Ok(field) = build_logarithm(c, &q, "t", &x).unwrap() else {
        panic!("log x is admitted")
    };
    CertifiedTower::first_level(c, FirstLevel::Logarithmic(field.admission)).unwrap()
}

#[test]
fn recursive_admission_admits_or_finds_the_invariant() {
    let mut c = ctx();
    let base = CertifiedTower::rational_functions();
    let t = base.tower().clone();
    let x = t.generator(&mut c, 1).unwrap();
    let inv = t.inverse(&mut c, 1, &x).unwrap();
    // t′ = 1/x is admitted (log x); t′ = 2x is not (t − x^2 is constant).
    assert!(matches!(
        admit_recursive(&mut c, &base, Construction::Primitive(inv.clone())).unwrap(),
        Admission::Admitted(..)
    ));
    let two_x = t.add(&mut c, 1, &x, &x).unwrap();
    let Admission::Dependent(_, Invariant::Additive { representative, .. }) =
        admit_recursive(&mut c, &base, Construction::Primitive(two_x)).unwrap()
    else {
        panic!("x^2 is a primitive of 2x")
    };
    assert_eq!(representative, t.mul(&mut c, 1, &x, &x).unwrap());
    // t′/t = 1 is admitted (e^x); t′/t = 1/x is not (t/x is constant).
    let one = t.one(1);
    let Admission::Admitted(e, _) = admit_recursive(&mut c, &base, Construction::Hyperexponential(one)).unwrap() else {
        panic!("e^x is admitted")
    };
    assert_eq!(e.height(), 2);
    let Admission::Dependent(_, Invariant::Multiplicative { index, factors, .. }) =
        admit_recursive(&mut c, &base, Construction::Hyperexponential(inv)).unwrap()
    else {
        panic!("x is e^(log x)")
    };
    assert_eq!((index, factors), (BigInt::ONE, alloc::vec![x]));
    // log(log x) over Q(x)(log x) is admitted.
    let l = log_x(&mut c);
    let g = l.tower().generator(&mut c, 2).unwrap();
    let Admission::Admitted(ll, _) = admit_recursive(&mut c, &l, Construction::Logarithm(g)).unwrap() else {
        panic!("log log x is admitted")
    };
    ll.check(&mut c).unwrap();
}

#[test]
fn the_structure_theorem_and_a_tampered_tower() {
    let mut c = ctx();
    let l = log_x(&mut c);
    let t = l.tower().clone();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    // log(x^2) = 2·log x: dependent, with representative 2t.
    let square = t.mul(&mut c, 2, &x2, &x2).unwrap();
    let Admission::Dependent(_, Invariant::Additive { representative, .. }) =
        admit_structured(&mut c, &l, Construction::Logarithm(square)).unwrap()
    else {
        panic!("log(x^2) is 2 log x")
    };
    let two = k(&mut c, &t, 2, 2);
    assert_eq!(representative, t.mul(&mut c, 2, &two, &g).unwrap());
    // e^(log x) = x: dependent; e^x: admitted.
    assert!(matches!(
        admit_structured(&mut c, &l, Construction::Exponential(g.clone())).unwrap(),
        Admission::Dependent(_, Invariant::Multiplicative { .. })
    ));
    let Admission::Admitted(le, _) = admit_structured(&mut c, &l, Construction::Exponential(x2)).unwrap() else {
        panic!("e^x is admitted over Q(x)(log x)")
    };
    le.check(&mut c).unwrap();
    // A primitive level breaks the structure theorem's tagged chain.
    let inv = t.inverse(&mut c, 2, &g).unwrap();
    let Admission::Admitted(p, _) = admit_recursive(&mut c, &l, Construction::Primitive(inv)).unwrap() else {
        panic!("1/log x has no primitive in Q(x)(log x)")
    };
    let top = p.tower().generator(&mut c, 3).unwrap();
    assert!(admit_structured(&mut c, &p, Construction::Exponential(top)).is_err());
    // A tampered tower does not check.
    let mut bad = le.clone();
    bad.tower.levels[1].rule = k(&mut c, &t, 2, 2);
    assert!(bad.check(&mut c).is_err());
}

#[test]
fn admissions_and_towers_verify_without_producers() {
    let mut c = ctx();
    let base = CertifiedTower::rational_functions();
    let t = base.tower().clone();
    let x = t.generator(&mut c, 1).unwrap();
    let inv = t.inverse(&mut c, 1, &x).unwrap();
    let two_x = t.add(&mut c, 1, &x, &x).unwrap();
    let one = t.one(1);
    let mut recursive = Vec::new();
    for construction in [
        Construction::Primitive(inv.clone()),
        Construction::Primitive(two_x),
        Construction::Hyperexponential(one),
        Construction::Hyperexponential(inv.clone()),
    ] {
        let e = match admit_recursive(&mut c, &base, construction.clone()).unwrap() {
            Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
        };
        recursive.push((construction, e));
    }
    let l = log_x(&mut c);
    let lt = l.tower().clone();
    let x2 = lt.embed(&mut c, 1, 2, &x).unwrap();
    let g = lt.generator(&mut c, 2).unwrap();
    let square = lt.mul(&mut c, 2, &x2, &x2).unwrap();
    let mut structured = Vec::new();
    for construction in [
        Construction::Logarithm(square),
        Construction::Exponential(g.clone()),
        Construction::Exponential(x2.clone()),
    ] {
        let e = match admit_structured(&mut c, &l, construction.clone()).unwrap() {
            Admission::Admitted(_, e) | Admission::Dependent(e, _) => e,
        };
        structured.push((construction, e));
    }
    let Admission::Admitted(ll, _) = admit_recursive(&mut c, &l, Construction::Logarithm(g.clone())).unwrap() else {
        panic!("log log x is admitted")
    };
    let Admission::Admitted(le, _) = admit_structured(&mut c, &l, Construction::Exponential(x2)).unwrap() else {
        panic!("e^x is admitted over Q(x)(log x)")
    };
    let gi = lt.inverse(&mut c, 2, &g).unwrap();
    let Admission::Admitted(li, _) = admit_recursive(&mut c, &l, Construction::Primitive(gi)).unwrap() else {
        panic!("li is admitted")
    };
    c.forbid_producers();
    for (construction, e) in &recursive {
        verify_recursive_admission(&mut c, &base, construction, e).unwrap();
    }
    for (construction, e) in &structured {
        verify_structured_admission(&mut c, &l, construction, e).unwrap();
    }
    for tower in [&l, &ll, &le, &li] {
        tower.verify(&mut c).unwrap();
    }
    assert!(ll.check(&mut c).is_err(), "check re-admits, a producer");
    // Tampered evidence: a dependent level claimed admitted, a wrong derivative, a dropped system row.
    let (construction, e) = &recursive[1];
    let mut bad = (**e).clone();
    bad.admitted = true;
    assert!(verify_recursive_admission(&mut c, &base, construction, &bad).is_err());
    let (construction, e) = &structured[2];
    let mut bad = (**e).clone();
    bad.derivative.derivative = lt.zero(2);
    assert!(verify_structured_admission(&mut c, &l, construction, &bad).is_err());
    let mut bad = (**e).clone();
    bad.comparison.rows[0].support.pop();
    assert!(verify_structured_admission(&mut c, &l, construction, &bad).is_err());
    let mut bad = le.clone();
    bad.tower.levels[1].rule = k(&mut c, &lt, 2, 2);
    assert!(bad.verify(&mut c).is_err());
}
