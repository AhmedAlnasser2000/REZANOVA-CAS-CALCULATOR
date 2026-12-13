// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::tests::tower;
use crate::alg_curve::{CurveConstant, certify_curve};
use crate::alg_divisor::{DivisorEntry as SourceEntry, construct_divisor as source_divisor};
use crate::alg_ideal::Orders;
use crate::alg_order::tests::ctx;
use crate::alg_place::{Place as SourcePlace, decompose_places as source_places};
use crate::field::Ring;
use crate::poly::Poly;

fn poly(c: &mut Ctx, s: &CurveSetting<'_>, infinity: bool, coefficients: &[i64]) -> Poly<CurveConstant> {
    let mut out = Vec::new();
    for &v in coefficients {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    s.chart_of(infinity).ring.make(c, out).unwrap()
}

fn place(
    c: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    infinity: bool,
    p: &[i64],
    i: usize,
) -> Rc<SourcePlace> {
    let orders = Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    };
    let prime = poly(c, s, infinity, p);
    source_places(c, s, orders, &prime, infinity).unwrap().places[i].clone()
}

/// P − O on y² = x³ + a·x + b for the place over x − x₀ with index i.
fn point_minus_origin(c: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, x0: i64, i: usize) -> SourceDivisor {
    let p = place(c, s, curve, false, &[-x0, 1], i);
    let o = place(c, s, curve, true, &[0, 1], 0);
    source_divisor(
        c,
        s,
        &[
            SourceEntry {
                place: p,
                coefficient: 1,
            },
            SourceEntry {
                place: o,
                coefficient: -1,
            },
        ],
    )
    .unwrap()
}

#[test]
fn a_three_torsion_point_has_order_three_at_every_screen() {
    let c = &mut ctx();
    // y² = x³ + 1, P = (0, ±1) of order 3 (bad at 2 and 3: the primes are 5, 7, 11).
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let d = point_minus_origin(c, &s, &curve, 0, 0);
    let proof = torsion_order(c, &s, &curve, &d).unwrap();
    assert_eq!(*proof.candidate(), BigInt::from(3));
    assert!(!proof.refuted());
    let primes: Vec<u64> = core::iter::once(&proof.first.reduction)
        .chain(proof.screens.iter().map(|s| &s.reduction))
        .map(|r| r.number.prime.characteristic())
        .collect();
    assert_eq!(primes, [5, 7, 11]);
    verify_torsion_order(c, &s, &curve, &d, &proof).unwrap();
    // A forged screen is refused.
    let mut forged = proof.clone();
    forged.screens[0].smaller[0].1 = true;
    assert!(verify_torsion_order(c, &s, &curve, &d, &forged).is_err());
}

#[test]
fn a_point_of_infinite_order_is_refuted_at_the_second_prime() {
    let c = &mut ctx();
    // y² = x³ − 2, P = (3, ±5): reduced orders 2 at 5 and 7 at 7 (exact checks in the G12 notes).
    let t = tower(c, &[&[2, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let d = point_minus_origin(c, &s, &curve, 3, 0);
    let proof = torsion_order(c, &s, &curve, &d).unwrap();
    assert_eq!(*proof.candidate(), BigInt::from(2));
    assert_eq!(proof.first.reduction.number.prime.characteristic(), 5);
    assert!(proof.refuted());
    assert_eq!(proof.screens.len(), 1);
    assert_eq!(proof.screens[0].reduction.number.prime.characteristic(), 7);
    assert!(!proof.screens[0].annihilated);
    verify_torsion_order(c, &s, &curve, &d, &proof).unwrap();
}

#[test]
fn class_keys_and_class_representatives_agree_on_multiples() {
    let c = &mut ctx();
    // y² = x³ + 2x + 1, P = (0, ±1): reduced orders 7 at 3 and 5 at 7 (exact checks in the G12 notes).
    let t = tower(c, &[&[-1, -2, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let d = point_minus_origin(c, &s, &curve, 0, 0);
    let (reduction, specialization) = reduce_at(c, &s, &curve, &d, &[]).unwrap();
    assert_eq!(reduction.number.prime.characteristic(), 3);
    let view = &reduction.model.view;
    let keys = group(c, view, &specialization.divisor).unwrap();
    assert!(matches!(keys, Group::Keys(..)));
    let anchor = infinity_anchor(c, view).unwrap();
    let empty = scale_divisor(c, view, &specialization.divisor, &BigInt::ZERO).unwrap();
    let zero = reduce_class(c, view, &anchor, &empty).unwrap();
    let one = reduce_class(c, view, &anchor, &specialization.divisor).unwrap();
    let classes = Group::Classes(alloc::boxed::Box::new((zero, one)));
    for k in 1..=15u64 {
        let k = BigInt::from(k);
        let a = multiple_vanishes(c, view, &keys, &k).unwrap();
        let b = multiple_vanishes(c, view, &classes, &k).unwrap();
        assert_eq!((a, b), (irem(c, &k, &BigInt::from(7)).unwrap().is_zero(), a));
    }
}
