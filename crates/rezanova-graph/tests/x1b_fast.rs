// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1b (X1 specification §2): fast products and quotients, the half-gcd, the interpolant bases and the routes between
//! them and classical Euclid over GF(p), against the classical code of X1a (itself checked against BPR's determinant
//! definitions in `x1a_chain`), on random pairs, planted common factors, planted gaps, planted repeated factors, a small
//! prime where defective sequences are common, and a 62-bit prime. The large sets run optimized in
//! `npm run test:rust-core`.

mod support;

use rezanova_graph::exact::chain;
use rezanova_graph::exact::fastpoly::Fourier;
use rezanova_graph::exact::field::{Fp31, PrimeField};
use rezanova_graph::exact::field62::Fp62;
use rezanova_graph::exact::halfgcd;
use rezanova_graph::exact::intbasis;
use rezanova_graph::exact::poly;
use rezanova_graph::exact::primes::{Prime, fourier_primes};
use rezanova_graph::exact::route::{self, HALF_GCD_RESULTANT_FROM, INTERPOLANT_GCD_FROM};
use support::Rng;

fn random<F: PrimeField>(f: &F, rng: &mut Rng, d: usize) -> Vec<F::Elem> {
    let p = f.modulus();
    let mut a: Vec<F::Elem> = (0..=d).map(|_| f.elem(rng.below(p))).collect();
    while f.is_zero(a[d]) {
        a[d] = f.elem(rng.below(p));
    }
    a
}

fn products<F: PrimeField>(c: &mut Fourier<F>, rng: &mut Rng, max: usize, count: usize) {
    let f = c.field;
    for _ in 0..count {
        let (da, db) = (rng.below(max as u64) as usize, rng.below(max as u64) as usize);
        let (a, b) = (random(&f, rng, da), random(&f, rng, db));
        assert_eq!(c.mul(&a, &b), poly::mul(&f, &a, &b), "degrees {da}, {db}");
    }
}

/// A pair with the given shape: random, a planted common factor, or a planted gap at a random step.
fn pair<F: PrimeField>(f: &F, rng: &mut Rng, n: usize) -> (Vec<F::Elem>, Vec<F::Elem>) {
    match rng.below(4) {
        0 => {
            let m = rng.below(n as u64 + 1) as usize;
            (random(f, rng, n), random(f, rng, m))
        }
        1 => {
            let dg = 1 + rng.below(n as u64 / 2 + 1) as usize;
            let g = random(f, rng, dg);
            let (da, db) = (
                n.saturating_sub(dg),
                rng.below(n.saturating_sub(dg) as u64 + 1) as usize,
            );
            (
                poly::mul(f, &random(f, rng, da), &g),
                poly::mul(f, &random(f, rng, db), &g),
            )
        }
        2 => {
            // b, then a = s·b + r with deg r well below deg b (a gap at the first step)
            let db = 1 + rng.below(n as u64) as usize;
            let b = random(f, rng, db);
            let s = random(f, rng, n - db.min(n));
            let dr = rng.below(db.saturating_sub(3) as u64 + 1) as usize;
            let r = random(f, rng, dr);
            (poly::add(f, &poly::mul(f, &s, &b), &r), b)
        }
        _ => {
            // equal degrees
            (random(f, rng, n), random(f, rng, n))
        }
    }
}

fn agree<F: PrimeField>(c: &mut Fourier<F>, rng: &mut Rng, max: usize, count: usize) {
    let f = c.field;
    for _ in 0..count {
        let n = 1 + rng.below(max as u64) as usize;
        let (a, b) = pair(&f, rng, n);
        let mut a = a;
        let mut b = b;
        poly::trim(&f, &mut a);
        poly::trim(&f, &mut b);
        assert_eq!(
            halfgcd::resultant(c, &a, &b),
            chain::resultant(&f, &a, &b),
            "Res, degrees {}, {}",
            a.len(),
            b.len()
        );
        assert_eq!(
            halfgcd::resultant(c, &b, &a),
            chain::resultant(&f, &b, &a),
            "Res swapped"
        );
        // the gcd from the matrix R_ℓ: its first row times (a, b)
        let (x, y) = if a.len() >= b.len() { (&a, &b) } else { (&b, &a) };
        if !x.is_empty() {
            let (_, r) = halfgcd::quotients(c, x, y);
            let g = poly::add(&f, &poly::mul(&f, &r[0][0], x), &poly::mul(&f, &r[0][1], y));
            assert_eq!(
                poly::monic(&f, &g),
                poly::gcd(&f, &a, &b),
                "gcd, degrees {}, {}",
                a.len(),
                b.len()
            );
        }
    }
}

/// The interpolant-basis gcd and cofactors against the classical gcd, and the cofactors by multiplying back.
fn cofactors<F: PrimeField>(c: &mut Fourier<F>, rng: &mut Rng, max: usize, count: usize) {
    let f = c.field;
    for _ in 0..count {
        let n = 1 + rng.below(max as u64) as usize;
        let (mut a, mut b) = pair(&f, rng, n);
        poly::trim(&f, &mut a);
        poly::trim(&f, &mut b);
        if a.len() < b.len() {
            core::mem::swap(&mut a, &mut b);
        }
        if a.is_empty() {
            continue;
        }
        let want = poly::gcd(&f, &a, &b);
        let (g, ag, bg) = intbasis::gcd_cofactors(c, &a, &b);
        assert_eq!(g, want, "gcd, degrees {}, {}", a.len(), b.len());
        assert_eq!(poly::mul(&f, &ag, &g), a, "a = (a/g)·g");
        assert_eq!(poly::mul(&f, &bg, &g), b, "b = (b/g)·g");
    }
}

/// Fast quotients against the division with remainder (any pair, exact or not), and series inverses by multiplying back.
fn quotients<F: PrimeField>(c: &mut Fourier<F>, rng: &mut Rng, max: usize, count: usize) {
    let f = c.field;
    for _ in 0..count {
        let n = 1 + rng.below(max as u64) as usize;
        let m = rng.below(n as u64 + 1) as usize;
        let (a, b) = (random(&f, rng, n), random(&f, rng, m));
        let (q, _) = poly::div_rem(&f, &a, &b).expect("b ≠ 0");
        assert_eq!(c.quotient(&a, &b), q, "quotient, degrees {n}, {m}");
        let k = 1 + rng.below(n as u64 + 1) as usize;
        let inv = c.series_inverse(&a, k);
        let mut one = poly::mul(&f, &a, &inv);
        one.truncate(k);
        poly::trim(&f, &mut one);
        assert_eq!(one, vec![f.one()], "a·(1/a) ≡ 1 mod x^{k}");
    }
}

/// `u·v²·w³⋯`: a random product with planted repeated factors of the given degrees.
fn powers<F: PrimeField>(f: &F, rng: &mut Rng, degrees: &[usize]) -> Vec<F::Elem> {
    let mut a = vec![f.one()];
    for (i, &d) in degrees.iter().enumerate() {
        let h = random(f, rng, d);
        for _ in 0..=i {
            a = poly::mul(f, &a, &h);
        }
    }
    a
}

/// The routes give the classical values on both sides of the crossovers (`span` degrees around each).
fn routes<F: PrimeField>(c: &mut Fourier<F>, rng: &mut Rng, span: usize, count: usize) {
    let f = c.field;
    for _ in 0..count {
        let n = INTERPOLANT_GCD_FROM - span + rng.below(2 * span as u64) as usize;
        let (a, b) = match rng.below(2) {
            0 => (random(&f, rng, n + 1), random(&f, rng, n)),
            _ => {
                let dg = 1 + rng.below(n as u64 / 2) as usize;
                let g = random(&f, rng, dg);
                let d = n + 1 - g.len();
                (
                    poly::mul(&f, &random(&f, rng, d + 1), &g),
                    poly::mul(&f, &random(&f, rng, d), &g),
                )
            }
        };
        let g = poly::gcd(&f, &a, &b);
        let want = (
            g.clone(),
            poly::div_exact(&f, &a, &g).unwrap(),
            poly::div_exact(&f, &b, &g).unwrap(),
        );
        assert_eq!(route::gcd_cofactors(c, &a, &b), want, "gcd, degree {n}");
        let (ga, cb, ca) = route::gcd_cofactors(c, &b, &a);
        assert_eq!((ga, ca, cb), want, "gcd swapped, degree {n}");
        let n = HALF_GCD_RESULTANT_FROM - span + rng.below(2 * span as u64) as usize;
        let m = n + rng.below(3) as usize;
        let (a, b) = (random(&f, rng, n), random(&f, rng, m));
        assert_eq!(
            route::resultant(c, &a, &b),
            chain::resultant(&f, &a, &b),
            "Res, degree {n}"
        );
        // Yun with a large repeated part (u·v²·w³ of degree above the crossover), so that the first gcd and its quotient
        // are large
        let t = INTERPOLANT_GCD_FROM + span;
        let du = 1 + rng.below(50) as usize;
        let a = powers(&f, rng, &[du, t / 4, t / 6]);
        assert_eq!(
            route::square_free(c, &a),
            poly::square_free(&f, &a),
            "Yun, degree {}",
            a.len() - 1
        );
    }
}

fn context31(p: u64) -> Fourier<Fp31> {
    Fourier::new(Fp31::new(p as u32), Prime::new(p))
}

#[test]
fn fast_products_are_schoolbook_products() {
    let mut rng = Rng::new(0x581e_0001);
    let p = fourier_primes(31, 20, 1)[0];
    products(&mut context31(p), &mut rng, 300, 60);
    let q = fourier_primes(62, 30, 1)[0];
    products(&mut Fourier::new(Fp62::new(q), Prime::new(q)), &mut rng, 200, 30);
}

#[test]
fn half_gcd_agrees_with_classical_euclid() {
    let mut rng = Rng::new(0x581e_0002);
    let p = fourier_primes(31, 20, 1)[0];
    agree(&mut context31(p), &mut rng, 120, 120);
    // past the schoolbook cutoff, so that the middle products run by transforms
    agree(&mut context31(p), &mut rng, 500, 60);
    agree(&mut context31(97), &mut rng, 60, 200);
    agree(&mut context31(7681), &mut rng, 80, 120);
    let q = fourier_primes(62, 30, 1)[0];
    agree(&mut Fourier::new(Fp62::new(q), Prime::new(q)), &mut rng, 80, 60);
}

#[test]
fn interpolant_bases_give_the_gcd_and_cofactors() {
    let mut rng = Rng::new(0x581e_0004);
    let p = fourier_primes(31, 20, 1)[0];
    cofactors(&mut context31(p), &mut rng, 150, 120);
    cofactors(&mut context31(97), &mut rng, 15, 300);
    cofactors(&mut context31(7681), &mut rng, 200, 120);
    let q = fourier_primes(62, 30, 1)[0];
    cofactors(&mut Fourier::new(Fp62::new(q), Prime::new(q)), &mut rng, 100, 60);
}

#[test]
fn fast_quotients_are_division_quotients() {
    let mut rng = Rng::new(0x581e_0005);
    let p = fourier_primes(31, 20, 1)[0];
    quotients(&mut context31(p), &mut rng, 400, 80);
    quotients(&mut context31(97), &mut rng, 80, 80);
    let q = fourier_primes(62, 30, 1)[0];
    quotients(&mut Fourier::new(Fp62::new(q), Prime::new(q)), &mut rng, 200, 40);
}

#[test]
fn routes_agree_with_classical_euclid_at_the_crossovers() {
    let mut rng = Rng::new(0x581e_0006);
    let p = fourier_primes(31, 13, 1)[0];
    routes(&mut context31(p), &mut rng, 2, 2);
    // a prime whose transforms cannot hold the points takes the classical route
    let small = fourier_primes(31, 11, 1)[0];
    routes(&mut context31(small), &mut rng, 2, 1);
}

#[test]
#[ignore = "large set: runs optimized in npm run test:rust-core"]
fn half_gcd_agrees_with_classical_euclid_large() {
    let mut rng = Rng::new(0x581e_0003);
    for p in fourier_primes(31, 20, 2) {
        products(&mut context31(p), &mut rng, 3_000, 40);
        agree(&mut context31(p), &mut rng, 3_000, 60);
    }
    agree(&mut context31(97), &mut rng, 90, 2_000);
    agree(&mut context31(7681), &mut rng, 400, 400);
    for p in fourier_primes(31, 20, 2) {
        cofactors(&mut context31(p), &mut rng, 3_000, 60);
    }
    cofactors(&mut context31(97), &mut rng, 15, 3_000);
    cofactors(&mut context31(7681), &mut rng, 255, 400);
    for p in fourier_primes(31, 20, 2) {
        quotients(&mut context31(p), &mut rng, 4_000, 60);
        routes(&mut context31(p), &mut rng, 100, 12);
    }
    let q = fourier_primes(62, 30, 1)[0];
    routes(&mut Fourier::new(Fp62::new(q), Prime::new(q)), &mut rng, 100, 4);
}
