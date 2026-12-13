// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_hermite::poly_native;
use crate::alg_order::tests::ctx;

/// Integrates f on the curve of `relation` and returns the parameter's kind (the candidate is checked by
/// differentiation inside).
fn integrate(relation: &[&[i64]], f: &dyn Fn(&mut Ctx, &CurveSetting<'_>) -> Alg<Element>) -> (ParameterKind, bool) {
    let c = &mut ctx();
    let t = tower(c, relation);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let full = crate::alg_geometry::curve_geometry(c, &s, &curve).unwrap();
    let reducer = crate::alg_infinity::reducer(c, &s, &curve, &full).unwrap();
    let geometry = full.canonical.clone();
    assert_eq!(geometry.genus, 0);
    let input = f(c, &s);
    let view = genus_zero_view(c, &s, &curve, &geometry).unwrap().unwrap();
    let (kind, extended) = match &view {
        View::Native(p) => (p.kind, false),
        View::Extended { parameter, .. } => (parameter.kind, true),
    };
    let proof = genus_zero_candidate(c, &s, &curve, &geometry, &reducer, &input)
        .unwrap()
        .unwrap();
    assert_eq!(proof.derivative, input);
    (kind, extended)
}

fn y_inverse(c: &mut Ctx, s: &CurveSetting<'_>) -> Alg<Element> {
    let y = s.owner.generator(c).unwrap();
    crate::field::Field::inverse(&s.owner, c, &y).unwrap()
}

#[test]
fn a_pointless_conic_takes_the_quadratic_fallback() {
    // x² + y² + 1 = 0 has no rational point: ∫ dx/y = i·log(x + iy) over Q(i)-type constants.
    let (kind, extended) = integrate(&[&[1, 0, 1], &[], &[1]], &y_inverse);
    assert_eq!(kind, ParameterKind::Anticanonical);
    assert!(extended);
}

#[test]
fn a_conic_without_rational_points_at_infinity() {
    // y² = 2x² − 1: the infinity place has degree two; ∫ dx/y = log(√2·x + y)/√2.
    let (_, _) = integrate(&[&[1, 0, -2], &[], &[1]], &y_inverse);
}

#[test]
fn an_odd_degree_curve_and_logarithms_over_cube_roots() {
    // (y³ − 2)x + y² + 1 = 0 (n = 3): ∫ y dx = xy + Σ_{a³=2} (a² + 1)/(3a²)·log(y − a).
    let (_, extended) = integrate(&[&[1, -2], &[], &[1], &[0, 1]], &|c, s| s.owner.generator(c).unwrap());
    assert!(!extended);
    // x(y³ − 2) = 1: ∫ (y − 1/(3xy²)) dx = xy.
    let (_, extended) = integrate(&[&[-1, -2], &[], &[], &[0, 1]], &|c, s| {
        let y = s.owner.generator(c).unwrap();
        let x = s.scalar.ring.x(c).unwrap();
        let x = poly_native(c, s, &x).unwrap();
        let three = s.owner.of_integer(c, &BigInt::from(3)).unwrap();
        let y2 = s.owner.mul(c, &y, &y).unwrap();
        let d = s.owner.mul(c, &three, &x).unwrap();
        let d = s.owner.mul(c, &d, &y2).unwrap();
        let q = crate::field::Field::inverse(&s.owner, c, &d).unwrap();
        s.owner.sub(c, &y, &q).unwrap()
    });
    assert!(!extended);
}

#[test]
fn exactness_on_a_rational_presentation() {
    let c = &mut ctx();
    // y² = x: 3y/2 = d(xy); 1/x = 2·dy/y is not exact.
    let t = tower(c, &[&[0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let y = s.owner.generator(c).unwrap();
    let r32 = Rational::new(c, &BigInt::from(3), &BigInt::from(2)).unwrap();
    let three_halves = s.c.rational(c, &r32).unwrap();
    let k3 = s.scalar.from_coefficient(c, three_halves).unwrap();
    let k3 = s.scalar_native(c, &k3).unwrap();
    let f = s.owner.mul(c, &k3, &y).unwrap();
    let r = rational_curve_exact(c, &s, &curve, &f).unwrap().unwrap();
    let x = s.scalar.ring.x(c).unwrap();
    let x = poly_native(c, &s, &x).unwrap();
    let xy = s.owner.mul(c, &x, &y).unwrap();
    assert_eq!(r.primitive, Some(xy));
    let inv = crate::field::Field::inverse(&s.owner, c, &x).unwrap();
    assert!(
        rational_curve_exact(c, &s, &curve, &inv)
            .unwrap()
            .unwrap()
            .primitive
            .is_none()
    );
}

#[test]
fn a_rational_root_log_primitive_on_an_elliptic_curve() {
    let c = &mut ctx();
    // y² = x³ + 1 carrying ∫ dx/(x² − 2) = Σ_{8a²=1} a·log(x − 4a) (PORT1's form): one root extension Q(√2).
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let domain = crate::primitive::FormalDomain::new("x").unwrap();
    let q = |c: &mut Ctx, n: i64, d: i64| Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap();
    let modulus = {
        let v = alloc::vec![q(c, -1, 8), q(c, 0, 1), q(c, 1, 1)];
        domain.z.make(c, v).unwrap()
    };
    let weight = {
        let v = alloc::vec![q(c, 0, 1), q(c, 1, 1)];
        domain.z.make(c, v).unwrap()
    };
    let argument = {
        let a = alloc::vec![q(c, 0, 1), q(c, -4, 1)];
        let a = domain.z.make(c, a).unwrap();
        let one = domain.z.one();
        domain.arguments.make(c, alloc::vec![a, one]).unwrap()
    };
    let term = domain.term(c, &modulus, &weight, &argument).unwrap();
    let zero = domain.fractions.zero();
    let e = embed_rational_primitive(c, &s, &curve, &domain, &zero, &[term]).unwrap();
    assert_eq!(e.primitive.terms.len(), 1);
    assert_eq!(e.primitive.terms[0].extension.degree(), 2);
    let m2 = q(c, -2, 1);
    let m2 = s.c.rational(c, &m2).unwrap();
    let x2m2 = s.scalar.ring.make(c, alloc::vec![m2, s.c.zero(), s.c.one()]).unwrap();
    let d = poly_native(c, &s, &x2m2).unwrap();
    assert_eq!(e.target, crate::field::Field::inverse(&s.owner, c, &d).unwrap());
}

#[test]
fn grouped_logarithms_keep_the_residues_field() {
    let c = &mut ctx();
    // y² = x, ∫ 2x/(x² − 2) dx = log(x² − 2): rational residues, so one term over Q (TypeScript's route, one root
    // extension per factor of t⁴ − 2, needs degree 4); an exact input needs no parameter at all.
    let t = tower(c, &[&[0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let full = crate::alg_geometry::curve_geometry(c, &s, &curve).unwrap();
    let reducer = crate::alg_infinity::reducer(c, &s, &curve, &full).unwrap();
    let x = s.scalar.ring.x(c).unwrap();
    let x2m2 = s.scalar.ring.mul(c, &x, &x).unwrap();
    let k2 = s.c.of_integer(c, &BigInt::from(2)).unwrap();
    let two = s.scalar.ring.constant(c, k2.clone()).unwrap();
    let x2m2 = s.scalar.ring.sub(c, &x2m2, &two).unwrap();
    let num = s.scalar.ring.scale(c, &x, &k2).unwrap();
    let f = crate::alg_hermite::value(c, &s, &[s.owner.one()], &[num], &x2m2).unwrap();
    let proof = genus_zero_candidate(c, &s, &curve, &full.canonical, &reducer, &f)
        .unwrap()
        .unwrap();
    assert!(proof.primitive.terms.iter().all(|t| t.extension.degree() == 1));
    let y = s.owner.generator(c).unwrap();
    let xn = poly_native(c, &s, &x).unwrap();
    let xy = s.owner.mul(c, &xn, &y).unwrap();
    let exact = crate::alg_hermite::derivative(c, &s, &xy).unwrap();
    let proof = genus_zero_candidate(c, &s, &curve, &full.canonical, &reducer, &exact)
        .unwrap()
        .unwrap();
    assert!(proof.primitive.terms.is_empty());
}
