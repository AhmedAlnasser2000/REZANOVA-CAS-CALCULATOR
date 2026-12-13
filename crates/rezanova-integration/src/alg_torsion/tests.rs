// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::tests::tower;
use crate::alg_curve::{CurveConstant, certify_curve};
use crate::alg_divisor::{
    DivisorEntry, add_divisors, construct_divisor, equal_divisors, principal_divisor, scale_divisor,
};
use crate::alg_ideal::Orders;
use crate::alg_order::tests::ctx;
use crate::alg_place::{Place, decompose_places};
use crate::alg_torsion_order::torsion_order;
use crate::field::Ring;
use crate::poly::Poly;

fn poly(c: &mut Ctx, s: &CurveSetting<'_>, infinity: bool, coefficients: &[i64]) -> Poly<CurveConstant> {
    let mut out = Vec::new();
    for &v in coefficients {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    s.chart_of(infinity).ring.make(c, out).unwrap()
}

fn place(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, infinity: bool, p: &[i64], i: usize) -> Rc<Place> {
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let prime = poly(c, s, infinity, p);
    decompose_places(c, s, orders, &prime, infinity).unwrap().places[i].clone()
}

fn divisor(c: &mut Ctx, s: &CurveSetting<'_>, terms: &[(Rc<Place>, i64)]) -> Divisor {
    let input: Vec<DivisorEntry> = terms
        .iter()
        .map(|(place, coefficient)| DivisorEntry {
            place: place.clone(),
            coefficient: *coefficient,
        })
        .collect();
    construct_divisor(c, s, &input).unwrap()
}

/// Decides, verifies, and checks a torsion witness's divisor (Σ e·div g = N·D).
fn decide(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, d: &Divisor) -> Torsion {
    let decision = decide_torsion(c, s, curve, d).unwrap();
    verify_torsion(c, s, curve, d, &decision).unwrap();
    if let (Some(n), Torsion::Tested(_, test)) = (decision.order(), &decision) {
        let mut total = scale_divisor(c, s, d, 0).unwrap();
        for (g, e) in test.witness.as_ref().unwrap() {
            let dg = principal_divisor(c, s, curve, g).unwrap().divisor;
            let scaled = scale_divisor(c, s, &dg, e.to_i64().unwrap()).unwrap();
            total = add_divisors(c, s, &total, &scaled).unwrap();
        }
        let expected = scale_divisor(c, s, d, n.to_i64().unwrap()).unwrap();
        assert!(equal_divisors(c, s, &total, &expected).unwrap());
    }
    decision
}

#[test]
fn torsion_on_elliptic_curves() {
    let c = &mut ctx();
    // y² = x³ + 1: (0, ±1) − O has order 3 (Charlwood's A9); deg ≠ 0 and D = 0 are decided at once.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[0, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p.clone(), 1), (o.clone(), -1)]);
    assert_eq!(decide(c, &s, &curve, &d).order(), Some(BigInt::from(3)));
    let single = divisor(c, &s, &[(p.clone(), 1)]);
    assert!(matches!(decide(c, &s, &curve, &single), Torsion::NonzeroDegree));
    let zero = divisor(c, &s, &[(p.clone(), 1), (p, -1)]);
    assert!(matches!(decide(c, &s, &curve, &zero), Torsion::Zero));
    // y² = x³ − 2: (3, ±5) − O is refuted by the second prime.
    let t = tower(c, &[&[2, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[-3, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    let decision = decide(c, &s, &curve, &d);
    assert!(matches!(decision, Torsion::Refuted(_)) && decision.order().is_none());
}

#[test]
fn torsion_in_genus_two() {
    let c = &mut ctx();
    // y² = x⁵ + 1: (0, ±1) − ∞ has order 5.
    let t = tower(c, &[&[-1, 0, 0, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[0, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    assert_eq!(decide(c, &s, &curve, &d).order(), Some(BigInt::from(5)));
}

#[test]
fn the_order_twenty_nine_divisor_at_infinity() {
    let c = &mut ctx();
    // Schultz's y² = x⁶ + 4x⁵ + 6x⁴ − 12x³ + 33x² − 16x: ∞⁺ − ∞⁻ has order 29 (TypeScript's slow case: 17.7–39.6 min
    // per file on CI).
    let t = tower(c, &[&[0, 16, -33, 12, -6, -4, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let plus = place(c, &s, &curve, true, &[0, 1], 0);
    let minus = place(c, &s, &curve, true, &[0, 1], 1);
    let d = divisor(c, &s, &[(plus, 1), (minus, -1)]);
    let decision = decide(c, &s, &curve, &d);
    assert_eq!(decision.order(), Some(BigInt::from(29)));
}

#[test]
fn mazur_excludes_candidates_over_q_in_genus_one_only() {
    let c = &mut ctx();
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[0, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    let order = torsion_order(c, &s, &curve, &d).unwrap();
    let mut forged = order.clone();
    for (n, outside) in [(3, false), (11, true), (12, false), (13, true)] {
        forged.first.order.order = BigInt::from(n);
        assert_eq!(forged.outside_mazur(&s).unwrap(), outside);
    }
    // A forged Mazur refutation is refused (the recomputed first order is 3).
    forged.first.order.order = BigInt::from(11);
    assert!(verify_torsion(c, &s, &curve, &d, &Torsion::Mazur(forged)).is_err());
}

/// y^k = h(x) (h ascending): the order of P − ∞ for the degree-one place P over x − x₀, ∞ the place at infinity.
fn superelliptic(k: usize, h: &[i64], x0: i64) -> Option<BigInt> {
    let c = &mut ctx();
    let minus: Vec<i64> = h.iter().map(|v| -v).collect();
    let mut relation: Vec<&[i64]> = alloc::vec![&minus];
    relation.extend(core::iter::repeat_n(&[][..], k - 1));
    relation.push(&[1]);
    let t = tower(c, &relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let prime = poly(c, &s, false, &[-x0, 1]);
    let p = decompose_places(c, &s, orders, &prime, false)
        .unwrap()
        .places
        .into_iter()
        .find(|p| p.degree == 1)
        .unwrap();
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    decide(c, &s, &curve, &d).order()
}

#[test]
fn superelliptic_and_genus_one_referee_cases() {
    // General route: y³ = x⁴ + 1, (0, 1) − ∞ of order 4; y³ = x⁴ + 5x³ + 1, (0, 1) − ∞ not torsion.
    assert_eq!(superelliptic(3, &[1, 0, 0, 0, 1], 0), Some(BigInt::from(4)));
    assert_eq!(superelliptic(3, &[1, 0, 0, 5, 1], 0), None);
    // Genus one (the doubling along O): y³ = x² + x, (0, 0) − O of order 3; y³ = x² + x + 6, (1, 2) − O not torsion.
    assert_eq!(superelliptic(3, &[0, 1, 1], 0), Some(BigInt::from(3)));
    assert_eq!(superelliptic(3, &[6, 1, 1], 1), None);
}
