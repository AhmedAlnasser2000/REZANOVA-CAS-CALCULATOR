// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Limits};
use crate::univariate::{factor_certified, verify_certified};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 400_000_000_000,
        allocation: 4_000_000_000,
    })
}

fn add(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len().max(b.len())];
    for (i, x) in a.iter().enumerate() {
        out[i] = &out[i] + x;
    }
    for (i, x) in b.iter().enumerate() {
        out[i] = &out[i] + x;
    }
    out
}

fn mul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = &out[i + j] + &(x * y);
        }
    }
    out
}

fn scale(a: &[BigInt], c: &BigInt) -> Vec<BigInt> {
    a.iter().map(|x| x * c).collect()
}

/// s(x + t) = A(x) + t·B(x) with t² = n, by Horner's rule in Z[t][x].
fn shift(s: &[BigInt], n: i64) -> (Vec<BigInt>, Vec<BigInt>) {
    let n = BigInt::from(n);
    let (mut a, mut b) = (vec![BigInt::ZERO], vec![BigInt::ZERO]);
    for c in s.iter().rev() {
        // (a + t·b)·(x + t) + c = (a·x + n·b + c) + t·(b·x + a).
        let x = [BigInt::ZERO, BigInt::ONE];
        let next_a = add(&add(&mul(&a, &x), &scale(&b, &n)), core::slice::from_ref(c));
        let next_b = add(&mul(&b, &x), &a);
        (a, b) = (next_a, next_b);
    }
    (a, b)
}

/// The Swinnerton-Dyer polynomial of `primes`: Π (x ± √p₁ ± … ± √p_k), irreducible of degree 2^k with at least
/// 2^{k−1} modular factors at every prime.
fn swinnerton_dyer(primes: &[i64]) -> Vec<BigInt> {
    let mut s = vec![BigInt::ZERO, BigInt::ONE];
    for &n in primes {
        let (a, b) = shift(&s, n);
        let b2 = scale(&mul(&b, &b), &BigInt::from(n));
        let a2 = mul(&a, &a);
        s = add(&a2, &scale(&b2, &BigInt::from(-1)));
        while s.last().is_some_and(BigInt::is_zero) {
            s.pop();
        }
    }
    s
}

fn translate(s: &[BigInt], by: i64) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO];
    for c in s.iter().rev() {
        out = add(&mul(&out, &[BigInt::from(by), BigInt::ONE]), core::slice::from_ref(c));
    }
    while out.last().is_some_and(BigInt::is_zero) {
        out.pop();
    }
    out
}

#[test]
fn an_irreducible_swinnerton_dyer_polynomial_is_proved_irreducible() {
    let c = &mut ctx();
    let f = swinnerton_dyer(&[2, 3, 5, 7, 11]);
    assert_eq!(f.len(), 33);
    let r = factor_certified(c, &f).unwrap();
    let z = r.certificate.as_ref().unwrap();
    assert!(z.modular.len() >= 16);
    assert!(!z.lattice.as_ref().unwrap().steps.is_empty());
    assert_eq!(r.factors, vec![f.clone()]);
    verify_certified(c, &f, &r).unwrap();
}

#[test]
fn two_swinnerton_dyer_factors_are_recombined_and_checked() {
    let c = &mut ctx();
    let g = swinnerton_dyer(&[2, 3, 5, 7]);
    let h = translate(&swinnerton_dyer(&[2, 3, 5]), 2);
    let f = mul(&g, &h);
    let r = factor_certified(c, &f).unwrap();
    let z = r.certificate.as_ref().unwrap();
    assert!(z.modular.len() > 10);
    let chain = z.lattice.as_ref().unwrap();
    assert!(!chain.steps.is_empty());
    assert_eq!(r.factors.len(), 2);
    assert!(r.factors.contains(&g) && r.factors.contains(&h));
    verify_certified(c, &f, &r).unwrap();

    // Tampering: a step dropped, a cut row kept back, a non-unimodular transformation, merged factors.
    let fails = |c: &mut Ctx, claim: &crate::univariate::Certified| {
        verify_certified(c, &f, claim).unwrap_err().code == Code::VerificationFailed
    };
    let mut dropped = r.clone();
    dropped
        .certificate
        .as_mut()
        .unwrap()
        .lattice
        .as_mut()
        .unwrap()
        .steps
        .pop();
    assert!(fails(c, &dropped));
    let mut kept = r.clone();
    let last = kept
        .certificate
        .as_mut()
        .unwrap()
        .lattice
        .as_mut()
        .unwrap()
        .steps
        .last_mut()
        .unwrap();
    last.kept += 1;
    assert!(fails(c, &kept));
    let mut doubled = r.clone();
    let step = &mut doubled.certificate.as_mut().unwrap().lattice.as_mut().unwrap().steps[0];
    step.transform[0] = step.transform[0].iter().map(|x| x * &BigInt::from(2)).collect();
    assert!(fails(c, &doubled));
    let mut merged = r.clone();
    let z = merged.certificate.as_mut().unwrap();
    let all: Vec<usize> = z.subsets.concat();
    z.subsets = vec![all];
    merged.factors = vec![f.clone()];
    assert!(fails(c, &merged));
}

#[test]
fn a_window_below_the_bound_is_refused() {
    let c = &mut ctx();
    let g = swinnerton_dyer(&[2, 3, 5, 7]);
    let f = mul(&g, &translate(&swinnerton_dyer(&[2, 3, 5]), 2));
    let mut r = factor_certified(c, &f).unwrap();
    let step = &mut r.certificate.as_mut().unwrap().lattice.as_mut().unwrap().steps[0];
    step.low = 0;
    assert_eq!(verify_certified(c, &f, &r).unwrap_err().code, Code::VerificationFailed);
}
