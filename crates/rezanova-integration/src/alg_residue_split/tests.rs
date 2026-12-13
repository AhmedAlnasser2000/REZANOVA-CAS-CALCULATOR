// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_geometry::curve_geometry;
use crate::alg_hermite::poly_native;
use crate::alg_order::tests::ctx;
use crate::field::IntegralDomain;

fn poly(ctx: &mut Ctx, s: &CurveSetting<'_>, cs: &[i64]) -> crate::poly::Poly<crate::alg_curve::CurveConstant> {
    let mut v = Vec::new();
    for &n in cs {
        let q = Rational::integer(BigInt::from(n));
        v.push(s.c.rational(ctx, &q).unwrap());
    }
    s.scalar.ring.make(ctx, v).unwrap()
}

#[test]
fn split_residues_and_their_rational_relations() {
    let c = &mut ctx();
    // y² = x³ + 1; 12(x² + 2x + 2)y/((x − 1)(8x + 7)(x³ + 1)): residues ±2√2 over x = 1 and ∓√2 over x = −7/8, rank
    // one over Q; over Q(√2) the relation divisor is ±(2P₁₊ − 2P₁₋ − P₂₊ + P₂₋) up to the basis's sign.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let y = s.owner.generator(c).unwrap();
    let num = poly(c, &s, &[24, 24, 12]);
    let den = poly(c, &s, &[-7, -1, 8]);
    let e = poly(c, &s, &[1, 0, 0, 1]);
    let den = s.scalar.ring.mul(c, &den, &e).unwrap();
    let numn = poly_native(c, &s, &num).unwrap();
    let denn = poly_native(c, &s, &den).unwrap();
    let h = s.owner.mul(c, &numn, &y).unwrap();
    let h = s.owner.exact_divide(c, &h, &denn).unwrap();
    let original = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    let split = split_residues(c, &s, &curve, Scope::Outside, &original).unwrap();
    assert!(split.change.is_some());
    assert_eq!(split.splitting.target.top().degree().unwrap(), 2);
    let relations = split
        .with_active(&s, &curve, Scope::Outside, &mut |t, _| residue_relations(c, t, &split))
        .unwrap();
    verify_residue_relations(c, &split, &relations).unwrap();
    assert_eq!(relations.basis_indices.len(), 1);
    let mut coefficients: Vec<i64> = relations.divisors[0].entries.iter().map(|e| e.coefficient).collect();
    coefficients.sort();
    assert_eq!(coefficients, [-2, -1, 1, 2]);
    assert_eq!(relations.divisors[0].degree, 0);
    // d log(y − 1): rational residues ±3, no extension, one basis element, m = 1.
    let one = s.owner.one();
    let ym1 = s.owner.sub(c, &y, &one).unwrap();
    let dy = crate::alg_hermite::derivative(c, &s, &ym1).unwrap();
    let h = s.owner.exact_divide(c, &dy, &ym1).unwrap();
    let original = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    let split = split_residues(c, &s, &curve, Scope::Outside, &original).unwrap();
    assert!(split.change.is_none());
    let relations = residue_relations(c, &s, &split).unwrap();
    assert_eq!(relations.basis_indices.len(), 1);
    assert_eq!(relations.denominator, BigInt::from(1u32));
    let mut coefficients: Vec<i64> = relations.divisors[0].entries.iter().map(|e| e.coefficient).collect();
    coefficients.sort();
    assert_eq!(coefficients, [-1, 1]);
}
