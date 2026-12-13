// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2c: the helpers for several variables.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::recursive::from_terms;
use crate::core::execution::Ctx;

/// A polynomial at level n from (coefficient, exponents) pairs.
pub(crate) fn poly(ctx: &mut Ctx, n: usize, list: &[(i64, &[usize])]) -> RPoly {
    let t: Vec<(Vec<usize>, BigInt)> = list.iter().map(|(c, e)| (e.to_vec(), BigInt::from(*c))).collect();
    from_terms(ctx, &t, n).unwrap()
}

#[test]
fn shifts_and_evaluations_invert() {
    let mut c = Ctx::unbounded();
    // x₁²x₂ − 3x₁x₃ + 7
    let a = poly(&mut c, 3, &[(1, &[2, 1, 0]), (-3, &[1, 0, 1]), (7, &[0, 0, 0])]);
    let s = shift_var(&mut c, &a, 3, 1, &BigInt::from(5)).unwrap();
    let back = shift_var(&mut c, &s, 3, 1, &BigInt::from(-5)).unwrap();
    assert_eq!(back, a);
    let e = eval_var(&mut c, &s, 3, 1, &BigInt::ZERO).unwrap();
    let direct = eval_var(&mut c, &a, 3, 1, &BigInt::from(5)).unwrap();
    assert_eq!(e, direct);
    assert_eq!(present(&e, 3), vec![2, 3]);
}

#[test]
fn square_roots_are_exact() {
    let mut c = Ctx::unbounded();
    // (x₁ + 2x₂ − 3)²
    let r = poly(&mut c, 2, &[(1, &[1, 0]), (2, &[0, 1]), (-3, &[0, 0])]);
    let sq = multiply(&mut c, &r, &r, 2).unwrap();
    let got = sqrt_exact(&mut c, &sq, 2).unwrap().unwrap();
    assert_eq!(got, r);
    let not = poly(&mut c, 2, &[(1, &[2, 0]), (1, &[0, 1])]);
    assert!(sqrt_exact(&mut c, &not, 2).unwrap().is_none());
}

#[test]
fn deflation_round_trips_and_contents_split() {
    let mut c = Ctx::unbounded();
    // x₁⁶ − x₂⁴
    let a = poly(&mut c, 2, &[(1, &[6, 0]), (-1, &[0, 4])]);
    let q = deflation_exponents(&mut c, &a, 2).unwrap();
    assert_eq!(q, vec![6, 4]);
    let d = deflate(&mut c, &a, 2, &q, false).unwrap();
    assert_eq!(d, poly(&mut c, 2, &[(1, &[1, 0]), (-1, &[0, 1])]));
    assert_eq!(deflate(&mut c, &d, 2, &q, true).unwrap(), a);
    // (x₁ + 1)·(x₂² + x₁x₂): content in x₂ is x₁ + 1 times... content of x₁x₂ + x₂² in x₂ is 1; in x₁ it is x₂.
    let b = poly(&mut c, 2, &[(1, &[1, 1]), (1, &[0, 2])]);
    assert_eq!(content_in(&mut c, &b, 2, 1).unwrap(), poly(&mut c, 2, &[(1, &[0, 1])]));
}

#[test]
fn points_start_at_zero_and_grow() {
    let p = points(&[1, 3], 9);
    assert_eq!(p.len(), 9);
    assert!(p[0].iter().all(|(_, v)| v.is_zero()));
    assert_eq!(p[0].iter().map(|(j, _)| *j).collect::<Vec<_>>(), vec![1, 3]);
}

#[test]
fn the_divisor_bound_covers_a_known_factor() {
    let mut c = Ctx::unbounded();
    // (x₁ + 12x₂ − 30)(x₁ − x₂ + 1): the factor's coefficient 30 is within the bound.
    let f = poly(&mut c, 2, &[(1, &[1, 0]), (12, &[0, 1]), (-30, &[0, 0])]);
    let g = poly(&mut c, 2, &[(1, &[1, 0]), (-1, &[0, 1]), (1, &[0, 0])]);
    let fg = multiply(&mut c, &f, &g, 2).unwrap();
    let b = divisor_bound(&mut c, &fg, 2).unwrap();
    assert!(b >= BigInt::from(30));
}
