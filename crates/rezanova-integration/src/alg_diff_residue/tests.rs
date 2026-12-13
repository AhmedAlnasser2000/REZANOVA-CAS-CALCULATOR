// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_geometry::curve_geometry;
use crate::alg_order::tests::ctx;

fn q(ctx: &mut Ctx, s: &CurveSetting<'_>, n: i64, d: i64) -> CurveConstant {
    let v = Rational::new(ctx, &BigInt::from(n), &BigInt::from(d)).unwrap();
    s.c.rational(ctx, &v).unwrap()
}

fn poly(ctx: &mut Ctx, s: &CurveSetting<'_>, cs: &[(i64, i64)]) -> P {
    let v: Vec<_> = cs.iter().map(|&(n, d)| q(ctx, s, n, d)).collect();
    s.scalar.ring.make(ctx, v).unwrap()
}

fn shape(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    proof: &DifferentialResidues,
) -> Vec<(bool, u64, u64, Vec<CurveConstant>)> {
    let _ = ctx;
    let mut out: Vec<_> = proof
        .entries
        .iter()
        .filter_map(|e| {
            e.minimal.as_ref().map(|m| {
                (
                    e.place.infinity,
                    e.place.degree,
                    e.place.ramification,
                    m.coefficients().to_vec(),
                )
            })
        })
        .collect();
    out.sort_by(|a, b| {
        (a.0, a.1, a.2)
            .cmp(&(b.0, b.1, b.2))
            .then(format_key(s, &a.3).cmp(&format_key(s, &b.3)))
    });
    out
}

fn format_key(_: &CurveSetting<'_>, v: &[CurveConstant]) -> alloc::string::String {
    alloc::format!("{v:?}")
}

#[test]
fn residues_by_evaluation_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ + 1.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let y = s.owner.generator(c).unwrap();
    // 1/(x + 1): residue 2 at the branch place (−1, 0) (e = 2, value 1 for the resultant), −2 at infinity (e = 2).
    let xp1 = poly(c, &s, &[(1, 1), (1, 1)]);
    let xp1n = poly_native(c, &s, &xp1).unwrap();
    let h = crate::field::Field::inverse(&s.owner, c, &xp1n).unwrap();
    let res = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    let two = q(c, &s, 2, 1);
    let minus_two = q(c, &s, -2, 1);
    let one = s.c.one();
    let found = shape(c, &s, &res);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0], (false, 1, 2, vec![minus_two.clone(), one.clone()]));
    assert_eq!(found[1], (true, 1, 2, vec![two.clone(), one.clone()]));
    // 3/(2x) + 3y/(2x(x³ + 1)) = d log(y − 1): +3 at (0, 1), −3 at infinity, zero elsewhere.
    let x = poly(c, &s, &[(0, 1), (1, 1)]);
    let xn = poly_native(c, &s, &x).unwrap();
    let e = poly(c, &s, &[(1, 1), (0, 1), (0, 1), (1, 1)]);
    let en = poly_native(c, &s, &e).unwrap();
    let three_halves = q(c, &s, 3, 2);
    let three_halves = s.constant_native(c, &three_halves).unwrap();
    let a = s.owner.exact_divide(c, &three_halves, &xn).unwrap();
    let b = s.owner.mul(c, &a, &y).unwrap();
    let b = s.owner.exact_divide(c, &b, &en).unwrap();
    let h = s.owner.add(c, &a, &b).unwrap();
    let res = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    let found = shape(c, &s, &res);
    let three = q(c, &s, 3, 1);
    let minus_three = q(c, &s, -3, 1);
    assert_eq!(
        found,
        vec![
            (false, 1, 1, vec![minus_three, one.clone()]),
            (true, 1, 2, vec![three, one.clone()])
        ]
    );
    // 12(x² + 2x + 2)y/((x − 1)(8x + 7)(x³ + 1)): ±2√2 over x = 1 and ±√2 over x = −7/8; the residue polynomial is
    // (Z² − 8)(Z² − 2).
    let num = poly(c, &s, &[(24, 1), (24, 1), (12, 1)]);
    let den = poly(c, &s, &[(-7, 1), (-1, 1), (8, 1)]);
    let den = s.scalar.ring.mul(c, &den, &e).unwrap();
    let numn = poly_native(c, &s, &num).unwrap();
    let denn = poly_native(c, &s, &den).unwrap();
    let h = s.owner.mul(c, &numn, &y).unwrap();
    let h = s.owner.exact_divide(c, &h, &denn).unwrap();
    let res = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    let expected = poly(c, &s, &[(16, 1), (0, 1), (-10, 1), (0, 1), (1, 1)]);
    assert_eq!(res.polynomial.coefficients(), expected.coefficients());
    // The regular-input check: 1/(x + 1)'s residues do not belong to y, which is regular over x = −1.
    let xp1 = poly(c, &s, &[(1, 1), (1, 1)]);
    let xp1n = poly_native(c, &s, &xp1).unwrap();
    let inv = crate::field::Field::inverse(&s.owner, c, &xp1n).unwrap();
    let res_inv = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &inv).unwrap();
    check_regular_input(c, &s, &curve, &inv, &res_inv).unwrap();
    assert!(check_regular_input(c, &s, &curve, &y, &res_inv).is_err());
    // A forged residue breaks the residue theorem.
    let mut forged = res.clone();
    let i = forged.entries.iter().position(|e| e.minimal.is_some()).unwrap();
    forged.entries[i].minimal = Some(poly(c, &s, &[(-1, 1), (1, 1)]));
    assert!(check_residue_theorem(c, &s, &forged).is_err());
}

#[test]
fn characteristic_polynomial_by_hessenberg() {
    let c = &mut ctx();
    let f = crate::field::RationalField;
    let int = |n: i64| Rational::integer(BigInt::from(n));
    // [[2, 1, 0], [1, 3, 1], [0, 1, 4]]: Z³ − 9Z² + 24Z − 18.
    let m = vec![
        vec![int(2), int(1), int(0)],
        vec![int(1), int(3), int(1)],
        vec![int(0), int(1), int(4)],
    ];
    let chi = characteristic(c, &f, &m).unwrap();
    assert_eq!(chi, vec![int(-18), int(24), int(-9), int(1)]);
    // A permutation needs the pivot swap: [[0, 0, 1], [1, 0, 0], [0, 1, 0]] has Z³ − 1.
    let m = vec![
        vec![int(0), int(0), int(1)],
        vec![int(1), int(0), int(0)],
        vec![int(0), int(1), int(0)],
    ];
    assert_eq!(
        characteristic(c, &f, &m).unwrap(),
        vec![int(-1), int(0), int(0), int(1)]
    );
}

#[test]
fn covered_residues_agree_with_the_pole_coverage() {
    let c = &mut ctx();
    // y² = x³ + 1; d log(y − 1) = 3/(2x) + 3y/(2x(x³ + 1)).
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let geometry = curve_geometry(c, &s, &curve).unwrap();
    let y = s.owner.generator(c).unwrap();
    let one = s.owner.one();
    let ym1 = s.owner.sub(c, &y, &one).unwrap();
    let dy = crate::alg_hermite::derivative(c, &s, &ym1).unwrap();
    let h = s.owner.exact_divide(c, &dy, &ym1).unwrap();
    let coverage = crate::alg_differential::pole_coverage(c, &s, &curve, &geometry.canonical, &h).unwrap();
    let covered = covered_residues(c, &s, &curve, &coverage).unwrap();
    let direct = differential_residues(c, &s, &curve, &geometry.canonical.infinity, &h).unwrap();
    assert_eq!(covered.polynomial, direct.polynomial);
    assert_eq!(shape(c, &s, &covered), shape(c, &s, &direct));
}
