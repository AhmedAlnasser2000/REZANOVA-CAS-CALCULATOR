// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec::Vec;

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ring() -> PolyRing<RationalField> {
    PolyRing::new(RationalField, "m").unwrap()
}

/// The product of (m − rᵢ) and the extra factors given by integer coefficients, times a rational scale.
fn poly(
    c: &mut Ctx,
    r: &PolyRing<RationalField>,
    roots: &[i64],
    extra: &[&[i64]],
    scale: (i64, i64),
) -> Poly<Rational> {
    let s = Rational::new(c, &BigInt::from(scale.0), &BigInt::from(scale.1)).unwrap();
    let mut p = r.constant(c, s).unwrap();
    for &k in roots {
        let f = r
            .make(c, [Rational::integer(BigInt::from(-k)), Rational::one()].into())
            .unwrap();
        p = r.mul(c, &p, &f).unwrap();
    }
    for e in extra {
        let f = r
            .make(c, e.iter().map(|&v| Rational::integer(BigInt::from(v))).collect())
            .unwrap();
        p = r.mul(c, &p, &f).unwrap();
    }
    p
}

fn roots(c: &mut Ctx, p: &Poly<Rational>) -> Vec<i64> {
    let r = ring();
    let found = positive_integer_roots(c, &r, p).unwrap();
    verify_integer_roots(c, &r, p, &found).unwrap();
    found.roots.iter().map(|v| v.to_i64().unwrap()).collect()
}

#[test]
fn positive_roots_ascending() {
    let (c, r) = (&mut ctx(), ring());
    let p = poly(c, &r, &[2, -3, 1], &[&[1, 0, 1]], (1, 1));
    assert_eq!(roots(c, &p), [1, 2]);
    // Multiplicities, a factor of m, rational coefficients.
    let p = poly(c, &r, &[7, 4, 4, 0, 0], &[], (-3, 5));
    assert_eq!(roots(c, &p), [4, 7]);
    let p = poly(c, &r, &[3], &[&[-1, 2]], (2, 7));
    assert_eq!(roots(c, &p), [3]);
    let p = poly(c, &r, &[1_000_003, -2], &[], (1, 1));
    assert_eq!(roots(c, &p), [1_000_003]);
    // No positive root; a constant.
    let p = poly(c, &r, &[-1, -5], &[&[1, 0, 1]], (1, 1));
    assert_eq!(roots(c, &p), Vec::<i64>::new());
    let constant = r.constant(c, Rational::integer(BigInt::from(9))).unwrap();
    let found = positive_integer_roots(c, &r, &constant).unwrap();
    assert!(found.roots.is_empty() && found.lifting.is_none());
    verify_integer_roots(c, &r, &constant, &found).unwrap();
    assert_eq!(
        positive_integer_roots(c, &r, &r.zero()).unwrap_err().code,
        Code::InvalidInput
    );
}

/// Every root in [1, B] found by direct evaluation, on seeded products.
#[test]
fn agrees_with_evaluation_on_seeded_polynomials() {
    let (c, r) = (&mut ctx(), ring());
    let mut seed = 20261205u64;
    let mut next = |m: u64| {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (seed >> 33) % m
    };
    for _ in 0..60 {
        let rs: Vec<i64> = (0..next(4)).map(|_| next(41) as i64 - 20).collect();
        let extra: Vec<i64> = (0..=next(3)).map(|_| next(11) as i64 - 5).collect();
        let extra = if extra.iter().all(|&v| v == 0) {
            alloc::vec![1]
        } else {
            extra
        };
        let p = poly(c, &r, &rs, &[&extra], (1 + next(5) as i64, 1 + next(3) as i64));
        let got = roots(c, &p);
        let mut expected: Vec<i64> = (1..=200)
            .filter(|&v| {
                r.evaluate(c, &p, &Rational::integer(BigInt::from(v)))
                    .unwrap()
                    .is_zero()
            })
            .collect();
        expected.dedup();
        assert_eq!(got, expected, "{p:?}");
    }
}

#[test]
fn the_verifier_rejects_wrong_evidence() {
    let (c, r) = (&mut ctx(), ring());
    let p = poly(c, &r, &[2, 5, -1], &[], (1, 1));
    let good = positive_integer_roots(c, &r, &p).unwrap();
    let mut missing = good.clone();
    missing.roots.pop();
    assert_eq!(
        verify_integer_roots(c, &r, &p, &missing).unwrap_err().code,
        Code::VerificationFailed
    );
    let mut dropped = good.clone();
    let l = dropped.lifting.as_mut().unwrap();
    l.residues.pop();
    l.lifts.pop();
    assert_eq!(
        verify_integer_roots(c, &r, &p, &dropped).unwrap_err().code,
        Code::VerificationFailed
    );
    let mut moved = good.clone();
    let l = moved.lifting.as_mut().unwrap();
    l.lifts[0] = iadd(c, &l.lifts[0], &BigInt::from(l.prime)).unwrap();
    assert_eq!(
        verify_integer_roots(c, &r, &p, &moved).unwrap_err().code,
        Code::VerificationFailed
    );
    let mut decomposition = good.clone();
    decomposition.decomposition.factors.pop();
    assert_eq!(
        verify_integer_roots(c, &r, &p, &decomposition).unwrap_err().code,
        Code::VerificationFailed
    );
}
