// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Small arithmetic that Rust's own integers have too (BIGINT9 part B), the least common multiple, and the top bits.

use crate::limb::{LIMB_BITS, Limb, low_digit, to_u64};
use crate::repr::{BigInt, magnitude};

impl BigInt {
    /// The least common multiple, never negative; 0 when either number is 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(-4).lcm(&BigInt::from(6)), BigInt::from(12));
    /// ```
    pub fn lcm(&self, other: &BigInt) -> BigInt {
        if self.is_zero() || other.is_zero() {
            return BigInt::ZERO;
        }
        let g = self.gcd(other);
        (&self.div_rem_trunc(&g).0 * other).abs()
    }

    /// Whether `self` is `other` times some integer. As for Rust's integers, only 0 is a multiple of 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert!(BigInt::from(-12).is_multiple_of(&BigInt::from(4)));
    /// assert!(!BigInt::from(5).is_multiple_of(&BigInt::ZERO));
    /// ```
    pub fn is_multiple_of(&self, other: &BigInt) -> bool {
        match (self.trailing_zeros(), other.trailing_zeros()) {
            (None, _) => true,
            (_, None) => false,
            // Fewer factors of 2 than the divisor: no division is needed.
            (Some(a), Some(b)) => a >= b && self.div_rem_trunc(other).1.is_zero(),
        }
    }

    /// `self / other`, rounded up.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(7).div_ceil(&BigInt::from(2)), BigInt::from(4));
    /// assert_eq!(BigInt::from(-7).div_ceil(&BigInt::from(2)), BigInt::from(-3));
    /// ```
    ///
    /// # Panics
    /// When `other` is 0.
    pub fn div_ceil(&self, other: &BigInt) -> BigInt {
        let (q, r) = self.div_rem_trunc(other);
        // Cutting off rounds a positive quotient down.
        if !r.is_zero() && r.is_negative() == other.is_negative() {
            q + BigInt::ONE
        } else {
            q
        }
    }

    /// `|self − other|`.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(3).abs_diff(&BigInt::from(-4)), BigInt::from(7));
    /// ```
    pub fn abs_diff(&self, other: &BigInt) -> BigInt {
        let d = self - other;
        if d.is_negative() { -d } else { d }
    }

    /// The 64 highest bits of `|self|`, the highest set bit on top and zeros below a shorter number, and whether any bit
    /// below them is set. `(0, false)` for 0. No new number is made.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(5).top_bits(), (5 << 61, false));
    /// let long = &BigInt::ONE.shl(100) + &BigInt::ONE;
    /// assert_eq!(long.top_bits(), (1 << 63, true));
    /// ```
    pub fn top_bits(&self) -> (u64, bool) {
        if let Some(v) = self.to_i64() {
            let m = magnitude(v);
            return if m == 0 {
                (0, false)
            } else {
                (m << m.leading_zeros(), false)
            };
        }
        slice_top(self.parts().1.slice())
    }
}

/// [`BigInt::top_bits`] of a magnitude of at least 64 bits' worth of digits, without a zero digit on top. A function of its
/// own, so that the proof tool of `rezanova-numerics` can read it.
fn slice_top(d: &[Limb]) -> (u64, bool) {
    // A long number has at least 64 bits' worth of digits. Those come first, then the shift takes some from the next.
    let whole = (64 / LIMB_BITS) as usize;
    let n = d.len();
    let mut top = 0;
    let mut i = 0;
    while i < whole {
        top = (top << (LIMB_BITS / 2) << (LIMB_BITS / 2)) | to_u64(d[n - 1 - i]);
        i += 1;
    }
    let up = top.leading_zeros();
    let next: Limb = if n > whole { d[n - 1 - whole] } else { 0 };
    if up > 0 {
        top = (top << up) | (to_u64(next) >> (LIMB_BITS - up));
    }
    let mut below = low_digit(to_u64(next) << up) != 0;
    let mut j = 0;
    while !below && j + 1 + whole < n {
        below = d[j] != 0;
        j += 1;
    }
    (top, below)
}
