// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L50 tests: the model of y² = x³ + 17 (r = 4f, M⁰ = diag(0, 2f′), G^∞₋₁ = diag(0, ½)), a genus-2 curve, the
//! superelliptic y³ = f of Balakrishnan–Tuitman 2020 Ex. 6.3 (r = −27f, exponents ⅓, ⅔ at ∞), and a basis where the
//! connection is not diagonal (η = (1, y + x)).

use super::*;
use crate::execution::Limits;
use crate::field::RationalField;
use crate::rational::Rational;

type Q = Rational;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 40,
        allocation: 1 << 40,
    })
}

fn q(v: i64) -> Q {
    Rational::integer(BigInt::from(v))
}

fn qf(c: &mut Ctx, n: i64, d: i64) -> Q {
    Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
}

fn poly(c: &mut Ctx, x: &PolyRing<RationalField>, cs: &[i64]) -> Poly<Q> {
    x.make(c, cs.iter().map(|v| q(*v)).collect()).unwrap()
}

/// The table of y^n = f with η = (1, y, …, y^(n−1)).
#[allow(clippy::needless_range_loop, reason = "the table's indices")]
fn superelliptic(c: &mut Ctx, n: usize, f: &[i64], weights: &[u64]) -> EtaTable<Q> {
    let x = PolyRing::new(RationalField, "x").unwrap();
    let fp = poly(c, &x, f);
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

#[test]
fn elliptic_model_matches_the_prototype() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    let t = superelliptic(c, 2, &[17, 0, 0, 1], &[0, 2]);
    let m = model(c, &RationalField, &t).unwrap();
    assert_eq!(m.genus, 1);
    assert_eq!(m.one, 0);
    assert_eq!(m.q, vec![poly(c, &x, &[-17, 0, 0, -1]), x.zero()]);
    assert_eq!(m.disc, poly(c, &x, &[68, 0, 0, 4]), "Δ = 4f");
    assert_eq!(m.r, poly(c, &x, &[68, 0, 0, 4]), "r = 4f");
    assert_eq!(m.m0[0], vec![x.zero(), x.zero()]);
    assert_eq!(m.m0[1], vec![x.zero(), poly(c, &x, &[0, 0, 6])], "M⁰ = diag(0, 2f′)");
    let half = qf(c, 1, 2);
    assert_eq!(m.ginf, vec![vec![q(0), q(0)], vec![q(0), half]]);
}

#[test]
fn genus_two_and_superelliptic_models() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    let t = superelliptic(c, 2, &[1, -1, 0, 0, 0, 1], &[0, 3]);
    let m = model(c, &RationalField, &t).unwrap();
    assert_eq!(m.genus, 2);
    assert_eq!(m.r, poly(c, &x, &[4, -4, 0, 0, 0, 4]));
    assert_eq!(m.m0[1][1], poly(c, &x, &[-2, 0, 0, 0, 10]), "2f′");
    assert_eq!(m.ginf[1][1], qf(c, 1, 2));
    // y³ = x⁵ − 2x⁴ − 2x³ − 2x² − 3x: δ = (0, 2, 4), g = 4, r = −27f, M⁰ = diag(0, −9f′, −18f′).
    let f = [0, -3, -2, -2, -2, 1];
    let t = superelliptic(c, 3, &f, &[0, 2, 4]);
    let m = model(c, &RationalField, &t).unwrap();
    assert_eq!(m.genus, 4);
    assert_eq!(m.r, poly(c, &x, &[0, 81, 54, 54, 54, -27]));
    assert_eq!(m.m0[1][1], poly(c, &x, &[27, 36, 54, 72, -45]));
    assert_eq!(m.m0[2][2], poly(c, &x, &[54, 72, 108, 144, -90]));
    assert_eq!(m.ginf[1][1], qf(c, 1, 3));
    assert_eq!(m.ginf[2][2], qf(c, 2, 3));
    for i in 0..3 {
        for j in 0..3 {
            if i != j {
                assert!(m.m0[i][j].is_zero());
                assert_eq!(m.ginf[i][j], q(0));
            }
        }
    }
}

#[test]
fn a_basis_with_a_non_diagonal_connection() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    // y² = f = x³ + 17 with η = (1, z), z = y + x: z² = 2x·z + (f − x²).
    let f = poly(c, &x, &[17, 0, 0, 1]);
    let two_x = poly(c, &x, &[0, 2]);
    let x2 = poly(c, &x, &[0, 0, 1]);
    let rest = x.sub(c, &f, &x2).unwrap();
    let eta = vec![
        vec![vec![x.one(), x.zero()], vec![x.zero(), x.one()]],
        vec![vec![x.zero(), rest], vec![x.one(), two_x]],
    ];
    let t = EtaTable {
        n: 2,
        weights: vec![0, 2],
        eta,
    };
    let m = model(c, &RationalField, &t).unwrap();
    assert_eq!(m.disc, poly(c, &x, &[68, 0, 0, 4]), "Δ = 4f again");
    assert_eq!(m.r, poly(c, &x, &[68, 0, 0, 4]));
    // dz = (f′/2f)·z + (1 − x f′/2f): M⁰ = r·G⁰ = [[0, 4f − 2x f′], [0, 2f′]].
    assert_eq!(m.m0[1][1], poly(c, &x, &[0, 0, 6]));
    assert_eq!(m.m0[0][1], poly(c, &x, &[68, 0, 0, -2]), "4f − 2x·3x² = 68 − 2x³");
    assert!(m.m0[0][0].is_zero() && m.m0[1][0].is_zero());
    assert_eq!(m.ginf[1][1], qf(c, 1, 2));
}

#[test]
fn a_table_without_a_primitive_element_is_refused() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    // η = (1, e) with e² = e: an idempotent, never primitive over a field (K would not be a field).
    let eta = vec![
        vec![vec![x.one(), x.zero()], vec![x.zero(), x.one()]],
        vec![vec![x.zero(), x.zero()], vec![x.one(), x.one()]],
    ];
    let t = EtaTable {
        n: 2,
        weights: vec![0, 0],
        eta,
    };
    assert!(model(c, &RationalField, &t).is_err());
}

#[test]
fn newton_data_of_the_examples() {
    let c = &mut ctx();
    let x = PolyRing::new(RationalField, "x").unwrap();
    // y² = f: Q_y = 2y, s = Δ/(2y) = 4f·y/(2f) = 2y; r = Δ so m = 1, g = 1.
    let t = superelliptic(c, 2, &[17, 0, 0, 1], &[0, 2]);
    let m = model(c, &RationalField, &t).unwrap();
    let (s, g, e) = newton_data(c, &RationalField, &m).unwrap();
    assert_eq!(s, vec![x.zero(), poly(c, &x, &[2])]);
    assert_eq!((g, e), (x.one(), 1));
    // y³ = f: Δ = −27f², r = −27f, r² = 729f² = −27·Δ → m = 2, g = −27; s = Δ/(3y²) = −9f·y.
    let t = superelliptic(c, 3, &[0, -3, -2, -2, -2, 1], &[0, 2, 4]);
    let m = model(c, &RationalField, &t).unwrap();
    let (s, g, e) = newton_data(c, &RationalField, &m).unwrap();
    assert_eq!(e, 2);
    assert_eq!(g, poly(c, &x, &[-27]));
    assert_eq!(s[1], poly(c, &x, &[0, 27, 18, 18, 18, -9]));
    assert!(s[0].is_zero() && s[2].is_zero());
    let w = w0_over_r(c, &RationalField, &m).unwrap();
    assert!(w.iter().flatten().all(|(_, a)| *a == 0), "η = y-powers: W⁰ = I");
}
