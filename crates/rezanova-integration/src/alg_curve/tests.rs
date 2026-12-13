// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_constants::{certify_constant_field, verify_constant_field};
use crate::alg_model::qx_poly;
use crate::alg_order::tests::ctx;

/// Q(x)(y) with the monic relation Σ cᵢ(x)·yⁱ, each cᵢ given by its integer coefficients in x.
pub(crate) fn tower(c: &mut Ctx, relation: &[&[i64]]) -> AlgebraicTower<RationalFunctions> {
    let base = RationalFunctions::new(c).unwrap();
    let r = qx_ring().unwrap();
    let coefficients = relation
        .iter()
        .map(|p| {
            let poly = r
                .make(c, p.iter().map(|&v| Rational::integer(BigInt::from(v))).collect())
                .unwrap();
            Alg::Base(qx_poly(c, &base, &poly).unwrap())
        })
        .collect();
    let mut t = AlgebraicTower::new(base);
    let relation = t.ring(0, "y").unwrap().make(c, coefficients).unwrap();
    t.extend(c, "y", relation).unwrap();
    t
}

/// g = 1 + (deg D_fin + ord_u D_∞ − 2n)/2 over the exact constants.
fn genus(curve: &AlgebraicCurve) -> i64 {
    let fin = curve.finite.discriminant.degree() as i64;
    let inf = curve
        .infinity
        .discriminant
        .coefficients()
        .iter()
        .position(|v| !matches!(v, Alg::Ext(p) if p.is_zero()))
        .unwrap_or(0) as i64;
    let n = curve.coordinates.degree as i64;
    let twice = fin + inf - 2 * n;
    assert_eq!(twice % 2, 0, "genus parity");
    1 + twice / 2
}

fn certified(c: &mut Ctx, relation: &[&[i64]], scope: Scope) -> (usize, i64) {
    let t = tower(c, relation);
    let f = certify_constant_field(c, &t, 1, scope).unwrap();
    verify_constant_field(c, &t, 1, &f).unwrap();
    let s = CurveSetting::new(&t, &f, scope).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    verify_curve(c, &s, &curve).unwrap();
    let mut forged = curve.clone();
    forged.finite.traces[0] = s.scalar.ring.zero();
    assert!(verify_curve(c, &s, &forged).is_err());
    (curve.coordinates.degree, genus(&curve))
}

#[test]
fn elliptic_and_trager_curves_over_their_exact_constants() {
    let c = &mut ctx();
    for scope in [Scope::Outside, Scope::Inside] {
        // y² = x³ − x + 1: C = Q, n = 2, genus one.
        assert_eq!(certified(c, &[&[-1, 1, 0, -1], &[], &[1]], scope), (2, 1));
        // y⁴ − 2x²: C = Q(√2), y² = √2·x over C(x), n = 2, genus zero.
        assert_eq!(certified(c, &[&[0, 0, -2], &[], &[], &[], &[1]], scope), (2, 0));
        // y² = x⁵ + 1: genus two.
        assert_eq!(certified(c, &[&[-1, 0, 0, 0, 0, -1], &[], &[1]], scope), (2, 2));
    }
}
