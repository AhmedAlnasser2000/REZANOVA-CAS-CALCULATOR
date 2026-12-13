// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for Cantor's arithmetic over Q: the TypeScript tests' cases, and independently known orders (checked by
//! exact computation in G5's reading: Gemini's elliptic points; Müller–Reitsma 2023, Example 5.3, on the corrected
//! curve).
use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

type Q = Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ring() -> PolyRing<RationalField> {
    PolyRing::new(RationalField, "X").unwrap()
}

fn p(c: &mut Ctx, r: &PolyRing<RationalField>, cs: &[i64]) -> Poly<Q> {
    let values = cs
        .iter()
        .map(|n| Rational::new(c, &BigInt::from(*n), &BigInt::from(1)).unwrap())
        .collect();
    r.make(c, values).unwrap()
}

fn point(c: &mut Ctx, r: &PolyRing<RationalField>, h: &Poly<Q>, x: i64, y: i64) -> CantorPair<Q> {
    let (u, v) = (p(c, r, &[-x, 1]), p(c, r, &[y]));
    construct_pair(c, r, h, u, v).unwrap()
}

fn genus(h: &Poly<Q>) -> usize {
    ((h.degree() - 1) / 2) as usize
}

fn times(c: &mut Ctx, r: &PolyRing<RationalField>, h: &Poly<Q>, d: &CantorPair<Q>, k: i64) -> Multiple<Q> {
    multiply(c, r, h, genus(h), d, &BigInt::from(k)).unwrap()
}

/// The first k ≥ 1 with k·d neutral, up to `limit`.
fn order(c: &mut Ctx, r: &PolyRing<RationalField>, h: &Poly<Q>, d: &CantorPair<Q>, limit: i64) -> Option<i64> {
    (1..=limit).find(|k| times(c, r, h, d, *k).result.u.degree() == 0)
}

#[test]
fn elliptic_doubles_triples_and_signed_multiples_match_the_typescript_tests() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 1]);
    let a = point(c, &r, &h, 0, 1);
    let double = add(c, &r, &h, 1, &a, &a).unwrap();
    assert_eq!(double.result.u, p(c, &r, &[0, 1]));
    assert_eq!(double.result.v, p(c, &r, &[-1]));
    assert_eq!(times(c, &r, &h, &a, 3).result.u.degree(), 0);
    assert_eq!(times(c, &r, &h, &a, -1).result, double.result);
    let branch = point(c, &r, &h, -1, 0);
    assert_eq!(add(c, &r, &h, 1, &branch, &branch).unwrap().result.u.degree(), 0);
}

#[test]
fn a_genus_two_reduction_matches_the_sourced_divisor() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 40, 10, -8, 2, 1]);
    let (u, v) = (p(c, &r, &[0, 8, 6, 1]), p(c, &r, &[1, -4, -1]));
    let input = construct_pair(c, &r, &h, u, v).unwrap();
    let step = reduce(c, &r, &h, 2, &input).unwrap();
    assert_eq!(step.result.u, p(c, &r, &[6, -5, 1]));
    assert_eq!(step.result.v, p(c, &r, &[-7, 9]));
    verify_reduction(c, &r, &h, 2, &input, &step).unwrap();
}

#[test]
fn known_elliptic_orders_are_found_exactly() {
    let (c, r) = (&mut ctx(), ring());
    for (curve, x, y, expected) in [
        (&[1, 0, 0, 1][..], 2, 3, 6),
        (&[16, 0, -4, 1][..], 0, 4, 5),
        (&[0, 81, 46, 1][..], -27, 108, 8),
    ] {
        let h = p(c, &r, curve);
        let a = point(c, &r, &h, x, y);
        assert_eq!(order(c, &r, &h, &a, 12), Some(expected));
    }
}

#[test]
fn a_genus_three_point_of_order_41_on_the_corrected_curve() {
    let (c, r) = (&mut ctx(), ring());
    // Müller–Reitsma's Example 5.3 with its x⁶ coefficient restored (407097961, not the printed 40709761).
    let h = p(
        c,
        &r,
        &[
            15625,
            19331250,
            5967984375,
            -6918402500,
            -2869931625,
            2812384530,
            407097961,
            583200000,
        ],
    );
    let (u, v) = (p(c, &r, &[0, 1]), p(c, &r, &[125]));
    let a = construct_pair(c, &r, &h, u, v).unwrap();
    let full = times(c, &r, &h, &a, 41);
    assert_eq!(full.result, neutral(&r, &h));
    verify_multiple(c, &r, &h, 3, &a, &BigInt::from(41), &full).unwrap();
    for k in [1, 40] {
        assert!(times(c, &r, &h, &a, k).result.u.degree() > 0);
    }
}

#[test]
fn edge_cases_cancel_and_scale_correctly() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 1]);
    let a = point(c, &r, &h, 2, 3);
    let minus = times(c, &r, &h, &a, -1);
    assert_eq!(minus.result.v, p(c, &r, &[-3]));
    assert_eq!(add(c, &r, &h, 1, &a, &minus.result).unwrap().result, neutral(&r, &h));
    let zero = times(c, &r, &h, &a, 0);
    assert!(zero.steps.is_empty() && zero.result == neutral(&r, &h));
    let none = times(c, &r, &h, &neutral(&r, &h), 5);
    assert!(none.steps.is_empty());
    // The composition and the multiple of a degree-six point stream norms of virtual degree ten.
    let higher = p(c, &r, &[1, 0, 0, 0, 0, 0, 0, 1]);
    let b = point(c, &r, &higher, 0, 1);
    let m = times(c, &r, &higher, &b, 5);
    verify_multiple(c, &r, &higher, 3, &b, &BigInt::from(5), &m).unwrap();
}

#[test]
fn function_products_double_their_exponents_and_close_negative_multiples() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 1]);
    let a = point(c, &r, &h, 2, 3);
    let m = times(c, &r, &h, &a, -5);
    let factors = multiple_functions(c, &m).unwrap();
    assert!(factors.iter().all(|f| !f.exponent.is_zero()));
    let last = factors.last().unwrap();
    assert_eq!(
        (last.kind, &last.polynomial, &last.exponent),
        (FactorKind::Polynomial, &a.u, &BigInt::from(-5))
    );
    let first = addition_functions(c, &m.steps[0].double).unwrap();
    assert_eq!(first[0].kind, FactorKind::Polynomial);
}

#[test]
fn altered_evidence_is_refused() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 1]);
    let a = point(c, &r, &h, 0, 1);
    let proof = add(c, &r, &h, 1, &a, &a).unwrap();
    let refused = |c: &mut Ctx, changed: &Addition<Q>| {
        verify_addition(c, &r, &h, 1, &a, &a, changed).unwrap_err().code == Code::VerificationFailed
    };
    let mut changed = proof.clone();
    changed.composition.opposite.gcd = r.zero();
    assert!(refused(c, &changed));
    let mut changed = proof.clone();
    changed.result = a.clone();
    assert!(refused(c, &changed));
    let mut changed = proof.clone();
    changed.composition.result.norm_quotient = r.one();
    assert!(refused(c, &changed));
    let multiple = times(c, &r, &h, &a, -5);
    let five = BigInt::from(-5);
    let mut changed = multiple.clone();
    changed.steps.remove(0);
    assert!(verify_multiple(c, &r, &h, 1, &a, &five, &changed).is_err());
    let mut changed = multiple.clone();
    changed.base = a.clone();
    assert!(verify_multiple(c, &r, &h, 1, &a, &five, &changed).is_err());
    assert!(verify_multiple(c, &r, &h, 1, &a, &BigInt::from(5), &multiple).is_err());
}

#[test]
fn malformed_requests_fail_like_typescript() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 1]);
    let (u, v) = (p(c, &r, &[0, 1]), p(c, &r, &[0, 1]));
    let e = construct_pair(c, &r, &h, u, v).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "canonical Mumford request")
    );
    let (u, v) = (p(c, &r, &[0, 2]), p(c, &r, &[1]));
    let e = construct_pair(c, &r, &h, u, v).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "monic norm quotient request")
    );
}
