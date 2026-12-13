// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use alloc::rc::Rc;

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

/// y² = h (h ascending), and the divisor a − b for the places (infinity, prime, index).
fn decide(h: &[i64], a: (bool, &[i64], usize), b: (bool, &[i64], usize)) -> Option<BigInt> {
    let c = &mut ctx();
    let minus: Vec<i64> = h.iter().map(|v| -v).collect();
    let t = tower(c, &[&minus, &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let pa = place(c, &s, &curve, a.0, a.1, a.2);
    let pb = place(c, &s, &curve, b.0, b.1, b.2);
    let input = [
        DivisorEntry {
            place: pa,
            coefficient: 1,
        },
        DivisorEntry {
            place: pb,
            coefficient: -1,
        },
    ];
    let d = construct_divisor(c, &s, &input).unwrap();
    let model = hyperelliptic_model(c, &s, &curve).unwrap().unwrap();
    let decision = hyper_torsion(c, &s, &curve, &model, &d).unwrap();
    verify_hyper_torsion(c, &s, &curve, &model, &d, &decision).unwrap();
    let order = decision.order();
    if let (Some(n), Some(w)) = (&order, decision.witness()) {
        let mut total = scale_divisor(c, &s, &d, 0).unwrap();
        for (g, e) in w {
            let dg = principal_divisor(c, &s, &curve, g).unwrap().divisor;
            let scaled = scale_divisor(c, &s, &dg, e.to_i64().unwrap()).unwrap();
            total = add_divisors(c, &s, &total, &scaled).unwrap();
        }
        let expected = scale_divisor(c, &s, &d, n.to_i64().unwrap()).unwrap();
        assert!(equal_divisors(c, &s, &total, &expected).unwrap());
    }
    order
}

const INFINITY: &[i64] = &[0, 1];
const AT_ZERO: &[i64] = &[0, 1];

#[test]
fn ramified_models_by_cantor() {
    // y² = x⁵ + 1: (0, ±1) − ∞ has order 5; y² = x⁵ + 3x³ + 1: not torsion.
    assert_eq!(
        decide(&[1, 0, 0, 0, 0, 1], (false, AT_ZERO, 0), (true, INFINITY, 0)),
        Some(BigInt::from(5))
    );
    assert_eq!(
        decide(&[1, 0, 0, 3, 0, 1], (false, AT_ZERO, 0), (true, INFINITY, 0)),
        None
    );
}

#[test]
fn split_models_by_the_balanced_arithmetic() {
    // y² = x⁶ + 1: (0, 1) − (0, −1) and ∞⁺ − ∞⁻ have order 3.
    let h = [1, 0, 0, 0, 0, 0, 1];
    assert_eq!(
        decide(&h, (false, AT_ZERO, 0), (false, AT_ZERO, 1)),
        Some(BigInt::from(3))
    );
    assert_eq!(
        decide(&h, (true, INFINITY, 0), (true, INFINITY, 1)),
        Some(BigInt::from(3))
    );
    // y² = x⁶ + x⁵ + x⁴ + 1: ∞⁺ − ∞⁻ is not torsion (orders 3 and 9 at 3 and 5).
    assert_eq!(
        decide(&[1, 0, 0, 0, 1, 1, 1], (true, INFINITY, 0), (true, INFINITY, 1)),
        None
    );
    // y² = x⁶ + x² + x + 1: (0, 1) − (0, −1) is not torsion.
    assert_eq!(
        decide(&[1, 1, 1, 0, 0, 0, 1], (false, AT_ZERO, 0), (false, AT_ZERO, 1)),
        None
    );
    // Schultz's curve: ∞⁺ − ∞⁻ has order 29.
    assert_eq!(
        decide(&[0, -16, 33, -12, 6, 4, 1], (true, INFINITY, 0), (true, INFINITY, 1)),
        Some(BigInt::from(29))
    );
}
