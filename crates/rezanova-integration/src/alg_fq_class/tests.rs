// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1_000_000_000,
        allocation: 1_000_000_000,
    })
}

fn f5(c: &mut Ctx) -> Fq {
    Fq::prime(c, &BigInt::from(5u64)).unwrap()
}

fn w(v: u64) -> FqE {
    FqE::W(v)
}

#[test]
fn series_inverse_of_one_plus_u() {
    let c = &mut ctx();
    let f = f5(c);
    let inv = series_inverse(c, &f, &[w(1), w(1)], 4).unwrap();
    assert_eq!(inv, alloc::vec![w(1), w(4), w(1), w(4)]);
}

#[test]
fn finite_remainders_are_canonical() {
    // The ideal with basis (x − 1, 2), (0, x) over F_5[x]: (x − 1, 2) is in it, (1, 0) is its own remainder, and
    // (x, 0) reduces to (1, 3) (subtract the first row; then 3 = −2 has degree 0 below the second diagonal x).
    let c = &mut ctx();
    let f = f5(c);
    let x = PolyRing::new(f, "x").unwrap();
    let p = |c: &mut Ctx, cs: &[u64]| x.make(c, cs.iter().map(|v| w(*v)).collect()).unwrap();
    let basis = alloc::vec![
        alloc::vec![p(c, &[4, 1]), p(c, &[2])],
        alloc::vec![p(c, &[]), p(c, &[0, 1])],
    ];
    assert_eq!(finite_degree(&basis, 2).unwrap(), 2);
    let member = alloc::vec![p(c, &[4, 1]), p(c, &[2])];
    assert!(
        finite_remainder(c, &x, &basis, &member)
            .unwrap()
            .iter()
            .all(|v| v.is_zero())
    );
    let one = alloc::vec![p(c, &[1]), p(c, &[])];
    assert_eq!(finite_remainder(c, &x, &basis, &one).unwrap(), one);
    let xs = alloc::vec![p(c, &[0, 1]), p(c, &[])];
    assert_eq!(
        finite_remainder(c, &x, &basis, &xs).unwrap(),
        alloc::vec![p(c, &[1]), p(c, &[3])]
    );
}

#[test]
fn local_exponents_demand_exact_diagonals() {
    let c = &mut ctx();
    let f = f5(c);
    let u = PolyRing::new(f.clone(), "u").unwrap();
    let p = |c: &mut Ctx, cs: &[u64]| u.make(c, cs.iter().map(|v| w(*v)).collect()).unwrap();
    let good = alloc::vec![
        alloc::vec![p(c, &[0, 1]), p(c, &[3])],
        alloc::vec![p(c, &[]), p(c, &[1])]
    ];
    assert_eq!(local_exponents(&f, &good, 2).unwrap(), alloc::vec![1, 0]);
    let scaled = alloc::vec![
        alloc::vec![p(c, &[0, 2]), p(c, &[3])],
        alloc::vec![p(c, &[]), p(c, &[1])]
    ];
    assert!(local_exponents(&f, &scaled, 2).is_err());
}
