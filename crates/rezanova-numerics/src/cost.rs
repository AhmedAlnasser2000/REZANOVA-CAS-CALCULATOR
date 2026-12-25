// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What the crate's operations cost, in `rezanova-bigint`'s [`Cost`] unit.
//!
//! A figure depends only on operand sizes in 64-bit words, the degree and the precision, never on the digit size, on
//! digit values or on time, so every platform charges the same. A later speed-up does not change a figure; any change
//! raises [`COST_MODEL_VERSION`] and is reviewed by the workspaces that count on it (roadmap §3).
//!
//! **The words are a running total** of the memory that operations asked for, not the memory in use at one time.
//!
//! **For plain integers:** [`one_pass`], [`sum`], [`product`] and [`exact_division`] are public, so that a method on
//! `BigInt` charges in the same unit and the same version as the methods on this crate's numbers.
//!
//! Each gate adds the figures of its own operations here; gate N1's are in `docs/architecture/numerics/n1-spec.md` §4.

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

/// The fixed part of every operation: about the time of a call with one short number.
pub(crate) const CALL: u64 = 16;

/// An operation with nothing to pay beyond its call.
pub(crate) fn fixed() -> Cost {
    Cost { work: CALL, words: 0 }
}

/// One pass over a number of `bits` bits, with a new number as the result: a shift, a negation or a copy.
pub fn one_pass(bits: u64) -> Cost {
    let w = words_of_bits(bits);
    Cost {
        work: CALL + w,
        words: w,
    }
}

/// A sum or a difference whose aligned operands and result fit in `span` bits: one pass to shift, one to add.
pub fn sum(span: u64) -> Cost {
    let w = words_of_bits(span);
    Cost {
        work: CALL + 2 * w,
        words: 2 * w,
    }
}

/// Rounding a number of `bits` bits, on top of the operation that made it: one more pass with a new number.
pub(crate) fn rounding(bits: u64) -> Cost {
    let w = words_of_bits(bits);
    Cost { work: w, words: w }
}

/// A comparison of digits up to `bits` bits, after a shift if the exponents differ.
pub(crate) fn comparison(bits: u64, shifted: bool) -> Cost {
    let w = words_of_bits(bits);
    if shifted {
        Cost {
            work: CALL + 2 * w,
            words: w,
        }
    } else {
        Cost {
            work: CALL + w,
            words: 0,
        }
    }
}

/// Two results of `a` and `b` bits, one pass each.
pub(crate) fn two_results(a: u64, b: u64) -> Cost {
    let w = words_of_bits(a) + words_of_bits(b);
    Cost {
        work: CALL + w,
        words: w,
    }
}

/// A product of numbers of `a` and `b` bits. If one has more than 2^28 bits, this crate's limit, the work is
/// `u64::MAX`: no budget covers it.
pub fn product(a: u64, b: u64) -> Cost {
    let (a, b) = (words_of_bits(a), words_of_bits(b));
    Cost {
        work: CALL.saturating_add(product_work(a, b)),
        words: a + b,
    }
}

/// A division of numbers of `a` and `b` bits, both copied first; its price is that of two products. The limit is that
/// of [`product`].
pub fn exact_division(a: u64, b: u64) -> Cost {
    let (a, b) = (words_of_bits(a), words_of_bits(b));
    let product = product_work(a, b);
    Cost {
        work: (CALL + a + b).saturating_add(product).saturating_add(product),
        words: 2 * (a + b),
    }
}

/// The most words a factor may have: 2^28 bits.
const MAX_WORDS: u64 = 1 << 22;

/// The work of a product of `a` and `b` words: digit by digit up to 56 words, then the lower of a Karatsuba-like and a
/// transform-like bound. Fitted in Chrome from 1 to 1,875 words, within 1.17 times. Graphing measured it up to 2^20
/// words (2026-12-24): it holds to 2^18 words, and above that time grows faster, by up to 1.62 times.
fn product_work(a: u64, b: u64) -> u64 {
    let (a, b) = if a >= b { (a, b) } else { (b, a) };
    if a > MAX_WORDS {
        return u64::MAX;
    }
    if b <= 56 {
        return a * b;
    }
    let split = 15 * a * square_root(256 * b) / 32;
    let length = a + b;
    let transform = 33 * length * u64::from(64 - length.leading_zeros()) / 4;
    if split <= transform { split } else { transform }
}

/// ⌊√x⌋ for x below 2^32, bit by bit. (`u64::isqrt` is unknown to the proof tool.)
fn square_root(x: u64) -> u64 {
    let mut root = 0;
    let mut bit = 1 << 15;
    while bit > 0 {
        let next = root + bit;
        if next * next <= x {
            root = next;
        }
        bit /= 2;
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_is_the_floor_at_every_square() {
        for r in 0..=65_535_u64 {
            assert_eq!(square_root(r * r), r);
            assert_eq!(square_root(r * r + 2 * r), r, "just below the next square");
        }
    }

    /// The figure never falls when a factor grows, and its pieces meet without a jump of more than 2%.
    #[test]
    fn a_longer_factor_never_costs_less() {
        for b in 1..3_000_u64 {
            let (now, next) = (product_work(b, b), product_work(b + 1, b + 1));
            assert!(now < next, "{b} words");
            assert!(product_work(b, b) <= product_work(b + 1, b));
            assert_eq!(product_work(b, 70), product_work(70, b));
        }
        assert!(product_work(57, 57) * 100 >= 56 * 56 * 98);
        assert!(product_work(1 << 22, 1 << 22) < 1 << 40, "far from the end of a u64");
    }
}
