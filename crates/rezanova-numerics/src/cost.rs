// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What the crate's operations cost, in `rezanova-bigint`'s [`Cost`] unit.
//!
//! A figure depends only on operand sizes in 64-bit words, the degree and the precision, never on the digit size, on
//! digit values or on time, so every platform charges the same. A later speed-up does not change a figure; any change
//! raises [`COST_MODEL_VERSION`] and is reviewed by the workspaces that count on it (roadmap §3).
//!
//! Each gate adds the figures of its own operations here. Gate N0 has none yet.

use rezanova_bigint::BigInt;
pub use rezanova_bigint::cost::Cost;

/// The model's version. 0 is provisional: figures may still change. Gate N4 sets version 1, measured in Chrome.
pub const COST_MODEL_VERSION: u32 = 0;

/// The size of a number of `bits` bits in 64-bit words, at least 1.
pub fn words_of_bits(bits: u64) -> u64 {
    if bits <= 64 { 1 } else { (bits - 1) / 64 + 1 }
}

/// The size of an integer in 64-bit words, at least 1. The sign does not count.
pub fn words(x: &BigInt) -> u64 {
    words_of_bits(x.bit_len())
}

/// Both costs together. Each amount stops at `u64::MAX` instead of wrapping.
pub fn plus(a: Cost, b: Cost) -> Cost {
    Cost {
        work: a.work.saturating_add(b.work),
        words: a.words.saturating_add(b.words),
    }
}
