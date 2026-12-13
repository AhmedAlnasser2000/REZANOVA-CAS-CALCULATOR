// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec::Vec;

use super::*;
use crate::execution::Limits;
use crate::integer::iadd;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ints(values: &[i64]) -> Vec<BigInt> {
    values.iter().map(|&v| BigInt::from(v)).collect()
}

fn certified(c: &mut Ctx, f: &[i64]) -> Certified {
    let f = ints(f);
    let result = factor_certified(c, &f).unwrap();
    verify_certified(c, &f, &result).unwrap();
    result
}

#[test]
fn factors_with_their_evidence() {
    let c = &mut ctx();
    // x^4 − 1 = (x − 1)(x + 1)(x^2 + 1).
    let r = certified(c, &[-1, 0, 0, 0, 1]);
    assert_eq!(r.factors.len(), 3);
    assert!(r.factors.contains(&ints(&[1, 0, 1])));
    // 6x^2 + x − 1 = (2x + 1)(3x − 1).
    let r = certified(c, &[-1, 1, 6]);
    assert!(r.factors.contains(&ints(&[1, 2])) && r.factors.contains(&ints(&[-1, 3])));
    // x^4 − 10x^2 + 1 is irreducible over Q but splits modulo every prime: its evidence excludes every subset.
    let r = certified(c, &[1, 0, -10, 0, 1]);
    assert_eq!(r.factors, [ints(&[1, 0, -10, 0, 1])]);
    assert!(r.certificate.as_ref().unwrap().modular.len() >= 2);
    // A linear input needs no certificate.
    assert_eq!(certified(c, &[3, 2]).certificate, None);
}

#[test]
fn the_verifier_rejects_a_coarser_claim() {
    let c = &mut ctx();
    let f = ints(&[-1, 0, 1]);
    let mut r = factor_certified(c, &f).unwrap();
    let z = r.certificate.as_mut().unwrap();
    // Claim x^2 − 1 is irreducible: the excluded subset {x − 1} divides it.
    z.subsets = vec![vec![0, 1]];
    r.factors = vec![f.clone()];
    assert_eq!(verify_certified(c, &f, &r).unwrap_err().code, Code::VerificationFailed);
    // A wrong modular factor fails Rabin's test or the product.
    let mut r = factor_certified(c, &ints(&[1, 0, -10, 0, 1])).unwrap();
    let z = r.certificate.as_mut().unwrap();
    let field = PolyRing::new(PrimeField::new(c, z.prime).unwrap(), "z").unwrap();
    z.modular[0] = field.x(c).unwrap();
    assert_eq!(
        verify_certified(c, &ints(&[1, 0, -10, 0, 1]), &r).unwrap_err().code,
        Code::VerificationFailed
    );
}

#[test]
fn rabin_test_on_small_fields() {
    let c = &mut ctx();
    let r = PolyRing::new(PrimeField::new(c, 2).unwrap(), "z").unwrap();
    let cases: [(&[u64], bool); 6] = [
        (&[1, 1, 1], true),
        (&[1, 1, 0, 0, 1], true),
        (&[1, 0, 1], false),
        // (x^2 + x + 1)^2 = x^4 + x^2 + 1: the GCD test finds the repeated factor.
        (&[1, 0, 1, 0, 1], false),
        (&[1, 1, 0, 1, 1, 0, 1], true),
        // (x^3 + x + 1)(x^3 + x^2 + 1): no root and no quadratic factor, found by the cubic GCD.
        (&[1, 1, 1, 1, 1, 1, 1], false),
    ];
    for (cs, expected) in cases {
        let g = r.make(c, cs.to_vec()).unwrap();
        assert_eq!(irreducible_mod_p(c, &r, &g).unwrap(), expected, "{cs:?}");
    }
}

fn product(c: &mut Ctx, factors: &[&[i64]]) -> Vec<BigInt> {
    let mut f = ints(&[1]);
    for g in factors {
        let mut next = alloc::vec![BigInt::ZERO; f.len() + g.len() - 1];
        for (i, a) in f.iter().enumerate() {
            for (j, b) in g.iter().enumerate() {
                let t = imul(c, a, &BigInt::from(*b)).unwrap();
                next[i + j] = iadd(c, &next[i + j], &t).unwrap();
            }
        }
        f = next;
    }
    f
}

/// (x − 1)(x − 2)⋯(x − 11): eleven modular factors, so the knapsack lattice recombines them.
#[test]
fn more_than_ten_modular_factors_use_the_lattice() {
    let c = &mut ctx();
    let linear: Vec<[i64; 2]> = (1..=11).map(|k| [-k, 1]).collect();
    let refs: Vec<&[i64]> = linear.iter().map(|l| &l[..]).collect();
    let f = product(c, &refs);
    let r = factor_certified(c, &f).unwrap();
    assert!(r.certificate.as_ref().unwrap().lattice.is_some());
    assert_eq!(r.factors.len(), 11);
    verify_certified(c, &f, &r).unwrap();
    // The Swinnerton-Dyer octic for √2, √3, √5 is irreducible but has four quadratic factors modulo every prime;
    // with eight linear factors that makes twelve modular factors.
    let sd: &[i64] = &[576, 0, -960, 0, 352, 0, -40, 0, 1];
    let mut parts: Vec<&[i64]> = refs[..8].to_vec();
    parts.push(sd);
    let g = product(c, &parts);
    let r = factor_certified(c, &g).unwrap();
    assert_eq!(r.certificate.as_ref().unwrap().modular.len(), 12);
    assert!(r.certificate.as_ref().unwrap().lattice.is_some());
    assert_eq!(r.factors.len(), 9);
    assert!(r.factors.contains(&ints(sd)));
    verify_certified(c, &g, &r).unwrap();
    // A coarser claim from the same lattice fails: the kept projections have rank 9.
    let mut coarse = r.clone();
    let z = coarse.certificate.as_mut().unwrap();
    let merged: Vec<usize> = z.subsets[0].iter().chain(&z.subsets[1]).copied().collect();
    z.subsets.splice(0..2, [merged]);
    let first = r.factors[0].iter().map(|v| v.to_i64().unwrap()).collect::<Vec<_>>();
    let second = r.factors[1].iter().map(|v| v.to_i64().unwrap()).collect::<Vec<_>>();
    let joined = product(c, &[&first, &second]);
    coarse.factors.splice(0..2, [joined]);
    assert_eq!(
        verify_certified(c, &g, &coarse).unwrap_err().code,
        Code::VerificationFailed
    );
}
