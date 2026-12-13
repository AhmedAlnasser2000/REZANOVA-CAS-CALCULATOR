// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: Hensel lifting in K[[x]][y], modulo a prime and over ℚ.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::execution::Ctx;

fn yx<K: Fld>(k: &K, c: &mut Ctx, rows: &[&[i64]], prec: usize) -> Yx<K::E> {
    rows.iter()
        .map(|r| {
            let mut v: Vec<K::E> = r.iter().map(|x| k.of_int(c, &BigInt::from(*x)).unwrap()).collect();
            v.resize(prec, k.zero());
            v
        })
        .collect()
}

fn check<K: Fld>(k: &K) {
    let mut c = Ctx::unbounded();
    let prec = 6;
    // F = (y − x − 1)(y + x² + 2) = y² + (x² − x + 1)y − (x + 1)(x² + 2); rows are coefficients of yˡ in x.
    let f = yx(k, &mut c, &[&[-2, -2, -1, -1], &[1, -1, 1], &[1]], prec);
    let fbar = monic_in_y(k, &mut c, &f, prec).unwrap();
    let one = k.one();
    let m1 = k.sub(&mut c, &k.zero(), &one).unwrap();
    let two = k.of_int(&mut c, &BigInt::from(2)).unwrap();
    let fibre = vec![vec![m1, one.clone()], vec![two, one]];
    let lifted = hensel_lift(k, &mut c, &fbar, &fibre, prec).unwrap();
    let product = yx_mul(k, &mut c, &lifted[0], &lifted[1], prec).unwrap();
    assert_eq!(product, fbar);
    // The first factor is exactly y − x − 1.
    let want = yx(k, &mut c, &[&[-1, -1], &[1]], prec);
    assert_eq!(lifted[0], want);
}

#[test]
fn lifting_recovers_the_factors_mod_p_and_over_q() {
    check(&ModP(1_000_003));
    check(&Rat);
}

#[test]
fn division_by_a_polynomial_with_a_unit_leading_series() {
    let k = ModP(101);
    let mut c = Ctx::unbounded();
    let prec = 5;
    // a = (y + x)(2 + x)y + 3, f = (2 + x)y + 1: a = q·f + r with deg r = 0.
    let f = yx(&k, &mut c, &[&[1], &[2, 1]], prec);
    let a = yx(&k, &mut c, &[&[3], &[0, 2, 1], &[2, 1]], prec);
    let (q, r) = yx_div_rem(&k, &mut c, &a, &f, prec).unwrap();
    let qf = yx_mul(&k, &mut c, &q, &f, prec).unwrap();
    let back = yx_sub(&k, &mut c, &a, &qf, prec).unwrap();
    assert_eq!(back[0], r[0]);
    assert!(back[1..].iter().all(|row| row.iter().all(|x| *x == 0)));
}
