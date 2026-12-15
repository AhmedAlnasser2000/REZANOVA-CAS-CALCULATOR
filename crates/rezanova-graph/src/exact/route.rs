// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The per-prime gcd, square-free split and resultant of the computations over Z (X1 specification, X1b; the user's
//! decisions of 2026-12-15): classical Euclid below the measured crossovers, the fast algorithms above them.
//!
//! The crossovers are Chrome 158's (SIMD build; the graph kernel runs only as WebAssembly), in the smaller of the two
//! degrees as FLINT's gcd cutoffs are (the measured pairs are balanced, so both readings agree there):
//! - the gcd with its cofactors, and every step of Yun's split, by the interpolant bases of Neiger, Safey El Din and
//!   Tran 2026 (PM-IntBasis2, [`super::intbasis`]) from degree 1,900 — Firefox crosses at 2,300;
//! - the resultant by the half-gcd ([`super::halfgcd`]) from degree 2,500 — Firefox crosses at 2,300.
//!
//! A prime whose 2-adicity cannot hold the transforms takes the classical route. Every route gives the same values.

use alloc::vec::Vec;

use super::chain;
use super::fastpoly::Fourier;
use super::field::PrimeField;
use super::halfgcd;
use super::intbasis;
use super::poly::{self, GcdCofactors, degree, trim};

/// From this smaller degree on, the gcd and Yun's steps use PM-IntBasis2 (the X1b measurement, Chrome 158).
pub const INTERPOLANT_GCD_FROM: usize = 1_900;

/// From this smaller degree on, the resultant uses the half-gcd (the X1b measurement, Chrome 158).
pub const HALF_GCD_RESULTANT_FROM: usize = 2_500;

/// Whether the prime's transforms reach the `n + m + 1` points (and products) the fast routes need.
fn fits<F: PrimeField>(c: &Fourier<F>, n: usize, m: usize) -> bool {
    n + m < c.capacity()
}

/// `(g, a/g, b/g)` with `g = gcd(a, b)` monic, for `a`, `b` not both zero (any degrees).
pub fn gcd_cofactors<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem], b: &[F::Elem]) -> GcdCofactors<F::Elem> {
    let f = c.field;
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    trim(&f, &mut x);
    trim(&f, &mut y);
    if degree(&x) < degree(&y) {
        let (g, cy, cx) = gcd_cofactors(c, &y, &x);
        return (g, cx, cy);
    }
    let n = degree(&x).expect("a and b are not both zero");
    match degree(&y) {
        Some(m) if m >= INTERPOLANT_GCD_FROM && fits(c, n, m) => intbasis::gcd_cofactors(c, &x, &y),
        _ => {
            let g = poly::gcd(&f, &x, &y);
            let (cx, cy) = (c.quotient(&x, &g), c.quotient(&y, &g));
            (g, cx, cy)
        }
    }
}

/// Yun's square-free split of `a` (as [`poly::square_free`]), each step routed by [`gcd_cofactors`].
pub fn square_free<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem]) -> Vec<Vec<F::Elem>> {
    let f = c.field;
    poly::square_free_by(&f, a, |x, y| gcd_cofactors(c, x, y))
}

/// `Res(A, B)` (any degrees; zero when either is zero).
pub fn resultant<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem], b: &[F::Elem]) -> F::Elem {
    let f = c.field;
    match (poly_degree(&f, a), poly_degree(&f, b)) {
        (Some(n), Some(m)) if n.min(m) >= HALF_GCD_RESULTANT_FROM && fits(c, n, m) => halfgcd::resultant(c, a, b),
        _ => chain::resultant(&f, a, b),
    }
}

/// The degree of `a` after trimming (`None` for zero).
fn poly_degree<F: PrimeField>(f: &F, a: &[F::Elem]) -> Option<usize> {
    a.iter().rposition(|&e| !f.is_zero(e))
}
