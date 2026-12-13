// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: the primitive element and the zeros of polynomials with several algebraic coefficients. The zeros found
//! through one field are compared, as sets of canonical roots, with today's tensor-product norm filtered by
//! Liouville's bound: both are exact, so they must agree.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::rational::rational;
use crate::core::decision::algebraic_coefficients::{norm_polynomial, vanishes_at};
use crate::core::decision::number_field_zeros::several_generator_zeros;
use crate::core::representation::evaluate::{EvaluationDomain, normalize_value};
use crate::core::test_support::store;

fn p(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|&x| BigInt::from(x)).collect()
}

fn roots(s: &mut ExpressionStore, poly: &[i64]) -> Vec<RootOf> {
    s.roots.roots(&mut s.ctx, &p(poly)).expect("roots")
}

fn value(r: &RootOf) -> ExactValue {
    ExactValue::Algebraic(r.clone())
}

fn int(s: &mut ExpressionStore, n: i64) -> ExactValue {
    ExactValue::Rational(rational(&mut s.ctx, BigInt::from(n), BigInt::ONE).expect("a rational"))
}

/// Canonical keys of exact values, sorted.
fn keys(s: &mut ExpressionStore, values: &[ExactValue]) -> Vec<String> {
    let mut out: Vec<String> = values
        .iter()
        .map(|v| match v {
            ExactValue::Rational(q) => format!("{}/{}", q.num, q.den),
            ExactValue::Algebraic(r) => s.roots.canonical(&mut s.ctx, r).expect("canonical").key,
        })
        .collect();
    out.sort();
    out
}

/// Today's route: the tensor-product norm, factored, every root filtered by Liouville's bound.
fn tensor_zeros(s: &mut ExpressionStore, c: &[ExactValue], domain: EvaluationDomain) -> Vec<ExactValue> {
    let norm = norm_polynomial(s, c).expect("the norm");
    let mut out = Vec::new();
    for (factor, _) in factor_q(&mut s.ctx, &norm).expect("factored").factors {
        for root in s.roots.roots(&mut s.ctx, &factor).expect("roots") {
            if domain == EvaluationDomain::Real && !matches!(root, RootOf::Real(_)) {
                continue;
            }
            let v = normalize_value(root);
            if vanishes_at(&mut s.ctx, c, &v).expect("decided") {
                out.push(v);
            }
        }
    }
    out
}

fn agree(c: impl Fn(&mut ExpressionStore) -> Vec<ExactValue>, domain: EvaluationDomain) -> usize {
    let mut s = store();
    let coefficients = c(&mut s);
    let new = several_generator_zeros(&mut s, &coefficients, domain)
        .expect("decided")
        .expect("several generators");
    let old = tensor_zeros(&mut s, &coefficients, domain);
    let (a, b) = (keys(&mut s, &new), keys(&mut s, &old));
    assert_eq!(a, b, "one field and the tensor norm agree");
    a.len()
}

#[test]
fn sqrt2_and_one_plus_sqrt2_share_one_field() {
    let mut s = store();
    let sqrt2 = roots(&mut s, &[-2, 0, 1]);
    let silver = roots(&mut s, &[-1, -2, 1]);
    let pe = primitive_element(&mut s, &[sqrt2[1].clone(), silver[1].clone()]).expect("a primitive element");
    assert_eq!(pe.field.degree(), 2, "1 + √2 adds nothing to ℚ(√2)");
    // (1 + √2) = 1 + √2 in the field: images[1] − images[0] = 1 or, for the other root of z² − 2z − 1, 1 − 2·√2.
    let ctx = &mut s.ctx;
    let diff = pe.field.sub(ctx, &pe.images[1], &pe.images[0]).expect("a difference");
    assert!(diff.len() <= 2);
}

#[test]
fn every_choice_of_roots_agrees_with_the_tensor_norm() {
    for i in 0..2 {
        for j in 0..2 {
            let n = agree(
                |s| {
                    let a = roots(s, &[-2, 0, 1])[i].clone();
                    let b = roots(s, &[-1, -2, 1])[j].clone();
                    // (1 ± √2)·y² + (±√2)·y − 3.
                    let three = int(s, -3);
                    vec![three, value(&a), value(&b)]
                },
                EvaluationDomain::Complex,
            );
            assert_eq!(n, 2);
        }
    }
}

#[test]
fn four_generators_of_the_gaussian_field() {
    // L417 over ℂ's generators: roots of z² ∓ 2z + 2 and z² ∓ 2z + 10, all in ℚ(i).
    let n = agree(
        |s| {
            let a = roots(s, &[2, -2, 1])[0].clone();
            let b = roots(s, &[2, 2, 1])[1].clone();
            let c = roots(s, &[10, -2, 1])[0].clone();
            let d = roots(s, &[10, 2, 1])[1].clone();
            let one = int(s, 1);
            vec![value(&a), value(&b), value(&c), value(&d), one]
        },
        EvaluationDomain::Complex,
    );
    assert_eq!(n, 4);
}

#[test]
fn unrelated_square_roots_build_a_quartic_field() {
    for domain in [EvaluationDomain::Real, EvaluationDomain::Complex] {
        agree(
            |s| {
                let a = roots(s, &[-2, 0, 1])[1].clone();
                let b = roots(s, &[-3, 0, 1])[0].clone();
                let c = roots(s, &[-6, 0, 1])[1].clone();
                let one = int(s, 1);
                // y³ + √6·y² − √3·y + √2 over ℚ(√2, √3).
                vec![value(&a), value(&b), value(&c), one]
            },
            domain,
        );
    }
}

#[test]
fn a_cube_root_and_a_square_root() {
    for domain in [EvaluationDomain::Real, EvaluationDomain::Complex] {
        agree(
            |s| {
                let a = roots(s, &[-2, 0, 0, 1])[0].clone();
                let b = roots(s, &[-3, 0, 1])[1].clone();
                let minus = int(s, -1);
                // y² − y·∛2 + √3 … with a rational leading coefficient.
                vec![value(&b), value(&a), minus]
            },
            domain,
        );
    }
}

#[test]
fn a_generator_and_its_conjugate() {
    // √2 and −√2 are two generators of one field.
    let n = agree(
        |s| {
            let r = roots(s, &[-2, 0, 1]);
            let one = int(s, 1);
            vec![value(&r[0]), value(&r[1]), one]
        },
        EvaluationDomain::Real,
    );
    assert!(n <= 2);
}

#[test]
fn a_first_multiplier_that_is_not_primitive() {
    // √2 and √3 − √2: with c = 1, θ = √2 + (√3 − √2) = √3 has degree 2, so χ = (t² − 3)² is not square-free and
    // the tower moves to c = −1. The budget is finite (the primitive element uses about 2·10⁵ units of each): were χ
    // taken without the square-free check, isolating the roots of a square would never separate its double roots,
    // and the test must stop instead of running out of memory.
    let mut s = ExpressionStore::new(Ctx::new(1_000_000_000, 100_000_000));
    let sqrt2 = roots(&mut s, &[-2, 0, 1])[1].clone();
    let sqrt3 = roots(&mut s, &[-3, 0, 1])[1].clone();
    let difference = crate::core::algebraic::arithmetic::subtract(&mut s.ctx, &sqrt3, &sqrt2).expect("√3 − √2");
    assert_eq!(difference.poly(), &p(&[1, 0, -10, 0, 1])[..]);
    let pe = primitive_element(&mut s, &[sqrt2.clone(), difference.clone()]).expect("a primitive element");
    assert_eq!(pe.field.degree(), 4);
    let n = agree(
        move |s| {
            let one = int(s, 1);
            vec![value(&sqrt2), value(&difference), one]
        },
        EvaluationDomain::Real,
    );
    assert!(n <= 2);
}
