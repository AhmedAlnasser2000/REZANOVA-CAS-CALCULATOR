// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Signed division in three rounding modes, exact division and single-word remainders.
//!
//! * truncated: the quotient rounds toward zero and the remainder takes the dividend's sign (JavaScript's BigInt
//!   `/` and `%`, Rust's integer `/` and `%`);
//! * floor: the quotient rounds toward −∞ and the remainder takes the divisor's sign;
//! * Euclidean: the remainder is always in `[0, |b|)`.
//!
//! The `/` and `%` operators are truncated and panic on a zero divisor, like Rust's integers; the `checked_`
//! methods return `None` instead.

use crate::limb::Limb;
use crate::nat;
use crate::repr::BigInt;

impl BigInt {
    /// Truncated `(quotient, remainder)`, or `None` for a zero divisor.
    pub fn checked_div_rem_trunc(&self, b: &BigInt) -> Option<(BigInt, BigInt)> {
        if b.is_zero() {
            return None;
        }
        if let (Some(x), Some(y)) = (self.small(), b.small()) {
            // Most divisors are 1. A division is slow, so the remainder comes from the quotient.
            if y == 1 {
                return Some((BigInt::from(x), BigInt::ZERO));
            }
            // i64::MIN / −1 overflows; everything else is exact in i64.
            if let Some(q) = x.checked_div(y) {
                return Some((BigInt::from(q), BigInt::from(x - q * y)));
            }
        }
        if b.is_one() {
            return Some((self.clone(), BigInt::ZERO));
        }
        let (an, am) = self.parts();
        let (bn, bm) = b.parts();
        let (q, r) = nat::div::div_rem(am.slice(), bm.slice());
        Some((BigInt::from_parts(an != bn, q), BigInt::from_parts(an, r)))
    }

    /// The truncated quotient and how the exact quotient compares with it, or `None` for a zero divisor: q is a/b
    /// rounded toward zero, and the `Ordering` is that of the exact a/b compared with q. `Equal` means that b divides
    /// a; otherwise the exact a/b lies beyond q, away from zero: `Greater` when a and b have the same sign, `Less` when
    /// not. The quotient is that of [`checked_div_rem_trunc`](Self::checked_div_rem_trunc), whose cost
    /// ([`cost::div_rem`](crate::cost::div_rem)) it has; the remainder is not built where that can be saved.
    ///
    /// ```
    /// use core::cmp::Ordering;
    /// use rezanova_bigint::BigInt;
    ///
    /// let (seven, two) = (BigInt::from(7), BigInt::from(2));
    /// // 7/2 = 3.5: the quotient is 3, and 3.5 is greater.
    /// assert_eq!(seven.checked_div_trunc_cmp(&two), Some((BigInt::from(3), Ordering::Greater)));
    /// // −7/2 = −3.5: the quotient is −3, and −3.5 is less.
    /// assert_eq!((-&seven).checked_div_trunc_cmp(&two), Some((BigInt::from(-3), Ordering::Less)));
    /// assert_eq!(BigInt::from(6).checked_div_trunc_cmp(&two), Some((BigInt::from(3), Ordering::Equal)));
    /// assert_eq!(seven.checked_div_trunc_cmp(&BigInt::ZERO), None);
    /// ```
    pub fn checked_div_trunc_cmp(&self, b: &BigInt) -> Option<(BigInt, core::cmp::Ordering)> {
        if b.is_zero() {
            return None;
        }
        // Where something is left, the exact a/b lies beyond q, away from zero.
        let beyond = if self.is_negative() != b.is_negative() {
            core::cmp::Ordering::Less
        } else {
            core::cmp::Ordering::Greater
        };
        if let (Some(x), Some(y)) = (self.small(), b.small()) {
            // i64::MIN / −1 overflows; everything else is exact in i64.
            if let Some(q) = x.checked_div(y) {
                let order = if x - q * y == 0 {
                    core::cmp::Ordering::Equal
                } else {
                    beyond
                };
                return Some((BigInt::from(q), order));
            }
        }
        if b.is_one() {
            return Some((self.clone(), core::cmp::Ordering::Equal));
        }
        let (an, am) = self.parts();
        let (bn, bm) = b.parts();
        let (q, left) = nat::div::div_left(am.slice(), bm.slice());
        let order = if left { beyond } else { core::cmp::Ordering::Equal };
        Some((BigInt::from_parts(an != bn, q), order))
    }

    /// Floor `(quotient, remainder)`, or `None` for a zero divisor.
    pub fn checked_div_rem_floor(&self, b: &BigInt) -> Option<(BigInt, BigInt)> {
        let (q, r) = self.checked_div_rem_trunc(b)?;
        if !r.is_zero() && r.is_negative() != b.is_negative() {
            Some((q - BigInt::ONE, r + b))
        } else {
            Some((q, r))
        }
    }

    /// Euclidean `(quotient, remainder)` with `0 ≤ remainder < |b|`, or `None` for a zero divisor.
    pub fn checked_div_rem_euclid(&self, b: &BigInt) -> Option<(BigInt, BigInt)> {
        let (q, r) = self.checked_div_rem_trunc(b)?;
        if r.is_negative() {
            if b.is_negative() {
                Some((q + BigInt::ONE, r - b))
            } else {
                Some((q - BigInt::ONE, r + b))
            }
        } else {
            Some((q, r))
        }
    }

    /// Truncated `(quotient, remainder)`. Panics on a zero divisor.
    pub fn div_rem_trunc(&self, b: &BigInt) -> (BigInt, BigInt) {
        self.checked_div_rem_trunc(b).expect("division by zero")
    }

    /// Floor `(quotient, remainder)`. Panics on a zero divisor.
    pub fn div_rem_floor(&self, b: &BigInt) -> (BigInt, BigInt) {
        self.checked_div_rem_floor(b).expect("division by zero")
    }

    /// Euclidean `(quotient, remainder)`. Panics on a zero divisor.
    pub fn div_rem_euclid(&self, b: &BigInt) -> (BigInt, BigInt) {
        self.checked_div_rem_euclid(b).expect("division by zero")
    }

    /// The Euclidean remainder `self mod b` in `[0, |b|)`, or `None` for a zero divisor.
    pub fn checked_rem_euclid(&self, b: &BigInt) -> Option<BigInt> {
        self.checked_div_rem_euclid(b).map(|(_, r)| r)
    }

    /// The exact quotient `self / b`; `None` when `b` is zero or does not divide `self`.
    pub fn div_exact(&self, b: &BigInt) -> Option<BigInt> {
        let (q, r) = self.checked_div_rem_trunc(b)?;
        if r.is_zero() { Some(q) } else { None }
    }

    /// `self mod m` in `[0, m)` for a single word `m > 0` (the residue used by multi-modular methods).
    pub fn rem_euclid_u64(&self, m: u64) -> Option<u64> {
        if m == 0 {
            return None;
        }
        let (neg, mag) = self.parts();
        let r = rem_mag_u64(mag.slice(), m);
        Some(if neg && r != 0 { m - r } else { r })
    }

    pub(crate) fn div_trunc_ref(&self, b: &BigInt) -> BigInt {
        self.div_rem_trunc(b).0
    }

    pub(crate) fn rem_trunc_ref(&self, b: &BigInt) -> BigInt {
        self.div_rem_trunc(b).1
    }
}

/// `|a| mod m` for a 64-bit `m > 0`: by a one-digit reciprocal when `m` fits a digit, otherwise by long division.
fn rem_mag_u64(a: &[Limb], m: u64) -> u64 {
    if let Some(d) = crate::limb::fits_digit(m) {
        return crate::limb::to_u64(nat::div::LimbDivisor::new(d).rem(a));
    }
    let (digits, len) = crate::repr::u64_digits(m);
    let (_, r) = nat::div::div_rem(a, &digits[..len]);
    crate::repr::mag_u64(&r).unwrap_or(0)
}
