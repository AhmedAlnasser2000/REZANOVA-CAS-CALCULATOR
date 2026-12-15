// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1_000_000_000,
        allocation: 1_000_000_000,
    })
}

fn row(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|x| BigInt::from(*x)).collect()
}

#[test]
fn saturation_divides_a_dependency_modulo_p() {
    // (1, 2) and (1, 7) agree modulo 5: (1, 7) is replaced by (4·(1, 2) + (1, 7))/5 = (1, 3); with (1, 2) it has
    // determinant 1, a basis of Z₍₅₎².
    let c = &mut ctx();
    let mut rows = alloc::vec![row(&[1, 2]), row(&[1, 7])];
    saturate(c, 5, &mut rows).unwrap();
    assert_eq!(rows, alloc::vec![row(&[1, 2]), row(&[1, 3])]);
}

#[test]
fn saturation_makes_rows_primitive_and_drops_zero_ones() {
    let c = &mut ctx();
    let mut rows = alloc::vec![row(&[25, 50]), row(&[0, 0]), row(&[0, 35])];
    saturate(c, 5, &mut rows).unwrap();
    assert_eq!(rows, alloc::vec![row(&[1, 2]), row(&[0, 7])]);
}

#[test]
fn saturation_keeps_an_already_saturated_lattice() {
    // (5, −1): primitive, independent modulo 5; the place (3, 5)'s y − 5 in the review check's example.
    let c = &mut ctx();
    let mut rows = alloc::vec![row(&[5, -1])];
    saturate(c, 5, &mut rows).unwrap();
    assert_eq!(rows, alloc::vec![row(&[5, -1])]);
}
