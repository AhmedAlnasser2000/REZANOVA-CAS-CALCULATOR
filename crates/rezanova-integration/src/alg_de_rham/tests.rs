// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L51 tests: the de Rham data of y² = x³ + 17 (the prototype's: six monomials, m = 5, the holomorphic form
//! η₁·dx/r = dx/4y), genus 2 (m = 9) and Balakrishnan–Tuitman's genus-4 superelliptic curve (m = 13: 2g plus six
//! boundary points less one), and the non-diagonal basis η = (1, y + x).

use super::*;
use crate::alg_coleman_model::{EtaTable, model};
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

fn data(c: &mut Ctx, t: &EtaTable<Rational>) -> DeRham<Rational> {
    let m = model(c, &RationalField, t).unwrap();
    de_rham(c, &RationalField, &m).unwrap()
}

#[test]
fn elliptic_de_rham_matches_the_prototype() {
    let c = &mut ctx();
    let t = superelliptic(c, 2, &[17, 0, 0, 1], &[0, 2]);
    let d = data(c, &t);
    assert_eq!(d.monomials, vec![(0, 0), (0, 1), (0, 2), (0, 3), (1, 0), (1, 1)]);
    assert_eq!((d.g, d.m), (1, 5));
    assert_eq!(d.functions, vec![(0, 1)], "B₀ ∩ B∞ = ⟨1, x⟩");
    assert_eq!(d.basis[0], vec![q(0), q(0), q(0), q(0), q(1), q(0)], "η₁·dx/r = dx/4y");
    assert_eq!(d.basis[1], vec![q(0), q(0), q(0), q(0), q(0), q(1)], "x·dx/4y");
    // dx = r·dx/r = (68 + 4x³)·dx/r.
    assert_eq!(d.basis[5], vec![q(68), q(0), q(0), q(4), q(0), q(0)]);
}

#[test]
fn higher_genus_dimensions() {
    let c = &mut ctx();
    let t = superelliptic(c, 2, &[1, -1, 0, 0, 0, 1], &[0, 3]);
    let d = data(c, &t);
    assert_eq!((d.g, d.m), (2, 9));
    let t = superelliptic(c, 3, &[0, -3, -2, -2, -2, 1], &[0, 2, 4]);
    let d = data(c, &t);
    assert_eq!((d.g, d.m), (4, 13));
    assert_eq!(d.basis.len(), d.monomials.len());
}

#[test]
fn non_diagonal_connection_de_rham() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    let f = x.make(c, vec![q(17), q(0), q(0), q(1)]).unwrap();
    let x2 = x.make(c, vec![q(0), q(0), q(1)]).unwrap();
    let two_x = x.make(c, vec![q(0), q(2)]).unwrap();
    let rest = x.sub(c, &f, &x2).unwrap();
    let t = EtaTable {
        n: 2,
        weights: vec![0, 2],
        eta: vec![
            vec![vec![x.one(), x.zero()], vec![x.zero(), x.one()]],
            vec![vec![x.zero(), rest], vec![x.one(), two_x]],
        ],
    };
    let d = data(c, &t);
    assert_eq!((d.g, d.m), (1, 5));
    // The holomorphic form is still dx/4y = (z − x)·dx/r, normalized to a first entry one: x·η₀ − η₁.
    assert_eq!(d.basis[0], vec![q(0), q(1), q(0), q(0), q(-1), q(0)]);
}
