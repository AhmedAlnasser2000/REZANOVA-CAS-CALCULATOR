// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use crate::rational::Rational;
use alloc::vec;

fn q(ctx: &mut Ctx, s: &CurveSetting<'_>, n: i64, d: i64) -> CurveConstant {
    let v = Rational::new(ctx, &BigInt::from(n), &BigInt::from(d)).unwrap();
    s.c.rational(ctx, &v).unwrap()
}

fn poly(ctx: &mut Ctx, s: &CurveSetting<'_>, cs: &[(i64, i64)]) -> P {
    let v: Vec<_> = cs.iter().map(|&(n, d)| q(ctx, s, n, d)).collect();
    s.scalar.ring.make(ctx, v).unwrap()
}

/// Replays a reduction with TypeScript's single dense system of size n·deg v at every step; the split's answer must
/// be the same.
fn dense_agrees(ctx: &mut Ctx, s: &CurveSetting<'_>, connection: &Connection, proof: &Hermite) {
    let n = connection.basis.len();
    let all: Vec<usize> = (0..n).collect();
    let mut a = proof.numerators.clone();
    for step in &proof.steps {
        let op = operator(ctx, s, connection, &step.u, &step.v, step.multiplicity - 1).unwrap();
        let dense = solve_block(ctx, s, &op, &all, &a, &step.v).unwrap();
        assert_eq!(dense, step.coefficients);
        a = next_numerators(ctx, s, connection, &a, step).unwrap();
    }
}

#[test]
fn hermite_on_a_cubic_radical_with_a_mixed_repeated_factor() {
    let c = &mut ctx();
    // y³ = x² + 1 (E = x² + 1); f = d(y/(x − 1) + y²/(x² + 1)): the repeated factor (x − 1)(x² + 1) has a part
    // prime to E (one inverse) and a part dividing E (the block system).
    let t = tower(c, &[&[-1, 0, -1], &[], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let connection = connection(c, &s, &curve).unwrap();
    verify_connection(c, &s, &connection).unwrap();
    let y = s.owner.generator(c).unwrap();
    let y2 = s.owner.mul(c, &y, &y).unwrap();
    let xm1 = poly(c, &s, &[(-1, 1), (1, 1)]);
    let x2p1 = poly(c, &s, &[(1, 1), (0, 1), (1, 1)]);
    let target = {
        let a = value(c, &s, core::slice::from_ref(&y), &[s.scalar.ring.one()], &xm1).unwrap();
        let b = value(c, &s, core::slice::from_ref(&y2), &[s.scalar.ring.one()], &x2p1).unwrap();
        s.owner.add(c, &a, &b).unwrap()
    };
    let f = derivative(c, &s, &target).unwrap();
    let proof = reduce_hermite(c, &s, &curve, &connection, &f).unwrap();
    assert!(s.owner.is_zero(&proof.remainder));
    assert_eq!(proof.field_part, target);
    assert!(!proof.steps.is_empty());
    let split = &proof.steps[0];
    let r = &s.scalar.ring;
    let v1 = gcd(c, r, &split.v, &connection.denominator).unwrap();
    assert!(
        v1.degree() > 0 && v1.degree() < split.v.degree(),
        "both parts of the split are exercised"
    );
    dense_agrees(c, &s, &connection, &proof);
    // A forged coefficient breaks the congruence.
    let mut forged = proof.clone();
    let one = r.one();
    forged.steps[0].coefficients[0] = r.add(c, &forged.steps[0].coefficients[0], &one).unwrap();
    assert!(verify_hermite(c, &s, &curve, &connection, &f, &forged).is_err());
    let _ = vec![0];
}

#[test]
fn hermite_on_an_elliptic_curve_and_a_simple_pole_input() {
    let c = &mut ctx();
    // y² = x³ + 1; (x³ − 3x² − 2)/(2y(x − 1)²) = d(y/(x − 1)); then f = y/(x³ + 1) = 1/y has nothing to reduce.
    let t = tower(c, &[&[-1, 0, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let connection = connection(c, &s, &curve).unwrap();
    let y = s.owner.generator(c).unwrap();
    let xm1 = poly(c, &s, &[(-1, 1), (1, 1)]);
    let target = value(c, &s, core::slice::from_ref(&y), &[s.scalar.ring.one()], &xm1).unwrap();
    let f = derivative(c, &s, &target).unwrap();
    let proof = reduce_hermite(c, &s, &curve, &connection, &f).unwrap();
    assert!(s.owner.is_zero(&proof.remainder));
    assert_eq!(proof.field_part, target);
    dense_agrees(c, &s, &connection, &proof);
    let inverse = crate::field::Field::inverse(&s.owner, c, &y).unwrap();
    let simple = reduce_hermite(c, &s, &curve, &connection, &inverse).unwrap();
    assert!(simple.steps.is_empty() && s.owner.is_zero(&simple.field_part));
    assert_eq!(simple.remainder, inverse);
}
