// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::tests::tower;
use crate::alg_curve::{CurveConstant, certify_curve};
use crate::alg_divisor::{
    DivisorEntry, add_divisors, construct_divisor, equal_divisors, principal_divisor, scale_divisor,
};
use crate::alg_order::tests::ctx;
use crate::alg_rr::{Principality, decide_principality, discriminant_genus};
use crate::poly::Poly;

fn poly(c: &mut Ctx, s: &CurveSetting<'_>, infinity: bool, coefficients: &[i64]) -> Poly<CurveConstant> {
    let mut out = Vec::new();
    for &v in coefficients {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    s.chart_of(infinity).ring.make(c, out).unwrap()
}

fn place(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, infinity: bool, p: &[i64], i: usize) -> Rc<Place> {
    let prime = poly(c, s, infinity, p);
    decompose_places(c, s, orders(curve), &prime, infinity).unwrap().places[i].clone()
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

/// div(Π gₖ^{eₖ}) = N·D, from each factor's principal divisor.
fn check_witness(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, d: &Divisor, proof: &MultipleClass) {
    let Some(w) = &proof.witness else {
        panic!("principal multiple without a witness");
    };
    let mut total = scale_divisor(c, s, d, 0).unwrap();
    for (g, e) in w {
        let e = e.to_i64().unwrap();
        let dg = principal_divisor(c, s, curve, g).unwrap().divisor;
        let scaled = scale_divisor(c, s, &dg, e).unwrap();
        total = add_divisors(c, s, &total, &scaled).unwrap();
    }
    let n = proof.multiple.to_i64().unwrap();
    let expected = scale_divisor(c, s, d, n).unwrap();
    assert!(equal_divisors(c, s, &total, &expected).unwrap());
}

/// For N = 1, …, up: the doubling's decision equals one Riemann–Roch test of N·D (TypeScript's), and every principal
/// multiple's factored witness has divisor N·D. Returns the least principal multiple.
fn decide_all(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, d: &Divisor, up: u64) -> Option<u64> {
    let genus = u64::try_from(discriminant_genus(s, curve).unwrap()).unwrap();
    let mut least = None;
    for n in 1..=up {
        let multiple = BigInt::from(n);
        let proof = multiple_class(c, s, curve, genus, d, &multiple).unwrap();
        let scaled = scale_divisor(c, s, d, n as i64).unwrap();
        let direct = matches!(
            decide_principality(c, s, curve, &scaled).unwrap(),
            Principality::Principal { .. }
        );
        assert_eq!((n, proof.principal()), (n, direct));
        verify_multiple_class(c, s, curve, genus, d, &proof).unwrap();
        if proof.principal() {
            check_witness(c, s, curve, d, &proof);
            least.get_or_insert(n);
        }
    }
    least
}

#[test]
fn doubling_decides_multiples_on_elliptic_curves() {
    let c = &mut ctx();
    // y² = x³ + 1: (0, ±1) − O has order 3.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[0, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    assert_eq!(decide_all(c, &s, &curve, &d, 7), Some(3));
    // y² = x³ − 2: (3, ±5) − O has infinite order.
    let t = tower(c, &[&[2, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[-3, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    assert_eq!(decide_all(c, &s, &curve, &d, 4), None);
}

#[test]
fn doubling_decides_multiples_in_genus_two() {
    let c = &mut ctx();
    // y² = x⁵ + 1 (one place at infinity, of degree one): (0, ±1) − ∞ has order 5.
    let t = tower(c, &[&[-1, 0, 0, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = place(c, &s, &curve, false, &[0, 1], 0);
    let o = place(c, &s, &curve, true, &[0, 1], 0);
    let d = divisor(c, &s, &[(p, 1), (o, -1)]);
    assert_eq!(decide_all(c, &s, &curve, &d, 5), Some(5));
    let genus = u64::try_from(discriminant_genus(&s, &curve).unwrap()).unwrap();
    let anchor = anchor(c, &s, &curve, genus).unwrap();
    assert_eq!(anchor.coefficients, [2]);
    // A forged step function and a forged witness are refused.
    let proof = multiple_class(c, &s, &curve, genus, &d, &BigInt::from(5)).unwrap();
    let mut forged = proof.clone();
    // (Here f₀ = 1 and the first doubling's function is 1 too: a forgery must change the function.)
    forged.steps[1].function = s.owner.generator(c).unwrap();
    assert!(verify_multiple_class(c, &s, &curve, genus, &d, &forged).is_err());
    let mut forged = proof.clone();
    if let Some(w) = forged.witness.as_mut() {
        w[1].1 = BigInt::from(1);
    }
    assert!(verify_multiple_class(c, &s, &curve, genus, &d, &forged).is_err());
}

#[test]
fn doubling_along_the_fibre_of_x_without_a_rational_place_at_infinity() {
    let c = &mut ctx();
    // y² = −x⁶ + 2 (the place at infinity has degree 2): (1, 1) − (1, −1), compared with Riemann–Roch for N ≤ 4.
    let t = tower(c, &[&[-2, 0, 0, 0, 0, 0, 1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let genus = u64::try_from(discriminant_genus(&s, &curve).unwrap()).unwrap();
    let anchor = anchor(c, &s, &curve, genus).unwrap();
    assert_eq!(
        (
            anchor.places.len(),
            anchor.places[0].degree,
            anchor.coefficients.clone()
        ),
        (1, 2, alloc::vec![1])
    );
    let a = place(c, &s, &curve, false, &[-1, 1], 0);
    let b = place(c, &s, &curve, false, &[-1, 1], 1);
    let d = divisor(c, &s, &[(a, 1), (b, -1)]);
    decide_all(c, &s, &curve, &d, 4);
}
