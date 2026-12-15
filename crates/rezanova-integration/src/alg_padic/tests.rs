// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L53 tests: valuations, inverses across p, cancellation to zero at the cap, and a solve whose first pivot is
//! divisible by p.

use super::*;
use crate::execution::Limits;
use crate::fq::{Fq, FqE};
use crate::poly::PolyRing;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn field(c: &mut Ctx) -> PaField {
    let prime = Fq::prime(c, &BigInt::from(5u64)).unwrap();
    let ring = PolyRing::new(prime.clone(), "beta").unwrap();
    let m = ring.make(c, vec![FqE::W(0), FqE::W(1)]).unwrap();
    let f = Fq::extension_proven(c, &prime, "beta", &m).unwrap();
    let gr = Gr::new(c, &prime, &f, 20, &[BigInt::ZERO, BigInt::from(1u64)]).unwrap();
    PaField::new(gr, 15)
}

fn int(c: &mut Ctx, f: &PaField, v: i64) -> Pa {
    f.of_integer(c, &BigInt::from(v)).unwrap()
}

#[test]
fn valuations_and_inverses() {
    let c = &mut ctx();
    let f = field(c);
    let fifty = int(c, &f, 50);
    assert_eq!(f.valuation(&fifty), Some(2));
    let inv = f.inverse(c, &fifty).unwrap();
    assert_eq!(f.valuation(&inv), Some(-2));
    let one = f.mul(c, &fifty, &inv).unwrap();
    assert_eq!(one, f.one());
    // (1/50)·50 − 1 cancels to zero.
    let z = f.sub(c, &one, &f.one()).unwrap();
    assert!(f.is_zero(&z));
    // 5^15 is zero at the cap.
    let big = f.of_integer(c, &BigInt::from(5u64).pow(15)).unwrap();
    assert!(f.is_zero(&big));
}

#[test]
fn a_solve_with_a_non_unit_first_pivot() {
    let c = &mut ctx();
    let f = field(c);
    // [[5, 1], [1, 1]]·v = [6, 2] → v = (1, 1).
    let a = vec![vec![int(c, &f, 5), int(c, &f, 1)], vec![int(c, &f, 1), int(c, &f, 1)]];
    let b = vec![vec![int(c, &f, 6)], vec![int(c, &f, 2)]];
    let v = solve(c, &f, &a, &b).unwrap().unwrap();
    assert_eq!(v, vec![vec![f.one()], vec![f.one()]]);
    // [[5, 0], [0, 25]]⁻¹ = diag(1/5, 1/25).
    let d = vec![vec![int(c, &f, 5), f.zero()], vec![f.zero(), int(c, &f, 25)]];
    let inv = inverse(c, &f, &d).unwrap();
    assert_eq!(f.valuation(&inv[0][0]), Some(-1));
    assert_eq!(f.valuation(&inv[1][1]), Some(-2));
}
