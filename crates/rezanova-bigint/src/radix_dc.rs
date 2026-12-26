// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal conversion by divide and conquer (W0A-3 BIGINT2 part 2b), with the word-at-a-time loops as the basecase.
//!
//! Text is handled in chunks of `CHUNK_DIGITS` decimal digits, one machine digit's worth each, in base
//! `C = 10^CHUNK_DIGITS`. Both directions use the powers `Pᵢ = C^(2ⁱ)`, built per call by squaring:
//! - **Out:** the value is divided by a power about half its length; the remainder is written as exactly `2ⁱ`
//!   chunks (zero-padded) by splitting it again by `Pᵢ₋₁`, the quotient as the leading chunks. Quotients and
//!   remainders come from the fast division, so the cost is a small multiple of a multiplication.
//! - **In:** the chunks are split so the lower part has exactly `2ⁱ` of them; the value is `high·Pᵢ + low` on the fast
//!   multiplication.
//!
//! Every split is exact, so the digits are those of the word-at-a-time methods.
//!
//! `C` is a parameter, so that text in any other base takes the same way (BIGINT9 part B, `radix_any`).

use alloc::vec;
use alloc::vec::Vec;

use crate::limb::Limb;
use crate::nat::add::{add, add_limb};
use crate::nat::div::{LimbDivisor, div_rem};
use crate::nat::mul::{mul, mul_limb, square};
use crate::nat::thresholds::{CONV_DC_IN, CONV_DC_OUT};
use crate::nat::trim;

/// Decimal digits per chunk: the largest `k` with `10^k` below the digit base.
pub(crate) const CHUNK_DIGITS: usize = if crate::limb::LIMB_BITS == 64 { 19 } else { 9 };

const fn chunk_base() -> Limb {
    let mut p: Limb = 1;
    let mut i = 0;
    while i < CHUNK_DIGITS {
        p *= 10;
        i += 1;
    }
    p
}

/// `C = 10^CHUNK_DIGITS`.
pub(crate) const CHUNK_BASE: Limb = chunk_base();

/// The conversion tiers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConvTier {
    /// One chunk at a time (step 1's quadratic loops).
    Chunked,
    /// Divide and conquer at the top, chunked below the crossover.
    DivideConquer,
}

/// `[P₀, P₁, …]` while each next power, at least `2·len − 1` digits long, stays within `limit` digits; at least `P₀`.
fn powers_within(limit: usize, base: Limb) -> Vec<Vec<Limb>> {
    let mut p = vec![vec![base]];
    while let Some(last) = p.last()
        && 2 * last.len() - 1 <= limit
    {
        let next = square(last);
        p.push(next);
    }
    p
}

/// `[P₀, …, P_k]`.
fn powers_upto(k: usize, base: Limb) -> Vec<Vec<Limb>> {
    let mut p = vec![vec![base]];
    while p.len() <= k {
        let next = square(&p[p.len() - 1]);
        p.push(next);
    }
    p
}

/// Appends the chunks of `x`, lowest first, with no leading zero chunk.
fn chunked_out(x: &[Limb], base: Limb, out: &mut Vec<Limb>) {
    let d = LimbDivisor::new(base);
    let mut rest = x.to_vec();
    while !rest.is_empty() {
        let (q, r) = d.div_rem(&rest);
        out.push(r);
        rest = q;
    }
}

/// Appends exactly `2ⁱ` chunks of `x < Pᵢ`, lowest first.
fn exact_out(x: &[Limb], i: usize, p: &[Vec<Limb>], out: &mut Vec<Limb>) {
    let start = out.len();
    if i == 0 || x.len() < CONV_DC_OUT.max(2) {
        chunked_out(x, p[0][0], out);
        debug_assert!(out.len() - start <= 1 << i, "a part outgrew its power");
    } else {
        let (q, r) = div_rem(x, &p[i - 1]);
        exact_out(&r, i - 1, p, out);
        exact_out(&q, i - 1, p, out);
    }
    out.resize(start + (1 << i), 0);
}

/// Appends the chunks of `x`, lowest first; the top split is taken even below the crossover when `force` is set.
fn top_out(x: &[Limb], p: &[Vec<Limb>], out: &mut Vec<Limb>, force: bool) {
    if x.is_empty() || (!force && x.len() < CONV_DC_OUT.max(2)) {
        chunked_out(x, p[0][0], out);
        return;
    }
    let i = p.iter().rposition(|q| q.len() <= x.len()).unwrap_or(0);
    let (q, r) = div_rem(x, &p[i]);
    exact_out(&r, i, p, out);
    top_out(&q, p, out, false);
}

/// The base-`10^CHUNK_DIGITS` chunks of the magnitude `x`, lowest first, with no leading zero chunk (none for zero).
pub(crate) fn to_chunks(x: &[Limb], tier: ConvTier) -> Vec<Limb> {
    to_chunks_of(x, tier, CHUNK_BASE)
}

/// The chunks of the magnitude `x` in base `base`, lowest first, with no leading zero chunk (none for zero).
pub(crate) fn to_chunks_of(x: &[Limb], tier: ConvTier, base: Limb) -> Vec<Limb> {
    let mut out = Vec::new();
    match tier {
        ConvTier::Chunked => chunked_out(x, base, &mut out),
        ConvTier::DivideConquer => {
            let p = powers_within(x.len().div_ceil(2) + 1, base);
            top_out(x, &p, &mut out, true);
        }
    }
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

/// The value of base-`C` chunks given highest first (each below `C`).
fn chunked_in(chunks: &[Limb], base: Limb) -> Vec<Limb> {
    let mut mag: Vec<Limb> = Vec::new();
    for &c in chunks {
        let shifted = if mag.is_empty() {
            Vec::new()
        } else {
            mul_limb(&mag, base)
        };
        mag = add_limb(&shifted, c);
    }
    trim(&mut mag);
    mag
}

/// The value of `chunks`, highest first, splitting even below the crossover when `force` is set.
fn split_in(chunks: &[Limb], p: &[Vec<Limb>], force: bool) -> Vec<Limb> {
    let m = chunks.len();
    if m <= 1 || (!force && m < CONV_DC_IN.max(2)) {
        return chunked_in(chunks, p[0][0]);
    }
    let i = (m - 1).ilog2() as usize;
    let split = m - (1 << i);
    let high = split_in(&chunks[..split], p, false);
    let low = split_in(&chunks[split..], p, false);
    let mut out = add(&mul(&high, &p[i]), &low);
    trim(&mut out);
    out
}

/// The magnitude whose base-`10^CHUNK_DIGITS` chunks, highest first, are `chunks`.
pub(crate) fn from_chunks(chunks: &[Limb], tier: ConvTier) -> Vec<Limb> {
    from_chunks_of(chunks, tier, CHUNK_BASE)
}

/// The magnitude whose chunks in base `base`, highest first, are `chunks`.
pub(crate) fn from_chunks_of(chunks: &[Limb], tier: ConvTier, base: Limb) -> Vec<Limb> {
    match tier {
        ConvTier::Chunked => chunked_in(chunks, base),
        ConvTier::DivideConquer if chunks.len() <= 1 => chunked_in(chunks, base),
        ConvTier::DivideConquer => {
            let p = powers_upto((chunks.len() - 1).ilog2() as usize, base);
            split_in(chunks, &p, true)
        }
    }
}

/// The tier for converting `n` digits out.
pub(crate) fn choose_out(n: usize) -> ConvTier {
    if n < CONV_DC_OUT.max(2) {
        ConvTier::Chunked
    } else {
        ConvTier::DivideConquer
    }
}

/// The tier for converting `m` chunks in.
pub(crate) fn choose_in(m: usize) -> ConvTier {
    if m < CONV_DC_IN.max(2) {
        ConvTier::Chunked
    } else {
        ConvTier::DivideConquer
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nat::testing::digits;
    use crate::nat::trimmed;

    #[test]
    fn both_tiers_agree_and_round_trip() {
        let mut s = 61;
        let t = CONV_DC_OUT.max(CONV_DC_IN);
        for n in [1usize, 2, 3, 7, 16, t - 1, t, t + 1, 2 * t + 3, 5 * t] {
            for style in 0..5 {
                let x = trimmed(&digits(&mut s, n, style)).to_vec();
                let want = to_chunks(&x, ConvTier::Chunked);
                assert_eq!(to_chunks(&x, ConvTier::DivideConquer), want, "out {n} style {style}");
                let high_first: Vec<Limb> = want.iter().rev().copied().collect();
                for tier in [ConvTier::Chunked, ConvTier::DivideConquer] {
                    assert_eq!(from_chunks(&high_first, tier), x, "in {tier:?} {n} style {style}");
                }
            }
        }
    }

    /// Both tiers in the bases of other radices too.
    #[test]
    fn both_tiers_agree_in_other_bases() {
        let mut s = 5;
        let n = 3 * CONV_DC_OUT.max(CONV_DC_IN);
        for radix in [3, 7, 11, 36] {
            let mut base: Limb = radix;
            while let Some(next) = base.checked_mul(radix) {
                base = next;
            }
            for style in 0..5 {
                let x = trimmed(&digits(&mut s, n, style)).to_vec();
                let want = to_chunks_of(&x, ConvTier::Chunked, base);
                assert_eq!(
                    to_chunks_of(&x, ConvTier::DivideConquer, base),
                    want,
                    "out, radix {radix}"
                );
                let high_first: Vec<Limb> = want.iter().rev().copied().collect();
                for tier in [ConvTier::Chunked, ConvTier::DivideConquer] {
                    assert_eq!(from_chunks_of(&high_first, tier, base), x, "in {tier:?}, radix {radix}");
                }
            }
        }
    }

    #[test]
    fn powers_of_ten_and_zero_runs() {
        let t = 4 * CONV_DC_OUT.max(CONV_DC_IN);
        // C^k − 1, C^k and C^k + 1 at and around every power the splits use, and runs of zero chunks.
        let mut p = vec![1 as Limb];
        for k in 1..t {
            p = mul_limb(&p, CHUNK_BASE);
            if !k.is_power_of_two() && k % 37 != 0 {
                continue;
            }
            for x in [crate::nat::add::sub(&p, &[1]), p.clone(), add_limb(&p, 1)] {
                let want = to_chunks(&x, ConvTier::Chunked);
                assert_eq!(to_chunks(&x, ConvTier::DivideConquer), want, "out around C^{k}");
                let high_first: Vec<Limb> = want.iter().rev().copied().collect();
                assert_eq!(from_chunks(&high_first, ConvTier::DivideConquer), x, "in around C^{k}");
            }
        }
        let mut chunks = vec![0 as Limb; t];
        chunks[0] = 7;
        chunks[t / 2] = 1;
        let x = from_chunks(&chunks, ConvTier::Chunked);
        assert_eq!(from_chunks(&chunks, ConvTier::DivideConquer), x);
        let back: Vec<Limb> = to_chunks(&x, ConvTier::DivideConquer).into_iter().rev().collect();
        assert_eq!(back, chunks);
    }
}
