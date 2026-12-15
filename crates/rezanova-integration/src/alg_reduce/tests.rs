// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L54 tests: exact reductions over Q checked by the identity ω = df + Σ aᵢωᵢ (forms with poles above r and above
//! ∞, on y² = x³ + 17 and the genus-4 superelliptic curve), and x²·dx/4y = d(y/6) reduced to zero.

use super::*;
use crate::alg_coleman_model::{EtaTable, model};
use crate::alg_de_rham::de_rham;
use crate::alg_matrix::invert_determinant;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(v: i64) -> Rational {
    Rational::integer(BigInt::from(v))
}

#[allow(clippy::needless_range_loop, reason = "the table's indices")]
fn superelliptic(c: &mut Ctx, n: usize, f: &[i64], weights: &[u64]) -> EtaTable<Rational> {
    let x = PolyRing::new(RationalField, "x").unwrap();
    let fp = x.make(c, f.iter().map(|v| q(*v)).collect()).unwrap();
    let mut eta = vec![vec![vec![x.zero(); n]; n]; n];
    for a in 0..n {
        for b in 0..n {
            let s = a + b;
            if s < n {
                eta[a][s][b] = x.one();
            } else {
                eta[a][s - n][b] = fp.clone();
            }
        }
    }
    EtaTable {
        n,
        weights: weights.to_vec(),
        eta,
    }
}

fn exact_inverse(c: &mut Ctx, m: &[Vec<Rational>]) -> Res<Vec<Vec<Rational>>> {
    Ok(invert_determinant(c, &RationalField, &m.to_vec())?
        .expect("invertible")
        .0)
}

/// Checks ω = df + Σ_(i<m) aᵢωᵢ exactly.
fn check(c: &mut Ctx, red: &Reducer<'_, RationalField>, form: &Sum<Rational>, out: &Reduction<Rational>) {
    let x = &red.x;
    let n = red.model.n;
    let mut rhs = differential(c, x, red.model, &red.lc_inverse, &out.f).unwrap();
    for (k, coefficient) in out.a.iter().enumerate().take(red.de_rham.m) {
        for (t, &(i, j)) in red.de_rham.monomials.iter().enumerate() {
            let v = RationalField.mul(c, coefficient, &red.de_rham.basis[k][t]).unwrap();
            let mono = x.monomial(c, v, j).unwrap();
            rhs[0][i] = x.add(c, &rhs[0][i], &mono).unwrap();
        }
    }
    let rhs = normalize(c, x, &red.model.r, &red.lc_inverse, rhs).unwrap();
    let lhs = normalize(c, x, &red.model.r, &red.lc_inverse, form.clone()).unwrap();
    let pad = |s: &Sum<Rational>, len: usize| {
        let mut s = s.clone();
        while s.len() < len {
            s.push(vec![x.zero(); n]);
        }
        s
    };
    let len = lhs.len().max(rhs.len());
    assert_eq!(pad(&lhs, len), pad(&rhs, len), "ω = df + Σ aω");
}

fn form(c: &mut Ctx, n: usize, entries: &[(usize, usize, &[i64])]) -> Sum<Rational> {
    let x = PolyRing::new(RationalField, "x").unwrap();
    let top = entries.iter().map(|e| e.0).max().unwrap_or(0);
    let mut s = vec![vec![x.zero(); n]; top + 1];
    for &(l, i, cs) in entries {
        s[l][i] = x.make(c, cs.iter().map(|v| q(*v)).collect()).unwrap();
    }
    s
}

#[test]
fn exact_reductions_on_the_elliptic_curve() {
    let c = &mut ctx();
    let t = superelliptic(c, 2, &[17, 0, 0, 1], &[0, 2]);
    let m = model(c, &RationalField, &t).unwrap();
    let d = de_rham(c, &RationalField, &m).unwrap();
    let mut red = Reducer::new(c, &RationalField, &m, &d).unwrap();
    // x²·η₁·dx/r = x²dx/4y = d(y/6): no cohomology.
    let w = form(c, 2, &[(0, 1, &[0, 0, 1])]);
    let out = red.reduce(c, &w, &exact_inverse).unwrap();
    assert!(out.a[..d.m].iter().all(|v| *v == q(0)), "exact form");
    check(c, &red, &w, &out);
    // Poles above r (order 3) and above ∞ (x⁷).
    for w in [
        form(c, 2, &[(2, 1, &[1, 2, 3])]),
        form(c, 2, &[(0, 1, &[0, 0, 0, 0, 0, 0, 0, 1]), (1, 0, &[5, 0, 1])]),
        form(c, 2, &[(3, 1, &[-1, 0, 7]), (0, 0, &[1, 1, 1, 1, 1, 1])]),
    ] {
        let out = red.reduce(c, &w, &exact_inverse).unwrap();
        check(c, &red, &w, &out);
    }
}

#[test]
fn exact_reductions_in_genus_four() {
    let c = &mut ctx();
    let t = superelliptic(c, 3, &[0, -3, -2, -2, -2, 1], &[0, 2, 4]);
    let m = model(c, &RationalField, &t).unwrap();
    let d = de_rham(c, &RationalField, &m).unwrap();
    let mut red = Reducer::new(c, &RationalField, &m, &d).unwrap();
    for w in [
        form(c, 3, &[(2, 2, &[1, 0, 0, 1]), (1, 1, &[2, 2])]),
        form(
            c,
            3,
            &[
                (0, 2, &[0, 0, 0, 0, 0, 0, 0, 0, 0, 3]),
                (0, 1, &[1, 1, 1, 1, 1, 1, 1, 1]),
            ],
        ),
    ] {
        let out = red.reduce(c, &w, &exact_inverse).unwrap();
        check(c, &red, &w, &out);
    }
}
