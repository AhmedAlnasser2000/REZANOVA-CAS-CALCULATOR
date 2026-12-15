// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L34 tests: forged components refused, the shared screens, the scaled argument's uniqueness.

use super::*;
use alloc::vec::Vec;

use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_decision::{Decision, decide};
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_infinity::reducer;
use crate::alg_order::tests::ctx;

fn px(c: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> Alg<Element> {
    let mut out = Vec::new();
    for &v in cs {
        out.push(s.c.of_integer(c, &BigInt::from(v)).unwrap());
    }
    let p = s.chart.ring.make(c, out).unwrap();
    poly_native(c, s, &p).unwrap()
}

type Check = dyn Fn(&mut Ctx, &CurveSetting<'_>, &AlgebraicCurve, &ResidueSplitting, &ResidueRelations, &Logarithms);

/// h = P(x)/(Q(x)·y) on the curve of `relation`; `check` gets the decision's split, relations and log part.
fn with_logs(relation: &[&[i64]], p: &[i64], q: &[i64], check: &Check) {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let r = reducer(c, &s, &curve, &geometry).unwrap();
    let (n, d, y) = (px(c, &s, p), px(c, &s, q), s.owner.generator(c).unwrap());
    let d = s.owner.mul(c, &d, &y).unwrap();
    let h = s.owner.exact_divide(c, &n, &d).unwrap();
    let proof = decide(c, &s, &curve, &geometry, &r, &h).unwrap();
    let path = match &proof.decision {
        Decision::Elementary(p, _) | Decision::Holomorphic(p, ..) | Decision::NonTorsion(p) => p,
        _ => panic!("no log part"),
    };
    let (split, relations, logarithms) = path.split_route().unwrap();
    check(c, &s, &curve, split, relations, logarithms);
}

#[test]
fn forged_components_are_refused() {
    // y² = x³ + 1, ∫dx/(2xy): one log term of an order-3 witness.
    with_logs(
        &[&[-1, 0, 0, -1], &[], &[1]],
        &[1],
        &[0, 2],
        &|c, s, curve, split, relations, logs| {
            verify_logarithms(c, s, curve, split, relations, logs).unwrap();
            assert_eq!(logs.components.len(), 1);
            assert_eq!(logs.components[0].order, BigInt::from(3));
            let y = s.owner.generator(c).unwrap();
            let mut forged = logs.clone();
            forged.components[0].argument = s.owner.mul(c, &forged.components[0].argument, &y).unwrap();
            assert!(verify_logarithms(c, s, curve, split, relations, &forged).is_err());
            let mut forged = logs.clone();
            let two = s.c.of_integer(c, &BigInt::from(2)).unwrap();
            forged.components[0].weight = s.c.mul(c, &forged.components[0].weight, &two).unwrap();
            assert!(verify_logarithms(c, s, curve, split, relations, &forged).is_err());
            let mut forged = logs.clone();
            forged.components[0].factors[0].1 += 1;
            assert!(verify_logarithms(c, s, curve, split, relations, &forged).is_err());
            let mut forged = logs.clone();
            if let LogOutcome::Complete { native, .. } = &mut forged.outcome {
                *native = s.owner.add(c, native, &y).unwrap();
            }
            assert!(verify_logarithms(c, s, curve, split, relations, &forged).is_err());
            let mut forged = logs.clone();
            forged.outcome = LogOutcome::NonTorsion(0, Box::new(forged.components.remove(0).torsion));
            assert!(verify_logarithms(c, s, curve, split, relations, &forged).is_err());
        },
    );
}

#[test]
fn shared_screens_and_the_scaled_argument() {
    // y² = x³ − 2, ∫dx/((x − 3)y): (3, ±5) has infinite order; the only divisor is not torsion.
    with_logs(
        &[&[2, 0, 0, -1], &[], &[1]],
        &[1],
        &[-3, 1],
        &|c, s, curve, split, relations, logs| {
            verify_logarithms(c, s, curve, split, relations, logs).unwrap();
            assert!(matches!(
                logs.outcome,
                LogOutcome::Refuted(0, _) | LogOutcome::NonTorsion(0, _)
            ));
            assert!(logs.components.is_empty());
        },
    );
    // y² = x⁵ + 1, ∫dx/(xy): order 5; λ·F scales to the same F for any λ ≠ 0 in C.
    with_logs(
        &[&[-1, 0, 0, 0, 0, -1], &[], &[1]],
        &[1],
        &[0, 1],
        &|c, s, curve, split, relations, logs| {
            verify_logarithms(c, s, curve, split, relations, logs).unwrap();
            let f = &logs.components[0].argument;
            let seven = px(c, s, &[-7]);
            let scaled = s.owner.mul(c, f, &seven).unwrap();
            let (g, k) = normalize(c, s, curve, &scaled).unwrap();
            assert_eq!(&g, f);
            assert_eq!(k, s.c.of_integer(c, &BigInt::from(-7)).unwrap());
            let product = expand(c, s, &logs.components[0].torsion.witness().unwrap()).unwrap();
            let (h, _) = normalize(c, s, curve, &product).unwrap();
            assert_eq!(&h, f);
        },
    );
}
