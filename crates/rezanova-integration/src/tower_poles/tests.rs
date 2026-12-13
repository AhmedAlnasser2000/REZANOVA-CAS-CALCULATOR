// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::tower::{Kind, Level};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn rat(c: &mut Ctx, n: i64, d: i64) -> Rational {
    Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
}

/// The rational n/d in height h.
fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64, d: i64) -> Element {
    let q = rat(c, n, d);
    t.rational(c, h, &q).unwrap()
}

/// Q(x)(t) with t = log x.
fn log_tower(c: &mut Ctx) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = empty.inverse(c, 1, &x).unwrap();
    Tower::new(
        c,
        vec![Level {
            kind: Kind::Logarithmic,
            argument: x,
            rule,
            logarithm: true,
        }],
    )
    .unwrap()
}

#[test]
fn signed_integer_roots_over_a_tower_field() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // (x·n^2 − x) + (t·n^2 − 4t): only the common roots of n^2 − 1 and n^2 − 4 survive, none.
    let lead = t.add(&mut c, 2, &x2, &g).unwrap();
    let four = k(&mut c, &t, 2, 4, 1);
    let four_t = t.mul(&mut c, 2, &four, &g).unwrap();
    let low = t.add(&mut c, 2, &x2, &four_t).unwrap();
    let low = t.neg(&mut c, 2, &low).unwrap();
    let roots = tower_integer_roots(&mut c, &t, 2, &[low, t.zero(2), lead]).unwrap();
    assert_eq!(roots.roots, Some(Vec::new()));
    // x·(n^2 − 1)·(n + 3): roots −3, −1, 1.
    let mx = t.neg(&mut c, 2, &x2).unwrap();
    let three = k(&mut c, &t, 2, 3, 1);
    let m3x = t.mul(&mut c, 2, &mx, &three).unwrap();
    let three_x = t.neg(&mut c, 2, &m3x).unwrap();
    let roots = tower_integer_roots(&mut c, &t, 2, &[m3x, mx, three_x, x2]).unwrap();
    let expected: Vec<BigInt> = [-3, -1, 1].iter().map(|&n| BigInt::from(n)).collect();
    assert_eq!(roots.roots, Some(expected));
    // n·t: the root 0. The zero polynomial: every integer.
    let roots = tower_integer_roots(&mut c, &t, 2, &[t.zero(2), g]).unwrap();
    assert_eq!(roots.roots, Some(vec![BigInt::ZERO]));
    let roots = tower_integer_roots(&mut c, &t, 2, &[t.zero(2)]).unwrap();
    assert_eq!(roots.roots, None);
}

#[test]
fn a_simple_pole_at_log_x() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let r = level_ring(&t, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    // a = 2·(1/x)/t: a simple pole at t with residue 2·Dt, so n = 2 resonates.
    let inv_x = t.inverse(&mut c, 1, &x).unwrap();
    let inv_x2 = t.embed(&mut c, 1, 2, &inv_x).unwrap();
    let two = k(&mut c, &t, 2, 2, 1);
    let top = t.mul(&mut c, 2, &two, &inv_x2).unwrap();
    let a = t.div(&mut c, 2, &top, &g).unwrap();
    let prime = r.make(&mut c, vec![t.zero(1), t.one(1)]).unwrap();
    let e = normal_pole_resonance(&mut c, &t, 2, &a, &prime).unwrap();
    assert_eq!(e.valuation.order, Some(-1));
    assert_eq!(e.positive, Some(BigInt::from(2)));
    // a = −1/(x·t): the root is −1, so no positive resonance.
    let minus = t.neg(&mut c, 2, &inv_x2).unwrap();
    let b = t.div(&mut c, 2, &minus, &g).unwrap();
    let e = normal_pole_resonance(&mut c, &t, 2, &b, &prime).unwrap();
    assert_eq!(e.positive, None);
    assert_eq!(e.roots.roots, Some(vec![BigInt::from(-1)]));
    // A double pole is not a simple one.
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let d = t.div(&mut c, 2, &top, &g2).unwrap();
    assert!(normal_pole_resonance(&mut c, &t, 2, &d, &prime).is_err());
    // Valuations of zero and of a unit.
    let zero = fraction_valuation(&mut c, &r, 2, &t.zero(2), &prime).unwrap();
    assert_eq!(zero.order, None);
    let unit = fraction_valuation(&mut c, &r, 2, &two, &prime).unwrap();
    assert_eq!(unit.order, Some(0));
}

#[test]
fn constants_level_by_level() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    // 3t^2 + 5x + 7/2 has constant 7/2; (x^2 + 1)/x has constant 0; 1/t has constant 0.
    let three = k(&mut c, &t, 2, 3, 1);
    let five = k(&mut c, &t, 2, 5, 1);
    let seven_halves = k(&mut c, &t, 2, 7, 2);
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let a = t.mul(&mut c, 2, &three, &g2).unwrap();
    let b = t.mul(&mut c, 2, &five, &x2).unwrap();
    let a = t.add(&mut c, 2, &a, &b).unwrap();
    let a = t.add(&mut c, 2, &a, &seven_halves).unwrap();
    let expected = rat(&mut c, 7, 2);
    assert_eq!(extract_constant(&mut c, &t, 2, &a).unwrap().constant, expected);
    let xx = t.mul(&mut c, 1, &x, &x).unwrap();
    let top = t.add(&mut c, 1, &xx, &t.one(1)).unwrap();
    let f = t.div(&mut c, 1, &top, &x).unwrap();
    assert_eq!(extract_constant(&mut c, &t, 1, &f).unwrap().constant, Rational::zero());
    let inv = t.inverse(&mut c, 2, &g).unwrap();
    assert_eq!(
        extract_constant(&mut c, &t, 2, &inv).unwrap().constant,
        Rational::zero()
    );
}

/// a = 2·(1/x)/t over log x, with its prime t.
fn pole_case(c: &mut Ctx, t: &Tower) -> (Element, Poly<Element>) {
    let r = level_ring(t, 2).unwrap();
    let x = t.generator(c, 1).unwrap();
    let g = t.generator(c, 2).unwrap();
    let inv_x = t.inverse(c, 1, &x).unwrap();
    let inv_x2 = t.embed(c, 1, 2, &inv_x).unwrap();
    let two = k(c, t, 2, 2, 1);
    let top = t.mul(c, 2, &two, &inv_x2).unwrap();
    let a = t.div(c, 2, &top, &g).unwrap();
    (a, r.make(c, vec![t.zero(1), t.one(1)]).unwrap())
}

#[test]
fn the_evidence_checks_without_producers() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let r = level_ring(&t, 2).unwrap();
    let (a, prime) = pole_case(&mut c, &t);
    let g = t.generator(&mut c, 2).unwrap();
    let resonance = normal_pole_resonance(&mut c, &t, 2, &a, &prime).unwrap();
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    let valuation = fraction_valuation(&mut c, &r, 2, &g2, &prime).unwrap();
    let zero = fraction_valuation(&mut c, &r, 2, &t.zero(2), &prime).unwrap();
    let roots = tower_integer_roots(&mut c, &t, 2, &[t.zero(2)]).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let three = k(&mut c, &t, 2, 3, 1);
    let mixed = t.add(&mut c, 2, &g2, &x2).unwrap();
    let mixed = t.add(&mut c, 2, &mixed, &three).unwrap();
    let constant = extract_constant(&mut c, &t, 2, &mixed).unwrap();
    c.forbid_producers();
    verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &resonance).unwrap();
    verify_fraction_valuation(&mut c, &r, 2, &g2, &prime, &valuation).unwrap();
    verify_fraction_valuation(&mut c, &r, 2, &t.zero(2), &prime, &zero).unwrap();
    verify_tower_roots(&mut c, &t, 2, &[t.zero(2)], &roots).unwrap();
    verify_constant(&mut c, &t, 2, &mixed, &constant).unwrap();
    assert!(normal_pole_resonance(&mut c, &t, 2, &a, &prime).is_err());
}

#[test]
fn tampered_evidence_is_refused() {
    let mut c = ctx();
    let t = log_tower(&mut c);
    let r = level_ring(&t, 2).unwrap();
    let (a, prime) = pole_case(&mut c, &t);
    let e = normal_pole_resonance(&mut c, &t, 2, &a, &prime).unwrap();
    let one = t.one(1);
    let bump = |c: &mut Ctx, p: &Poly<Element>| {
        let lifted = r.make(c, vec![one.clone()]).unwrap();
        r.add(c, p, &lifted).unwrap()
    };
    let mut bad = e.clone();
    bad.positive = None;
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.residue.quotient = bump(&mut c, &bad.residue.quotient);
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.normal.s = bump(&mut c, &bad.normal.s);
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.valuation.denominator.divisions.pop();
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.roots.signed.as_mut().unwrap().zero = true;
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.roots.comparison.rows[0].support.pop();
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let mut bad = e.clone();
    bad.derivative.derivative = t.zero(2);
    assert!(verify_normal_pole_resonance(&mut c, &t, 2, &a, &prime, &bad).is_err());
    let g = t.generator(&mut c, 2).unwrap();
    let mut constant = extract_constant(&mut c, &t, 2, &g).unwrap();
    constant.constant = rat(&mut c, 1, 1);
    assert!(verify_constant(&mut c, &t, 2, &g, &constant).is_err());
}
