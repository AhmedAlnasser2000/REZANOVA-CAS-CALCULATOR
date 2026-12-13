// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

use super::*;
use crate::execution::Limits;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn matrix(rows: &[&[i64]]) -> Matrix {
    rows.iter()
        .map(|r| r.iter().map(|&v| BigInt::from(v)).collect())
        .collect()
}

/// Size-reduced (|μ| ≤ 1/2) and Lovász (δ = 3/4), checked on the exact integer Gram–Schmidt data.
fn assert_reduced(c: &mut Ctx, rows: &[Vec<BigInt>]) {
    let (d, lambda) = gram_schmidt(c, rows).unwrap();
    for k in 0..rows.len() {
        for j in 0..k {
            let twice = imul(c, &lambda[k][j], &BigInt::from(2)).unwrap();
            assert!(twice.abs() <= d[j + 1], "size reduction at {k},{j}");
        }
        if k > 0 {
            let dd = imul(c, &d[k + 1], &d[k - 1]).unwrap();
            let left = imul(c, &dd, &BigInt::from(4)).unwrap();
            let dk = imul(c, &d[k], &d[k]).unwrap();
            let l2 = imul(c, &lambda[k][k - 1], &lambda[k][k - 1]).unwrap();
            let (three, four) = (
                imul(c, &dk, &BigInt::from(3)).unwrap(),
                imul(c, &l2, &BigInt::from(4)).unwrap(),
            );
            let right = isub(c, &three, &four).unwrap();
            assert!(left >= right, "Lovász at {k}");
        }
    }
}

#[test]
fn reduces_and_certifies_small_lattices() {
    let c = &mut ctx();
    for rows in [
        matrix(&[&[1, 1, 1], &[-1, 0, 2], &[3, 5, 6]]),
        matrix(&[&[201, 37], &[1648, 297]]),
        matrix(&[
            &[1, 0, 0, 0, 1000],
            &[0, 1, 0, 0, 1731],
            &[0, 0, 1, 0, 2236],
            &[0, 0, 0, 1, 2645],
            &[0, 0, 0, 0, 10007],
        ]),
    ] {
        let r = lll(c, &rows).unwrap();
        verify_same_lattice(c, &rows, &r).unwrap();
        assert_reduced(c, &r.reduced);
        // The lattice's determinant is unchanged.
        let (d0, _) = gram_schmidt(c, &rows).unwrap();
        let (d1, _) = gram_schmidt(c, &r.reduced).unwrap();
        assert_eq!(d0.last(), d1.last());
    }
    // (201, 37), (1648, 297) reduces to vectors of squared length at most 2^(n−1) times the shortest.
    let r = lll(c, &matrix(&[&[201, 37], &[1648, 297]])).unwrap();
    let first = dot(c, &r.reduced[0], &r.reduced[0]).unwrap();
    assert!(first <= BigInt::from(2 * (1 + 32 * 32)));
}

#[test]
fn wrong_transformations_and_dependent_rows_fail() {
    let c = &mut ctx();
    let rows = matrix(&[&[1, 1, 1], &[-1, 0, 2], &[3, 5, 6]]);
    let mut r = lll(c, &rows).unwrap();
    r.backward[0][0] = isub(c, &r.backward[0][0], &BigInt::ONE).unwrap();
    assert_eq!(
        verify_same_lattice(c, &rows, &r).unwrap_err().code,
        Code::VerificationFailed
    );
    let dependent = matrix(&[&[1, 2], &[2, 4]]);
    assert_eq!(lll(c, &dependent).unwrap_err().code, Code::InvalidInput);
    assert_eq!(
        round_div(c, &BigInt::from(-7), &BigInt::from(2)).unwrap(),
        BigInt::from(-3)
    );
    assert_eq!(
        round_div(c, &BigInt::from(7), &BigInt::from(2)).unwrap(),
        BigInt::from(4)
    );
    assert_eq!(
        round_div(c, &BigInt::from(-8), &BigInt::from(3)).unwrap(),
        BigInt::from(-3)
    );
}
