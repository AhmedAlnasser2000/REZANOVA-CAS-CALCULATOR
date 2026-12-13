// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn prime(c: &mut Ctx, p: u64) -> Fq {
    Fq::prime(c, &BigInt::from(p)).unwrap()
}

fn w(v: u64) -> FqE {
    FqE::W(v)
}

/// F_p[ρ]/(m) from coefficient words, low first.
fn ext(c: &mut Ctx, parent: &Fq, m: &[u64]) -> Fq {
    let ring = PolyRing::new(parent.clone(), "rho").unwrap();
    let pd = parent.dim();
    let coefficients = m
        .chunks(pd)
        .map(|chunk| {
            if pd == 1 {
                FqE::W(chunk[0])
            } else {
                FqE::V(chunk.to_vec().into_boxed_slice())
            }
        })
        .collect();
    let modulus = ring.make(c, coefficients).unwrap();
    Fq::extension_proven(c, parent, "rho", &modulus).unwrap()
}

fn all(c: &mut Ctx, f: &Fq) -> Vec<FqE> {
    let n = f.size().to_u64().unwrap();
    (0..n).map(|i| f.element(c, &BigInt::from(i)).unwrap()).collect()
}

#[test]
fn prime_field_arithmetic_and_indices() {
    let mut c = ctx();
    let f = prime(&mut c, 5);
    assert_eq!(f.add(&mut c, &w(3), &w(4)).unwrap(), w(2));
    assert_eq!(f.sub(&mut c, &w(1), &w(3)).unwrap(), w(3));
    assert_eq!(f.mul(&mut c, &w(3), &w(4)).unwrap(), w(2));
    for v in 1..5 {
        let inv = f.inverse(&mut c, &w(v)).unwrap();
        assert_eq!(f.mul(&mut c, &w(v), &inv).unwrap(), w(1));
    }
    for (i, e) in all(&mut c, &f).into_iter().enumerate() {
        assert_eq!(f.index(&mut c, &e).unwrap(), BigInt::from(i as u64));
    }
    assert_eq!(f.of_integer(&mut c, &BigInt::from(-1)).unwrap(), w(4));
    assert!(f.inverse(&mut c, &w(0)).is_err());
    assert!(Fq::prime(&mut c, &BigInt::from(6u64)).is_err());
    assert_eq!(
        Fq::prime(&mut c, &BigInt::from(PRIME_LIMIT + 11)).unwrap_err().code,
        Code::Unsupported
    );
}

#[test]
fn quadratic_extension_is_a_field_in_index_order() {
    let mut c = ctx();
    let f3 = prime(&mut c, 3);
    let f9 = ext(&mut c, &f3, &[1, 0, 1]);
    assert_eq!(f9.size(), &BigInt::from(9u64));
    let elements = all(&mut c, &f9);
    // Index 1·3 + 2 is ρ + 2 (digits low first).
    assert_eq!(elements[5], FqE::V(vec![2, 1].into_boxed_slice()));
    let rho = f9.generator(&mut c).unwrap();
    let square = f9.mul(&mut c, &rho, &rho).unwrap();
    assert_eq!(square, f9.of_integer(&mut c, &BigInt::from(-1)).unwrap());
    for a in &elements[1..] {
        let inv = f9.inverse(&mut c, a).unwrap();
        assert_eq!(f9.mul(&mut c, a, &inv).unwrap(), f9.one());
        let root = f9.inverse_frobenius(&mut c, a).unwrap();
        assert_eq!(f9.power(&mut c, &root, &BigInt::from(3u64)).unwrap(), *a);
    }
    // The multiplicative group has order 8.
    for a in &elements[1..] {
        assert_eq!(f9.power(&mut c, a, &BigInt::from(8u64)).unwrap(), f9.one());
    }
}

#[test]
fn a_reducible_modulus_is_refused() {
    let mut c = ctx();
    let f3 = prime(&mut c, 3);
    let ring = PolyRing::new(f3.clone(), "rho").unwrap();
    // ρ² − 1 = (ρ − 1)(ρ + 1).
    let m = ring.make(&mut c, vec![w(2), w(0), w(1)]).unwrap();
    assert!(Fq::extension_proven(&mut c, &f3, "rho", &m).is_err());
}

#[test]
fn towers_nest_with_flat_coordinates() {
    let mut c = ctx();
    let f3 = prime(&mut c, 3);
    // A degree-one level (β = 1), as TypeScript reduces a constant field, then F_9 over it, then F_729 over F_9.
    let k = ext(&mut c, &f3, &[2, 1]);
    assert_eq!(k.dim(), 1);
    let f9 = ext(&mut c, &k, &[1, 0, 1]);
    assert_eq!(f9.dim(), 2);
    // σ³ − σ − (ρ + 1) is irreducible over F_9 (Artin–Schreier: Tr(ρ + 1) = 2 ≠ 0, while Tr(ρ) = 0).
    let generator = f9.generator(&mut c).unwrap();
    let rho = f9.add(&mut c, &generator, &f9.one()).unwrap();
    let ring = PolyRing::new(f9.clone(), "sigma").unwrap();
    let minus_one = f9.of_integer(&mut c, &BigInt::from(-1)).unwrap();
    let minus_rho = f9.neg(&mut c, &rho).unwrap();
    let m = ring
        .make(&mut c, vec![minus_rho, minus_one, f9.zero(), f9.one()])
        .unwrap();
    let big = Fq::extension_proven(&mut c, &f9, "sigma", &m).unwrap();
    assert_eq!(big.dim(), 6);
    assert_eq!(big.size(), &BigInt::from(729u64));
    let sigma = big.generator(&mut c).unwrap();
    let cube = big.power(&mut c, &sigma, &BigInt::from(3u64)).unwrap();
    let embedded = big.embed(&mut c, &rho).unwrap();
    let rhs = big.add(&mut c, &sigma, &embedded).unwrap();
    assert_eq!(cube, rhs);
    for i in [1u64, 2, 100, 364, 728] {
        let a = big.element(&mut c, &BigInt::from(i)).unwrap();
        assert_eq!(big.index(&mut c, &a).unwrap(), BigInt::from(i));
        let inv = big.inverse(&mut c, &a).unwrap();
        assert_eq!(big.mul(&mut c, &a, &inv).unwrap(), big.one());
        assert_eq!(big.power(&mut c, &a, &BigInt::from(728u64)).unwrap(), big.one());
    }
}
