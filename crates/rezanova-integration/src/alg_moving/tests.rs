// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L57 tests: Hensel lifts of a factorization modulo 7⁶ and their check (forged lifts refused).

use super::*;
use crate::execution::Limits;
use crate::fq_factor::factor_fq;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

#[test]
fn hensel_lifts_of_x3_plus_17_at_7() {
    let c = &mut ctx();
    let prime = Fq::prime(c, &BigInt::from(7u64)).unwrap();
    let fx = PolyRing::new(prime.clone(), "x").unwrap();
    // x³ + 17 ≡ x³ + 3 (mod 7): 3 is not a cube mod 7, so it is irreducible; x² + 3 factors? use (x³ + 17)(x + 1).
    let f: Vec<BigInt> = [17i64, 17, 0, 1, 1].iter().map(|v| BigInt::from(*v)).collect();
    let fbar = fx
        .make(c, f.iter().map(|v| FqE::W(v.rem_euclid_u64(7).unwrap())).collect())
        .unwrap();
    let FqFactorization::Factors { factors, .. } = factor_fq(c, &fx, &fbar).unwrap() else {
        panic!("factors");
    };
    let polys: Vec<_> = factors.iter().map(|f| f.polynomial.clone()).collect();
    let lifts = hensel_factors(c, &prime, &f, &polys, 6).unwrap();
    let lifted: Vec<Lifted> = factors
        .into_iter()
        .zip(lifts)
        .map(|(factor, lift)| Lifted { factor, lift })
        .collect();
    check_factors(c, &prime, &f, &lifted, 6).unwrap();
    let mut bad = lifted.clone();
    bad[0].lift[0] = iadd(c, &bad[0].lift[0], &BigInt::from(7u64).pow(3)).unwrap();
    assert!(
        check_factors(c, &prime, &f, &bad, 6).is_err(),
        "a lift off at 7³ refused"
    );
}
