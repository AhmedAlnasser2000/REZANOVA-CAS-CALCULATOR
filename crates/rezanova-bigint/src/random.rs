// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Random integers from the caller's source of random words (BIGINT9 part B). The crate has no source of its own.
//!
//! **Which words are taken, and the number they give, never changes,** so a computation that uses a seeded source gives the
//! same result in every version of the crate, with either digit size.

use alloc::vec::Vec;

use crate::repr::BigInt;

impl BigInt {
    /// A number from 0 to 2^`bits` − 1, each equally likely when `next` gives 64 random bits each time.
    ///
    /// It takes ⌈`bits` / 64⌉ words, none for 0 bits, the lowest first, and drops the highest bits of the last one.
    /// A number too long for memory ends the program, like any other.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut words = [7, u64::MAX].into_iter();
    /// let x = BigInt::random_bits(65, || words.next().unwrap());
    /// assert_eq!(x, &BigInt::ONE.shl(64) + &BigInt::from(7));
    /// ```
    pub fn random_bits(bits: u64, mut next: impl FnMut() -> u64) -> BigInt {
        let mut bytes = Vec::new();
        let mut left = bits;
        while left > 0 {
            let word = next();
            let word = if left < 64 { word & ((1 << left) - 1) } else { word };
            bytes.extend_from_slice(&word.to_le_bytes());
            left = left.saturating_sub(64);
        }
        BigInt::from_le_bytes(false, &bytes)
    }

    /// A number from 0 to `bound` − 1, each equally likely when `next` gives 64 random bits each time; `None` when `bound`
    /// is below 1.
    ///
    /// It draws [`random_bits`](Self::random_bits) with as many bits as `bound` − 1 has, and draws again while the number is
    /// not below `bound`: ⌈bits of (`bound` − 1) / 64⌉ words each time. More than half of the draws succeed, and every one
    /// when `bound` is a power of two. A source that is stuck on one word may never give a number below `bound`; then this
    /// never returns.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut state = 42_u64;
    /// let mut next = || {
    ///     state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
    ///     state ^ (state >> 32)
    /// };
    /// let die = BigInt::random_below(&BigInt::from(6), &mut next).unwrap();
    /// assert!(die < BigInt::from(6));
    /// ```
    pub fn random_below(bound: &BigInt, mut next: impl FnMut() -> u64) -> Option<BigInt> {
        if !bound.is_positive() {
            return None;
        }
        let bits = (bound - &BigInt::ONE).bit_len();
        loop {
            let number = BigInt::random_bits(bits, &mut next);
            if number < *bound {
                return Some(number);
            }
        }
    }
}
