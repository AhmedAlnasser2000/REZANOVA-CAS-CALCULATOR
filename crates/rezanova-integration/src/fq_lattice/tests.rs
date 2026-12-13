// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::poly::PolyRing;
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn field(c: &mut Ctx, p: u64) -> FqFrac {
    let f = Fq::prime(c, &BigInt::from(p)).unwrap();
    FractionField::new(PolyRing::new(f, "u").unwrap())
}

fn frac(c: &mut Ctx, f: &FqFrac, n: &[u64], d: &[u64]) -> FqFraction {
    let num = f.ring.make(c, n.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    let den = f.ring.make(c, d.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    f.make(c, &num, &den).unwrap()
}

#[test]
fn reciprocals_and_orders() {
    let mut c = ctx();
    let f = field(&mut c, 5);
    // u/(u + 1) at 1/u is 1/(1 + u).
    let a = frac(&mut c, &f, &[0, 1], &[1, 1]);
    assert_eq!(reciprocal(&mut c, &f, &a).unwrap(), frac(&mut c, &f, &[1], &[1, 1]));
    assert_eq!(order_at_zero(&f, &a), Some(1));
    assert_eq!(order_at_zero(&f, &frac(&mut c, &f, &[3], &[0, 0, 1])), Some(-2));
    assert_eq!(order_at_zero(&f, &f.zero()), None);
}

#[test]
fn lattices_and_their_evidence() {
    let mut c = ctx();
    let f = field(&mut c, 7);
    // Rows (1/u, 1) and (0, u): a full-rank lattice of F_7(u)².
    let m = vec![
        vec![frac(&mut c, &f, &[1], &[0, 1]), f.one()],
        vec![f.zero(), frac(&mut c, &f, &[0, 1], &[1])],
    ];
    let l = lattice(&mut c, &f, &m, 2).unwrap();
    assert_eq!(l.denominators.common.degree(), 1);
    let coords = coordinates(&mut c, &f, &l, &m[0]).unwrap();
    assert!(coords.iter().all(|x| x.denominator().degree() == 0));
    let mut forged = l.clone();
    forged.inverse[0][0] = f.one();
    assert!(verify_lattice(&mut c, &f, &m, 2, &forged).is_err());
    // A rank-one input is not a full lattice.
    let flat = vec![vec![f.one(), f.one()], vec![f.one(), f.one()]];
    assert_eq!(lattice(&mut c, &f, &flat, 2).unwrap_err().code, Code::InvalidInput);
}

#[test]
fn local_module_is_canonical_and_its_replay_is_checked() {
    let mut c = ctx();
    let f = field(&mut c, 5);
    let m = vec![
        vec![frac(&mut c, &f, &[4, 1], &[1]), frac(&mut c, &f, &[0, 1], &[1])],
        vec![f.zero(), frac(&mut c, &f, &[0, 0, 1, 1], &[1])],
    ];
    let local = normalize_local(&mut c, &f, &m).unwrap();
    assert_eq!(local.basis[0][0], f.one());
    assert_eq!(local.basis[1][1], frac(&mut c, &f, &[0, 0, 1], &[1]));
    let mut forged = local.clone();
    forged.operations.pop();
    assert!(verify_local(&mut c, &f, &m, &forged).is_err());
}
