// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Bounds for the modular computations over Z (X1 specification, X1b), with integers only (the crate has no floats).
//!
//! **Logarithms** are fixed-point numbers with [`FRAC`] fractional bits: [`log2_upper`] and [`log2_lower`] bracket
//! `log₂|x|` by squaring the top 64 bits of `x` once per fractional bit, rounding each square up (or down) — every step
//! keeps the side of the bound, so the results are proven brackets, within a few units of `2^{−FRAC}` of the truth.
//!
//! **Resultants and subresultants:** a coefficient of `sResP_j(P, Q)` is a minor of the Sylvester matrix with `q − j`
//! rows from `P` and `p − j` rows from `Q`; a row restricted to any columns is no longer than the whole row, so Hadamard's
//! inequality gives `|·| ≤ ‖P‖₂^{q−j}·‖Q‖₂^{p−j}` (for integer matrices Goldstein and Graham's bound is Hadamard's: the
//! user's decision of 2026-12-15, with one extra check prime per run).

use rezanova_bigint::BigInt;

/// Fractional bits of the fixed-point logarithms.
pub const FRAC: u32 = 16;

/// The top 64 bits of `|x|` (`x ≠ 0`) as `m ∈ [2^63, 2^64)`, with whether lower bits were dropped, and `bit_len(x)`.
fn top_bits(x: &BigInt) -> (u64, bool, u64) {
    let len = x.bit_len();
    let a = x.abs();
    if len <= 64 {
        let v = a.to_u64().expect("fits") << (64 - len);
        return (v, false, len);
    }
    let shifted = a.shr_floor(len - 64);
    let dropped = shifted.shl(len - 64) != a;
    (shifted.to_u64().expect("64 bits"), dropped, len)
}

/// `⌈log₂|x|·2^FRAC⌉`, or larger by at most a few units (an upper bound); `x ≠ 0`.
pub fn log2_upper(x: &BigInt) -> u64 {
    assert!(!x.is_zero(), "log of zero");
    let (m, dropped, len) = top_bits(x);
    // y represents y/2^63 ∈ [1, 2], rounded up.
    let mut y: u128 = m as u128 + dropped as u128;
    let mut frac: u64 = 0;
    for _ in 0..FRAC {
        if y >= 1u128 << 64 {
            // y/2^63 = 2: its square is 4, every remaining bit is 1 and y stays 2.
            frac = (frac << 1) | 1;
            continue;
        }
        let sq = y * y; // value sq/2^126 ∈ [1, 4)
        frac <<= 1;
        if sq >= 1u128 << 127 {
            frac |= 1;
            y = sq.div_ceil(1u128 << 64);
        } else {
            y = sq.div_ceil(1u128 << 63);
        }
    }
    ((len - 1) << FRAC) + frac + 1
}

/// `⌊log₂|x|·2^FRAC⌋`, or smaller by at most a few units (a lower bound); `x ≠ 0`.
pub fn log2_lower(x: &BigInt) -> u64 {
    assert!(!x.is_zero(), "log of zero");
    let (m, _, len) = top_bits(x);
    let mut y: u128 = m as u128;
    let mut frac: u64 = 0;
    for _ in 0..FRAC {
        let sq = y * y;
        frac <<= 1;
        if sq >= 1u128 << 127 {
            frac |= 1;
            y = sq >> 64;
        } else {
            y = sq >> 63;
        }
    }
    ((len - 1) << FRAC) + frac
}

/// An upper bound, in fixed point, of `log₂(‖a‖₂^r·‖b‖₂^s)` from the squared norms (both nonzero).
pub fn hadamard(norm2_sq_a: &BigInt, r: u64, norm2_sq_b: &BigInt, s: u64) -> u64 {
    (r * log2_upper(norm2_sq_a) + s * log2_upper(norm2_sq_b)).div_ceil(2)
}

/// Whole bits from a fixed-point logarithm (rounded up).
pub fn bits(log: u64) -> u64 {
    log.div_ceil(1 << FRAC)
}
