// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::alg_basis::Scope;
use crate::alg_constants::certify_constant_field;
use crate::alg_curve::certify_curve;
use crate::alg_curve::tests::tower;
use crate::alg_order::tests::ctx;
use alloc::vec;

/// (degree, multiplicity) of each factor.
fn places(r: &ResidueAlgebra) -> Vec<(isize, u64)> {
    r.factorization.factors.iter().map(|(p, m)| (p.degree(), *m)).collect()
}

#[test]
fn residue_algebras_coefficient_systems_and_constants() {
    let c = &mut ctx();
    // y² = x³ − x + 1.
    let t = tower(c, &[&[-1, 1, 0, -1], &[], &[1]]);
    let k = certify_constant_field(c, &t, 1, Scope::Outside).unwrap();
    let s = CurveSetting::new(&t, &k, Scope::Outside).unwrap();
    let curve = certify_curve(c, &s).unwrap();
    let r = &s.scalar.ring;
    let one = s.c.one();
    let zero = s.c.zero();
    let minus = s.c.neg(c, &one).unwrap();
    // At x: y = ±1, two places of degree one.
    let x = r.make(c, vec![zero.clone(), one.clone()]).unwrap();
    let a = residue_algebra(c, &s, &curve.finite, &x).unwrap();
    verify_residue_algebra(c, &s, &curve.finite, &x, &a).unwrap();
    assert_eq!(places(&a), [(1, 1), (1, 1)]);
    // At x³ − x + 1: ramified, one place with e = 2.
    let cubic = r.make(c, vec![one.clone(), minus, zero.clone(), one.clone()]).unwrap();
    let b = residue_algebra(c, &s, &curve.finite, &cubic).unwrap();
    verify_residue_algebra(c, &s, &curve.finite, &cubic, &b).unwrap();
    assert_eq!(places(&b), [(1, 2)]);
    let mut forged = b.clone();
    forged.seed += 1;
    assert!(verify_residue_algebra(c, &s, &curve.finite, &cubic, &forged).is_err());
    // y as a combination of 1 and y: consistent; L(0) = Q.
    let y = curve.coordinates.basis[1].clone();
    let columns = [s.owner.one(), y.clone()];
    let system = coefficient_system(c, &s, &curve.coordinates, &y, &columns).unwrap();
    verify_coefficient_system(c, &s, &curve.coordinates, &y, &columns, &system).unwrap();
    assert_eq!(system.degree, 0);
    let combined = combine_columns(c, &s, &[zero.clone(), one.clone()], &columns).unwrap();
    assert_eq!(combined, y);
    let space = global_functions(c, &s).unwrap();
    assert_eq!(space.basis, [s.owner.one()]);
    assert_eq!(
        global_coordinate(c, &s, &curve.coordinates, &s.owner.one())
            .unwrap()
            .coefficient,
        Some(one)
    );
    assert_eq!(
        global_coordinate(c, &s, &curve.coordinates, &y).unwrap().coefficient,
        None
    );
}
