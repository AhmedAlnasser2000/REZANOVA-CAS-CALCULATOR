// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;
use crate::fq_lattice::lattice;
use crate::rational_function::FractionField;
use crate::reduced_curve::{chart_field, construct_order};
use alloc::vec;
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

/// y² = f(x) over F_p with the order F_p[x][y] (basis 1, y).
fn curve(c: &mut Ctx, p: u64, f: &[u64]) -> (CurveAlgebra, CurveOrder) {
    let k = Fq::prime(c, &BigInt::from(p)).unwrap();
    let scalar = chart_field(&k, "x").unwrap();
    let ring = PolyRing::new(scalar.clone(), "y").unwrap();
    let fx = scalar.ring.make(c, f.iter().map(|v| FqE::W(*v)).collect()).unwrap();
    let one = scalar.ring.one();
    let fx = scalar.make(c, &fx, &one).unwrap();
    let minus = scalar.neg(c, &fx).unwrap();
    let relation = ring.make(c, vec![minus, scalar.zero(), scalar.one()]).unwrap();
    let algebra = CurveAlgebra::new(k, scalar.clone(), ring, relation).unwrap();
    let identity = vec![vec![scalar.one(), scalar.zero()], vec![scalar.zero(), scalar.one()]];
    let l = lattice(c, &scalar, &identity, 2).unwrap();
    let order = construct_order(c, &algebra, false, &scalar, &l).unwrap();
    (algebra, order)
}

#[test]
fn a_smooth_affine_model_is_maximal_without_a_radical() {
    let mut c = ctx();
    // y² = x³ + x over F_5: discriminant 4(x³ + x), square-free.
    let (algebra, order) = curve(&mut c, 5, &[0, 1, 0, 1]);
    let proof = certify_maximality(&mut c, &algebra, &order).unwrap();
    assert!(proof.radical.is_none());
    assert_eq!(proof.q.degree(), 0);
}

#[test]
fn a_cusp_is_rejected_and_a_node_too() {
    let mut c = ctx();
    // y² = x³ over F_5: discriminant 4x³ (x repeated); F_5[x, y] is not integrally closed at x = 0.
    let (algebra, order) = curve(&mut c, 5, &[0, 0, 0, 1]);
    assert_eq!(
        certify_maximality(&mut c, &algebra, &order).unwrap_err().code,
        Code::Rejected
    );
    // y² = x²(x + 1) over F_7: a node at the origin.
    let (algebra, order) = curve(&mut c, 7, &[0, 0, 1, 1]);
    assert_eq!(
        certify_maximality(&mut c, &algebra, &order).unwrap_err().code,
        Code::Rejected
    );
}

#[test]
fn the_square_free_decomposition_handles_zero_derivatives() {
    let mut c = ctx();
    let k = Fq::prime(&mut c, &BigInt::from(3u64)).unwrap();
    let r = PolyRing::new(k, "x").unwrap();
    // x³ (derivative zero in characteristic 3) times (x + 1)²: parts (x + 1, 2) and (x, 3).
    let x = r.x(&mut c).unwrap();
    let x1 = r.make(&mut c, vec![FqE::W(1), FqE::W(1)]).unwrap();
    let mut d = r.one();
    for _ in 0..3 {
        d = r.mul(&mut c, &d, &x).unwrap();
    }
    for _ in 0..2 {
        d = r.mul(&mut c, &d, &x1).unwrap();
    }
    let proof = square_free(&mut c, &r, &d).unwrap();
    let mut parts = proof.parts.clone();
    parts.sort_by_key(|(_, m)| *m);
    assert_eq!(parts, vec![(x1, 2), (x, 3)]);
    let _ = FractionField::new(r);
}
