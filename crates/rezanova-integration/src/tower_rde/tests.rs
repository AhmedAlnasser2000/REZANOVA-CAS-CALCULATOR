// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::tower::Level;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn k(c: &mut Ctx, t: &Tower, h: usize, n: i64) -> Element {
    t.rational(c, h, &Rational::integer(BigInt::from(n))).unwrap()
}

/// Q(x)(t): t = log x, or θ = e^x.
fn tower(c: &mut Ctx, kind: Kind) -> Tower {
    let empty = Tower { levels: Vec::new() };
    let x = empty.generator(c, 1).unwrap();
    let rule = match kind {
        Kind::Logarithmic => empty.inverse(c, 1, &x).unwrap(),
        Kind::Exponential => empty.one(1),
    };
    Tower::new(
        c,
        vec![Level {
            kind,
            argument: x,
            rule,
            logarithm: kind == Kind::Logarithmic,
        }],
    )
    .unwrap()
}

/// 2·(1/x)/t over Q(x)(log x): a simple pole at t resonating at 2.
fn resonant(c: &mut Ctx, t: &Tower) -> Element {
    let x = t.generator(c, 1).unwrap();
    let inv = t.inverse(c, 1, &x).unwrap();
    let inv = t.embed(c, 1, 2, &inv).unwrap();
    let two = k(c, t, 2, 2);
    let top = t.mul(c, 2, &two, &inv).unwrap();
    let g = t.generator(c, 2).unwrap();
    t.div(c, 2, &top, &g).unwrap()
}

#[test]
fn the_gauge_removes_a_positive_resonance() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let a = resonant(&mut c, &t);
    let f = k(&mut c, &t, 2, 3);
    let n = normalize_rde(&mut c, &t, 2, &a, core::slice::from_ref(&f)).unwrap();
    // g = t^2, and a − g′/g = 2/(x t) − 2/(x t) = 0.
    let g = t.generator(&mut c, 2).unwrap();
    let g2 = t.mul(&mut c, 2, &g, &g).unwrap();
    assert_eq!(n.gauge, g2);
    assert!(t.is_zero(&n.coefficient));
    let expected = t.mul(&mut c, 2, &g2, &f).unwrap();
    assert_eq!(n.forcing, vec![expected]);
    assert_eq!(n.poles.len(), 1);
}

#[test]
fn the_universal_denominator_at_normal_and_special_poles() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let a = resonant(&mut c, &t);
    // f = 1/t^3: the forcing's pole gives 3 − 1 = 2, the resonance 2.
    let g = t.generator(&mut c, 2).unwrap();
    let g3 = t.mul(&mut c, 2, &g, &g).unwrap();
    let g3 = t.mul(&mut c, 2, &g3, &g).unwrap();
    let f = t.inverse(&mut c, 2, &g3).unwrap();
    let b = bound_denominator(&mut c, &t, 2, &a, &[f]).unwrap();
    assert_eq!(b.poles.len(), 1);
    assert_eq!(b.poles[0].bound, 2);
    assert_eq!(b.denominator.degree(), 2);
    // y′ + y = 1 over Q(x)(e^x): the special pole θ is added; e^{−x} = θ^{−1} bounds it by 1.
    let e = tower(&mut c, Kind::Exponential);
    let one = e.one(2);
    let b = bound_denominator(&mut c, &e, 2, &one, core::slice::from_ref(&one)).unwrap();
    assert_eq!(b.poles.len(), 1);
    assert_eq!(b.poles[0].kind, PoleKind::Special);
    assert_eq!(b.poles[0].bound, 1);
    assert_eq!(b.denominator.degree(), 1);
}

#[test]
fn the_polynomial_equation_is_the_cleared_equation() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let r = level_ring(&t, 2).unwrap();
    let a = resonant(&mut c, &t);
    let x = t.generator(&mut c, 1).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x2 = t.embed(&mut c, 1, 2, &x).unwrap();
    let xg = t.add(&mut c, 2, &x2, &g).unwrap();
    let f = t.inverse(&mut c, 2, &xg).unwrap();
    // U = t^2 + x, P = x·t + 1.
    let u = r.make(&mut c, vec![x.clone(), t.zero(1), t.one(1)]).unwrap();
    let p = r.make(&mut c, vec![t.one(1), x.clone()]).unwrap();
    let e = polynomial_equation(&mut c, &t, 2, &a, core::slice::from_ref(&f), &u).unwrap();
    let (pv, uv) = (value(&mut c, &r, 2, &p).unwrap(), value(&mut c, &r, 2, &u).unwrap());
    let dp = t.derive(&mut c, 2, &pv).unwrap();
    let (av, bv) = (value(&mut c, &r, 2, &e.a).unwrap(), value(&mut c, &r, 2, &e.b).unwrap());
    let left = t.mul(&mut c, 2, &av, &dp).unwrap();
    let right = t.mul(&mut c, 2, &bv, &pv).unwrap();
    let lhs = t.add(&mut c, 2, &left, &right).unwrap();
    let y = t.div(&mut c, 2, &pv, &uv).unwrap();
    let dy = t.derive(&mut c, 2, &y).unwrap();
    let ay = t.mul(&mut c, 2, &a, &y).unwrap();
    let image = t.add(&mut c, 2, &dy, &ay).unwrap();
    let u2 = r.mul(&mut c, &u, &u).unwrap();
    let cu2 = r.mul(&mut c, &e.common, &u2).unwrap();
    let scale = value(&mut c, &r, 2, &cu2).unwrap();
    let expected = t.mul(&mut c, 2, &scale, &image).unwrap();
    assert_eq!(lhs, expected);
    // C = f·common·U^2.
    let cv = value(&mut c, &r, 2, &e.c[0]).unwrap();
    let expected = t.mul(&mut c, 2, &scale, &f).unwrap();
    assert_eq!(cv, expected);
}

#[test]
fn family_maps_and_the_paired_identity() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let r = level_ring(&t, 2).unwrap();
    let g = t.generator(&mut c, 2).unwrap();
    let x = t.generator(&mut c, 1).unwrap();
    let inv = t.inverse(&mut c, 1, &x).unwrap();
    let inv2 = t.embed(&mut c, 1, 2, &inv).unwrap();
    // y = t solves y′ + 0·y = c·(1/x) with c = 1.
    let pair = RdePair {
        coefficients: vec![Rational::one()],
        value: g.clone(),
        derivative: inv2.clone(),
    };
    let zero = t.zero(2);
    check_rde_pair(&mut c, &t, 2, &zero, &zero, core::slice::from_ref(&inv2), &pair).unwrap();
    let wrong = RdePair {
        coefficients: vec![Rational::integer(BigInt::from(2))],
        ..pair
    };
    assert!(check_rde_pair(&mut c, &t, 2, &zero, &zero, &[inv2], &wrong).is_err());
    let two = Rational::integer(BigInt::from(2));
    let sum = rational_vector_combination(
        &mut c,
        &[vec![Rational::one(), two.clone()]],
        core::slice::from_ref(&two),
        2,
    )
    .unwrap();
    assert_eq!(sum, vec![two.clone(), Rational::integer(BigInt::from(4))]);
    let p = r.make(&mut c, vec![x.clone(), t.one(1)]).unwrap();
    let doubled = polynomial_combination(&mut c, &r, core::slice::from_ref(&p), core::slice::from_ref(&two)).unwrap();
    let expected = r.add(&mut c, &p, &p).unwrap();
    assert_eq!(doubled, expected);
    let s = homogeneous_constraints(&r, &[p, r.one()]);
    assert_eq!((s.columns, s.matrix.len()), (2, 2));
    let v = native_combination(&mut c, &t, 2, core::slice::from_ref(&g), &[two]).unwrap();
    let expected = t.add(&mut c, 2, &g, &g).unwrap();
    assert_eq!(v, expected);
}

#[test]
fn the_reductions_check_without_producers() {
    let mut c = ctx();
    let t = tower(&mut c, Kind::Logarithmic);
    let r = level_ring(&t, 2).unwrap();
    let a = resonant(&mut c, &t);
    let g = t.generator(&mut c, 2).unwrap();
    let g3 = t.mul(&mut c, 2, &g, &g).unwrap();
    let g3 = t.mul(&mut c, 2, &g3, &g).unwrap();
    let f = t.inverse(&mut c, 2, &g3).unwrap();
    let forcing = vec![f];
    let n = normalize_rde(&mut c, &t, 2, &a, &forcing).unwrap();
    let b = bound_denominator(&mut c, &t, 2, &a, &forcing).unwrap();
    let eq = polynomial_equation(&mut c, &t, 2, &a, &forcing, &b.denominator).unwrap();
    let e = tower(&mut c, Kind::Exponential);
    let one = e.one(2);
    let special = bound_denominator(&mut c, &e, 2, &one, core::slice::from_ref(&one)).unwrap();
    c.forbid_producers();
    verify_normalization(&mut c, &t, 2, &a, &forcing, &n).unwrap();
    verify_denominator_bound(&mut c, &t, 2, &a, &forcing, &b).unwrap();
    verify_polynomial_equation(&mut c, &t, 2, &a, &forcing, &b.denominator, &eq).unwrap();
    verify_denominator_bound(&mut c, &e, 2, &one, core::slice::from_ref(&one), &special).unwrap();
    assert!(normalize_rde(&mut c, &t, 2, &a, &forcing).is_err());
    // A lower bound, a dropped resonance, a wrong gauge derivative, a wrong quotient.
    let mut bad = b.clone();
    bad.poles[0].bound = 1;
    assert!(verify_denominator_bound(&mut c, &t, 2, &a, &forcing, &bad).is_err());
    let mut bad = special.clone();
    bad.poles[0].special = None;
    assert!(verify_denominator_bound(&mut c, &e, 2, &one, core::slice::from_ref(&one), &bad).is_err());
    let mut bad = n.clone();
    bad.derivative.derivative = t.one(2);
    assert!(verify_normalization(&mut c, &t, 2, &a, &forcing, &bad).is_err());
    let mut bad = eq.clone();
    bad.quotients[0].quotient = r.one();
    assert!(verify_polynomial_equation(&mut c, &t, 2, &a, &forcing, &b.denominator, &bad).is_err());
}
