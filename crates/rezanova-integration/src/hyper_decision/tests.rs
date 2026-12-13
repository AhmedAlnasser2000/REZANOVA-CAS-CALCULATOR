// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::poly::PolyRing;
use crate::rational_function::FractionField;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(c: &mut Ctx, k: &Qx, num: &[i64], den: &[i64]) -> QxElement {
    let p = |c: &mut Ctx, cs: &[i64]| {
        k.ring
            .make(c, cs.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    };
    let (n, d) = (p(c, num), p(c, den));
    k.make(c, &n, &d).unwrap()
}

#[test]
fn liouville_over_q_of_x() {
    let mut c = ctx();
    let k = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
    // ∫ x·e^x = (x − 1)·e^x.
    let (b, r) = (q(&mut c, &k, &[0, 1], &[1]), q(&mut c, &k, &[0, 1], &[1]));
    let HyperResult::Decided(d) = integrate_hyperexponential(&mut c, &k, &b, &r).unwrap() else {
        panic!("x is not constant")
    };
    let (y, _) = d.primitive.clone().unwrap();
    assert_eq!(y, q(&mut c, &k, &[-1, 1], &[1]));
    // ∫ e^x/x is not elementary.
    let b = q(&mut c, &k, &[1], &[0, 1]);
    let HyperResult::Decided(d) = integrate_hyperexponential(&mut c, &k, &b, &r).unwrap() else {
        panic!("x is not constant")
    };
    assert!(d.primitive.is_none());
    // ∫ 2x·e^(x^2) = e^(x^2); a constant exponent is unsupported.
    let (b, r2) = (q(&mut c, &k, &[0, 2], &[1]), q(&mut c, &k, &[0, 0, 1], &[1]));
    let HyperResult::Decided(d) = integrate_hyperexponential(&mut c, &k, &b, &r2).unwrap() else {
        panic!("x^2 is not constant")
    };
    assert_eq!(d.primitive.unwrap().0, q(&mut c, &k, &[1], &[1]));
    let three = q(&mut c, &k, &[3], &[1]);
    assert_eq!(
        integrate_hyperexponential(&mut c, &k, &b, &three).unwrap(),
        HyperResult::Unsupported
    );
}

#[test]
fn decisions_verify_without_producers() {
    let mut c = ctx();
    let k = Qx::new(crate::poly::PolyRing::new(crate::field::RationalField, "x").unwrap());
    // x·e^x (elementary), e^x/x (Ei), e^(x²) (erf-like).
    let cases = alloc::vec![
        (q(&mut c, &k, &[0, 1], &[1]), q(&mut c, &k, &[0, 1], &[1])),
        (q(&mut c, &k, &[1], &[0, 1]), q(&mut c, &k, &[0, 1], &[1])),
        (q(&mut c, &k, &[1], &[1]), q(&mut c, &k, &[0, 0, 1], &[1])),
    ];
    let decided: alloc::vec::Vec<HyperDecision> = cases
        .iter()
        .map(|(b, r)| match integrate_hyperexponential(&mut c, &k, b, r).unwrap() {
            HyperResult::Decided(d) => *d,
            HyperResult::Unsupported => panic!("nonconstant exponent"),
        })
        .collect();
    assert!(decided.iter().any(|d| d.primitive.is_none()) && decided.iter().any(|d| d.primitive.is_some()));
    c.forbid_producers();
    for ((b, r), d) in cases.iter().zip(&decided) {
        verify_hyperexponential(&mut c, &k, b, r, d).unwrap();
    }
    let mut bad = decided[1].clone();
    bad.certificate.as_mut().unwrap().witness.clear();
    assert!(verify_hyperexponential(&mut c, &k, &cases[1].0, &cases[1].1, &bad).is_err());
    let mut bad = decided[0].clone();
    bad.certificate = decided[1].certificate.clone();
    assert!(verify_hyperexponential(&mut c, &k, &cases[0].0, &cases[0].1, &bad).is_err());
}
