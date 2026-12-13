// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Unit tests for the finite-field domains and Pell entry: the TypeScript tests' cases (F_5, F_7, F_11, F_101 and
//! F_9 = F_3(a), a² = −1), the admission failures with TypeScript's reasons, and the Bézout routine the generic
//! arithmetic uses against TypeScript's `positiveBezout`.
use super::*;
use crate::execution::Limits;
use crate::poly::extended_gcd;
use alloc::vec::Vec;

pub(crate) fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

pub(crate) fn prime(c: &mut Ctx, p: u64) -> FqRing {
    PolyRing::new(Fq::prime(c, &BigInt::from(p)).unwrap(), "x").unwrap()
}

/// F_9 = F_3[a]/(a² + 1).
pub(crate) fn nine(c: &mut Ctx) -> FqRing {
    let f3 = Fq::prime(c, &BigInt::from(3u64)).unwrap();
    let ar = PolyRing::new(f3.clone(), "a").unwrap();
    let one = f3.one();
    let modulus = ar.make(c, alloc::vec![one.clone(), f3.zero(), one]).unwrap();
    PolyRing::new(Fq::extension_proven(c, &f3, "a", &modulus).unwrap(), "x").unwrap()
}

pub(crate) fn poly(c: &mut Ctx, r: &FqRing, cs: &[i64]) -> Poly<FqE> {
    let values: Vec<FqE> = cs
        .iter()
        .map(|n| r.base.of_integer(c, &BigInt::from(*n)).unwrap())
        .collect();
    r.make(c, values).unwrap()
}

fn refused(err: &crate::execution::Error, code: Code, reason: &str) {
    assert_eq!(err.code, code);
    assert_eq!(err.reason, reason);
}

fn e(n: i64) -> BigInt {
    BigInt::from(n)
}

#[test]
fn signed_multiples_of_an_order_three_point_over_f5() {
    let c = &mut ctx();
    let r = prime(c, 5);
    let h = poly(c, &r, &[1, 0, 0, 1]);
    let d = FiniteCantorDomain::construct(c, r.clone(), h).unwrap();
    assert_eq!(d.genus(), 1);
    let (u, v) = (poly(c, &r, &[0, 1]), poly(c, &r, &[1]));
    let point = d.pair(c, u, v).unwrap();
    for k in [2i64, 3, -3] {
        let m = d.multiply(c, &point, &e(k)).unwrap();
        assert_eq!(m.result.u.degree(), if k % 3 == 0 { 0 } else { 1 });
        d.verify_multiple(c, &point, &e(k), &m).unwrap();
    }
    let three = d.multiply(c, &point, &e(3)).unwrap();
    let mut forged = three.clone();
    forged.result = point.clone();
    assert!(d.verify_multiple(c, &point, &e(3), &forged).is_err());
}

#[test]
fn an_order_four_point_over_f9() {
    let c = &mut ctx();
    let r = nine(c);
    let h = poly(c, &r, &[2, 1, 0, 1]);
    let d = FiniteCantorDomain::construct(c, r.clone(), h).unwrap();
    let a = r.base.generator(c).unwrap();
    let (u, v) = (r.x(c).unwrap(), r.constant(c, a).unwrap());
    let point = d.pair(c, u, v).unwrap();
    let double = d.multiply(c, &point, &e(2)).unwrap();
    assert_eq!(double.result.u, poly(c, &r, &[1, 1]));
    assert!(double.result.v.is_zero());
    let four = d.multiply(c, &point, &e(4)).unwrap();
    assert_eq!(four.result.u.degree(), 0);
}

#[test]
fn norm_quotients_under_the_actual_degree() {
    let c = &mut ctx();
    let r = prime(c, 11);
    let h = poly(c, &r, &[1, 0, 0, 0, 0, 2, 0, 1]);
    let d = FiniteCantorDomain::construct(c, r.clone(), h).unwrap();
    let (u, v) = (poly(c, &r, &[0, 0, 0, 0, 0, 0, 1]), poly(c, &r, &[1, 0, 0, 0, 0, 1]));
    let pair = d.pair(c, u, v).unwrap();
    d.verify_pair(c, &pair).unwrap();
    assert_eq!(pair.norm_quotient.degree(), 4);
}

#[test]
fn admission_failures_carry_typescripts_reasons() {
    let c = &mut ctx();
    let two = prime(c, 2);
    let h = poly(c, &two, &[1, 1]);
    let err = FiniteCantorDomain::construct(c, two.clone(), h).unwrap_err();
    refused(
        &err,
        Code::DomainMismatch,
        "odd-characteristic Cantor coefficient owner",
    );
    let h = poly(c, &two, &[1, 1, 1]);
    let one = two.base.one();
    let err = FiniteBalancedDomain::construct(c, two.clone(), h.clone(), &one).unwrap_err();
    refused(&err, Code::DomainMismatch, "odd-characteristic balanced owner");
    let err = solve_finite_pell(c, &two, &h, &e(3)).unwrap_err();
    refused(
        &err,
        Code::DomainMismatch,
        "owned odd-characteristic finite Pell coefficients",
    );
    let r = prime(c, 7);
    let one = r.base.one();
    let quartic = poly(c, &r, &[0, 0, 0, 0, 1]);
    let err = FiniteBalancedDomain::construct(c, r.clone(), quartic, &one).unwrap_err();
    assert_eq!(err.code, Code::InvalidInput);
    let even = poly(c, &r, &[1, 0, 1]);
    let err = FiniteCantorDomain::construct(c, r.clone(), even).unwrap_err();
    refused(&err, Code::InvalidInput, "finite ramified Cantor model");
    let repeated = poly(c, &r, &[0, 0, 1, 1]);
    let err = FiniteCantorDomain::construct(c, r.clone(), repeated).unwrap_err();
    refused(&err, Code::InvalidInput, "square-free finite Cantor polynomial");
    for cs in [&[1][..], &[1, 1], &[1, 2, 1]] {
        let h = poly(c, &r, cs);
        let err = solve_finite_pell(c, &r, &h, &e(3)).unwrap_err();
        assert_eq!(err.code, Code::InvalidInput);
    }
}

#[test]
fn a_balanced_point_of_order_twenty_nine_in_characteristics_seven_and_eleven() {
    for p in [7u64, 11] {
        let c = &mut ctx();
        let r = prime(c, p);
        let h = poly(c, &r, &[0, -16, 33, -12, 6, 4, 1]);
        let one = r.base.one();
        let d = FiniteBalancedDomain::construct(c, r.clone(), h, &one).unwrap();
        let input = d.divisor(c, r.one(), r.zero(), &e(2)).unwrap();
        let m = d.multiply(c, &input, &e(29)).unwrap();
        assert_eq!(m.result, d.neutral(c).unwrap());
        assert_ne!(input, m.result);
        d.verify_multiple(c, &input, &e(29), &m).unwrap();
        assert!(d.verify_multiple(c, &input, &e(28), &m).is_err());
    }
}

#[test]
fn a_balanced_root_over_f9_and_a_signed_multiple() {
    let c = &mut ctx();
    let r = nine(c);
    let h = poly(c, &r, &[2, 0, 0, 0, 2]);
    let a = r.base.generator(c).unwrap();
    let d = FiniteBalancedDomain::construct(c, r.clone(), h, &a).unwrap();
    let (u, v) = (r.x(c).unwrap(), r.constant(c, a).unwrap());
    let input = d.divisor(c, u, v, &e(0)).unwrap();
    let m = d.multiply(c, &input, &e(-2)).unwrap();
    assert_eq!(m.result, d.neutral(c).unwrap());
}

#[test]
fn pell_over_f101_at_degree_bounds_28_and_29() {
    let c = &mut ctx();
    let r = prime(c, 101);
    let h = poly(c, &r, &[0, -16, 33, -12, 6, 4, 1]);
    let below = solve_finite_pell(c, &r, &h, &e(28)).unwrap();
    assert_eq!(below.kind, pell::Kind::BoundedEmpty);
    let at = solve_finite_pell(c, &r, &h, &e(29)).unwrap();
    assert_eq!((at.kind, at.least_degree.clone()), (pell::Kind::Unit, Some(e(29))));
    verify_finite_pell(c, &r, &h, &e(29), &at).unwrap();
    let err = verify_finite_pell(c, &r, &h, &e(28), &at).unwrap_err();
    assert_eq!(err.reason, "finite Pell exact requested degree bound");
    let mut forged = at.clone();
    forged.norm = Some(r.base.zero());
    assert!(verify_finite_pell(c, &r, &h, &e(29), &forged).is_err());
}

#[test]
fn pell_over_f9_keeps_its_constant_norm() {
    let c = &mut ctx();
    let r = nine(c);
    let a = r.base.generator(c).unwrap();
    let h = r.make(c, alloc::vec![a.clone(), r.base.zero(), r.base.one()]).unwrap();
    let proof = solve_finite_pell(c, &r, &h, &e(1)).unwrap();
    assert_eq!(proof.kind, pell::Kind::Unit);
    let minus = r.base.neg(c, &a).unwrap();
    assert_eq!(proof.norm, Some(minus));
}

/// TypeScript's Cantor arithmetic over F_q takes `positiveBezout`; the generic Rust arithmetic takes the monic
/// extended Euclid. Both return the cofactors of least degree, so they agree on every pair of nonzero inputs.
#[test]
fn the_generic_bezout_is_typescripts_positive_bezout_on_nonzero_inputs() {
    let c = &mut ctx();
    for r in [prime(c, 3), prime(c, 7), nine(c)] {
        let q = r.base.size().to_u64().unwrap();
        let mut seed = 1u64;
        for round in 0..300 {
            let mut draw = |len: usize| -> Poly<FqE> {
                let mut cs = Vec::with_capacity(len + round % 3);
                for _ in 0..len + round % 3 {
                    seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    cs.push(r.base.element(&mut ctx(), &BigInt::from((seed >> 33) % q)).unwrap());
                }
                r.make(&mut ctx(), cs).unwrap()
            };
            let (a, b) = (draw(3), draw(5));
            if a.is_zero() || b.is_zero() {
                continue;
            }
            let ours = extended_gcd(c, &r, &a, &b).unwrap();
            let theirs = positive_bezout(c, &r, &a, &b).unwrap();
            assert_eq!(ours, theirs, "{a:?} {b:?}");
        }
    }
}
