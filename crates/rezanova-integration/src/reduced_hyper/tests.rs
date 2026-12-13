// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the reduced hyperelliptic bridges: the TypeScript tests' cases built directly over F_p (orders 2
//! and 3 in genus one, inert and degree-two split places, both infinities of a split quartic), each principal
//! witness checked against the divisor it claims, forged evidence refused, and every order checked against G3's
//! independent divisor-order search ([`crate::reduced_class::divisor_order`], TypeScript's).
use super::*;
use crate::fq::Fq;
use crate::reduced_class::divisor_order;
use crate::reduced_curve::CurveView;
use crate::reduced_curve::fixture::{ctx, elliptic, hyperelliptic};
use crate::reduced_divisor::{DivisorEntry, construct_divisor, equal_divisors, principal_divisor, scale_divisor};
use crate::reduced_place::decompose_places;
use alloc::vec;

pub(crate) fn field(c: &mut Ctx, p: u64) -> Fq {
    Fq::prime(c, &BigInt::from(p)).unwrap()
}

/// y² = h over F_p.
pub(crate) fn over(c: &mut Ctx, p: u64, h: &[i64]) -> CurveModel {
    let k = field(c, p);
    hyperelliptic(c, &k, h)
}

/// The places over a finite prime (coefficients constant first), or over u at infinity.
pub(crate) fn places(c: &mut Ctx, curve: &CurveView, prime: &[i64], infinity: bool) -> Vec<Rc<Place>> {
    let ring = &curve.order(infinity).field.ring;
    let cs: Vec<FqE> = prime
        .iter()
        .map(|n| ring.base.of_integer(c, &BigInt::from(*n)).unwrap())
        .collect();
    let p = ring.make(c, cs).unwrap();
    decompose_places(c, curve, &p, infinity)
        .unwrap()
        .places
        .into_iter()
        .map(Rc::new)
        .collect()
}

/// The place over a finite prime where y = target.
pub(crate) fn choose(c: &mut Ctx, curve: &CurveView, prime: &[i64], target: i64) -> Rc<Place> {
    let y = curve.algebra.unit(1);
    for place in places(c, curve, prime, false) {
        let value = evaluate_integral(c, curve, &place, &y).unwrap();
        if value == place.residue.of_integer(c, &BigInt::from(target)).unwrap() {
            return place;
        }
    }
    panic!("no place with that y");
}

pub(crate) fn divisor(c: &mut Ctx, curve: &CurveView, entries: &[(Rc<Place>, i64)]) -> Divisor {
    let input: Vec<DivisorEntry> = entries
        .iter()
        .map(|(place, k)| DivisorEntry {
            place: place.clone(),
            coefficient: BigInt::from(*k),
        })
        .collect();
    construct_divisor(c, curve, &input).unwrap()
}

pub(crate) fn power(c: &mut Ctx, a: &CurveAlgebra, v: &CurveValue, e: &BigInt) -> CurveValue {
    let base = if e.is_negative() {
        a.inverse(c, v).unwrap()
    } else {
        v.clone()
    };
    let mut out = a.from_integer(c, 1).unwrap();
    let mut k = e.abs();
    while !k.is_zero() {
        out = a.mul(c, &out, &base).unwrap();
        k = iadd(c, &k, &BigInt::from(-1)).unwrap();
    }
    out
}

/// div(Π f^e) = scale · divisor.
pub(crate) fn principal_witness(
    c: &mut Ctx,
    curve: &CurveView,
    witness: &[FactoredValue],
    d: &Divisor,
    scale: &BigInt,
) {
    let a = &curve.algebra;
    let mut value = a.from_integer(c, 1).unwrap();
    for f in witness {
        let p = power(c, a, &f.value, &f.exponent);
        value = a.mul(c, &value, &p).unwrap();
    }
    let principal = principal_divisor(c, curve, &value).unwrap();
    let expected = scale_divisor(c, curve, d, scale).unwrap();
    assert!(equal_divisors(c, curve, &principal, &expected).unwrap());
}

#[test]
fn cantor_orders_two_and_three_with_their_principal_witnesses() {
    for (p, h, y, expected) in [(3u64, &[0i64, -1, 0, 1][..], 0i64, 2i64), (5, &[1, 0, 0, 1], 1, 3)] {
        let c = &mut ctx();
        let k = field(c, p);
        let model = hyperelliptic(c, &k, h);
        let curve = &model.view;
        let point = choose(c, curve, &[0, 1], y);
        let infinity = places(c, curve, &[0, 1], true).remove(0);
        let d = divisor(c, curve, &[(point, 1), (infinity, -1)]);
        let proof = reduced_cantor_order(c, &model, &d).unwrap();
        assert_eq!(proof.order, BigInt::from(expected));
        principal_witness(c, curve, &proof.witness, &d, &proof.order);
        verify_reduced_cantor_order(c, &model, &d, &proof).unwrap();
        assert_eq!(divisor_order(c, curve, &d).unwrap().order, proof.order);
        let signed = scale_divisor(c, curve, &d, &BigInt::from(-expected)).unwrap();
        assert_eq!(reduced_cantor_order(c, &model, &signed).unwrap().order, BigInt::from(1));
        // Altered evidence is refused.
        let mut forged = alloc::vec::Vec::new();
        let mut x = proof.clone();
        x.terms.clear();
        forged.push(x);
        let mut x = proof.clone();
        x.witness.clear();
        forged.push(x);
        let mut x = proof.clone();
        x.order = BigInt::from(1);
        forged.push(x);
        let mut x = proof.clone();
        x.pair = proof.order_evidence.multiple.result.clone();
        forged.push(x);
        let mut x = proof.clone();
        x.order_evidence.exclusions.clear();
        forged.push(x);
        let mut x = proof.clone();
        x.order_evidence.bound.upper = BigInt::from(1);
        forged.push(x);
        for x in &forged {
            assert!(verify_reduced_cantor_order(c, &model, &d, x).is_err());
        }
    }
}

#[test]
fn inert_and_degree_two_split_places_reach_the_zero_class() {
    // y² = x³ + 1 over F_5: over x = 1, y² = 2 is not a square (an inert place); P − 2∞ = div(x − 1).
    let c = &mut ctx();
    let k = field(c, 5);
    let model = hyperelliptic(c, &k, &[1, 0, 0, 1]);
    let curve = &model.view;
    let inert = places(c, curve, &[-1, 1], false).remove(0);
    let infinity = places(c, curve, &[0, 1], true).remove(0);
    let d = divisor(c, curve, &[(inert, 1), (infinity, -2)]);
    let proof = reduced_cantor_order(c, &model, &d).unwrap();
    assert_eq!(proof.order, BigInt::from(1));
    assert!(proof.terms.iter().any(|t| t.transport.kind == CantorKind::Inert));
    principal_witness(c, curve, &proof.witness, &d, &BigInt::from(1));
    // y² = x⁵ + x³ + 1 over F_7: div(y − 1) = 3·(0, 1) + P − 5∞, P the degree-two place over x² + 1 with y = 1.
    let model = over(c, 7, &[1, 0, 0, 1, 0, 1]);
    let curve = &model.view;
    let pair = choose(c, curve, &[1, 0, 1], 1);
    let origin = choose(c, curve, &[0, 1], 1);
    let infinity = places(c, curve, &[0, 1], true).remove(0);
    let d = divisor(c, curve, &[(pair, 1), (origin, 3), (infinity, -5)]);
    let proof = reduced_cantor_order(c, &model, &d).unwrap();
    assert_eq!(proof.order, BigInt::from(1));
    assert!(
        proof
            .terms
            .iter()
            .any(|t| t.transport.place.degree == 2 && t.transport.kind == CantorKind::Split)
    );
    principal_witness(c, curve, &proof.witness, &d, &BigInt::from(1));
}

/// Every rational point of y² = x³ + 3 over F_7 (13 points, a prime group): P − ∞ has order 13, as G3's search
/// finds; and y² = x⁵ + 2x⁴ + 1 over F_3 (a prime Jacobian of order 17).
#[test]
fn cantor_orders_agree_with_the_independent_divisor_order_search() {
    let c = &mut ctx();
    let model = elliptic(c);
    let curve = &model.view;
    let infinity = places(c, curve, &[0, 1], true).remove(0);
    for x in 0..7 {
        for place in places(c, curve, &[-x, 1], false) {
            if place.degree != 1 {
                continue;
            }
            let d = divisor(c, curve, &[(place, 1), (infinity.clone(), -1)]);
            let ours = reduced_cantor_order(c, &model, &d).unwrap();
            assert_eq!(ours.order, BigInt::from(13));
            assert_eq!(divisor_order(c, curve, &d).unwrap().order, ours.order);
        }
    }
    let model = over(c, 3, &[1, 0, 0, 0, 2, 1]);
    let curve = &model.view;
    let infinity = places(c, curve, &[0, 1], true).remove(0);
    let point = choose(c, curve, &[0, 1], 1);
    let d = divisor(c, curve, &[(point, 1), (infinity, -1)]);
    let ours = reduced_cantor_order(c, &model, &d).unwrap();
    assert_eq!(ours.order, BigInt::from(17));
    assert_eq!(divisor_order(c, curve, &d).unwrap().order, ours.order);
}

#[test]
fn both_infinities_of_a_split_quartic() {
    let c = &mut ctx();
    let model = over(c, 3, &[1, 0, 0, 0, 1]);
    let curve = &model.view;
    let at = places(c, curve, &[0, 1], true);
    let d = divisor(c, curve, &[(at[0].clone(), 1), (at[1].clone(), -1)]);
    let proof = reduced_balanced_order(c, &model, &d).unwrap();
    assert_eq!(proof.order, BigInt::from(2));
    let mut kinds: Vec<BalancedKind> = proof.terms.iter().map(|t| t.transport.kind).collect();
    kinds.sort_by_key(|k| *k as u8);
    assert_eq!(kinds, vec![BalancedKind::InfinityPlus, BalancedKind::InfinityMinus]);
    principal_witness(c, curve, &proof.witness, &d, &proof.order);
    verify_reduced_balanced_order(c, &model, &d, &proof).unwrap();
    let doubled = scale_divisor(c, curve, &d, &BigInt::from(-2)).unwrap();
    assert_eq!(
        reduced_balanced_order(c, &model, &doubled).unwrap().order,
        BigInt::from(1)
    );
    let mut forged = Vec::new();
    let mut x = proof.clone();
    x.terms.clear();
    forged.push(x);
    let mut x = proof.clone();
    x.witness.clear();
    forged.push(x);
    let mut x = proof.clone();
    x.order = BigInt::from(1);
    forged.push(x);
    let mut x = proof.clone();
    x.result.n = iadd(c, &x.result.n, &BigInt::from(1)).unwrap();
    forged.push(x);
    let mut x = proof.clone();
    x.order_evidence.exclusions.clear();
    forged.push(x);
    for x in &forged {
        assert!(verify_reduced_balanced_order(c, &model, &d, x).is_err());
    }
}

/// ∞⁺ − ∞⁻ on y² = x⁶ + 4x⁵ + 6x⁴ − 12x³ + 33x² − 16x has order 29 over F_7 and F_11 (the TypeScript tests' class
/// (1, 0, 2)); a finite point minus ∞⁺ on y² = x⁴ + 1 over F_5; each order checked against G3's search.
#[test]
fn balanced_orders_agree_with_the_independent_divisor_order_search() {
    let c = &mut ctx();
    for p in [7u64, 11] {
        let model = over(c, p, &[0, -16, 33, -12, 6, 4, 1]);
        let curve = &model.view;
        let at = places(c, curve, &[0, 1], true);
        let d = divisor(c, curve, &[(at[0].clone(), 1), (at[1].clone(), -1)]);
        let ours = reduced_balanced_order(c, &model, &d).unwrap();
        assert_eq!(ours.order, BigInt::from(29));
        principal_witness(c, curve, &ours.witness, &d, &ours.order);
        assert_eq!(divisor_order(c, curve, &d).unwrap().order, ours.order);
    }
    let model = over(c, 5, &[1, 0, 0, 0, 1]);
    let curve = &model.view;
    let at = places(c, curve, &[0, 1], true);
    let point = choose(c, curve, &[0, 1], 1);
    let d = divisor(c, curve, &[(point, 1), (at[0].clone(), -1)]);
    let ours = reduced_balanced_order(c, &model, &d).unwrap();
    principal_witness(c, curve, &ours.witness, &d, &ours.order);
    assert_eq!(divisor_order(c, curve, &d).unwrap().order, ours.order);
}
