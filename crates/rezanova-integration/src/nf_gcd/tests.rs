// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::integer::ipow;
use crate::nf_modular::NumberFieldRing;
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(n: i64) -> Alg<Rational> {
    Alg::Base(Rational::integer(BigInt::from(n)))
}

fn sqrt2(c: &mut Ctx) -> AlgebraicTower<RationalField> {
    let mut t = AlgebraicTower::new(RationalField);
    let relation = t.ring(0, "a").unwrap().make(c, vec![q(-2), q(0), q(1)]).unwrap();
    t.extend(c, "a", relation).unwrap();
    t
}

/// (x − r₁)(x − r₂)… over the ring's field.
fn roots(c: &mut Ctx, r: &NumberFieldRing<'_>, rs: &[Alg<Rational>]) -> Poly<Alg<Rational>> {
    let mut p = r.one();
    for root in rs {
        let minus = r.base.neg(c, root).unwrap();
        let factor = r.make(c, vec![minus, r.base.one()]).unwrap();
        p = r.mul(c, &p, &factor).unwrap();
    }
    p
}

fn checked(c: &mut Ctx, r: &NumberFieldRing<'_>, a: &Poly<Alg<Rational>>, b: &Poly<Alg<Rational>>) -> NumberFieldGcd {
    let proof = number_field_gcd(c, r, a, b).unwrap();
    assert_eq!(r.mul(c, &proof.gcd, &proof.quotient_a).unwrap(), *a);
    proof
}

#[test]
fn the_gcd_over_q() {
    let c = &mut ctx();
    let t = AlgebraicTower::new(RationalField);
    let r = t.ring(0, "x").unwrap();
    let a = roots(c, &r, &[q(1), q(-2)]);
    let b = roots(c, &r, &[q(1), q(3)]);
    let proof = checked(c, &r, &a, &b);
    assert_eq!(proof.gcd, roots(c, &r, &[q(1)]));
    assert_eq!(proof.kind, GcdKind::Modular);
    assert_eq!(rational_modular_gcd(c, &r, &a, &b).unwrap(), Some(proof.gcd));
}

#[test]
fn the_gcd_over_a_quadratic_field() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let r = t.ring(1, "x").unwrap();
    let k = t.top();
    let s = k.generator(c).unwrap();
    let minus_one = k.of_integer(c, &BigInt::from(-1)).unwrap();
    let a = roots(c, &r, &[s.clone(), minus_one]);
    let five = k.of_integer(c, &BigInt::from(5)).unwrap();
    let b = roots(c, &r, &[s.clone(), five]);
    let proof = checked(c, &r, &a, &b);
    assert_eq!(proof.gcd, roots(c, &r, &[s]));
    assert_eq!(rational_modular_gcd(c, &r, &a, &b).unwrap(), None);
}

#[test]
fn the_gcd_over_a_two_level_tower_through_one_extension() {
    let c = &mut ctx();
    let mut t = sqrt2(c);
    let relation = {
        let k = t.top();
        let minus_three = k.of_integer(c, &BigInt::from(-3)).unwrap();
        t.ring(1, "b")
            .unwrap()
            .make(c, vec![minus_three, k.zero(), k.one()])
            .unwrap()
    };
    t.extend_assumed(c, "b", relation).unwrap();
    let r = t.ring(2, "x").unwrap();
    let k = t.top();
    let alpha = t.field(1).unwrap().generator(c).unwrap();
    let a2 = k.embed(c, alpha).unwrap();
    let b2 = k.generator(c).unwrap();
    let six = k.mul(c, &a2, &b2).unwrap();
    let one = k.one();
    let p = roots(c, &r, &[six.clone(), b2.clone()]);
    let other = roots(c, &r, &[six.clone(), one]);
    let proof = checked(c, &r, &p, &other);
    assert_eq!(proof.gcd, roots(c, &r, &[six]));
    assert_eq!(proof.bound.as_ref().unwrap().trial, 1);
}

#[test]
fn large_coefficients_need_several_primes() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let r = t.ring(1, "x").unwrap();
    let k = t.top();
    let n = ipow(c, &BigInt::from(2), 90).unwrap();
    let n = crate::integer::iadd(c, &n, &BigInt::ONE).unwrap();
    let d = ipow(c, &BigInt::from(3), 40).unwrap();
    let big = Rational::new(c, &n, &d).unwrap();
    let big = k.rational(c, &big).unwrap();
    let s = k.generator(c).unwrap();
    let w = ipow(c, &BigInt::from(5), 30).unwrap();
    let w = k.of_integer(c, &w).unwrap();
    let sw = k.mul(c, &s, &w).unwrap();
    let root = k.add(c, &big, &sw).unwrap();
    let a = roots(c, &r, &[root.clone(), k.one()]);
    let two = k.of_integer(c, &BigInt::from(2)).unwrap();
    let b = roots(c, &r, &[root.clone(), two]);
    let proof = checked(c, &r, &a, &b);
    assert_eq!(proof.gcd, roots(c, &r, &[root]));
}

#[test]
fn coprime_and_trivial_inputs() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let r = t.ring(1, "x").unwrap();
    let k = t.top();
    let s = k.generator(c).unwrap();
    let minus = k.neg(c, &s).unwrap();
    let a = roots(c, &r, &[s]);
    let b = roots(c, &r, &[minus]);
    let proof = checked(c, &r, &a, &b);
    assert_eq!((proof.gcd.clone(), proof.kind), (r.one(), GcdKind::Modular));
    let zero = r.zero();
    let both = checked(c, &r, &zero, &zero);
    assert_eq!((both.gcd.clone(), both.kind), (zero.clone(), GcdKind::Trivial));
    let three = k.of_integer(c, &BigInt::from(3)).unwrap();
    let scaled = r.scale(c, &a, &three).unwrap();
    let monic = checked(c, &r, &zero, &scaled);
    assert_eq!(monic.gcd, a);
}

#[test]
fn tampered_certificates_are_refused() {
    let c = &mut ctx();
    let t = sqrt2(c);
    let r = t.ring(1, "x").unwrap();
    let k = t.top();
    let s = k.generator(c).unwrap();
    let three = k.of_integer(c, &BigInt::from(3)).unwrap();
    let four = k.of_integer(c, &BigInt::from(4)).unwrap();
    let a = roots(c, &r, &[s.clone(), three]);
    let b = roots(c, &r, &[s, four]);
    let proof = checked(c, &r, &a, &b);
    // The candidate from the first prime is confirmed by the second, whose identity is the evidence.
    assert_eq!(proof.bound.as_ref().unwrap().prime, 2147483629);
    let mut wrong_prime = proof.clone();
    wrong_prime.bound.as_mut().unwrap().prime = 2147483587;
    assert_eq!(
        verify_number_field_gcd(c, &r, &a, &b, &wrong_prime).unwrap_err().code,
        Code::VerificationFailed
    );
    let mut smaller = proof.clone();
    smaller.gcd = r.one();
    smaller.quotient_a = a.clone();
    smaller.quotient_b = b.clone();
    let e = verify_number_field_gcd(c, &r, &a, &b, &smaller).unwrap_err();
    assert_eq!(e.reason, "complete modular GCD degree bound");
    let mut trivial = proof;
    trivial.kind = GcdKind::Trivial;
    trivial.bound = None;
    assert!(verify_number_field_gcd(c, &r, &a, &b, &trivial).is_err());
}
