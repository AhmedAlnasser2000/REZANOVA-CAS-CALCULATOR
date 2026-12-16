// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L49 tests: the Hensel factors (μ̃ = T² − 2 at p = 7: t − 10 modulo 49, then modulo 343), checked by L46.

use super::*;
use crate::execution::Limits;
use crate::fq::{Fq, FqE};
use crate::poly::extended_gcd;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

#[test]
fn hensel_factors_divide_the_relation() {
    let c = &mut ctx();
    let prime = Fq::prime(c, &BigInt::from(7u64)).unwrap();
    let r = PolyRing::new(prime.clone(), "beta").unwrap();
    let phi = r.make(c, vec![FqE::W(4), FqE::W(1)]).unwrap(); // t − 3
    let psi = r.make(c, vec![FqE::W(3), FqE::W(1)]).unwrap(); // t + 3
    let coprime = extended_gcd(c, &r, &phi, &psi).unwrap();
    let field = Fq::extension_proven(c, &prime, "beta", &phi).unwrap();
    let k = KatzPrime {
        prime: 7,
        modulus: phi.clone(),
        evidence: field.irreducibility().cloned().unwrap(),
        cofactor: psi,
        coprime,
    };
    let relation = [BigInt::from(-2), BigInt::ZERO, BigInt::from(1u64)];
    for (level, root) in [(2u32, 10i64), (3, 108)] {
        let lift = hensel(c, &prime, &relation, &k, level).unwrap();
        let m = BigInt::from(7u64).pow(level as u64);
        assert_eq!(
            lift.phi,
            vec![(BigInt::from(-root)).div_rem_euclid(&m).1, BigInt::from(1u64)]
        );
        crate::gr::check_lift(c, &prime, &field, &relation, &lift).unwrap();
    }
}
