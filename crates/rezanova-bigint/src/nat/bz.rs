// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Burnikel–Ziegler recursive division ("Fast Recursive Division", MPI-I-98-1-022, 1998): a `2n/n` division is
//! two `3n/2n` divisions, each one `2(n/2)/(n/2)` division plus a multiplication, so division costs a small
//! multiple of the fast multiplication's time. The divisor is padded to `n = j·2ᵏ` digits (`j` below the basecase
//! crossover) and normalized, the dividend is taken in `n`-digit blocks from the top, and the recursion bottoms out
//! in Knuth's Algorithm D. Every step's quotient is corrected exactly, so the result is `(⌊a/b⌋, a mod b)`.

use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering;

use super::add::{add, sub};
use super::div::knuth_or_small;
use super::mul::mul;
use super::shift::{shl, shr};
use super::thresholds::DIV_BZ;
use super::{cmp, trim, trimmed};
use crate::limb::{LIMB_BITS, Limb};

/// `x · B^k` (normalized).
fn shift_digits(x: &[Limb], k: usize) -> Vec<Limb> {
    if x.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; k];
    out.extend_from_slice(x);
    out
}

/// Digits `[lo, hi)` of `x`, normalized (missing digits are zero).
fn digits(x: &[Limb], lo: usize, hi: usize) -> Vec<Limb> {
    let hi = hi.min(x.len());
    if lo >= hi {
        return Vec::new();
    }
    trimmed(&x[lo..hi]).to_vec()
}

/// `x − 1` for `x ≥ 1`.
fn decrement(x: &[Limb]) -> Vec<Limb> {
    sub(x, &[1])
}

/// `(⌊a/b⌋, a mod b)` for `a < b·Bⁿ`, `b` normalized with exactly `n` digits. With `force`, an even `n` is split
/// even below the crossover (tier timing); the halves follow the crossover.
fn div_2n_1n(a: &[Limb], b: &[Limb], n: usize, force: bool) -> (Vec<Limb>, Vec<Limb>) {
    if n % 2 == 1 || (n < DIV_BZ && !force) {
        return knuth_or_small(a, b);
    }
    let h = n / 2;
    // a = [a₁ a₂ a₃ a₄] in h-digit parts, high to low.
    let (q1, r) = div_3n_2n(&digits(a, h, 4 * h), b, h);
    let rest = add(&shift_digits(&r, h), &digits(a, 0, h));
    let (q2, s) = div_3n_2n(&rest, b, h);
    let mut q = add(&shift_digits(&q1, h), &q2);
    trim(&mut q);
    (q, s)
}

/// `(⌊a/b⌋, a mod b)` for `a < b·Bʰ` with `a` of at most `3h` digits and `b = b₁·Bʰ + b₂` normalized with `2h`
/// digits.
fn div_3n_2n(a: &[Limb], b: &[Limb], h: usize) -> (Vec<Limb>, Vec<Limb>) {
    let b1 = digits(b, h, 2 * h);
    let b2 = digits(b, 0, h);
    let a12 = digits(a, h, 3 * h);
    let a1 = digits(a, 2 * h, 3 * h);
    let (mut qhat, r1) = if cmp(&a1, &b1) == Ordering::Less {
        div_2n_1n(&a12, &b1, h, false)
    } else {
        // a₁ = b₁ (a < b·Bʰ): q̂ = Bʰ − 1 and r₁ = a₁₂ − q̂·b₁ = a₁₂ − b₁·Bʰ + b₁.
        let qmax = vec![Limb::MAX; h];
        let r1 = sub(&add(&a12, &b1), &shift_digits(&b1, h));
        (qmax, r1)
    };
    let d = mul(&qhat, &b2);
    let mut rhat = add(&shift_digits(&r1, h), &digits(a, 0, h));
    // q̂ is at most two too large: add b back until r̂ ≥ d.
    let mut steps = 0;
    while cmp(&rhat, &d) == Ordering::Less {
        qhat = decrement(&qhat);
        rhat = add(&rhat, b);
        steps += 1;
        debug_assert!(steps <= 2, "Burnikel–Ziegler correction ran more than twice");
    }
    let mut r = sub(&rhat, &d);
    trim(&mut r);
    trim(&mut qhat);
    (qhat, r)
}

/// The block size: the smallest `n = j·2ᵏ ≥ len` with `j < DIV_BZ` (so the recursion halves down to Knuth); with
/// `force`, at least one halving (`k ≥ 1`).
fn block_size(len: usize, force: bool) -> usize {
    let mut m = if force { 2 } else { 1 };
    while len.div_ceil(m) >= DIV_BZ.max(2) {
        m *= 2;
    }
    len.div_ceil(m) * m
}

/// `(⌊a/b⌋, a mod b)` for normalized `a ≥ b` and `b` of at least two digits. With `force`, every block's division
/// splits at least once, even below the crossover (tier timing).
pub fn div_rem(a: &[Limb], b: &[Limb], force: bool) -> (Vec<Limb>, Vec<Limb>) {
    let n = block_size(b.len(), force);
    let pad = n - b.len();
    let bits = u64::from(b[b.len() - 1].leading_zeros()) + pad as u64 * u64::from(LIMB_BITS);
    let bb = shl(b, bits);
    let aa = shl(a, bits);
    debug_assert_eq!(bb.len(), n);
    // t blocks of n digits with a zero digit on top, so the top block is below bb.
    let t = (aa.len() + 1).div_ceil(n).max(2);
    let mut z = digits(&aa, (t - 2) * n, t * n);
    let mut q = vec![0; (t - 1) * n];
    let mut r = Vec::new();
    for i in (0..t - 1).rev() {
        let (qi, ri) = div_2n_1n(&z, &bb, n, force);
        q[i * n..i * n + qi.len()].copy_from_slice(&qi);
        if i > 0 {
            z = add(&shift_digits(&ri, n), &digits(&aa, (i - 1) * n, i * n));
        } else {
            r = ri;
        }
    }
    trim(&mut q);
    let mut r = shr(&r, bits);
    trim(&mut r);
    (q, r)
}
