// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The references `word/ecm.rs`'s arithmetic is checked against (tests only, never built into the library): the
//! stage-1 ladder that Task 11's Lucas chains replaced, the product of prime powers it ran over, and one curve's own
//! set-up, which the batched inversion of a group of curves must match curve for curve.

use super::*;

/// A curve's a24 = (A + 2)/4 and the x-coordinate of its start point (whose Z is 1), or `Err` with a factor of n, or
/// with `None` when the curve is skipped.
pub(super) type Setup<M> = Result<(<M as Modular>::W, <M as Modular>::W), Option<<M as Modular>::W>>;

/// One curve's set-up on its own, the reference [`setup_group`]'s batched inversion is checked against: a24 and the
/// start point's x₀ (normalized, z₀ = 1); `Err` with a factor, or with `None` to skip the curve. One inversion gives
/// both: with d = 16·u³·v, 1/d = v³/(d·v³) and 1/v³ = d/(d·v³).
pub(super) fn setup<M: Modular>(ar: &M, sigma: u64) -> Setup<M> {
    let parts = curve_parts(ar, sigma);
    let both = ar.from_m(ar.mul(parts.2, parts.3));
    match ar.inverse(both) {
        Some(inverse) => Ok(curve_from_inverse(ar, parts, ar.to_m(inverse))),
        None => Err(proper(ar, ar.gcd(both))),
    }
}

/// Multiplies the little-endian number in `words[..len]` by m < 2^32, in place; returns its new length in words
/// (`words` must have room for one more).
pub(super) const fn multiply_small(words: &mut [u64], len: usize, m: u64) -> usize {
    let mut carry = 0u64;
    let mut i = 0;
    // One pass per word.
    while i < len {
        let product = words[i] as u128 * m as u128 + carry as u128;
        words[i] = product as u64;
        carry = (product >> 64) as u64;
        i += 1;
    }
    if carry == 0 {
        len
    } else {
        words[len] = carry;
        len + 1
    }
}

/// Stage 1's odd multiplier, the product of the largest power of each odd prime p ≤ B1 (B1 < 2^16) that is at most
/// B1, into `words` (little-endian); returns its length in words. `words` needs [`multiplier_words`] words.
pub(super) const fn stage1_multiplier(b1: u64, words: &mut [u64]) -> usize {
    words[0] = 1;
    let mut len = 1;
    let mut i = 0;
    // At most one pass per odd prime below 2^16.
    while i < TRIAL_COUNT && (TRIAL_PRIMES[i] as u64) <= b1 {
        let p = TRIAL_PRIMES[i] as u64;
        let mut e = stage1_exponent(p, b1);
        // At most 63 passes, one per power.
        while e > 0 {
            len = multiply_small(words, len, p);
            e -= 1;
        }
        i += 1;
    }
    len
}

/// Words that hold [`stage1_multiplier`] for a B1: the product is at most e^ψ(B1) < e^(1.04·B1) (Rosser and
/// Schoenfeld's bound on ψ), below 2^(1.51·B1), so 3·B1/128 + 2 words suffice.
pub(super) const fn multiplier_words(b1: u64) -> usize {
    (3 * b1 / 128 + 2) as usize
}

/// The bit length of a little-endian number with no zero top word.
pub(super) const fn bit_length(words: &[u64]) -> u64 {
    match words.last() {
        Some(&top) => (words.len() as u64 - 1) * 64 + (u64::BITS - top.leading_zeros()) as u64,
        None => 0,
    }
}

/// P + Q, given P − Q = (x_d : 1) (5 products).
#[inline(always)]
pub(super) fn add_normalized<M: Modular>(ar: &M, p: Point<M::W>, q: Point<M::W>, x_diff: M::W) -> Point<M::W> {
    let u = ar.mul(ar.sub(p.x, p.z), ar.add(q.x, q.z));
    let w = ar.mul(ar.add(p.x, p.z), ar.sub(q.x, q.z));
    Point {
        x: ar.sqr(ar.add(u, w)),
        z: ar.mul(x_diff, ar.sqr(ar.sub(u, w))),
    }
}

/// The stage-1 ladder this task replaced, kept as the reference the chains are checked against: `[k]P` for
/// P = (x₀ : 1) on each of `L` curves at once, for a little-endian k ≥ 2 with no zero top word, by the Montgomery
/// ladder with the normalized difference P (5 products, then 10 a bit).
pub(super) fn stage1_ladder<M: Modular, const L: usize>(
    ar: &M,
    a24: &[M::W; L],
    x0: &[M::W; L],
    k: &[u64],
) -> Points<M, L> {
    let mut r0: Points<M, L> = core::array::from_fn(|l| Point { x: x0[l], z: ar.one() });
    let mut r1: Points<M, L> = core::array::from_fn(|l| dbl(ar, a24[l], r0[l]));
    let top = bit_length(k);
    // One pass per bit of k below the top one: at most 64 per word of the multiplier.
    for i in (0..top.saturating_sub(1)).rev() {
        if (k[(i / 64) as usize] >> (i % 64)) & 1 == 1 {
            for l in 0..L {
                r0[l] = add_normalized(ar, r1[l], r0[l], x0[l]);
                r1[l] = dbl(ar, a24[l], r1[l]);
            }
        } else {
            for l in 0..L {
                r1[l] = add_normalized(ar, r0[l], r1[l], x0[l]);
                r0[l] = dbl(ar, a24[l], r0[l]);
            }
        }
    }
    r0
}
