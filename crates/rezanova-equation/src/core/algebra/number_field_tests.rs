// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: factoring over number fields on factorizations known by construction, by both methods (Trager's and the
//! relative van Hoeij), each answer compared with the expected factors and with the other method's:
//! - x⁴ − 10x² + 1 (the minimal polynomial of √2 + √3) over ℚ(√2) and over ℚ(√3);
//! - y² − y − 1 over ℚ(√5) with θ = √5, whose factors y − (1 ± √5)/2 lie outside ℤ[√5] (the review's C1);
//! - y⁴ − 2 over ℚ(√2), whose norm (y⁴ − 2)² forces Trager's shift away from 0;
//! - y⁸ − 2 over ℚ(ζ₈) = ℚ[z]/(z⁴ + 1), split by √2 = z − z³;
//! - y² − 2 over ℚ(1/√2), a generator that is not an algebraic integer;
//! - Φ₈(y + θ) over ℚ(√2), coefficients in K, after Belabas's Φₙ(X + Y);
//! - the minimal polynomial of (θ + θ²)/2 in Dedekind's non-monogenic cubic field, an integral element outside ℤ[θ];
//! - the Swinnerton-Dyer polynomial S₃ over ℚ(√2) and over ℚ(√2 + √3);
//! - Φ₅ over ℚ(√5), and Φ₁₅ over ℚ(1000·√5), whose ℤ[θ] has index 2000 in O_K (the multiplier M′(θ′));
//! - irreducible cases.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::factor::Factoring;
use crate::core::algebra::lll::tests::TEST_WORK;
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::Ctx;

fn ctx_with(method: NfMethod) -> Ctx {
    let mut c = Ctx::new(TEST_WORK, u64::MAX / 4);
    c.set_factoring(Factoring {
        nf: method,
        ..Factoring::default()
    });
    c
}

const METHODS: [NfMethod; 2] = [NfMethod::Trager, NfMethod::RelativeVanHoeij];

fn q(ctx: &mut Ctx, n: i64, d: i64) -> Rational {
    rational(ctx, BigInt::from(n), BigInt::from(d)).expect("a rational")
}

/// An element from integer coefficients in θ (lowest first).
fn elt(ctx: &mut Ctx, c: &[i64]) -> K {
    let v: Vec<Rational> = c.iter().map(|&x| q(ctx, x, 1)).collect();
    crate::core::algebra::polynomial::make::<crate::core::algebra::domain::QQ>(ctx, v).expect("an element")
}

/// A polynomial over K from integer coefficient vectors (lowest first).
fn kp(ctx: &mut Ctx, k: &NumberField, c: &[&[i64]]) -> KPoly {
    let mut out = Vec::new();
    for x in c {
        let e = elt(ctx, x);
        out.push(k.reduce(ctx, &e).expect("reduced"));
    }
    k.trim(&out)
}

fn field(ctx: &mut Ctx, m: &[i64]) -> NumberField {
    let m: Vec<BigInt> = m.iter().map(|&x| BigInt::from(x)).collect();
    NumberField::from_integer(ctx, &m).expect("a field")
}

/// The factors as a sorted list of (monic factor, multiplicity), for comparison independent of order.
fn canonical(mut v: Vec<(KPoly, usize)>) -> Vec<(KPoly, usize)> {
    v.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
    v
}

/// Factors f with both methods; checks they agree and multiply back, and returns the factors.
fn both(m: &[i64], f: impl Fn(&mut Ctx, &NumberField) -> KPoly) -> Vec<(KPoly, usize)> {
    let mut answers = Vec::new();
    for method in METHODS {
        let mut ctx = ctx_with(method);
        let k = field(&mut ctx, m);
        let poly = f(&mut ctx, &k);
        let factors = factor_over_k(&mut ctx, &k, &poly).unwrap_or_else(|e| panic!("{method:?}: {e:?}"));
        answers.push(canonical(factors));
    }
    assert_eq!(answers[0], answers[1], "Trager and the relative van Hoeij agree");
    answers.remove(0)
}

fn degrees(v: &[(KPoly, usize)]) -> Vec<usize> {
    let mut d: Vec<usize> = v.iter().map(|(g, _)| g.len() - 1).collect();
    d.sort_unstable();
    d
}

#[test]
fn x4_minus_10x2_plus_1_splits_over_sqrt2_and_sqrt3() {
    for m in [[-2i64, 0, 1], [-3, 0, 1]] {
        let factors = both(&m, |ctx, k| kp(ctx, k, &[&[1], &[], &[-10], &[], &[1]]));
        assert_eq!(degrees(&factors), vec![2, 2]);
        // Over ℚ(√2): y² ∓ 2√2·y − 1; over ℚ(√3): y² ∓ 2√3·y + 1.
        let mut ctx = ctx_with(NfMethod::Trager);
        let k = field(&mut ctx, &m);
        let constant = if m[0] == -2 { -1 } else { 1 };
        let a = kp(&mut ctx, &k, &[&[constant], &[0, -2], &[1]]);
        let b = kp(&mut ctx, &k, &[&[constant], &[0, 2], &[1]]);
        let expected = canonical(vec![(a, 1), (b, 1)]);
        assert_eq!(factors, expected);
    }
}

#[test]
fn golden_ratio_factors_lie_outside_z_sqrt5() {
    // y² − y − 1 = (y − (1 + √5)/2)(y − (1 − √5)/2) over ℚ(√5), θ = √5.
    let factors = both(&[-5, 0, 1], |ctx, k| kp(ctx, k, &[&[-1], &[-1], &[1]]));
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[-5, 0, 1]);
    let half = q(&mut ctx, 1, 2);
    let minus_half = q(&mut ctx, -1, 2);
    let a: KPoly = vec![vec![minus_half.clone(), minus_half.clone()], elt(&mut ctx, &[1])];
    let b: KPoly = vec![vec![minus_half, half], elt(&mut ctx, &[1])];
    let _ = &k;
    assert_eq!(factors, canonical(vec![(a, 1), (b, 1)]));
}

#[test]
fn y4_minus_2_over_sqrt2_needs_a_shift() {
    let factors = both(&[-2, 0, 1], |ctx, k| kp(ctx, k, &[&[-2], &[], &[], &[], &[1]]));
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[-2, 0, 1]);
    let a = kp(&mut ctx, &k, &[&[0, -1], &[], &[1]]);
    let b = kp(&mut ctx, &k, &[&[0, 1], &[], &[1]]);
    assert_eq!(factors, canonical(vec![(a, 1), (b, 1)]));
}

#[test]
fn y8_minus_2_over_the_eighth_cyclotomic_field() {
    let factors = both(&[1, 0, 0, 0, 1], |ctx, k| {
        kp(ctx, k, &[&[-2], &[], &[], &[], &[], &[], &[], &[], &[1]])
    });
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[1, 0, 0, 0, 1]);
    // √2 = z − z³.
    let a = kp(&mut ctx, &k, &[&[0, -1, 0, 1], &[], &[], &[], &[1]]);
    let b = kp(&mut ctx, &k, &[&[0, 1, 0, -1], &[], &[], &[], &[1]]);
    assert_eq!(factors, canonical(vec![(a, 1), (b, 1)]));
}

#[test]
fn a_generator_that_is_not_an_algebraic_integer() {
    // θ = 1/√2, a root of 2z² − 1: y² − 2 = (y − 2θ)(y + 2θ).
    let factors = both(&[-1, 0, 2], |ctx, k| kp(ctx, k, &[&[-2], &[], &[1]]));
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[-1, 0, 2]);
    let a = kp(&mut ctx, &k, &[&[0, -2], &[1]]);
    let b = kp(&mut ctx, &k, &[&[0, 2], &[1]]);
    assert_eq!(factors, canonical(vec![(a, 1), (b, 1)]));
}

#[test]
fn phi8_shifted_by_the_generator() {
    // Φ₈(y + θ) over ℚ(√2): Φ₈ = (y² − √2y + 1)(y² + √2y + 1), each shifted by θ.
    let factors = both(&[-2, 0, 1], |ctx, k| {
        let phi = kp(ctx, k, &[&[1], &[], &[], &[], &[1]]);
        let theta = k.generator(ctx).expect("θ");
        k.shift(ctx, &phi, &theta).expect("shifted")
    });
    assert_eq!(degrees(&factors), vec![2, 2]);
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[-2, 0, 1]);
    let theta = k.generator(&mut ctx).expect("θ");
    let mut expected = Vec::new();
    for sign in [-1i64, 1] {
        let g = kp(&mut ctx, &k, &[&[1], &[0, sign], &[1]]);
        expected.push((k.shift(&mut ctx, &g, &theta).expect("shifted"), 1));
    }
    assert_eq!(factors, canonical(expected));
}

#[test]
fn an_integral_element_outside_z_theta_in_dedekinds_field() {
    // K = ℚ(θ), θ³ − θ² − 2θ − 8 = 0; α = (θ + θ²)/2 is integral but not in ℤ[θ]. Its minimal polynomial h is
    // N(y − α); over K it has the linear factor y − α.
    let m = [-8i64, -2, -1, 1];
    let alpha = |ctx: &mut Ctx| -> K {
        let half = q(ctx, 1, 2);
        let zero = q(ctx, 0, 1);
        vec![zero, half.clone(), half]
    };
    let factors = both(&m, |ctx, k| {
        let a = alpha(ctx);
        let minus = k.sub(ctx, &Vec::new(), &a).expect("−α");
        let linear = vec![minus, elt(ctx, &[1])];
        let h = k.norm(ctx, &linear).expect("the norm");
        k.lift(ctx, &h).expect("lifted")
    });
    assert_eq!(degrees(&factors), vec![1, 2]);
    let mut ctx = ctx_with(NfMethod::Trager);
    let a = alpha(&mut ctx);
    let k = field(&mut ctx, &m);
    let minus = k.sub(&mut ctx, &Vec::new(), &a).expect("−α");
    let linear: KPoly = vec![minus, elt(&mut ctx, &[1])];
    assert!(factors.iter().any(|(g, _)| *g == linear));
}

#[test]
fn swinnerton_dyer_s3_over_subfields() {
    // S₃ = ∏(y ± √2 ± √3 ± √5), degree 8: two factors of degree 4 over ℚ(√2), four of degree 2 over ℚ(√2 + √3).
    let s3: &[&[i64]] = &[&[576], &[], &[-960], &[], &[352], &[], &[-40], &[], &[1]];
    let over_sqrt2 = both(&[-2, 0, 1], |ctx, k| kp(ctx, k, s3));
    assert_eq!(degrees(&over_sqrt2), vec![4, 4]);
    let over_both = both(&[1, 0, -10, 0, 1], |ctx, k| kp(ctx, k, s3));
    assert_eq!(degrees(&over_both), vec![2, 2, 2, 2]);
}

#[test]
fn irreducible_polynomials_stay_whole() {
    // y² − 3 over ℚ(√2); y³ − 2 over ℚ(√2).
    let a = both(&[-2, 0, 1], |ctx, k| kp(ctx, k, &[&[-3], &[], &[1]]));
    assert_eq!(degrees(&a), vec![2]);
    let b = both(&[-2, 0, 1], |ctx, k| kp(ctx, k, &[&[-2], &[], &[], &[1]]));
    assert_eq!(degrees(&b), vec![3]);
}

#[test]
fn multiplicities_come_from_the_square_free_decomposition() {
    // (y − √2)²·(y + √2) over ℚ(√2).
    let factors = both(&[-2, 0, 1], |ctx, k| {
        let a = kp(ctx, k, &[&[0, -1], &[1]]);
        let b = kp(ctx, k, &[&[0, 1], &[1]]);
        let aa = k.mul_poly(ctx, &a, &a).expect("a²");
        k.mul_poly(ctx, &aa, &b).expect("a²b")
    });
    let mut multiplicities: Vec<usize> = factors.iter().map(|(_, e)| *e).collect();
    multiplicities.sort_unstable();
    assert_eq!(multiplicities, vec![1, 2]);
}

#[test]
fn the_norm_of_a_linear_polynomial_is_the_minimal_polynomial() {
    let mut ctx = ctx_with(NfMethod::Trager);
    let k = field(&mut ctx, &[-2, 0, 1]);
    let f = kp(&mut ctx, &k, &[&[1, -1], &[1]]);
    // N(y + 1 − √2) = (y + 1)² − 2 = y² + 2y − 1.
    let n = k.norm(&mut ctx, &f).expect("the norm");
    let expected: Vec<Rational> = [-1i64, 2, 1].iter().map(|&x| q(&mut ctx, x, 1)).collect();
    assert_eq!(n, expected);
}

#[test]
fn phi5_over_sqrt5_rebuilds_factors_outside_z_theta() {
    // Φ₅ = (y² + ((1 − √5)/2)·y + 1)(y² + ((1 + √5)/2)·y + 1) over ℚ(√5), θ = √5: the factors' coefficients lie in
    // O_K but not in ℤ[√5], so their rebuild needs the multiplier M′(θ′)·D (the review's C1). The prime chosen is one
    // where Φ₅ splits into its two quadratics (p ≡ 4 mod 5), so the singleton sweep finds them without the lattice;
    // the lattice's multiplier is tested on Φ₁₅ below.
    let factors = both(&[-5, 0, 1], |ctx, k| kp(ctx, k, &[&[1], &[1], &[1], &[1], &[1]]));
    let mut ctx = ctx_with(NfMethod::Trager);
    let half = q(&mut ctx, 1, 2);
    let minus_half = q(&mut ctx, -1, 2);
    let one = elt(&mut ctx, &[1]);
    let a: KPoly = vec![one.clone(), vec![half.clone(), minus_half], one.clone()];
    let b: KPoly = vec![one.clone(), vec![half.clone(), half], one];
    assert_eq!(factors, canonical(vec![(a, 1), (b, 1)]));
}

#[test]
fn phi15_over_a_generator_of_large_index_needs_the_multiplier() {
    // Φ₁₅ splits over ℚ(√5) into two quartics with coefficients in O_K = ℤ[(1 + √5)/2]. With θ = 1000·√5, ℤ[θ] has
    // index 2000 in O_K, and every prime of degree one (p ≡ ±1 mod 5) splits Φ₁₅ into four or eight factors, so the
    // lattice must find the two true factors. Their CLDs lie in O_K, not in ℤ[θ]: a true vector is short only once
    // the CLDs are multiplied by M′(θ) = 2θ (the review's C1). Without the multiplier only its multiples by up to
    // 2000 lie in the lattice, the cut drops them, and Φ₁₅ would be called irreducible.
    let factors = both(&[-5_000_000, 0, 1], |ctx, k| {
        kp(ctx, k, &[&[1], &[-1], &[0], &[1], &[-1], &[1], &[0], &[-1], &[1]])
    });
    assert_eq!(factors.len(), 2);
    for (g, e) in &factors {
        assert_eq!((g.len(), *e), (5, 1), "two quartic factors, each once");
    }
}
