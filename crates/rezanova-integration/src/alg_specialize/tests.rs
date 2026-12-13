// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::tests::tower;
use crate::alg_curve::{AlgebraicCurve, CurveConstant, certify_curve};
use crate::alg_divisor::{DivisorEntry as SourceEntry, construct_divisor as source_divisor};
use crate::alg_ideal::Orders;
use crate::alg_order::tests::ctx;
use crate::alg_place::decompose_places as source_places;
use crate::alg_reduction::find_good_reduction;
use crate::execution::Ctx;
use crate::field::Ring;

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

fn shape(d: &Divisor) -> Vec<(BigInt, u64, bool)> {
    let mut out: Vec<_> = d
        .entries
        .iter()
        .map(|e| (e.coefficient.clone(), e.place.degree, e.place.infinity))
        .collect();
    out.sort();
    out
}

#[test]
fn places_and_divisors_specialize_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ − x + 1 (discriminant −23): good at 3 and at 5.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let at3 = find_good_reduction(c, &s, &curve, None, &[], &mut |_, _| Ok(())).unwrap();
    let at5 = find_good_reduction(c, &s, &curve, Some(3), &[], &mut |_, _| Ok(())).unwrap();
    assert_eq!(at5.number.prime.characteristic(), 5);
    // P₊ − P₋ over x = 1 (y = ±1) stays a difference of two rational places.
    let plus = place(c, &s, &curve, false, &[-1, 1], 0);
    let minus = place(c, &s, &curve, false, &[-1, 1], 1);
    let d = source_divisor(
        c,
        &s,
        &[
            SourceEntry {
                place: plus.clone(),
                coefficient: 1,
            },
            SourceEntry {
                place: minus.clone(),
                coefficient: -1,
            },
        ],
    )
    .unwrap();
    let proof = specialize_divisor(c, &s, &at3, &d).unwrap();
    assert_eq!(
        shape(&proof.divisor),
        [(BigInt::from(-1), 1, false), (BigInt::from(1), 1, false)]
    );
    verify_divisor_specialization(c, &s, &at3, &d, &proof).unwrap();
    // The place over x² + 1 (y² = 1 − 2i is not a square in Q(i): degree 4) stays one place at 3 (1 + i is not a
    // square in F₉), and at 5 splits over x − 2 (y² = 2, a non-residue: degree 2) and x + 2 (y² = 0: ramified,
    // coefficient 2).
    let quartic = place(c, &s, &curve, false, &[1, 0, 1], 0);
    assert_eq!(quartic.degree, 4);
    let infinity = place(c, &s, &curve, true, &[0, 1], 0);
    let d = source_divisor(
        c,
        &s,
        &[
            SourceEntry {
                place: quartic.clone(),
                coefficient: 1,
            },
            SourceEntry {
                place: infinity.clone(),
                coefficient: -4,
            },
        ],
    )
    .unwrap();
    let p3 = specialize_divisor(c, &s, &at3, &d).unwrap();
    assert_eq!(
        shape(&p3.divisor),
        [(BigInt::from(-4), 1, true), (BigInt::from(1), 4, false)]
    );
    let p5 = specialize_divisor(c, &s, &at5, &d).unwrap();
    assert_eq!(
        shape(&p5.divisor),
        [
            (BigInt::from(-4), 1, true),
            (BigInt::from(1), 2, false),
            (BigInt::from(2), 1, false)
        ]
    );
    assert_eq!(p5.places[0].decompositions.len(), 2);
    verify_divisor_specialization(c, &s, &at5, &d, &p5).unwrap();
    // A forged coefficient, a dropped valuation row and a proof from the other prime are refused.
    let mut forged = p5.clone();
    forged.places[0].divisor.entries[0].coefficient = BigInt::from(3);
    assert!(verify_divisor_specialization(c, &s, &at5, &d, &forged).is_err());
    let mut forged = p5.clone();
    forged.places[0].valuations.pop();
    assert!(verify_divisor_specialization(c, &s, &at5, &d, &forged).is_err());
    assert!(verify_divisor_specialization(c, &s, &at5, &d, &p3).is_err());
    // A base prime that is not square-free at the prime (x² − 5 at 5) is a rejection: the search moves on.
    let ramified = place(c, &s, &curve, false, &[-5, 0, 1], 0);
    let e = specialize_place(c, &s, &at5, &ramified).unwrap_err();
    assert_eq!(
        (e.code, e.reason.as_str()),
        (Code::Rejected, "place base-prime separability")
    );
}
