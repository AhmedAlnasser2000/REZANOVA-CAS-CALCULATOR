// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the balanced arithmetic over Q: the TypeScript tests' cases, and independently known orders (G5's
//! reading: Müller–Reitsma 2023's genus-3 point of order 91; Gemini's genus-3 Pellian curve, whose ∞⁺ − ∞⁻ has order
//! 5, checked by its least Pell unit).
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

/// The model of a monic h, ∞⁺ named by the root 1.
fn model(c: &mut Ctx, r: &PolyRing<RationalField>, cs: &[i64]) -> BalancedModel<Q> {
    let h = p(c, r, cs);
    let infinity = construct_infinity(c, r, &h, &r.base.one()).unwrap();
    BalancedModel {
        genus: (h.degree() / 2 - 1) as usize,
        polynomial: h,
        plus: infinity.plus,
        minus: infinity.minus,
    }
}

fn divisor(
    c: &mut Ctx,
    r: &PolyRing<RationalField>,
    m: &BalancedModel<Q>,
    u: &[i64],
    v: &[i64],
    n: i64,
) -> BalancedDivisor<Q> {
    let (u, v) = (p(c, r, u), p(c, r, v));
    let pair = construct_pair(c, r, m, u, v).unwrap();
    normalize(c, r, m, &pair, &BigInt::from(n)).unwrap().result
}

fn times(
    c: &mut Ctx,
    r: &PolyRing<RationalField>,
    m: &BalancedModel<Q>,
    d: &BalancedDivisor<Q>,
    k: i64,
) -> Multiple<Q> {
    multiply(c, r, m, d, &BigInt::from(k)).unwrap()
}

fn is_zero(c: &mut Ctx, r: &PolyRing<RationalField>, m: &BalancedModel<Q>, d: &BalancedDivisor<Q>) -> bool {
    *d == neutral(c, r, m).unwrap()
}

/// Whether k·d is the zero class.
fn vanishes(c: &mut Ctx, r: &PolyRing<RationalField>, m: &BalancedModel<Q>, d: &BalancedDivisor<Q>, k: i64) -> bool {
    let multiple = times(c, r, m, d, k).result;
    is_zero(c, r, m, &multiple)
}

#[test]
fn both_infinite_places_and_quartic_classes_of_order_two() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[1, 0, 0, 0, 1]);
    let delta = divisor(c, &r, &m, &[1], &[], 0);
    let point = divisor(c, &r, &m, &[0, 1], &[1], 0);
    assert!(!is_zero(c, &r, &m, &delta) && point != delta);
    for d in [&delta, &point] {
        let twice = times(c, &r, &m, d, 2).result;
        assert!(is_zero(c, &r, &m, &twice));
    }
    let zero = neutral(c, &r, &m).unwrap();
    assert_eq!(add(c, &r, &m, &point, &zero).unwrap().result, point);
}

#[test]
fn the_order_29_infinity_class_of_the_typescript_tests() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[0, -16, 33, -12, 6, 4, 1]);
    let delta = divisor(c, &r, &m, &[1], &[], 2);
    let full = times(c, &r, &m, &delta, 29);
    assert!(is_zero(c, &r, &m, &full.result));
    for k in [1, 2, 7, -1] {
        let some = times(c, &r, &m, &delta, k).result;
        assert!(!is_zero(c, &r, &m, &some));
    }
    verify_multiple(c, &r, &m, &delta, &BigInt::from(29), &full).unwrap();
    assert!(
        multiple_functions(c, &full)
            .unwrap()
            .iter()
            .all(|f| !f.exponent.is_zero())
    );
    let back = times(c, &r, &m, &delta, -29);
    assert!(is_zero(c, &r, &m, &back.result));
    let factors = multiple_functions(c, &back).unwrap();
    assert!(factors.iter().any(|f| f.exponent == BigInt::from(-29)));
}

#[test]
fn signed_families_in_both_genus_parities_keep_their_flips() {
    let (c, r) = (&mut ctx(), ring());
    for h in [&[1, 0, 0, 0, 0, 0, 1][..], &[1, 0, 0, 0, 0, 0, 0, 0, 1][..]] {
        let m = model(c, &r, h);
        let point = divisor(c, &r, &m, &[0, 1], &[1], 0);
        let (left, right) = (times(c, &r, &m, &point, 7), times(c, &r, &m, &point, -7));
        let sum = add(c, &r, &m, &left.result, &right.result).unwrap().result;
        assert!(is_zero(c, &r, &m, &sum));
        let (four, three) = (times(c, &r, &m, &point, 4), times(c, &r, &m, &point, 3));
        assert_eq!(add(c, &r, &m, &four.result, &three.result).unwrap().result, left.result);
        let flips = left
            .steps
            .iter()
            .flat_map(|s| core::iter::once(&s.double).chain(s.add.as_ref()))
            .map(|a| a.normalization.ordinary.len() + a.normalization.infinity.len())
            .sum::<usize>();
        assert!(flips > 0);
    }
}

#[test]
fn infinity_flips_against_degree_limits() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[1, 0, 0, 0, 0, 0, 1]);
    let (u, v) = (p(c, &r, &[1]), r.zero());
    let pair = construct_pair(c, &r, &m, u, v).unwrap();
    let proof = normalize(c, &r, &m, &pair, &BigInt::from(8)).unwrap();
    assert!(!proof.infinity.is_empty());
    assert!(proof.infinity.iter().all(|s| s.norm_quotient.degree() <= 2));
    verify_normalization(c, &r, &m, &pair, &BigInt::from(8), &proof).unwrap();
}

#[test]
fn a_genus_three_point_of_order_91() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[1, 0, -6, 10, -1, -6, 7, -2, 1]);
    // 2(1, 2) − ∞⁺ − ∞⁻: u = (x − 1)², v = 5x − 3 (tangent at (1, 2)), weight 1 at ∞⁺.
    let d = divisor(c, &r, &m, &[1, -2, 1], &[-3, 5], 1);
    assert!(vanishes(c, &r, &m, &d, 91));
    for k in [7, 13] {
        assert!(!vanishes(c, &r, &m, &d, k));
    }
}

#[test]
fn a_pellian_genus_three_curve_has_infinity_class_of_order_five() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[2, 0, 1, 2, 0, 2, 0, 0, 1]);
    // ∞⁺ − ∞⁻ = div[1, 0] + 3∞⁺ − D∞ with D∞ = 2∞⁺ + ∞⁻.
    let delta = divisor(c, &r, &m, &[1], &[], 3);
    for k in 1..5 {
        assert!(!vanishes(c, &r, &m, &delta, k));
    }
    assert!(vanishes(c, &r, &m, &delta, 5));
}

#[test]
fn odd_genus_inverses_renormalize_and_cancel() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[1, 0, 0, 0, 0, 0, 0, 0, 1]);
    let point = divisor(c, &r, &m, &[0, 1], &[1], 0);
    let negative = inverse(c, &r, &m, &point).unwrap();
    verify_inverse(c, &r, &m, &point, &negative).unwrap();
    assert!(!negative.normalization.infinity.is_empty());
    let sum = add(c, &r, &m, &point, &negative.result).unwrap().result;
    assert!(is_zero(c, &r, &m, &sum));
}

#[test]
fn altered_weights_flips_and_coverage_are_refused() {
    let (c, r) = (&mut ctx(), ring());
    let m = model(c, &r, &[0, -16, 33, -12, 6, 4, 1]);
    let delta = divisor(c, &r, &m, &[1], &[], 2);
    let k = BigInt::from(-29);
    let proof = times(c, &r, &m, &delta, -29);
    let refused = |c: &mut Ctx, p: &Multiple<Q>| verify_multiple(c, &r, &m, &delta, &k, p).is_err();
    let mut changed = proof.clone();
    changed.coefficient = BigInt::from(29);
    assert!(refused(c, &changed));
    let mut changed = proof.clone();
    changed.steps.remove(0);
    assert!(refused(c, &changed));
    let mut changed = proof.clone();
    changed.inverse = None;
    assert!(refused(c, &changed));
    let mut changed = proof.clone();
    changed.result = delta.clone();
    assert!(refused(c, &changed));
    let (u, v) = (p(c, &r, &[1]), r.zero());
    let pair = construct_pair(c, &r, &m, u, v).unwrap();
    let three = BigInt::from(3);
    let normalized = normalize(c, &r, &m, &pair, &three).unwrap();
    let mut changed = normalized.clone();
    changed.infinity.clear();
    assert!(verify_normalization(c, &r, &m, &pair, &three, &changed).is_err());
    let mut changed = normalized.clone();
    changed.result.n = BigInt::from(1);
    assert!(verify_normalization(c, &r, &m, &pair, &three, &changed).is_err());
    let mut changed = normalized.clone();
    changed.infinity[0].plus = iadd(c, &changed.infinity[0].plus, &BigInt::from(1)).unwrap();
    assert!(verify_normalization(c, &r, &m, &pair, &three, &changed).is_err());
}

#[test]
fn the_infinity_root_must_square_to_the_leading_coefficient() {
    let (c, r) = (&mut ctx(), ring());
    let h = p(c, &r, &[1, 0, 0, 0, 4]);
    let e = construct_infinity(c, &r, &h, &r.base.one()).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::InvalidInput, "supplied split infinity root")
    );
    let two = Rational::new(c, &BigInt::from(2), &BigInt::from(1)).unwrap();
    let infinity = construct_infinity(c, &r, &h, &two).unwrap();
    verify_infinity(c, &r, &h, 1, &infinity).unwrap();
    assert_eq!(infinity.plus, p(c, &r, &[0, 0, 2]));
}
