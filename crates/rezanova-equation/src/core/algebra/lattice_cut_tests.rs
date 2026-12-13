// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The certified cut against an exact rational Gram–Schmidt, with bounds between, below, above and exactly at the
//! Gram–Schmidt norms (where only the exact fallback can decide, since the cut needs a strict inequality).

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::lll::lll_integral;
use crate::core::algebra::lll::tests::{ctx, gram_schmidt, int, lcg};
use crate::core::algebra::lll_float::lll_float;
use crate::core::algebra::rational::{Rational, r_compare};

/// The cut computed from exact rational norms: trailing vectors leave while their norm is strictly above the bound.
fn expected(c: &mut Ctx, norms: &[Rational], bound: &Bound) -> usize {
    let b = crate::core::algebra::rational::rational(c, bound.num.clone(), bound.den.clone()).unwrap();
    let mut keep = norms.len();
    while keep > 0 && r_compare(c, &norms[keep - 1], &b).unwrap() == Ordering::Greater {
        keep -= 1;
    }
    keep
}

fn bases() -> Vec<Vec<Vec<BigInt>>> {
    let mut seed = 31_337;
    let mut out = Vec::new();
    for n in [2usize, 4, 7, 11] {
        let mut basis: Vec<Vec<BigInt>> = (0..n)
            .map(|_| (0..n + 1).map(|_| int(lcg(&mut seed))).collect())
            .collect();
        for (i, row) in basis.iter_mut().enumerate() {
            row[i] = &row[i] + &int(1 << 24);
        }
        out.push(basis);
    }
    out
}

#[test]
fn both_cuts_agree_with_exact_gram_schmidt() {
    for basis in bases() {
        let mut c = ctx();
        let exact = lll_integral(&mut c, basis.clone(), (99, 100), false).unwrap();
        let floated = lll_float(&mut c, basis, false).unwrap();
        for reduced in [&exact.basis, &floated.basis] {
            let (_, norms) = gram_schmidt(&mut c, reduced);
            // Bounds at each norm exactly, and just below and above it.
            let mut bounds = Vec::new();
            for q in &norms {
                bounds.push(Bound {
                    num: q.num.clone(),
                    den: q.den.clone(),
                });
                bounds.push(Bound {
                    num: &q.num * &int(999),
                    den: &q.den * &int(1000),
                });
                bounds.push(Bound {
                    num: &q.num * &int(1001),
                    den: &q.den * &int(1000),
                });
            }
            bounds.push(Bound {
                num: int(0),
                den: int(1),
            });
            for bound in &bounds {
                let want = expected(&mut c, &norms, bound);
                let got = cut_certified(&mut c, reduced, bound, 80).unwrap();
                assert_eq!(got, want, "certified cut at {}/{}", bound.num, bound.den);
            }
        }
        // The exact LLL's own determinants give the same cut.
        let (_, norms) = gram_schmidt(&mut c, &exact.basis);
        for q in &norms {
            let bound = Bound {
                num: q.num.clone(),
                den: q.den.clone(),
            };
            let want = expected(&mut c, &norms, &bound);
            assert_eq!(cut_exact(&mut c, &exact.d, &bound).unwrap(), want);
        }
    }
}

#[test]
fn leading_minors_are_the_gram_determinants() {
    for basis in bases() {
        let mut c = ctx();
        let exact = lll_integral(&mut c, basis, (3, 4), false).unwrap();
        let g = gram(&mut c, &exact.basis).unwrap();
        assert_eq!(leading_minors(&mut c, &g).unwrap(), exact.d);
    }
}

#[test]
fn a_low_precision_still_decides_through_the_fallback() {
    // At 4 bits almost no interval decides; the exact minors must give the same cut.
    for basis in bases() {
        let mut c = ctx();
        let reduced = lll_integral(&mut c, basis, (99, 100), false).unwrap();
        let (_, norms) = gram_schmidt(&mut c, &reduced.basis);
        for q in &norms {
            let bound = Bound {
                num: q.num.clone(),
                den: q.den.clone(),
            };
            let want = expected(&mut c, &norms, &bound);
            assert_eq!(cut_certified(&mut c, &reduced.basis, &bound, 4).unwrap(), want);
        }
    }
}
