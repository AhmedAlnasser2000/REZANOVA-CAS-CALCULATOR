// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::{ConstantField, certify_constant_field};
use crate::alg_curve::tests::tower;
use crate::alg_curve::{AlgebraicCurve, certify_curve};
use crate::alg_hess::solve_hess;
use crate::alg_lattice;
use crate::alg_order::tests::ctx;
use crate::alg_residue::residue_algebra;
use crate::algebraic::{AlgebraicTower, RationalFunctions};
use crate::execution::Ctx;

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
    1 + (fin + inf - 2 * n) / 2
}

struct Case {
    t: AlgebraicTower<RationalFunctions>,
    k: ConstantField,
}

fn case(c: &mut Ctx, relation: &[&[i64]]) -> Case {
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    Case { t, k }
}

/// (\[C : Q\], n, genus).
fn shape(c: &mut Ctx, relation: &[&[i64]]) -> (usize, usize, i64) {
    let x = case(c, relation);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    (s.c.degree().unwrap(), curve.coordinates.degree, genus(&curve))
}

#[test]
fn the_reviews_stress_curves() {
    let c = &mut ctx();
    // 1a′ (y² − x³)² − 2x²: Q(√2), genus one.
    assert_eq!(
        shape(c, &[&[0, 0, -2, 0, 0, 0, 1], &[], &[0, 0, 0, -2], &[], &[1]]),
        (2, 2, 1)
    );
    // 1b (y² − x³)² + (x + 1)²: Q(i), genus one.
    assert_eq!(
        shape(c, &[&[1, 2, 1, 0, 0, 0, 1], &[], &[0, 0, 0, -2], &[], &[1]]),
        (2, 2, 1)
    );
    // 1c (y − 1)³ − 2x³: Q(∛2), n = 1.
    assert_eq!(shape(c, &[&[-1, 0, 0, -2], &[3], &[-3], &[1]]), (3, 1, 0));
    // 1d y⁴ − 2x²y² + 9x⁴: Q(√2, i), n = 1.
    assert_eq!(shape(c, &[&[0, 0, 0, 0, 9], &[], &[0, 0, -2], &[], &[1]]), (4, 1, 0));
    // 2a tacnode y² = x⁴(x³ + x + 1): genus one.
    assert_eq!(shape(c, &[&[0, 0, 0, 0, -1, -1, 0, -1], &[], &[1]]), (1, 2, 1));
    // 2b (y − x²)(y² − x³) + x⁶: genus zero.
    assert_eq!(
        shape(c, &[&[0, 0, 0, 0, 0, 1, 1], &[0, 0, 0, -1], &[0, 0, -1], &[1]]),
        (1, 3, 0)
    );
    // 4a θ² + xθ − (x³ + x − 1): genus one.
    assert_eq!(shape(c, &[&[1, -1, 0, -1], &[0, 1], &[1]]), (1, 2, 1));
    // 4b y² = x⁶ + x³ + 1 and y² = x⁵ − x + 1: genus two.
    assert_eq!(shape(c, &[&[-1, 0, 0, -1, 0, 0, -1], &[], &[1]]), (1, 2, 2));
    assert_eq!(shape(c, &[&[-1, 1, 0, 0, 0, -1], &[], &[1]]), (1, 2, 2));
    // 4c x·y³ + y² − y + (x + 2): genus zero, n = 3.
    assert_eq!(shape(c, &[&[2, 1], &[-1], &[1], &[0, 1]]), (1, 3, 0));
}

fn places_at_x(c: &mut Ctx, relation: &[&[i64]]) -> Vec<(isize, u64)> {
    let x = case(c, relation);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = s.scalar.ring.x(c).unwrap();
    let r = residue_algebra(c, &s, &curve.finite, &p).unwrap();
    let mut v: Vec<(isize, u64)> = r.factorization.factors.iter().map(|(q, m)| (q.degree(), *m)).collect();
    v.sort();
    v
}

#[test]
fn places_over_x_of_the_singular_curves() {
    let c = &mut ctx();
    // 2b: a smooth place and a cusp (e = 2) over x = 0.
    assert_eq!(
        places_at_x(c, &[&[0, 0, 0, 0, 0, 1, 1], &[0, 0, 0, -1], &[0, 0, -1], &[1]]),
        [(1, 1), (1, 2)]
    );
    // 2a: two split places over the tacnode.
    assert_eq!(
        places_at_x(c, &[&[0, 0, 0, 0, -1, -1, 0, -1], &[], &[1]]),
        [(1, 1), (1, 1)]
    );
}

/// ℓ(m·(x)_∞) and Σ weights, from Hess over the unit finite order and u^(−m)·O_∞.
fn space(c: &mut Ctx, relation: &[&[i64]], m: usize) -> (usize, i64) {
    let x = case(c, relation);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let u = s.chart.from_poly(s.chart.ring.monomial(c, s.c.one(), m).unwrap());
    let mut rows = Vec::new();
    for row in &curve.infinity.lattice.basis {
        let mut r = Vec::new();
        for v in row {
            r.push(s.chart.exact_divide(c, v, &u).unwrap());
        }
        rows.push(r);
    }
    let n = curve.coordinates.degree;
    let infinity = alg_lattice::lattice(c, &s.rules, &s.chart, &rows, n).unwrap();
    let h = solve_hess(c, &s.rules, &s.scalar, &curve.finite.lattice, &s.chart, &infinity).unwrap();
    (h.basis.len(), h.weights.iter().sum())
}

#[test]
fn riemann_roch_dimensions_on_the_genus_two_curves() {
    let c = &mut ctx();
    let even: &[&[i64]] = &[&[-1, 0, 0, -1, 0, 0, -1], &[], &[1]];
    let odd: &[&[i64]] = &[&[-1, 1, 0, 0, 0, -1], &[], &[1]];
    // Σ w = g + n − 1 − deg D, deg D = 2m.
    for (m, l) in [(0, 1), (1, 2), (3, 5)] {
        assert_eq!(space(c, even, m), (l, 3 - 2 * m as i64), "even, m = {m}");
    }
    for (m, l) in [(0, 1), (1, 2), (2, 3)] {
        assert_eq!(space(c, odd, m), (l, 3 - 2 * m as i64), "odd, m = {m}");
    }
}

#[test]
fn models_of_the_reviews_curves() {
    let c = &mut ctx();
    // 4a: Weierstrass Y² = X³ + X² + 16X − 64.
    let x = case(c, &[&[1, -1, 0, -1], &[0, 1], &[1]]);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let e = try_elliptic(c, &s, &curve.coordinates).unwrap().unwrap();
    let q = |c: &mut Ctx, v: i64| {
        s.c.of_integer(c, &BigInt::from(v.unsigned_abs()))
            .map(|a| if v < 0 { s.c.neg(c, &a).unwrap() } else { a })
            .unwrap()
    };
    let expected: Vec<CurveConstant> = [-64, 16, 1, 1].iter().map(|&v| q(c, v)).collect();
    assert_eq!(e.polynomial.coefficients(), expected.as_slice());
    assert!(try_split(c, &s, &curve.coordinates).unwrap().is_none());
    assert!(try_ramified(c, &s, &curve.coordinates).unwrap().is_some());
    // 4b: split even and ramified odd.
    let x = case(c, &[&[-1, 0, 0, -1, 0, 0, -1], &[], &[1]]);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    assert_eq!(try_split(c, &s, &curve.coordinates).unwrap().unwrap().half_degree, 3);
    assert!(try_ramified(c, &s, &curve.coordinates).unwrap().is_none());
    assert!(try_elliptic(c, &s, &curve.coordinates).unwrap().is_none());
    // 4c: TypeScript clears by the product of the denominators (x³), so its cleared coefficients are quadratic and
    // the linear-in-x shape does not apply (the review assumed the LCM).
    let x = case(c, &[&[2, 1], &[-1], &[1], &[0, 1]]);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    assert!(try_parametrization(c, &s, &curve.coordinates).unwrap().is_none());
    // y² = x and y³ + x·y + 1: linear in x.
    for relation in [&[&[0, -1][..], &[], &[1]][..], &[&[1], &[0, 1], &[], &[1]]] {
        let x = case(c, relation);
        let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
        let curve = certify_curve(c, &s).unwrap();
        let p = try_parametrization(c, &s, &curve.coordinates).unwrap().unwrap();
        assert_eq!(p.kind, ParametrizationKind::LinearX);
    }
    // 1c: degree one.
    let x = case(c, &[&[-1, 0, 0, -2], &[3], &[-3], &[1]]);
    let s = CurveSetting::new(&x.t, &x.k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let p = try_parametrization(c, &s, &curve.coordinates).unwrap().unwrap();
    assert_eq!(p.kind, ParametrizationKind::DegreeOne);
}

/// ABCL 2022 Examples 1–4: F = y⁷ − x(x³ + y² + xy)² (a measurement, run on request).
#[test]
#[ignore = "heavy: degree seven with index x^15 at x = 0"]
fn abcl_degree_seven_curve() {
    let c = &mut ctx();
    let relation: &[&[i64]] = &[
        &[0, 0, 0, 0, 0, 0, 0, -1],
        &[0, 0, 0, 0, 0, -2],
        &[0, 0, 0, -1, -2],
        &[0, 0, -2],
        &[0, -1],
        &[],
        &[],
        &[1],
    ];
    assert_eq!(shape(c, relation), (1, 7, 0));
    let mut v = places_at_x(c, relation);
    v.sort();
    assert_eq!(v, [(1, 2), (1, 3), (2, 1)]);
}
