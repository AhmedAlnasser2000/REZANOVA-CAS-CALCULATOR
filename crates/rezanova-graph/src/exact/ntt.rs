// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Number-theoretic transforms and the coset grid (X1 specification, X1a).
//!
//! **The transform** of length `n = 2^k` is the decimation in frequency (Gentleman–Sande): the stage of half-length
//! `len` uses the twiddles `ω_{2·len}^j`, stored at `twiddles[len + j]`, and the output is in bit-reversed order —
//! position `i` holds `A(ω^{rev(i)})`. That order is the truncated transform's ([`super::tft`]): its first `D + 1`
//! positions are the points of a degree-`D` problem.
//!
//! **The grid** is a coset `α·⟨ω⟩` with `α = g^t` (`g` the least primitive root): `t` is searched from 1, never 0,
//! because `⟨ω⟩` itself contains 1, where `x − 1` vanishes, and for `4 | n` the roots of `x² + 1` (the user's round-3
//! correction). The caller names the polynomials that must not vanish on the grid (leading coefficients).

use alloc::vec;
use alloc::vec::Vec;

use super::field::PrimeField;
use super::primes::Prime;

/// The twiddles of the transforms of length `n` for one root `ω` of order `n`.
#[derive(Clone, Debug)]
pub struct Twiddles<F: PrimeField> {
    /// The length, a power of two.
    pub n: usize,
    /// `ω_{2·len}^j` at `[len + j]`, prepared for multiplication.
    pub forward: Vec<F::Const>,
    /// The same for `ω⁻¹`.
    pub backward: Vec<F::Const>,
    /// `1/n`, prepared for multiplication.
    pub n_inv: F::Const,
}

fn stage_table<F: PrimeField>(f: &F, n: usize, root: F::Elem) -> Vec<F::Const> {
    let mut table = vec![f.constant(f.one()); n.max(1)];
    // ω_{2·len} = root^{n/(2·len)}
    let mut len = n / 2;
    let mut base = root;
    while len >= 1 {
        let mut x = f.one();
        for j in 0..len {
            table[len + j] = f.constant(x);
            x = f.mul(x, base);
        }
        base = f.mul(base, base);
        len /= 2;
    }
    table
}

impl<F: PrimeField> Twiddles<F> {
    /// The twiddles for `root`, of order exactly `n` (a power of two).
    pub fn new(f: &F, n: usize, root: F::Elem) -> Twiddles<F> {
        assert!(n.is_power_of_two(), "the transform's length is a power of two");
        let root_inv = f.inv(root).expect("a root of unity is not zero");
        let n_inv = f
            .inv(f.elem(n as u64 % f.modulus()))
            .expect("the length is invertible modulo p");
        Twiddles {
            n,
            forward: stage_table(f, n, root),
            backward: stage_table(f, n, root_inv),
            n_inv: f.constant(n_inv),
        }
    }
}

/// The forward transform in place: `a[i] ← A(ω^{rev(i)})` for `A = Σ a_j x^j`.
pub fn forward<F: PrimeField>(f: &F, a: &mut [F::Elem], tw: &Twiddles<F>) {
    debug_assert_eq!(a.len(), tw.n);
    if !f.forward_fast(a, &tw.forward) {
        dif(f, a, &tw.forward);
    }
}

fn dif<F: PrimeField>(f: &F, a: &mut [F::Elem], table: &[F::Const]) {
    let n = a.len();
    let mut len = n / 2;
    while len >= 1 {
        for blk in (0..n).step_by(2 * len) {
            for j in 0..len {
                let (x, y) = (a[blk + j], a[blk + j + len]);
                a[blk + j] = f.add(x, y);
                a[blk + j + len] = f.mul_const(f.sub(x, y), table[len + j]);
            }
        }
        len /= 2;
    }
}

/// Swaps `a[i]` and `a[rev(i)]` for every `i`.
pub fn bit_reverse<T>(a: &mut [T]) {
    let n = a.len();
    if n < 2 {
        return;
    }
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            a.swap(i, j);
        }
    }
}

/// The inverse of [`forward`]: from `A(ω^{rev(i)})` at position `i` back to the coefficients of `A` (degree < n).
pub fn inverse<F: PrimeField>(f: &F, a: &mut [F::Elem], tw: &Twiddles<F>) {
    debug_assert_eq!(a.len(), tw.n);
    bit_reverse(a);
    if !f.forward_fast(a, &tw.backward) {
        dif(f, a, &tw.backward);
    }
    bit_reverse(a);
    for x in a.iter_mut() {
        *x = f.mul_const(*x, tw.n_inv);
    }
}

/// A coset grid `α·⟨ω⟩` of `n` points of one prime.
#[derive(Clone, Debug)]
pub struct Grid<F: PrimeField> {
    /// The field.
    pub field: F,
    /// The transforms of length `n`.
    pub twiddles: Twiddles<F>,
    /// The exponent `t ≥ 1` of `α = g^t`.
    pub t: u64,
    /// `α`.
    pub alpha: F::Elem,
    /// `α^i`, prepared, for `i < n`.
    pub alpha_powers: Vec<F::Const>,
    /// `α^{−i}`, prepared, for `i < n`.
    pub alpha_inv_powers: Vec<F::Const>,
}

impl<F: PrimeField> Grid<F> {
    /// The grid of `n` points (a power of two dividing `p − 1`) with `α = g^t`.
    pub fn with_t(field: F, prime: Prime, n: usize, t: u64) -> Grid<F> {
        let f = &field;
        assert!(t >= 1, "the coset search starts at t = 1");
        assert!(
            n.is_power_of_two() && n.trailing_zeros() <= prime.two_adicity,
            "n divides p − 1"
        );
        let g = f.elem(prime.g);
        let root = f.pow(g, (prime.p - 1) / n as u64);
        let alpha = f.pow(g, t);
        let alpha_inv = f.inv(alpha).expect("a power of a primitive root is not zero");
        let (mut x, mut y) = (f.one(), f.one());
        let mut alpha_powers = Vec::with_capacity(n);
        let mut alpha_inv_powers = Vec::with_capacity(n);
        for _ in 0..n {
            alpha_powers.push(f.constant(x));
            alpha_inv_powers.push(f.constant(y));
            x = f.mul(x, alpha);
            y = f.mul(y, alpha_inv);
        }
        Grid {
            field,
            twiddles: Twiddles::new(f, n, root),
            t,
            alpha,
            alpha_powers,
            alpha_inv_powers,
        }
    }

    /// The first grid, `t = 1, 2, …`, on which none of `guard` vanishes (each a polynomial, lowest coefficient first,
    /// in the field's elements), with its `t`; `None` when every coset other than `⟨ω⟩` meets a root of the guard (the
    /// caller then takes another prime). The cosets `g^t·⟨ω⟩`, `1 ≤ t < (p − 1)/n`, are pairwise disjoint and are all
    /// the others (`t = (p − 1)/n` is `⟨ω⟩` again), and a nonzero polynomial of degree `d` meets at most `d` of them, so
    /// a guard of total degree below `(p − 1)/n − 1` always leaves one.
    pub fn search(field: F, prime: Prime, n: usize, guard: &[&[F::Elem]]) -> Option<(Grid<F>, u64)> {
        let cosets = (prime.p - 1) / n as u64;
        for t in 1..cosets {
            let grid = Grid::with_t(field, prime, n, t);
            if guard
                .iter()
                .all(|poly| grid.evaluate(poly).iter().all(|&v| !field.is_zero(v)))
            {
                return Some((grid, t));
            }
        }
        None
    }

    /// The number of points.
    pub fn len(&self) -> usize {
        self.twiddles.n
    }

    /// Whether the grid is empty (never: it has at least one point).
    pub fn is_empty(&self) -> bool {
        self.twiddles.n == 0
    }

    /// The values of `poly` (lowest coefficient first, any length) at `α·ω^{rev(i)}`, `i < n`.
    pub fn evaluate(&self, poly: &[F::Elem]) -> Vec<F::Elem> {
        let f = &self.field;
        let n = self.len();
        let mut a = vec![f.zero(); n];
        // c_i (α ω^k)^i: scale by α^i, then fold i mod n (ω^{ik} = ω^{(i mod n)k}); α^i for i ≥ n is α^{i mod n}·α^{n⌊i/n⌋}.
        let alpha_n = f.pow(self.alpha, n as u64);
        let mut block_scale = f.one();
        for (i, &c) in poly.iter().enumerate() {
            if i > 0 && i % n == 0 {
                block_scale = f.mul(block_scale, alpha_n);
            }
            let v = f.mul_const(f.mul(c, block_scale), self.alpha_powers[i % n]);
            a[i % n] = f.add(a[i % n], v);
        }
        forward(f, &mut a, &self.twiddles);
        a
    }

    /// The coefficients (degree < n) of the polynomial with the given values at `α·ω^{rev(i)}`.
    pub fn interpolate(&self, values: &mut [F::Elem]) {
        let f = &self.field;
        inverse(f, values, &self.twiddles);
        for (x, &c) in values.iter_mut().zip(self.alpha_inv_powers.iter()) {
            *x = f.mul_const(*x, c);
        }
    }
}
