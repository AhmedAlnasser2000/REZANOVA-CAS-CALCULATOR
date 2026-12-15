// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The truncated Fourier transform and its inverse (van der Hoeven 2004; in the formulation of Harvey and Roche 2010)
//! (X1 specification, X1a). A degree-`D` result is evaluated and interpolated at `D + 1` points instead of the next
//! power of two, so the per-point work of a modular computation is done only where it is needed.
//!
//! With `ω` of order `N = 2^k` and `ω_s = ω^{rev_k(s)}`, the transform of `F` (`deg F < l ≤ N`) is
//! `F̂_s = F(ω_s)`, `s < l`: exactly the first `l` positions of the full transform of [`super::ntt`]. Writing
//! `F = G(x²) + x·H(x²)`, the relations `F̂_{2s} = Ĝ_s + ω_{2s}·Ĥ_s` and `F̂_{2s+1} = Ĝ_s − ω_{2s}·Ĥ_s` (Harvey–Roche,
//! eq. 1) give the transform from those of `G` (length `⌈l/2⌉`) and `H` (length `⌊l/2⌋`); for odd `l` the last value
//! `F̂_{l−1} = Ĝ_{(l−1)/2} + ω_{l−1}·H(ω_{(l−1)/2})` needs one direct evaluation of `H`. The inverse runs the same tree
//! backwards: inverse butterflies (halving), then the `H` subtree, then the last value corrected, then the `G`
//! subtree. Both walk the tree with an explicit stack of at most `k + 1` frames: no recursion.

use alloc::vec::Vec;

use super::field::PrimeField;

/// The roots `ω_s`, `s < N`, and what the inverse needs.
#[derive(Clone, Debug)]
pub struct Tft<F: PrimeField> {
    /// `N`, a power of two: the transforms take lengths up to `N`.
    pub capacity: usize,
    /// `ω_s` for `s < N`.
    roots: Vec<F::Elem>,
    /// `ω_s`, prepared.
    roots_c: Vec<F::Const>,
    /// `1/ω_s`, prepared.
    roots_inv_c: Vec<F::Const>,
    /// `1/2`, prepared.
    half: F::Const,
}

impl<F: PrimeField> Tft<F> {
    /// The roots for `ω` of order exactly `N` (a power of two, `N ≥ 1`).
    pub fn new(f: &F, capacity: usize, omega: F::Elem) -> Tft<F> {
        assert!(capacity.is_power_of_two(), "the capacity is a power of two");
        let k = capacity.trailing_zeros();
        let mut powers = Vec::with_capacity(capacity);
        let mut x = f.one();
        for _ in 0..capacity {
            powers.push(x);
            x = f.mul(x, omega);
        }
        let rev = |s: usize| {
            if k == 0 {
                0
            } else {
                s.reverse_bits() >> (usize::BITS - k)
            }
        };
        let roots: Vec<F::Elem> = (0..capacity).map(|s| powers[rev(s)]).collect();
        let roots_c = roots.iter().map(|&w| f.constant(w)).collect();
        let roots_inv_c = roots
            .iter()
            .map(|&w| f.constant(f.inv(w).expect("a root of unity is not zero")))
            .collect();
        let half = f.constant(f.inv(f.elem(2)).expect("p is odd"));
        Tft {
            capacity,
            roots,
            roots_c,
            roots_inv_c,
            half,
        }
    }
}

/// One node of the recursion tree: the subarray `x[q + i·2^r]`, `i < m`, and how far its work has gone.
#[derive(Clone, Copy)]
struct Frame {
    q: usize,
    r: u32,
    m: usize,
    phase: u8,
}

/// `H(ω_e)` for the odd entries `x[q + (2i + 1)·2^r]`, `i < count`, read as the coefficients of `H`.
fn odd_value<F: PrimeField>(f: &F, x: &[F::Elem], q: usize, r: u32, count: usize, at: F::Const) -> F::Elem {
    let mut v = f.zero();
    for i in (0..count).rev() {
        v = f.add(f.mul_const(v, at), x[q + ((2 * i + 1) << r)]);
    }
    v
}

/// The truncated transform in place: `x[s] ← F(ω_s)` for `s < l = x.len() ≤ N`, `F = Σ x_j t^j`.
pub fn forward<F: PrimeField>(f: &F, x: &mut [F::Elem], t: &Tft<F>) {
    let l = x.len();
    assert!(l <= t.capacity, "the length is at most the capacity");
    if l <= 1 {
        return;
    }
    let mut stack: Vec<Frame> = Vec::with_capacity(t.capacity.trailing_zeros() as usize + 2);
    stack.push(Frame {
        q: 0,
        r: 0,
        m: l,
        phase: 0,
    });
    while let Some(fr) = stack.last_mut() {
        let Frame { q, r, m, phase } = *fr;
        if m <= 1 {
            stack.pop();
            continue;
        }
        let at = |i: usize| q + (i << r);
        match phase {
            0 => {
                fr.phase = 1;
                stack.push(Frame {
                    q,
                    r: r + 1,
                    m: m.div_ceil(2),
                    phase: 0,
                });
            }
            1 => {
                if m % 2 == 1 {
                    // F̂_{m−1} = Ĝ_{(m−1)/2} + ω_{m−1}·H(ω_{(m−1)/2}); the odd entries still hold H's coefficients.
                    let v = odd_value(f, x, q, r, m / 2, t.roots_c[(m - 1) / 2]);
                    x[at(m - 1)] = f.add(x[at(m - 1)], f.mul_const(v, t.roots_c[m - 1]));
                }
                fr.phase = 2;
                stack.push(Frame {
                    q: q + (1 << r),
                    r: r + 1,
                    m: m / 2,
                    phase: 0,
                });
            }
            _ => {
                for i in 0..m / 2 {
                    let (g, h) = (x[at(2 * i)], f.mul_const(x[at(2 * i + 1)], t.roots_c[2 * i]));
                    x[at(2 * i)] = f.add(g, h);
                    x[at(2 * i + 1)] = f.sub(g, h);
                }
                stack.pop();
            }
        }
    }
}

/// The inverse of [`forward`]: from `F(ω_s)`, `s < l`, back to the `l` coefficients of `F` (`deg F < l`).
pub fn inverse<F: PrimeField>(f: &F, x: &mut [F::Elem], t: &Tft<F>) {
    let l = x.len();
    assert!(l <= t.capacity, "the length is at most the capacity");
    if l <= 1 {
        return;
    }
    let mut stack: Vec<Frame> = Vec::with_capacity(t.capacity.trailing_zeros() as usize + 2);
    stack.push(Frame {
        q: 0,
        r: 0,
        m: l,
        phase: 0,
    });
    while let Some(fr) = stack.last_mut() {
        let Frame { q, r, m, phase } = *fr;
        if m <= 1 {
            stack.pop();
            continue;
        }
        let at = |i: usize| q + (i << r);
        match phase {
            0 => {
                // (Ĝ_i, Ĥ_i) = ((F̂_{2i} + F̂_{2i+1})/2, (F̂_{2i} − F̂_{2i+1})/(2·ω_{2i}))
                for i in 0..m / 2 {
                    let (a, b) = (x[at(2 * i)], x[at(2 * i + 1)]);
                    x[at(2 * i)] = f.mul_const(f.add(a, b), t.half);
                    x[at(2 * i + 1)] = f.mul_const(f.mul_const(f.sub(a, b), t.half), t.roots_inv_c[2 * i]);
                }
                fr.phase = 1;
                stack.push(Frame {
                    q: q + (1 << r),
                    r: r + 1,
                    m: m / 2,
                    phase: 0,
                });
            }
            1 => {
                if m % 2 == 1 {
                    // H's coefficients are back in the odd entries: Ĝ_{(m−1)/2} = F̂_{m−1} − ω_{m−1}·H(ω_{(m−1)/2}).
                    let v = odd_value(f, x, q, r, m / 2, t.roots_c[(m - 1) / 2]);
                    x[at(m - 1)] = f.sub(x[at(m - 1)], f.mul_const(v, t.roots_c[m - 1]));
                }
                fr.phase = 2;
                stack.push(Frame {
                    q,
                    r: r + 1,
                    m: m.div_ceil(2),
                    phase: 0,
                });
            }
            _ => {
                stack.pop();
            }
        }
    }
}

/// `ω_s`, the point of position `s` (`s < N`).
pub fn point<F: PrimeField>(t: &Tft<F>, s: usize) -> F::Elem {
    t.roots[s]
}
