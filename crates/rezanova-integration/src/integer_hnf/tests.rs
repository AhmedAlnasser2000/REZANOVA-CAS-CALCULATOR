// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use alloc::vec;
use alloc::vec::Vec;

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn replay() -> Ctx {
    let mut c = ctx();
    c.forbid_producers();
    c
}

fn m(rows: &[&[i64]]) -> Matrix {
    rows.iter()
        .map(|r| r.iter().map(|&x| BigInt::from(x)).collect())
        .collect()
}

#[test]
fn hermite_bases_of_small_modules() {
    let c = &mut ctx();
    let r = &mut replay();
    for (generators, width, basis) in [
        (m(&[&[3], &[6]]), 1, m(&[&[3]])),
        (m(&[&[4], &[6]]), 1, m(&[&[2]])),
        (m(&[&[-5]]), 1, m(&[&[5]])),
        (m(&[&[0], &[0]]), 1, m(&[])),
        (m(&[&[2, 0], &[0, 2], &[1, 1]]), 2, m(&[&[1, 1], &[0, 2]])),
        (m(&[&[1, 0], &[1, 1]]), 2, m(&[&[1, 0], &[0, 1]])),
        (
            m(&[&[0, 4, 6], &[0, 6, 9], &[2, 1, 0]]),
            3,
            m(&[&[2, 1, 0], &[0, 2, 3]]),
        ),
    ] {
        let h = hnf(c, &generators, width).unwrap();
        assert_eq!(h.basis, basis, "{generators:?}");
        verify_hnf(r, &generators, width, &h).unwrap();
    }
}

#[test]
fn the_basis_does_not_depend_on_the_generators_order() {
    let c = &mut ctx();
    let generators = m(&[&[6, -4, 2], &[3, 5, -7], &[0, 12, 8], &[9, 1, -5]]);
    let h = hnf(c, &generators, 3).unwrap();
    for shift in 1..4 {
        let rotated: Matrix = generators[shift..]
            .iter()
            .chain(&generators[..shift])
            .cloned()
            .collect();
        assert_eq!(hnf(c, &rotated, 3).unwrap().basis, h.basis);
    }
    verify_hnf(&mut replay(), &generators, 3, &h).unwrap();
}

#[test]
fn tampered_certificates_are_rejected() {
    let c = &mut ctx();
    let r = &mut replay();
    let generators = m(&[&[2, 0], &[0, 2], &[1, 1]]);
    let h = hnf(c, &generators, 2).unwrap();
    let mut t = h.clone();
    t.coordinates[0][0] = &t.coordinates[0][0] + &BigInt::ONE;
    assert!(verify_hnf(r, &generators, 2, &t).is_err(), "coordinates");
    let mut t = h.clone();
    t.combinations[1][0] = &t.combinations[1][0] + &BigInt::ONE;
    assert!(verify_hnf(r, &generators, 2, &t).is_err(), "combinations");
    // A sublattice basis in Hermite form: the generators are not in it.
    let t = Hnf {
        basis: m(&[&[2, 0], &[0, 2]]),
        coordinates: m(&[&[1, 0], &[0, 1], &[1, 1]]),
        combinations: m(&[&[1, 0, 0], &[0, 1, 0]]),
    };
    assert!(verify_hnf(r, &generators, 2, &t).is_err(), "sublattice");
    // The same lattice, not reduced above the pivot.
    let t = Hnf {
        basis: m(&[&[1, 3], &[0, 2]]),
        coordinates: Vec::new(),
        combinations: Vec::new(),
    };
    assert!(verify_hnf(r, &generators, 2, &t).is_err(), "unreduced");
    assert!(check_form(r, &m(&[&[0, 1], &[1, 0]])).is_err(), "pivot order");
    assert!(check_form(r, &m(&[&[-1]])).is_err(), "pivot sign");
    assert_eq!(solve(r, &m(&[&[2]]), &[BigInt::from(3)]).unwrap(), None);
    assert_eq!(
        solve(r, &m(&[&[2]]), &[BigInt::from(6)]).unwrap(),
        Some(vec![BigInt::from(3)])
    );
}

#[test]
fn reduction_is_a_producer() {
    assert!(hnf(&mut replay(), &m(&[&[1]]), 1).is_err());
}
