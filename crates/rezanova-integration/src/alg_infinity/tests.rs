// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_order::tests::ctx;
use crate::rational::Rational;

fn q(ctx: &mut Ctx, s: &CurveSetting<'_>, n: i64, d: i64) -> CurveConstant {
    let v = Rational::new(ctx, &BigInt::from(n), &BigInt::from(d)).unwrap();
    s.c.rational(ctx, &v).unwrap()
}

fn poly(ctx: &mut Ctx, s: &CurveSetting<'_>, cs: &[(i64, i64)]) -> P {
    let v: Vec<_> = cs.iter().map(|&(n, d)| q(ctx, s, n, d)).collect();
    s.scalar.ring.make(ctx, v).unwrap()
}

/// Schultz's full system (with Mⱼᵢ in his notation, our rows): unknown pᵢ of degree ≤ N − δᵢ and gⱼ of degree
/// < deg b − δⱼ with aⱼ = b·pⱼ′ + (b/E)·Σᵢ pᵢMᵢⱼ + gⱼ. Returns (p, g) or none when inconsistent.
fn dense(ctx: &mut Ctx, s: &CurveSetting<'_>, normal: &NormalBasis, a: &[P], b: &P) -> Option<(Vec<P>, Vec<P>)> {
    let r = &s.scalar.ring;
    let c = &s.c;
    let n = a.len();
    let d = degree(b);
    let big_n = top_weight(a, &normal.weights, d)?.max(0);
    let t = exact_divide(ctx, r, b, &normal.connection.denominator).unwrap();
    // Unknown slots: (kind, i, power).
    let mut slots: Vec<(bool, usize, usize)> = Vec::new();
    for (i, w) in normal.weights.iter().enumerate().take(n) {
        for k in 0..=(big_n - w).max(-1) {
            if k >= 0 {
                slots.push((true, i, k as usize));
            }
        }
        for k in 0..(d - w).max(0) {
            slots.push((false, i, k as usize));
        }
    }
    // Each slot's image in coordinate j, as polynomials.
    let mut images: Vec<Vec<P>> = Vec::new();
    for &(is_p, i, k) in &slots {
        let mono = r.monomial(ctx, c.one(), k).unwrap();
        let mut column = vec![r.zero(); n];
        if is_p {
            let dm = r.derivative(ctx, &mono).unwrap();
            column[i] = r.mul(ctx, b, &dm).unwrap();
            for j in 0..n {
                let m = r.mul(ctx, &mono, &normal.connection.matrix[i][j]).unwrap();
                let m = r.mul(ctx, &t, &m).unwrap();
                column[j] = r.add(ctx, &column[j], &m).unwrap();
            }
        } else {
            column[i] = mono;
        }
        images.push(column);
    }
    let rows = images
        .iter()
        .flatten()
        .map(|p| p.degree().max(0) as usize + 1)
        .max()
        .unwrap_or(1)
        .max(a.iter().map(|p| p.degree().max(0) as usize + 1).max().unwrap_or(1));
    let mut matrix = Vec::new();
    let mut rhs = Vec::new();
    for j in 0..n {
        for e in 0..rows {
            matrix.push(
                images
                    .iter()
                    .map(|col| col[j].coefficient(e).cloned().unwrap_or_else(|| c.zero()))
                    .collect(),
            );
            rhs.push(a[j].coefficient(e).cloned().unwrap_or_else(|| c.zero()));
        }
    }
    let system = LinearSystem {
        columns: slots.len(),
        matrix,
        rhs,
    };
    let Outcome::Consistent { particular, .. } = solve_linear_system(ctx, c, &system).unwrap().outcome else {
        return None;
    };
    let mut p = vec![r.zero(); n];
    let mut g = vec![r.zero(); n];
    for (&(is_p, i, k), v) in slots.iter().zip(&particular) {
        let m = r.monomial(ctx, v.clone(), k).unwrap();
        let target = if is_p { &mut p[i] } else { &mut g[i] };
        *target = r.add(ctx, target, &m).unwrap();
    }
    Some((p, g))
}

#[test]
fn layer_by_layer_matches_schultz_full_system_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ + 1: ramified at infinity (e = 2), δ = (0, 2).
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let reducer = reducer(c, &s, &curve, &geometry).unwrap();
    let mut weights = reducer.normal.weights.clone();
    weights.sort();
    assert_eq!(weights, [0, 2]);
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly)).unwrap();
    let y = s.owner.generator(c).unwrap();
    let e = poly(c, &s, &[(1, 1), (0, 1), (0, 1), (1, 1)]);
    let e_native = poly_native(c, &s, &e).unwrap();
    // y = d(2xy/5) + 3y/(5(x³ + 1)): the remainder keeps E in its denominator yet is holomorphic.
    let r = reduce_infinity(c, &s, &curve, &reducer.normal, &y).unwrap();
    let InfinityOutcome::Reduced {
        primitive, remainder, ..
    } = &r.outcome
    else {
        panic!("reduced")
    };
    let xy = s.owner.mul(c, &x, &y).unwrap();
    let two_fifths = q(c, &s, 2, 5);
    let two_fifths = s.constant_native(c, &two_fifths).unwrap();
    assert_eq!(*primitive, s.owner.mul(c, &two_fifths, &xy).unwrap());
    let three_fifths = q(c, &s, 3, 5);
    let three_fifths = s.constant_native(c, &three_fifths).unwrap();
    let h = s.owner.mul(c, &three_fifths, &y).unwrap();
    assert_eq!(*remainder, s.owner.exact_divide(c, &h, &e_native).unwrap());
    // x/y: a double pole at the ramified place at infinity and nothing else; no reduction.
    let x_over_y = s.owner.exact_divide(c, &x, &y).unwrap();
    let r = reduce_infinity(c, &s, &curve, &reducer.normal, &x_over_y).unwrap();
    assert!(matches!(r.outcome, InfinityOutcome::Obstructed { .. }));
    assert!(dense(c, &s, &reducer.normal, &r.numerators, &r.denominator).is_none());
    // A forged witness is refused.
    let mut forged = r.clone();
    forged.layers[0].c[0] = s.c.one();
    assert!(verify_infinity(c, &s, &curve, &reducer.normal, &x_over_y, &forged).is_err());
    // 1 + x²y + 1/(x + 1): F = x + 2(x³ + 1)y/9, h = 1/(x + 1); and 3x²/(2y): F = y, h = 0. Each against the
    // full system: the same remainder, the primitives equal up to a constant.
    let xp1 = poly(c, &s, &[(1, 1), (1, 1)]);
    let xp1n = poly_native(c, &s, &xp1).unwrap();
    let inv = crate::field::Field::inverse(&s.owner, c, &xp1n).unwrap();
    let x2 = s.owner.mul(c, &x, &x).unwrap();
    let x2y = s.owner.mul(c, &x2, &y).unwrap();
    let one_plus = s.owner.add(c, &s.owner.one(), &x2y).unwrap();
    let mixed = s.owner.add(c, &one_plus, &inv).unwrap();
    let three_halves = q(c, &s, 3, 2);
    let three_halves = s.constant_native(c, &three_halves).unwrap();
    let cubic = s.owner.mul(c, &three_halves, &x2).unwrap();
    let exact = s.owner.exact_divide(c, &cubic, &y).unwrap();
    for f in [mixed, exact.clone(), y.clone()] {
        let r = reduce_infinity(c, &s, &curve, &reducer.normal, &f).unwrap();
        let InfinityOutcome::Reduced {
            primitive, numerators, ..
        } = &r.outcome
        else {
            panic!("reduced")
        };
        let (p, g) = dense(c, &s, &reducer.normal, &r.numerators, &r.denominator).unwrap();
        assert_eq!(&g, numerators);
        let other = crate::alg_hermite::combine(c, &s, &p, &reducer.normal.basis).unwrap();
        let diff = s.owner.sub(c, primitive, &other).unwrap();
        assert!(s.owner.is_zero(&derivative(c, &s, &diff).unwrap()));
    }
    // Exactness by the reduction: 3x²/(2y) = dy; 1/y is not exact.
    let ex = exact_differential(c, &s, &curve, &reducer, &exact).unwrap();
    assert_eq!(ex.primitive, Some(y.clone()));
    let inv_y = crate::field::Field::inverse(&s.owner, c, &y).unwrap();
    let ex = exact_differential(c, &s, &curve, &reducer, &inv_y).unwrap();
    assert!(ex.primitive.is_none());
    verify_differential_reduction(c, &s, &curve, &reducer, &inv_y, &ex.reduction).unwrap();
}

#[test]
fn finite_and_infinite_poles_together_with_split_infinity() {
    let c = &mut ctx();
    // y² = x² + x (genus zero, two unramified places at infinity) with f = (x + y)/y + d(y/(x − 1)²):
    // high poles at a finite place and at both infinity places at once.
    let t = tower(c, &[&[0, -1, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let reducer = reducer(c, &s, &curve, &geometry).unwrap();
    let x_poly = s.scalar.ring.x(c).unwrap();
    let x = s.scalar_native(c, &s.scalar.from_poly(x_poly)).unwrap();
    let y = s.owner.generator(c).unwrap();
    let xm1 = poly(c, &s, &[(1, 1), (-2, 1), (1, 1)]);
    let xm1n = poly_native(c, &s, &xm1).unwrap();
    let g = s.owner.exact_divide(c, &y, &xm1n).unwrap();
    let dg = derivative(c, &s, &g).unwrap();
    let xy = s.owner.add(c, &x, &y).unwrap();
    let base = s.owner.exact_divide(c, &xy, &y).unwrap();
    let f = s.owner.add(c, &base, &dg).unwrap();
    let red = reduce_differential(c, &s, &curve, &reducer, &f).unwrap();
    verify_differential_reduction(c, &s, &curve, &reducer, &f, &red).unwrap();
    // ∫ (x + y)/y = x + y − ½·log(2x + 1 + 2y): the remainder is −1/(2y), g = x + y + y/(x − 1)² (up to a constant).
    let h = red.remainder.clone().unwrap();
    let half = q(c, &s, -1, 2);
    let half = s.constant_native(c, &half).unwrap();
    let expected_h = s.owner.exact_divide(c, &half, &y).unwrap();
    assert_eq!(h, expected_h);
    let expected_g = s.owner.add(c, &x, &y).unwrap();
    let expected_g = s.owner.add(c, &expected_g, &g).unwrap();
    let diff = s.owner.sub(c, red.field_part.as_ref().unwrap(), &expected_g).unwrap();
    assert!(s.owner.is_zero(&derivative(c, &s, &diff).unwrap()));
    // The pole-bound check: g's poles are exactly where f·dx has poles of order ≥ 2, one order lower; a forged g with
    // an extra pole is refused.
    check_pole_bound(c, &s, &curve, &geometry, &red).unwrap();
    let mut forged = red.clone();
    let xp2 = poly(c, &s, &[(2, 1), (1, 1)]);
    let xp2n = poly_native(c, &s, &xp2).unwrap();
    let extra = crate::field::Field::inverse(&s.owner, c, &xp2n).unwrap();
    forged.field_part = Some(s.owner.add(c, red.field_part.as_ref().unwrap(), &extra).unwrap());
    assert!(check_pole_bound(c, &s, &curve, &geometry, &forged).is_err());
}
