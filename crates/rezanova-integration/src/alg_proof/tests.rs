// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L36 tests: G13's answers as log parts, checked by multiplication and differentiation only.

use super::*;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_decision::{Answer, Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_infinity::reducer;
use crate::alg_log_term::{log_inputs, split_extension};
use crate::alg_order::tests::ctx;
use crate::alg_primitive::{native_primitive, primitive};

fn px(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Alg<Element> {
    let mut out = Vec::new();
    for &v in cs {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    let p = s.chart.ring.make(c, out).unwrap();
    poly_native(c, s, &p).unwrap()
}

/// P(x)/(Q(x)·y).
fn over_y(c: &mut Ctx, s: &CurveSetting<'_>, p: &[i64], q: &[i64]) -> Alg<Element> {
    let (p, q) = (px(c, s, p), px(c, s, q));
    let y = s.owner.generator(c).unwrap();
    let d = s.owner.mul(c, &q, &y).unwrap();
    s.owner.exact_divide(c, &p, &d).unwrap()
}

type Input = dyn Fn(&mut Ctx, &CurveSetting<'_>) -> Alg<Element>;

/// The decision's kind and whether φ is as it should be (zero for an answer, nonzero and G13's ω for a holomorphic
/// remainder).
fn remainder_of(relation: &[&[i64]], input: &Input) -> (&'static str, bool) {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let r = reducer(c, &s, &curve, &geometry).unwrap();
    let h = input(c, &s);
    let proof = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
    let constants = proof_constants(&s).unwrap();
    let e = embed(c, s.owner, &constants).unwrap();
    let part = match &proof.decision {
        Decision::GenusZero(x) => trace_log_part(c, &s, &e, &x.primitive).unwrap(),
        Decision::Elementary(_, a) => match &**a {
            Answer::Trace(x) => trace_log_part(c, &s, &e, &x.primitive).unwrap(),
            Answer::Native(x) => native_log_part(c, &s, &e, &x.primitive).unwrap(),
        },
        Decision::Holomorphic(path, omega, _) => {
            let extension = split_extension(c, &s, &path.split).unwrap();
            let (trace, native) = log_inputs(c, extension, &path.logarithms).unwrap();
            let base = primitive(c, &s, &curve, &path.field_part, &trace).unwrap();
            let p = native_primitive(c, &s, base, &native).unwrap();
            let part = native_log_part(c, &s, &e, &p).unwrap();
            let phi = remainder(c, &e, &h, &part).unwrap();
            return ("holomorphic", phi == *omega && !s.owner.is_zero(&phi));
        }
        _ => return ("other", false),
    };
    let phi = remainder(c, &e, &h, &part).unwrap();
    ("elementary", s.owner.is_zero(&phi))
}

const ELLIPTIC: &[&[i64]] = &[&[-1, 0, 0, -1], &[], &[1]];

#[test]
fn elementary_answers_differentiate_back() {
    // −3/(x² + 2x + 4) + (3x³ + 8x² − 2x + 8)/(2x(x² + 2x + 4)y) on y² = x³ + 1 (two orders, C′ ≠ C).
    let two_orders = |c: &mut Ctx, s: &CurveSetting<'_>| {
        let q = px(c, s, &[4, 2, 1]);
        let three = px(c, s, &[-3]);
        let first = s.owner.exact_divide(c, &three, &q).unwrap();
        let second = over_y(c, s, &[8, -2, 8, 3], &[0, 8, 4, 2]);
        s.owner.add(c, &first, &second).unwrap()
    };
    assert_eq!(remainder_of(ELLIPTIC, &two_orders), ("elementary", true));
    // 3x²/(2y) = y′: a field part only.
    let derivative_of_y = |c: &mut Ctx, s: &CurveSetting<'_>| over_y(c, s, &[0, 0, 3], &[2]);
    assert_eq!(remainder_of(ELLIPTIC, &derivative_of_y), ("elementary", true));
}

#[test]
fn holomorphic_remainder_is_nonzero() {
    let one_over_y = |c: &mut Ctx, s: &CurveSetting<'_>| over_y(c, s, &[1], &[1]);
    assert_eq!(remainder_of(ELLIPTIC, &one_over_y), ("holomorphic", true));
}
