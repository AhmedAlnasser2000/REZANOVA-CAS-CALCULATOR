// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The truncated Fourier transform and its inverse (van der Hoeven, "The truncated Fourier transform and applications",
//! ISSAC 2004, §§3–4) (X1 specification, X1a; rewritten in X1b for speed, the user's decision of 2026-12-15). A
//! degree-`D` result is evaluated and interpolated at `D + 1` points instead of the next power of two.
//!
//! With `n = 2^p ≥ l` and `ω_i = ω^{[i]_p}` (bit reversal), the transform of `(a_0, …, a_{l−1})` is
//! `(A(ω_0), …, A(ω_{l−1}))`, the first `l` positions of the full transform of [`super::ntt`]; it does not depend on `n`
//! (his Remark 1), so one table of roots serves every length. **Forward** (his Theorem 1): the in-place "repeated
//! crossings" `x_{s,u} = x_{s−1,u} + w·x_{s−1,v}`, `x_{s,v} = x_{s−1,u} − w·x_{s−1,v}` (`v = u + m_s`, `m_s = 2^{p−s}`,
//! `w = ω_{u/m_s}`), computing at stage `s` only the positions up to the end of the `m_s`-block that holds `l − 1`: at
//! most `lp + n` additions and `(lp + n)/2` products. **Inverse** (his Theorem 2): one known value of each crossing pair
//! gives the other two; the block holding `l − 1` is solved by halves, the half below `l − 1` by a full inverse of its
//! power-of-two size — same cost. Recursion depth is `p ≤ log₂ capacity`.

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

/// The forward transform in place: `x[s] ← F(ω_s)` for `s < l = x.len() ≤ N`, `F = Σ x_j t^j`.
pub fn forward<F: PrimeField>(f: &F, x: &mut [F::Elem], t: &Tft<F>) {
    let l = x.len();
    assert!(l <= t.capacity, "the length is at most the capacity");
    if l <= 1 {
        return;
    }
    let n = l.next_power_of_two();
    let mut buf = x.to_vec();
    buf.resize(n, f.zero());
    let mut m = n / 2;
    let mut prev = n; // the positions computed at the previous stage
    while m >= 1 {
        let bound = ((l - 1) / m + 1) * m;
        for b in (0..prev).step_by(2 * m) {
            let w = t.roots_c[b / m];
            if f.tft_cross(&mut buf, b, b + m, m, w, b + m < bound) {
                continue;
            }
            for j in 0..m {
                let (u, v) = (b + j, b + m + j);
                let tv = f.mul_const(buf[v], w);
                let a = buf[u];
                buf[u] = f.add(a, tv);
                if v < bound {
                    buf[v] = f.sub(a, tv);
                }
            }
        }
        prev = bound;
        m /= 2;
    }
    x.copy_from_slice(&buf[..l]);
}

/// The full inverse of the crossings of stages `stop + 1 ..= p` on the aligned block `lo .. lo + size` (a power of two):
/// from its stage-`p` values back to stage `stop`.
fn inverse_block<F: PrimeField>(f: &F, x: &mut [F::Elem], t: &Tft<F>, lo: usize, size: usize) {
    let mut m = 1;
    while m < size {
        for b in (lo..lo + size).step_by(2 * m) {
            let wi = t.roots_inv_c[b / m];
            if f.tft_uncross(x, b, b + m, m, t.half, wi) {
                continue;
            }
            for j in 0..m {
                let (u, v) = (b + j, b + m + j);
                let (a, c) = (x[u], x[v]);
                x[u] = f.mul_const(f.add(a, c), t.half);
                x[v] = f.mul_const(f.mul_const(f.sub(a, c), t.half), wi);
            }
        }
        m *= 2;
    }
}

/// His recursive step at stage `s` (`m = n >> s`): positions `< l` of the block `k .. k + m` that holds `l − 1` carry
/// stage-`p` values, positions `≥ l` carry stage-`s` values; afterwards the positions `< l` carry stage-`s` values.
fn inverse_stage<F: PrimeField>(f: &F, x: &mut [F::Elem], t: &Tft<F>, l: usize, m: usize) {
    if m == 1 {
        return;
    }
    let h = m / 2;
    let k = (l - 1) / m * m;
    let w = t.roots_c[k / h];
    let wi = t.roots_inv_c[k / h];
    if (l - 1) >= k + h {
        // l − 1 in the upper half: the lower half is all values, invert it fully to stage s + 1
        inverse_block(f, x, t, k, h);
        // pairs whose partner lies at or beyond l: x_{s,i} = x_{s+1,i} − w·x_{s,i+h}, x_{s+1,i+h} = x_{s,i} − w·x_{s,i+h}
        for i in (l - h)..(k + h) {
            let wv = f.mul_const(x[i + h], w);
            let xs = f.sub(x[i], wv);
            x[i] = xs;
            x[i + h] = f.sub(xs, wv);
        }
        inverse_stage(f, x, t, l, h);
        // pairs with both stage-(s + 1) values known: the inverse butterfly
        for i in k..(l - h) {
            let (a, c) = (x[i], x[i + h]);
            x[i] = f.mul_const(f.add(a, c), t.half);
            x[i + h] = f.mul_const(f.mul_const(f.sub(a, c), t.half), wi);
        }
    } else {
        // l − 1 in the lower half: positions l .. k + h get their stage-(s + 1) values by the forward crossing
        for i in l..(k + h) {
            x[i] = f.add(x[i], f.mul_const(x[i + h], w));
        }
        inverse_stage(f, x, t, l, h);
        for i in k..l {
            x[i] = f.sub(x[i], f.mul_const(x[i + h], w));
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
    let n = l.next_power_of_two();
    let mut buf = x.to_vec();
    buf.resize(n, f.zero()); // the coefficients beyond l are zero: stage-0 values
    inverse_stage(f, &mut buf, t, l, n);
    x.copy_from_slice(&buf[..l]);
}

/// `ω_s`, the point of position `s` (`s < N`).
pub fn point<F: PrimeField>(t: &Tft<F>, s: usize) -> F::Elem {
    t.roots[s]
}
