// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::fq::{Fq, FqE};

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn ring(c: &mut Ctx, p: u64) -> PolyRing<Fq> {
    PolyRing::new(Fq::prime(c, &BigInt::from(p)).unwrap(), "x").unwrap()
}

fn poly(c: &mut Ctx, r: &PolyRing<Fq>, v: &[u64]) -> Poly<FqE> {
    r.make(c, v.iter().map(|x| FqE::W(*x)).collect()).unwrap()
}

#[test]
fn bezout_matches_typescripts_edge_cases() {
    let mut c = ctx();
    let r = ring(&mut c, 7);
    let zero = r.zero();
    let both = positive_bezout(&mut c, &r, &zero, &zero).unwrap();
    assert_eq!(
        (both.gcd.clone(), both.s.clone(), both.t.clone()),
        (r.zero(), r.one(), r.zero())
    );
    let b = poly(&mut c, &r, &[1, 3]);
    let only_b = positive_bezout(&mut c, &r, &zero, &b).unwrap();
    assert_eq!(only_b.gcd, poly(&mut c, &r, &[5, 1]));
    assert_eq!((only_b.s, only_b.t), (r.zero(), poly(&mut c, &r, &[5])));
    // gcd((x+1)(x+2), (x+1)(x+3)) = x + 1.
    let a = poly(&mut c, &r, &[2, 3, 1]);
    let b = poly(&mut c, &r, &[3, 4, 1]);
    let g = positive_bezout(&mut c, &r, &a, &b).unwrap();
    assert_eq!(g.gcd, poly(&mut c, &r, &[1, 1]));
}

#[test]
fn rabin_evidence_accepts_irreducibles_and_refuses_the_rest() {
    let mut c = ctx();
    let r = ring(&mut c, 2);
    let q = BigInt::from(2u64);
    // x⁴ + x + 1 is irreducible over F_2; x⁴ + x² + 1 = (x² + x + 1)² is not; x³ + x + 1 is.
    let good = poly(&mut c, &r, &[1, 1, 0, 0, 1]);
    let proof = finite_irreducibility(&mut c, &r, &good, &q).unwrap();
    assert_eq!(proof.frobenius.len(), 5);
    assert_eq!(proof.exclusions.iter().map(|e| e.index).collect::<Vec<_>>(), vec![2]);
    let bad = poly(&mut c, &r, &[1, 0, 1, 0, 1]);
    assert!(finite_irreducibility(&mut c, &r, &bad, &q).is_err());
    let cubic = poly(&mut c, &r, &[1, 1, 0, 1]);
    assert!(finite_irreducibility(&mut c, &r, &cubic, &q).is_ok());
    // A forged exclusion list (one missing) is refused.
    let mut forged = proof.clone();
    forged.exclusions.clear();
    assert!(verify_finite_irreducibility(&mut c, &r, &good, &q, &forged).is_err());
}

#[test]
fn prime_quotients_list_every_prime_divisor() {
    let mut c = ctx();
    assert_eq!(prime_quotients(&mut c, 12).unwrap(), vec![6, 4]);
    assert_eq!(prime_quotients(&mut c, 7).unwrap(), vec![1]);
    assert_eq!(prime_quotients(&mut c, 1).unwrap(), Vec::<usize>::new());
    assert_eq!(prime_quotients(&mut c, 30).unwrap(), vec![15, 10, 6]);
}
