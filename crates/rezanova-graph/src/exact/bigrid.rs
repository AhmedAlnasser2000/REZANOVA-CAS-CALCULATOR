// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The points of one prime for the computations in two variables (X1 specification, X1c): evaluation in `x` at the
//! first `l` points `α·ω_s` (`s < l`) of a coset of the subgroup of order `N = 2^⌈log₂ l⌉`, and interpolation back from
//! exactly `l` values, by van der Hoeven's truncated transform (X1a's [`super::tft`]) — `l` points, not `N`.
//!
//! **The coset.** `α = g^t`, `t = 1, 2, …`, the first one on whose `l` points none of the caller's guard polynomials
//! vanishes (X1a's rule for [`super::ntt::Grid::search`]): the cosets `g^t·⟨ω⟩`, `1 ≤ t < (p − 1)/N`, are disjoint and a
//! nonzero polynomial of degree `d` meets at most `d` of them, so a guard of total degree below `(p − 1)/N − 1` always
//! leaves one; otherwise the search says no and the caller takes another prime. The point `0` is never on a coset.
//!
//! **Evaluation:** `P(α·ω_s) = Σ_r d_r·α^r·ω_s^r` with `d_r = Σ_q c_{qN+r}·α^{Nq}` (as `z^N = α^N` on the coset), so the
//! coefficients are folded to `N`, scaled by `α^r` and transformed. **Interpolation:** the inverse transform gives `Q`
//! with `Q(ω_s) = v_s`, and `P(x) = Q(x/α)`.

use alloc::vec;
use alloc::vec::Vec;

use super::field::PrimeField;
use super::primes::Prime;
use super::tft::{self, Tft};

/// The first `l` points of a coset `α·⟨ω⟩` of one prime, with their transforms.
#[derive(Clone, Debug)]
pub struct CosetPoints<F: PrimeField> {
    /// The field.
    pub field: F,
    /// The number of points `l`.
    pub len: usize,
    /// The exponent `t ≥ 1` of `α = g^t`.
    pub t: u64,
    /// `α`.
    pub alpha: F::Elem,
    tft: Tft<F>,
    /// `α^i`, prepared, `i < N`.
    alpha_pow: Vec<F::Const>,
    /// `α^{−i}`, prepared, `i < N`.
    alpha_inv_pow: Vec<F::Const>,
    /// `α^N`.
    alpha_n: F::Elem,
}

impl<F: PrimeField> CosetPoints<F> {
    /// The `l ≥ 1` points of the coset `g^t·⟨ω⟩` (`t ≥ 1`); `N = 2^⌈log₂ l⌉` must divide `p − 1`.
    pub fn with_t(field: F, prime: Prime, l: usize, t: u64) -> CosetPoints<F> {
        let f = &field;
        assert!(l >= 1 && t >= 1, "at least one point; the search starts at t = 1");
        let n = l.next_power_of_two();
        assert!(n.trailing_zeros() <= prime.two_adicity, "N divides p − 1");
        let g = f.elem(prime.g);
        let omega = f.pow(g, (prime.p - 1) / n as u64);
        let alpha = f.pow(g, t);
        let alpha_inv = f.inv(alpha).expect("a power of a primitive root is not zero");
        let (mut x, mut y) = (f.one(), f.one());
        let mut alpha_pow = Vec::with_capacity(n);
        let mut alpha_inv_pow = Vec::with_capacity(n);
        for _ in 0..n {
            alpha_pow.push(f.constant(x));
            alpha_inv_pow.push(f.constant(y));
            x = f.mul(x, alpha);
            y = f.mul(y, alpha_inv);
        }
        CosetPoints {
            field,
            len: l,
            t,
            alpha,
            tft: Tft::new(f, n, omega),
            alpha_pow,
            alpha_inv_pow,
            alpha_n: x,
        }
    }

    /// The first coset, `t = 1, 2, …`, on whose `l` points none of `guard` vanishes; `None` when every coset other than
    /// `⟨ω⟩` meets a root of the guard (only for a guard of total degree at least `(p − 1)/N − 1`).
    pub fn search(field: F, prime: Prime, l: usize, guard: &[&[F::Elem]]) -> Option<CosetPoints<F>> {
        let cosets = (prime.p - 1) / l.next_power_of_two() as u64;
        (1..cosets)
            .map(|t| CosetPoints::with_t(field, prime, l, t))
            .find(|pts| {
                guard
                    .iter()
                    .all(|poly| pts.evaluate(poly).iter().all(|&v| !field.is_zero(v)))
            })
    }

    /// The capacity `N` of the transforms.
    pub fn capacity(&self) -> usize {
        self.tft.capacity
    }

    /// The point `α·ω_s`, `s < N`.
    pub fn point(&self, s: usize) -> F::Elem {
        self.field.mul(self.alpha, tft::point(&self.tft, s))
    }

    /// The values of `poly` (lowest coefficient first, any length) at the `l` points.
    pub fn evaluate(&self, poly: &[F::Elem]) -> Vec<F::Elem> {
        let f = &self.field;
        let (l, n) = (self.len, self.capacity());
        // fold modulo z^N − α^N, then scale by α^r
        let width = poly.len().min(n);
        let mut x = vec![f.zero(); width.max(l)];
        let mut block = f.one();
        for (i, &c) in poly.iter().enumerate() {
            if i > 0 && i % n == 0 {
                block = f.mul(block, self.alpha_n);
            }
            x[i % n] = f.add(x[i % n], f.mul(c, block));
        }
        for (r, v) in x.iter_mut().enumerate().take(width) {
            *v = f.mul_const(*v, self.alpha_pow[r]);
        }
        if x.len() > l {
            // more coefficients than points: the full transform, then its first l values
            x.resize(n, f.zero());
            tft::forward(f, &mut x, &self.tft);
            x.truncate(l);
        } else {
            tft::forward(f, &mut x, &self.tft);
        }
        x
    }

    /// The coefficients (degree `< k`) of the polynomial with the given values at the first `k = values.len() ≤ l`
    /// points (the truncated transform's points of length `k` are the first `k` of length `l`: van der Hoeven's
    /// Remark 1).
    pub fn interpolate(&self, values: &mut [F::Elem]) {
        assert!(values.len() <= self.len, "at most one value per point");
        let f = &self.field;
        tft::inverse(f, values, &self.tft);
        for (v, &c) in values.iter_mut().zip(&self.alpha_inv_pow) {
            *v = f.mul_const(*v, c);
        }
    }
}

/// The rows of a polynomial in two variables at the points: `rows[j][s]` is the coefficient of `y^j` (a polynomial in
/// `x`, in the field's elements) at point `s`. Row `j` of a lockstep tile is a slice of `rows[j]`.
pub fn rows<F: PrimeField>(pts: &CosetPoints<F>, coefficients: &[Vec<F::Elem>]) -> Vec<Vec<F::Elem>> {
    coefficients.iter().map(|c| pts.evaluate(c)).collect()
}

/// The polynomial in `y` at point `s` (not trimmed: the formal degree is kept).
pub fn at_point<E: Copy>(rows: &[Vec<E>], s: usize) -> Vec<E> {
    rows.iter().map(|r| r[s]).collect()
}
