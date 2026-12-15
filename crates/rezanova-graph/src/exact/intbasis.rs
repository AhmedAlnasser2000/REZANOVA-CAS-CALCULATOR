// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The gcd with both cofactors over GF(p) from an interpolant basis (X1 specification, X1b; the user's decision of
//! 2026-12-15): Neiger, Safey El Din and Tran, arXiv 2609.21051 (2026) — notes X1-bu.
//!
//! For `deg a = n ≥ deg b = m`, the module `I_ω(a, b) = {(p, q) : a(ω_i)p(ω_i) + b(ω_i)q(ω_i) = 0}` at `d = n + m + 1`
//! distinct points has, in `s`-weak Popov form with `s = n − m`, the syzygy `[−λb/g, λa/g]` as its second row (their
//! Lemma 4 and §3.7, with `d ≥ d_syz + ℓ`, so no coprimality with `g` is needed): the gcd `g` and both cofactors come
//! from it, which is what Yun's steps need.
//!
//! **The basis** is computed by Beckermann and Labahn's divide and conquer (their Lemma 5; the paper's PM-IntBasis2,
//! §5.2.1) with the split of their Prop. 11 (the first part a power of two) at the points of the truncated Fourier
//! transform `ω_i = ω^{[i]}` (bit-reversed order, X1a's [`super::tft`]): every range of points then starts at a multiple
//! of its own power-of-two size, so evaluating at it is a transform of `p(c·x)` (their Lemma 18). Small ranges use the
//! one-point-at-a-time update, which keeps the `s`-weak Popov form (a tie of shifted degrees goes to the first row).

use alloc::vec;
use alloc::vec::Vec;

use super::fastpoly::Fourier;
use super::field::PrimeField;
use super::ntt::forward;
use super::poly::{self, degree};

/// Ranges of at most this many points are done point by point (the X1b measurement in Chrome 158: 8, 16, 32, 64 and 128
/// tried, 16 the fastest).
pub const POINTWISE_UP_TO: usize = 16;

type Mat<E> = [[Vec<E>; 2]; 2];

pub use super::poly::GcdCofactors;

/// The degree as an integer, `−∞` (a large negative) for zero.
fn deg<E>(p: &[E]) -> i64 {
    degree(p).map_or(i64::MIN / 4, |d| d as i64)
}

/// The `s`-row degree of a row `[p0, p1]`: `max(deg p0 + s, deg p1)`.
fn row_degree<E>(row: &[Vec<E>; 2], s: i64) -> i64 {
    (deg(&row[0]) + s).max(deg(&row[1]))
}

/// The basis of `I_ω(a, b)` at the points `pts` (values `a_i`, `b_i` there) in `s`-weak Popov form, one point at a time,
/// in place (no allocation per point).
fn pointwise<F: PrimeField>(f: &F, pts: &[F::Elem], a: &[F::Elem], b: &[F::Elem], s: i64) -> Mat<F::Elem> {
    let cap = pts.len() + 1;
    let mut m: Mat<F::Elem> = core::array::from_fn(|r| {
        core::array::from_fn(|c| {
            let mut v = Vec::with_capacity(cap);
            if r == c {
                v.push(f.one());
            }
            v
        })
    });
    for (i, &w) in pts.iter().enumerate() {
        let eval = |p: &[F::Elem]| p.iter().rev().fold(f.zero(), |v, &c| f.add(f.mul(v, w), c));
        let e: [F::Elem; 2] = core::array::from_fn(|r| f.mul_add(eval(&m[r][0]), a[i], eval(&m[r][1]), b[i]));
        let (z0, z1) = (f.is_zero(e[0]), f.is_zero(e[1]));
        if z0 && z1 {
            continue;
        }
        // the pivot row: least s-row degree among the rows not yet satisfied; a tie goes to row 0
        let pi = if !z0 && !z1 && row_degree(&m[1], s) < row_degree(&m[0], s) {
            1
        } else if !z0 {
            0
        } else {
            1
        };
        let other = 1 - pi;
        if !f.is_zero(e[other]) {
            let c = f.constant(f.mul(e[other], f.inv(e[pi]).expect("e_π ≠ 0")));
            let [r0, r1] = &mut m;
            let (piv, oth) = if pi == 0 { (r0, r1) } else { (r1, r0) };
            for col in 0..2 {
                let (src, dst) = (&piv[col], &mut oth[col]);
                if dst.len() < src.len() {
                    dst.resize(src.len(), f.zero());
                }
                for (d, &x) in dst.iter_mut().zip(src.iter()) {
                    *d = f.sub(*d, f.mul_const(x, c));
                }
                poly::trim(f, dst);
            }
        }
        // the pivot row times (x − ω), in place: p_k ← p_{k−1} − ω·p_k
        for p in m[pi].iter_mut() {
            if p.is_empty() {
                continue;
            }
            let wc = f.constant(w);
            p.push(f.zero());
            for k in (1..p.len()).rev() {
                p[k] = f.sub(p[k - 1], f.mul_const(p[k], wc));
            }
            p[0] = f.neg(f.mul_const(p[0], wc));
        }
    }
    m
}

/// The context of one computation: the field's Fourier data and the points `ω_i = ω^{[i]_N}` of a length-`N`
/// bit-reversed list (`N = 2^log`).
struct Points<'a, F: PrimeField> {
    fourier: &'a mut Fourier<F>,
    pts: Vec<F::Elem>,
}

impl<F: PrimeField> Points<'_, F> {
    /// `p(ω_i)` for `lo ≤ i < lo + len`, `lo` a multiple of the smallest power of two `K ≥ len`: the length-`K` transform
    /// of `p(c·x) mod (x^K − 1)` with `c = ω^{[lo]_N}`.
    fn eval_range(&mut self, p: &[F::Elem], lo: usize, len: usize) -> Vec<F::Elem> {
        let f = self.fourier.field;
        let k = len.next_power_of_two();
        debug_assert!(lo.is_multiple_of(k));
        let c = self.pts[lo];
        let mut v = vec![f.zero(); k];
        if lo == 0 {
            for (i, &coeff) in p.iter().enumerate() {
                v[i % k] = f.add(v[i % k], coeff);
            }
        } else {
            let mut power = f.one();
            for (i, &coeff) in p.iter().enumerate() {
                v[i % k] = f.add(v[i % k], f.mul(coeff, power));
                power = f.mul(power, c);
            }
        }
        if k > 1 {
            let tw = self.fourier.twiddles(k.trailing_zeros());
            forward(&f, &mut v, tw);
        }
        v.truncate(len);
        v
    }

    /// The basis at the points `lo .. lo + len` for the values `a`, `b` there, shift `s` (PM-IntBasis2).
    fn basis(&mut self, lo: usize, a: &[F::Elem], b: &[F::Elem], s: i64) -> Mat<F::Elem> {
        let f = self.fourier.field;
        let len = a.len();
        if len <= POINTWISE_UP_TO {
            return pointwise(&f, &self.pts[lo..lo + len], a, b, s);
        }
        let d1 = len.next_power_of_two() / 2; // the largest power of two below len
        let p = self.basis(lo, &a[..d1], &b[..d1], s);
        let d2 = len - d1;
        let ev: [[Vec<F::Elem>; 2]; 2] =
            core::array::from_fn(|r| core::array::from_fn(|col| self.eval_range(&p[r][col], lo + d1, d2)));
        let alpha: Vec<F::Elem> = (0..d2)
            .map(|i| f.mul_add(ev[0][0][i], a[d1 + i], ev[0][1][i], b[d1 + i]))
            .collect();
        let beta: Vec<F::Elem> = (0..d2)
            .map(|i| f.mul_add(ev[1][0][i], a[d1 + i], ev[1][1][i], b[d1 + i]))
            .collect();
        let t = s + deg(&p[0][0]) - deg(&p[1][1]);
        let q = self.basis(lo + d1, &alpha, &beta, t);
        self.fourier.mat_mul(&q, &p)
    }
}

/// `(g, a/g, b/g)` with `g = gcd(a, b)` monic, for `a ≠ 0` (trimmed), `deg a ≥ deg b`; needs `2^{two_adicity} ≥
/// deg a + deg b + 1`.
pub fn gcd_cofactors<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem], b: &[F::Elem]) -> GcdCofactors<F::Elem> {
    let f = c.field;
    let n = degree(a).expect("a is not zero");
    let Some(m) = degree(b) else {
        let g = poly::monic(&f, a);
        let ca = vec![a[n]];
        return (g, ca, Vec::new());
    };
    assert!(m <= n, "deg b ≤ deg a");
    let d = n + m + 1;
    let log = d.next_power_of_two().trailing_zeros();
    assert!(
        log <= c.prime.two_adicity,
        "the prime's 2-adicity covers deg a + deg b + 1 points"
    );
    let root = c.root(log);
    // ω_i = ω^{[i]_N}
    let big_n = 1usize << log;
    let mut powers = Vec::with_capacity(big_n);
    let mut x = f.one();
    for _ in 0..big_n {
        powers.push(x);
        x = f.mul(x, root);
    }
    let rev = |i: usize| {
        if log == 0 {
            0
        } else {
            i.reverse_bits() >> (usize::BITS - log)
        }
    };
    let pts: Vec<F::Elem> = (0..d).map(|i| powers[rev(i)]).collect();
    let mut ctx = Points { fourier: c, pts };
    let av = ctx.eval_range(a, 0, d);
    let bv = ctx.eval_range(b, 0, d);
    let basis = ctx.basis(0, &av, &bv, (n - m) as i64);
    // the second row is λ·[−b/g, a/g]
    let ca = &basis[1][1];
    let lam = f.mul(*ca.last().expect("a/g is not zero"), f.inv(a[n]).expect("lc a ≠ 0"));
    let inv = f.inv(lam).expect("λ ≠ 0");
    let a_g = poly::scale(&f, ca, inv);
    let b_g = poly::scale(&f, &basis[1][0], f.neg(inv));
    // lc(a/g) = lc(a), so the quotient is the monic g; it needs only the top deg g + 1 coefficients
    let g = ctx.fourier.quotient(a, &a_g);
    debug_assert_eq!(ctx.fourier.mul(&g, &a_g), a, "g·(a/g) = a");
    (g, a_g, b_g)
}
