// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L35 tests: exact answers (each elementary answer is checked inside by differentiating it back; every decision is
//! verified).

use super::*;
use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_infinity::reducer;
use crate::alg_order::tests::ctx;
use crate::field::IntegralDomain;
use rezanova_bigint::BigInt;

/// What a decision showed.
#[derive(Debug)]
pub(crate) struct Seen {
    pub(crate) kind: &'static str,
    pub(crate) reason: Option<&'static str>,
    /// The components' orders, sorted.
    pub(crate) orders: Vec<u64>,
    /// The answer's log terms.
    pub(crate) terms: usize,
    /// \[C′ : Q\] (the largest rupture field's degree on G16's route).
    pub(crate) degree: usize,
}

pub(crate) type Input = dyn Fn(&mut Ctx, &CurveSetting<'_>) -> Alg<Element>;

pub(crate) fn px(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Alg<Element> {
    let mut out = Vec::new();
    for &v in cs {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    let p = s.chart.ring.make(c, out).unwrap();
    poly_native(c, s, &p).unwrap()
}

pub(crate) fn y(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    s.owner.generator(c).unwrap()
}

pub(crate) fn div(c: &mut Ctx, s: &CurveSetting<'_>, a: &Alg<Element>, b: &Alg<Element>) -> Alg<Element> {
    s.owner.exact_divide(c, a, b).unwrap()
}

pub(crate) fn mul(c: &mut Ctx, s: &CurveSetting<'_>, a: &Alg<Element>, b: &Alg<Element>) -> Alg<Element> {
    s.owner.mul(c, a, b).unwrap()
}

pub(crate) fn add(c: &mut Ctx, s: &CurveSetting<'_>, a: &Alg<Element>, b: &Alg<Element>) -> Alg<Element> {
    s.owner.add(c, a, b).unwrap()
}

/// P(x)/(Q(x)·y).
pub(crate) fn over_y(c: &mut Ctx, s: &CurveSetting<'_>, p: &[i64], q: &[i64]) -> Alg<Element> {
    let (p, q, y) = (px(c, s, p), px(c, s, q), y(c, s));
    let d = mul(c, s, &q, &y);
    div(c, s, &p, &d)
}

pub(crate) fn decide_on(relation: &[&[i64]], input: &Input) -> Seen {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let r = reducer(c, &s, &curve, &geometry).unwrap();
    let h = input(c, &s);
    let proof = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
    verify_decision(c, &s, &curve, &geometry, &r, &h, &proof).unwrap();
    let (kind, reason) = proof.kind();
    let (mut orders, degree) = match &proof.decision {
        Decision::Elementary(p, _) | Decision::Holomorphic(p, ..) | Decision::NonTorsion(p) => match &p.route {
            ResidueRoute::Split(r) => (
                r.logarithms
                    .components
                    .iter()
                    .map(|x| x.order.to_u64().unwrap())
                    .collect(),
                r.split.splitting.target.top().degree().unwrap(),
            ),
            ResidueRoute::Rupture(r) => (
                crate::alg_rupture::components(r)
                    .map(|x| x.order.to_u64().unwrap())
                    .collect(),
                r.fields
                    .iter()
                    .map(|f| f.extension.change.constants.top().degree().unwrap())
                    .max()
                    .unwrap_or(1),
            ),
        },
        _ => (Vec::new(), 1),
    };
    orders.sort_unstable();
    let terms = summary(&proof).map_or(0, |(_, n)| n);
    Seen {
        kind,
        reason,
        orders,
        terms,
        degree,
    }
}

pub(crate) const ELLIPTIC: &[&[i64]] = &[&[-1, 0, 0, -1], &[], &[1]];
pub(crate) const GENUS_TWO: &[&[i64]] = &[&[-1, 0, 0, 0, 0, -1], &[], &[1]];
pub(crate) const SCHULTZ: &[&[i64]] = &[&[0, 16, -33, 12, -6, -4, -1], &[], &[1]];
pub(crate) const KLEIN: &[&[i64]] = &[&[0, 1], &[0, 0, 0, 1], &[], &[1]];
pub(crate) const FERMAT: &[&[i64]] = &[&[-1, 0, 0, 0, 1], &[], &[], &[], &[1]];
pub(crate) const LEGENDRE: &[&[i64]] = &[&[0, 1, 0, -1], &[], &[1]];
pub(crate) const MORDELL: &[&[i64]] = &[&[2, 0, 0, -1], &[], &[1]];
pub(crate) const CONIC: &[&[i64]] = &[&[-1, 0, -1], &[], &[1]];

fn elementary(seen: &Seen, orders: &[u64], degree: usize) {
    assert_eq!((seen.kind, seen.reason), ("elementary", None), "{seen:?}");
    assert_eq!((seen.orders.as_slice(), seen.degree), (orders, degree), "{seen:?}");
    assert_eq!(seen.terms, orders.len(), "{seen:?}");
}

/// −3/(x² + 2x + 4) + (3x³ + 8x² − 2x + 8)/(2x(x² + 2x + 4)y) on y² = x³ + 1 (the outside review's 5(a)).
pub(crate) fn two_orders(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let q = px(c, s, &[4, 2, 1]);
    let three = px(c, s, &[-3]);
    let first = div(c, s, &three, &q);
    let second = over_y(c, s, &[8, -2, 8, 3], &[0, 8, 4, 2]);
    add(c, s, &first, &second)
}

pub(crate) fn one_over_xy(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[1], &[0, 1])
}

pub(crate) fn one_plus_x_over_xy(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[1, 1], &[0, 1])
}

/// y²/(x(x³ + 3y²)) on the Klein quartic.
pub(crate) fn klein(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let y = y(c, s);
    let y2 = mul(c, s, &y, &y);
    let three = px(c, s, &[3]);
    let t = mul(c, s, &three, &y2);
    let x3 = px(c, s, &[0, 0, 0, 1]);
    let q = add(c, s, &x3, &t);
    let x = px(c, s, &[0, 1]);
    let d = mul(c, s, &x, &q);
    div(c, s, &y2, &d)
}

/// (y² + 1)/(2xy³) on the Fermat quartic.
pub(crate) fn fermat(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let y = y(c, s);
    let y2 = mul(c, s, &y, &y);
    let one = px(c, s, &[1]);
    let n = add(c, s, &y2, &one);
    let y3 = mul(c, s, &y2, &y);
    let two_x = px(c, s, &[0, 2]);
    let d = mul(c, s, &two_x, &y3);
    div(c, s, &n, &d)
}

pub(crate) fn degree_six(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[-2, 0, 0, 1], &[4, 0, 0, 1])
}

/// 1/(2x) on y² = x³ − x (algebraic-decision-divisors, order 2).
pub(crate) fn order_two(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let one = px(c, s, &[1]);
    let two_x = px(c, s, &[0, 2]);
    div(c, s, &one, &two_x)
}

/// (y + 1)/(2xy) on y² = x³ + 1 (algebraic-decision-divisors, order 3).
pub(crate) fn order_three(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let y = y(c, s);
    let one = px(c, s, &[1]);
    let n = add(c, s, &y, &one);
    let two_x = px(c, s, &[0, 2]);
    let d = mul(c, s, &two_x, &y);
    div(c, s, &n, &d)
}

/// 1/((x − 3)y) on y² = x³ − 2 (algebraic-decision-divisors, non-torsion third kind).
pub(crate) fn third_kind(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[1], &[-3, 1])
}

/// (6x³ − 20x² + 8x + 4)/((2x − 1)(x³ − 2x² + 1)y) on y² = x³ + 1 (Schultz's dependent residues).
pub(crate) fn dependent(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let a = px(c, s, &[-1, 2]);
    let b = px(c, s, &[1, 0, -2, 1]);
    let q = mul(c, s, &a, &b);
    let y = y(c, s);
    let d = mul(c, s, &q, &y);
    let n = px(c, s, &[4, 8, -20, 6]);
    div(c, s, &n, &d)
}

/// (29x² + 18x − 3)/y on Schultz's genus-two curve (algebraic-decision-order29).
pub(crate) fn order_twenty_nine(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[-3, 18, 29], &[1])
}

/// R + 1: (29x² + 18x − 2)/y.
pub(crate) fn r_plus_one(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[-2, 18, 29], &[1])
}

pub(crate) fn x_over_y(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[0, 1], &[1])
}

pub(crate) fn one_over_y(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    over_y(c, s, &[1], &[1])
}

#[test]
fn two_log_terms_of_orders_three_and_two() {
    // ∫ = (1/3)log((y−1)/(y+1)) + (√−3/2)log((y − 2ω²x + 1)/(y − 2ωx + 1)) (checked exactly beforehand).
    elementary(&decide_on(ELLIPTIC, &two_orders), &[2, 3], 2);
}

#[test]
fn torsion_residues_with_a_holomorphic_remainder_in_genus_two() {
    // y² = x⁵ + 1: ∫dx/(xy) = (1/5)log((y−1)/(y+1)); adding dx/y leaves that holomorphic remainder.
    elementary(&decide_on(GENUS_TWO, &one_over_xy), &[5], 1);
    let seen = decide_on(GENUS_TWO, &one_plus_x_over_xy);
    assert_eq!((seen.reason, seen.orders.as_slice()), (Some(HOLOMORPHIC), &[5][..]));
}

#[test]
fn plane_quartics_klein_and_fermat() {
    // Klein: (1/7)log(x²y), order 7; Fermat: (1/4)log((y−1)/(y+1)), order 4 (neither hyperelliptic).
    elementary(&decide_on(KLEIN, &klein), &[7], 1);
    elementary(&decide_on(FERMAT, &fermat), &[4], 1);
}

#[test]
fn residues_over_a_degree_six_field() {
    // ∫(x³ − 2)/((x³ + 4)y) dx: residues ∓b√−3/6 over b³ = −4, two log terms of order 3.
    elementary(&decide_on(ELLIPTIC, &degree_six), &[3, 3], 6);
}

#[test]
fn the_slow_cases_integrals() {
    elementary(&decide_on(LEGENDRE, &order_two), &[2], 1);
    elementary(&decide_on(ELLIPTIC, &order_three), &[3], 1);
    assert_eq!(decide_on(MORDELL, &third_kind).reason, Some(NON_TORSION));
    elementary(&decide_on(ELLIPTIC, &dependent), &[1], 2);
}

#[test]
fn schultz_order_twenty_nine_and_the_r_plus_one_pair() {
    elementary(&decide_on(SCHULTZ, &order_twenty_nine), &[29], 1);
    let seen = decide_on(SCHULTZ, &r_plus_one);
    assert_eq!((seen.reason, seen.orders.as_slice()), (Some(HOLOMORPHIC), &[29][..]));
}

#[test]
fn infinity_and_genus_zero() {
    // x·dx/y on y² = x³ + 1 has a double pole at infinity that no function removes; dx/y on y² = x² + 1 is elementary.
    assert_eq!(decide_on(ELLIPTIC, &x_over_y).reason, Some(INFINITY_OBSTRUCTION));
    assert_eq!(decide_on(CONIC, &one_over_y).kind, "elementary");
}

#[test]
#[ignore = "measurement: each case's time, the decision and its verifier included (cargo test --release)"]
fn timing_cases() {
    extern crate std;
    let cases: [(&str, &[&[i64]], &Input); 14] = [
        ("review 5(a): orders 3 and 2", ELLIPTIC, &two_orders),
        ("review 5(b): companion, order 5", GENUS_TWO, &one_over_xy),
        ("review 5(b): holomorphic remainder", GENUS_TWO, &one_plus_x_over_xy),
        ("review 5(c): Klein, order 7", KLEIN, &klein),
        ("review 5(c): Fermat, order 4", FERMAT, &fermat),
        ("review 5(d): degree-six residues", ELLIPTIC, &degree_six),
        ("divisors: order 2", LEGENDRE, &order_two),
        ("divisors: order 3", ELLIPTIC, &order_three),
        ("divisors: non-torsion third kind", MORDELL, &third_kind),
        ("divisors: Schultz's dependent residues", ELLIPTIC, &dependent),
        ("order29: Schultz's integral", SCHULTZ, &order_twenty_nine),
        ("order29: R + 1", SCHULTZ, &r_plus_one),
        ("infinity obstruction", ELLIPTIC, &x_over_y),
        ("genus zero", CONIC, &one_over_y),
    ];
    for (name, relation, f) in cases {
        let started = std::time::Instant::now();
        let seen = decide_on(relation, f);
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        std::println!("{ms:9.1} ms  {name}: {} {:?} {:?}", seen.kind, seen.reason, seen.orders);
    }
}
