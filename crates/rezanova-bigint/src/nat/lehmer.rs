// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lehmer's GCD on digit vectors (Knuth, TAOCP vol. 2, §4.5.2, Algorithm L), with the cosequence computed on a
//! window of the top `2·LIMB_BITS − 2` bits and applied to the full numbers digit by digit, without a `BigInt`
//! allocation per step: each step writes into reused buffers. Cosequence entries stay below `2^(LIMB_BITS − 1)`, so
//! each digit of `a·u + b·v` fits one signed double-width accumulator. When a cosequence cannot be applied (no
//! quotient agreed, or a result would be negative), a plain Euclid step runs instead, so the result is exact whatever
//! the window shows.
//!
//! The matrix-tracking form ([`reduce`]) records every step as `(a, b)ᵀ = M·(u, v)ᵀ` with a non-negative `M` of
//! determinant ±1; the half-GCD and the extended GCD build on it.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use super::add::add;
use super::div::div_rem;
use super::mul::mul;
use super::{bit_len, cmp, trim};
use crate::limb::{LIMB_BITS, Limb, Wide};

/// The signed double-width word: the window, the cosequence and the accumulator for one digit of `a·u + b·v` (64
/// bits for 32-bit digits, so WebAssembly needs no 128-bit arithmetic here).
#[cfg(any(target_arch = "wasm32", feature = "limb32"))]
type SWide = i64;
#[cfg(not(any(target_arch = "wasm32", feature = "limb32")))]
type SWide = i128;

/// Cosequence entries are kept at or below this.
const ENTRY_MAX: SWide = (1 << (LIMB_BITS - 1)) - 1;

/// The window width in bits.
const WINDOW: u64 = 2 * LIMB_BITS as u64 - 2;

/// `⌊x / 2^shift⌋` for a result below `2^(2·LIMB_BITS − 1)`.
fn bits_from(x: &[Limb], shift: u64) -> SWide {
    let l = u64::from(LIMB_BITS);
    let i = (shift / l) as usize;
    let off = (shift % l) as u32;
    let mut acc: Wide = 0;
    for (j, &d) in x.iter().enumerate().skip(i) {
        let d = Wide::from(d);
        let pos = (j - i) as u64 * l;
        if pos == 0 {
            acc |= d >> off;
        } else if pos - u64::from(off) < u64::from(Wide::BITS) {
            acc |= d << (pos - u64::from(off));
        }
    }
    acc as SWide
}

/// `(⌊n/d⌋, n mod d)` for `n ≥ 0`, `d > 0`, by subtraction when the quotient is below 3 (most of Euclid's quotients:
/// 1 and 2 make up about 58% by the Gauss–Kuzmin law), so the cosequence divides only for the rest.
fn quotient(n: SWide, d: SWide) -> (SWide, SWide) {
    let r = n - d;
    if r < d {
        return if r < 0 { (0, n) } else { (1, r) };
    }
    let r2 = r - d;
    if r2 < d { (2, r2) } else { (n / d, n % d) }
}

/// Algorithm L's cosequence `(a, b, c, d)` for the windows `uh ≥ vh` of `u` and `v`: `(a·u + b·v, c·u + d·v)` is
/// a later pair of Euclid's remainder sequence. `None` when no quotient could be accepted.
///
/// Plain arithmetic cannot overflow: the windows stay below `2^(2·LIMB_BITS − 2)`, the entries and the accepted
/// quotients at most `ENTRY_MAX`, so every product `q·c` and every sum stays below `2^(2·LIMB_BITS − 1)`. The
/// remainders follow without multiplying the windows: `uh − q·vh = r₁ − a′` and `(uh + b) − q·(vh + d) = (uh − q·vh)
/// + b′`, where `r₁` is the first bound's remainder and `a′`, `b′` the new entries.
fn cosequence(mut uh: SWide, mut vh: SWide) -> Option<[SWide; 4]> {
    let (mut a, mut b, mut c, mut d): (SWide, SWide, SWide, SWide) = (1, 0, 0, 1);
    loop {
        let (n1, d1, n2, d2) = (uh + a, vh + c, uh + b, vh + d);
        if d1 <= 0 || d2 <= 0 || n1 < 0 || n2 < 0 {
            break;
        }
        let (q, r1) = quotient(n1, d1);
        if q > ENTRY_MAX {
            break;
        }
        let (na, nb) = (a - q * c, b - q * d);
        if na.abs() > ENTRY_MAX || nb.abs() > ENTRY_MAX {
            break;
        }
        let nu = r1 - na;
        // The second bound agrees with q when 0 ≤ (uh + b) − q·(vh + d) < vh + d.
        let r2 = nu + nb;
        if r2 < 0 || r2 >= d2 {
            break;
        }
        (a, c) = (c, na);
        (b, d) = (d, nb);
        (uh, vh) = (vh, nu);
    }
    if b == 0 { None } else { Some([a, b, c, d]) }
}

/// `out ← a·x + b·y` for cosequence entries of opposite signs (or one zero), reusing `out`'s buffer; `false` (and
/// `out` unspecified) if the result would be negative or the signs agree.
fn lin_comb_into(out: &mut Vec<Limb>, x: &[Limb], y: &[Limb], a: SWide, b: SWide) -> bool {
    if a != 0 && b != 0 && (a > 0) == (b > 0) {
        return false;
    }
    let m = x.len().min(y.len());
    out.clear();
    let mut carry: SWide = 0;
    for (&xi, &yi) in x[..m].iter().zip(&y[..m]) {
        let acc = carry + a * xi as SWide + b * yi as SWide;
        out.push(acc as Limb);
        carry = acc >> LIMB_BITS;
    }
    for (&d, f) in x[m..].iter().map(|d| (d, a)).chain(y[m..].iter().map(|d| (d, b))) {
        let acc = carry + f * d as SWide;
        out.push(acc as Limb);
        carry = acc >> LIMB_BITS;
    }
    if carry < 0 {
        return false;
    }
    if carry > 0 {
        out.push(carry as Limb);
    }
    trim(out);
    true
}

/// One Lehmer step on `u ≥ v > 0` of similar size: the cosequence from the top window, applied to both into `nu` and
/// `nv` (reused buffers). `None` when it cannot make progress (the caller then takes a Euclid step).
fn lehmer_step_into(u: &[Limb], v: &[Limb], nu: &mut Vec<Limb>, nv: &mut Vec<Limb>) -> Option<[SWide; 4]> {
    let shift = bit_len(u).saturating_sub(WINDOW);
    let (uh, vh) = (bits_from(u, shift), bits_from(v, shift));
    let k = cosequence(uh, vh)?;
    if !lin_comb_into(nu, u, v, k[0], k[1]) || !lin_comb_into(nv, u, v, k[2], k[3]) {
        return None;
    }
    // A step is kept only if the pair stays in order and strictly shrinks, so the loops end whatever the window
    // shows (Euclid's own steps always shrink it).
    if cmp(nu, nv) == Ordering::Less || cmp(nu, u) != Ordering::Less {
        return None;
    }
    Some(k)
}

/// Whether the magnitude fits 64 bits.
fn small(x: &[Limb]) -> Option<u64> {
    if bit_len(x) <= 64 {
        Some(crate::repr::mag_u64(x).unwrap_or(0))
    } else {
        None
    }
}

/// `gcd(u, v)` for normalized magnitudes. Each Lehmer step writes into two buffers swapped with `u` and `v`, so the
/// loop allocates only for its Euclid steps.
pub fn gcd(u: &[Limb], v: &[Limb]) -> Vec<Limb> {
    let (mut u, mut v) = if cmp(u, v) == Ordering::Less {
        (v.to_vec(), u.to_vec())
    } else {
        (u.to_vec(), v.to_vec())
    };
    let (mut nu, mut nv) = (Vec::with_capacity(u.len() + 1), Vec::with_capacity(u.len() + 1));
    loop {
        if v.is_empty() {
            return u;
        }
        if let (Some(a), Some(b)) = (small(&u), small(&v)) {
            let (d, len) = crate::repr::u64_digits(crate::gcd::gcd_u64(a, b));
            return d[..len].to_vec();
        }
        let stepped = u.len() <= v.len() + 1 && lehmer_step_into(&u, &v, &mut nu, &mut nv).is_some();
        if stepped {
            core::mem::swap(&mut u, &mut nu);
            core::mem::swap(&mut v, &mut nv);
        } else {
            let (_, r) = div_rem(&u, &v);
            u = core::mem::replace(&mut v, r);
        }
    }
}

/// `out ← ex·x + ey·y` for non-negative factors below `2^(LIMB_BITS − 1)`, reusing `out`'s buffer.
fn comb_into(out: &mut Vec<Limb>, x: &[Limb], ex: Limb, y: &[Limb], ey: Limb) {
    out.clear();
    let mut carry: Wide = 0;
    for i in 0..x.len().max(y.len()) {
        let (xi, yi) = (x.get(i).copied().unwrap_or(0), y.get(i).copied().unwrap_or(0));
        // At most (2^L − 1)² in all, so the sum fits the double-width word.
        let acc = carry + Wide::from(xi) * Wide::from(ex) + Wide::from(yi) * Wide::from(ey);
        out.push(acc as Limb);
        carry = acc >> LIMB_BITS;
    }
    if carry > 0 {
        out.push(carry as Limb);
    }
    trim(out);
}

/// A non-negative 2×2 matrix of determinant ±1, `[m00, m01, m10, m11]`, with `(a, b)ᵀ = M·(u, v)ᵀ` for the pair it
/// was built from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matrix {
    /// Entries, row by row.
    pub m: [Vec<Limb>; 4],
    /// Whether the determinant is −1.
    pub negative: bool,
}

impl Matrix {
    /// The identity.
    pub fn identity() -> Matrix {
        Matrix {
            m: [vec![1], Vec::new(), Vec::new(), vec![1]],
            negative: false,
        }
    }

    /// Whether this is the identity.
    pub fn is_identity(&self) -> bool {
        *self == Matrix::identity()
    }

    /// `M·[[q, 1], [1, 0]]` (one Euclid quotient).
    pub fn push_quotient(&mut self, q: &[Limb]) {
        let [m00, m01, m10, m11] = &self.m;
        let n00 = add(&mul(m00, q), m01);
        let n10 = add(&mul(m10, q), m11);
        self.m = [n00, m00.clone(), n10, m10.clone()];
        self.negative = !self.negative;
    }

    /// `M·K⁻¹` for a cosequence `K = [[a, b], [c, d]]` (so `(u', v') = K·(u, v)`); `K⁻¹ = det·[[d, −b], [−c, a]]`
    /// is non-negative. The new entries are written into `spare`, which then holds the old ones.
    fn push_cosequence(&mut self, k: [SWide; 4], spare: &mut [Vec<Limb>; 4]) {
        let det_negative = k[0] * k[3] - k[1] * k[2] < 0;
        let sign = if det_negative { -1 } else { 1 };
        let inv = [sign * k[3], -sign * k[1], -sign * k[2], sign * k[0]];
        debug_assert!(
            inv.iter().all(|&e| (0..=ENTRY_MAX).contains(&e)),
            "cosequence inverse out of range"
        );
        let e = inv.map(|x| x as Limb);
        let [m00, m01, m10, m11] = &self.m;
        let [s0, s1, s2, s3] = spare;
        comb_into(s0, m00, e[0], m01, e[2]);
        comb_into(s1, m00, e[1], m01, e[3]);
        comb_into(s2, m10, e[0], m11, e[2]);
        comb_into(s3, m10, e[1], m11, e[3]);
        core::mem::swap(&mut self.m, spare);
        self.negative ^= det_negative;
    }

    /// `M·N`.
    pub fn times(&self, n: &Matrix) -> Matrix {
        let [a, b, c, d] = &self.m;
        let [e, f, g, h] = &n.m;
        Matrix {
            m: [
                add(&mul(a, e), &mul(b, g)),
                add(&mul(a, f), &mul(b, h)),
                add(&mul(c, e), &mul(d, g)),
                add(&mul(c, f), &mul(d, h)),
            ],
            negative: self.negative != n.negative,
        }
    }

    /// `M⁻¹·(a, b)ᵀ` when both results are non-negative and in order (first ≥ second); otherwise `None`.
    pub fn apply_inverse(&self, a: &[Limb], b: &[Limb]) -> Option<(Vec<Limb>, Vec<Limb>)> {
        // M⁻¹ = det·[[m11, −m01], [−m10, m00]].
        let [m00, m01, m10, m11] = &self.m;
        let (p, q) = (mul(m11, a), mul(m01, b));
        let (r, s) = (mul(m00, b), mul(m10, a));
        let (x, y) = if self.negative {
            ((q, p), (s, r))
        } else {
            ((p, q), (r, s))
        };
        if cmp(&x.0, &x.1) == Ordering::Less || cmp(&y.0, &y.1) == Ordering::Less {
            return None;
        }
        let alpha = super::add::sub(&x.0, &x.1);
        let beta = super::add::sub(&y.0, &y.1);
        if cmp(&alpha, &beta) == Ordering::Less {
            return None;
        }
        Some((alpha, beta))
    }
}

/// Lehmer and Euclid steps on `u ≥ v` until `v` has at most `stop` digits (or is zero), tracking the matrix:
/// returns `(M, u', v')` with `(u, v)ᵀ = M·(u', v')ᵀ`. Lehmer steps reuse their buffers, as in [`gcd`].
pub fn reduce(u: &[Limb], v: &[Limb], stop: usize) -> (Matrix, Vec<Limb>, Vec<Limb>) {
    let (mut u, mut v) = (u.to_vec(), v.to_vec());
    let (mut nu, mut nv) = (Vec::with_capacity(u.len() + 1), Vec::with_capacity(u.len() + 1));
    let mut m = Matrix::identity();
    let mut spare: [Vec<Limb>; 4] = Default::default();
    while !v.is_empty() && v.len() > stop {
        let k = if u.len() > v.len() + 1 {
            None
        } else {
            lehmer_step_into(&u, &v, &mut nu, &mut nv)
        };
        match k {
            Some(k) => {
                m.push_cosequence(k, &mut spare);
                core::mem::swap(&mut u, &mut nu);
                core::mem::swap(&mut v, &mut nv);
            }
            None => {
                let (q, r) = div_rem(&u, &v);
                m.push_quotient(&q);
                u = core::mem::replace(&mut v, r);
            }
        }
    }
    (m, u, v)
}

/// Lehmer and Euclid steps on `u ≥ v` while the remainders stay at or above `bound > 0` (W0A-9 BIGINT4), tracking the
/// matrix as [`reduce`] does: returns `(M, u', v')` where `(u', v')` are consecutive remainders of Euclid's sequence
/// and `v'` is the first one below `bound` (or `v` itself when it already is). A Lehmer step jumps over several
/// remainders, so one is applied only when its new `v` is still at or above `bound`; otherwise a single Euclid step is
/// taken, which lands exactly on the first remainder below `bound` when it crosses.
pub fn reduce_until(u: &[Limb], v: &[Limb], bound: &[Limb]) -> (Matrix, Vec<Limb>, Vec<Limb>) {
    let (mut u, mut v) = (u.to_vec(), v.to_vec());
    let (mut nu, mut nv) = (Vec::with_capacity(u.len() + 1), Vec::with_capacity(u.len() + 1));
    let mut m = Matrix::identity();
    let mut spare: [Vec<Limb>; 4] = Default::default();
    while cmp(&v, bound) != Ordering::Less {
        let k = if u.len() > v.len() + 1 {
            None
        } else {
            lehmer_step_into(&u, &v, &mut nu, &mut nv)
        };
        match k {
            Some(k) if cmp(&nv, bound) != Ordering::Less => {
                m.push_cosequence(k, &mut spare);
                core::mem::swap(&mut u, &mut nu);
                core::mem::swap(&mut v, &mut nv);
            }
            _ => {
                let (q, r) = div_rem(&u, &v);
                m.push_quotient(&q);
                u = core::mem::replace(&mut v, r);
            }
        }
    }
    (m, u, v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::testing::digits;
    use crate::nat::trimmed;

    fn euclid(a: &[Limb], b: &[Limb]) -> Vec<Limb> {
        let (mut u, mut v) = (a.to_vec(), b.to_vec());
        while !v.is_empty() {
            let (_, r) = div_rem(&u, &v);
            (u, v) = (v, r);
        }
        u
    }

    #[test]
    fn digit_level_lehmer_matches_euclid() {
        let mut s = 31;
        for (an, bn) in [
            (1usize, 1usize),
            (2, 1),
            (2, 2),
            (3, 3),
            (8, 7),
            (20, 20),
            (40, 3),
            (100, 99),
            (150, 150),
        ] {
            for style in 0..5 {
                let a = trimmed(&digits(&mut s, an, style)).to_vec();
                let b = trimmed(&digits(&mut s, bn, style + 2)).to_vec();
                assert_eq!(gcd(&a, &b), euclid(&a, &b), "{an} {bn} style {style}");
                // A common factor survives.
                let g = trimmed(&digits(&mut s, 3, 2)).to_vec();
                let (ga, gb) = (mul(&a, &g), mul(&b, &g));
                assert_eq!(gcd(&ga, &gb), euclid(&ga, &gb), "{an} {bn} common factor");
            }
        }
    }

    #[test]
    fn consecutive_fibonacci_numbers_take_every_step() {
        let (mut f0, mut f1) = (vec![1 as Limb], vec![1 as Limb]);
        for _ in 0..2000 {
            let f2 = add(&f0, &f1);
            (f0, f1) = (f1, f2);
        }
        assert_eq!(gcd(&f1, &f0), vec![1]);
        let (m, u, v) = reduce(&f1, &f0, 0);
        assert!(v.is_empty() && u == vec![1]);
        // (F, F') = M·(1, 0): the first column is the pair itself.
        assert_eq!((m.m[0].clone(), m.m[2].clone()), (f1, f0));
    }

    #[test]
    fn the_tracked_matrix_rebuilds_the_inputs() {
        let mut s = 32;
        for n in [2usize, 9, 30, 64] {
            for style in 0..5 {
                let mut a = trimmed(&digits(&mut s, n, style)).to_vec();
                let mut b = trimmed(&digits(&mut s, n, style + 1)).to_vec();
                if cmp(&a, &b) == Ordering::Less {
                    core::mem::swap(&mut a, &mut b);
                }
                for stop in [0, n / 2] {
                    let (m, u, v) = reduce(&a, &b, stop);
                    // (a, b) = M·(u, v).
                    assert_eq!(
                        add(&mul(&m.m[0], &u), &mul(&m.m[1], &v)),
                        a,
                        "{n} style {style} stop {stop}"
                    );
                    assert_eq!(
                        add(&mul(&m.m[2], &u), &mul(&m.m[3], &v)),
                        b,
                        "{n} style {style} stop {stop}"
                    );
                    assert_eq!(m.apply_inverse(&a, &b), Some((u.clone(), v.clone())));
                }
            }
        }
    }
}
