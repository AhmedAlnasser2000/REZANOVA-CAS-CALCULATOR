// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::rational::Rational;
use crate::tower::Level;
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64) -> Element {
    let q = Rational::integer(BigInt::from(n));
    t.rational(c, h, &q).unwrap()
}

/// Q(x)(t1)(t2)(t3): t1 = log x, t2 = e^{x²}, t3 = log(t2 + x).
fn mixed(c: &mut Ctx) -> Tower {
    let mut t = Tower { levels: Vec::new() };
    let x = t.generator(c, 1).unwrap();
    let log_rule = t.inverse(c, 1, &x).unwrap();
    t = Tower::new(
        c,
        vec![Level {
            kind: Kind::Logarithmic,
            argument: x.clone(),
            rule: log_rule,
            logarithm: true,
        }],
    )
    .unwrap();
    let x2 = t.embed(c, 1, 2, &x).unwrap();
    let square = t.mul(c, 2, &x2, &x2).unwrap();
    let two = k(c, &t, 2, 2);
    let rate = t.mul(c, 2, &two, &x2).unwrap();
    let mut levels = t.levels.clone();
    levels.push(Level {
        kind: Kind::Exponential,
        argument: square,
        rule: rate,
        logarithm: false,
    });
    t = Tower::new(c, levels).unwrap();
    let t2 = t.generator(c, 3).unwrap();
    let x3 = t.embed(c, 1, 3, &x).unwrap();
    let argument = t.add(c, 3, &t2, &x3).unwrap();
    let derivative = t.derive(c, 3, &argument).unwrap();
    let rule = t.div(c, 3, &derivative, &argument).unwrap();
    let mut levels = t.levels.clone();
    levels.push(Level {
        kind: Kind::Logarithmic,
        argument,
        rule,
        logarithm: true,
    });
    Tower::new(c, levels).unwrap()
}

/// Elements of every height, with fractions at each level.
fn samples(c: &mut Ctx, t: &Tower) -> Vec<(usize, Element)> {
    let mut out = Vec::new();
    for h in 1..=4 {
        let g = t.generator(c, h).unwrap();
        let base = t.generator(c, 1).unwrap();
        let x = t.embed(c, 1, h, &base).unwrap();
        let three = k(c, t, h, 3);
        let num = t.add(c, h, &g, &three).unwrap();
        let num = t.mul(c, h, &num, &g).unwrap();
        let den = t.add(c, h, &g, &x).unwrap();
        let one = t.one(h);
        let den = t.add(c, h, &den, &one).unwrap();
        out.push((h, t.div(c, h, &num, &den).unwrap()));
        out.push((h, g));
        out.push((h, three));
    }
    out
}

#[test]
fn dual_numbers_agree_with_the_derivation() {
    let mut c = ctx();
    let t = mixed(&mut c);
    for (h, a) in samples(&mut c, &t) {
        let d = differentiate(&mut c, &t, h, &a).unwrap();
        verify_derivative(&mut c, &t, h, &a, &d).unwrap();
    }
}

#[test]
fn wrong_derivatives_are_refused() {
    let mut c = ctx();
    let t = mixed(&mut c);
    for (h, a) in samples(&mut c, &t) {
        let mut d = differentiate(&mut c, &t, h, &a).unwrap();
        let one = t.one(h);
        d.derivative = t.add(&mut c, h, &d.derivative, &one).unwrap();
        let e = verify_derivative(&mut c, &t, h, &a, &d).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed);
        let mut d = differentiate(&mut c, &t, h, &a).unwrap();
        d.input = t.add(&mut c, h, &a, &one).unwrap();
        assert!(verify_derivative(&mut c, &t, h, &a, &d).is_err());
    }
}

#[test]
fn the_check_runs_with_producers_forbidden() {
    let mut c = ctx();
    let t = mixed(&mut c);
    let all: Vec<(usize, Element, Derivative)> = samples(&mut c, &t)
        .into_iter()
        .map(|(h, a)| {
            let d = differentiate(&mut c, &t, h, &a).unwrap();
            (h, a, d)
        })
        .collect();
    c.forbid_producers();
    assert!(c.replaying());
    for (h, a, d) in &all {
        verify_derivative(&mut c, &t, *h, a, d).unwrap();
        let e = differentiate(&mut c, &t, *h, a).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed);
        assert!(e.reason.contains("invoked during replay"));
    }
}
