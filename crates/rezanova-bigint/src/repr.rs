// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The integer type and its canonical representation.
//!
//! Every value that fits an `i64` is stored inline as `Small`; anything larger is `Large` with a sign and a
//! normalized magnitude (no zero digit at the top). The form is canonical, so structural equality is numeric
//! equality, and there is no negative zero.

use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::limb::{LIMB_BITS, Limb};
use crate::nat;

/// An arbitrary-precision signed integer.
#[derive(Clone, PartialEq, Eq)]
pub struct BigInt(pub(crate) Repr);

#[derive(Clone, PartialEq, Eq)]
pub(crate) enum Repr {
    Small(i64),
    Large { neg: bool, mag: Vec<Limb> },
}

/// A magnitude borrowed from a `BigInt`: inline digits for small values, a slice for large ones. A large magnitude is
/// never empty, so an empty `large` means the inline digits count.
pub(crate) struct Mag<'a> {
    inline: [Limb; 2],
    len: usize,
    large: &'a [Limb],
}

impl Mag<'_> {
    #[inline]
    pub(crate) fn slice(&self) -> &[Limb] {
        if self.large.is_empty() {
            &self.inline[..self.len]
        } else {
            self.large
        }
    }
}

/// The digits of a `u64`, little-endian, with their count.
#[inline]
pub(crate) fn u64_digits(m: u64) -> ([Limb; 2], usize) {
    let mut out: [Limb; 2] = [0; 2];
    let mut x = m;
    let mut len = 0;
    while x != 0 {
        out[len] = crate::limb::low_digit(x);
        // In two steps, because a shift by all 64 bits is not allowed.
        x = (x >> (LIMB_BITS / 2)) >> (LIMB_BITS / 2);
        len += 1;
    }
    (out, len)
}

/// `|v|`.
#[inline]
pub(crate) fn magnitude(v: i64) -> u64 {
    if v < 0 { 0u64.wrapping_sub(v as u64) } else { v as u64 }
}

/// The value of a magnitude of at most 64 bits.
#[inline]
pub(crate) fn mag_u64(mag: &[Limb]) -> Option<u64> {
    if nat::bit_len(mag) > 64 {
        return None;
    }
    let mut v: u64 = 0;
    for &d in mag.iter().rev() {
        v = ((v << (LIMB_BITS / 2)) << (LIMB_BITS / 2)) | crate::limb::to_u64(d);
    }
    Some(v)
}

impl BigInt {
    /// Zero.
    pub const ZERO: BigInt = BigInt(Repr::Small(0));
    /// One.
    pub const ONE: BigInt = BigInt(Repr::Small(1));

    /// Builds the canonical value `(−1)^neg · mag` from a magnitude that may have zero digits on top.
    pub(crate) fn from_parts(neg: bool, mut mag: Vec<Limb>) -> BigInt {
        nat::trim(&mut mag);
        if let Some(m) = mag_u64(&mag) {
            if m <= i64::MAX as u64 {
                let v = m as i64;
                return BigInt(Repr::Small(if neg { -v } else { v }));
            }
            if neg && m == 1u64 << 63 {
                return BigInt(Repr::Small(i64::MIN));
            }
        }
        BigInt(Repr::Large { neg, mag })
    }

    /// The sign (`true` for negative) and the magnitude.
    #[inline]
    pub(crate) fn parts(&self) -> (bool, Mag<'_>) {
        match &self.0 {
            Repr::Small(v) => {
                let (inline, len) = u64_digits(magnitude(*v));
                (
                    *v < 0,
                    Mag {
                        inline,
                        len,
                        large: &[],
                    },
                )
            }
            Repr::Large { neg, mag } => (
                *neg,
                Mag {
                    inline: [0; 2],
                    len: 0,
                    large: mag,
                },
            ),
        }
    }

    /// The inline value, when the integer fits an `i64`.
    #[inline]
    pub(crate) fn small(&self) -> Option<i64> {
        match self.0 {
            Repr::Small(v) => Some(v),
            Repr::Large { .. } => None,
        }
    }

    /// Whether the value is zero.
    pub fn is_zero(&self) -> bool {
        matches!(self.0, Repr::Small(0))
    }

    /// Whether the value is one.
    pub fn is_one(&self) -> bool {
        matches!(self.0, Repr::Small(1))
    }

    /// Whether the value is negative.
    pub fn is_negative(&self) -> bool {
        match &self.0 {
            Repr::Small(v) => *v < 0,
            Repr::Large { neg, .. } => *neg,
        }
    }

    /// Whether the value is positive.
    pub fn is_positive(&self) -> bool {
        !self.is_negative() && !self.is_zero()
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        if self.is_zero() {
            0
        } else if self.is_negative() {
            -1
        } else {
            1
        }
    }

    /// Whether the value is even.
    pub fn is_even(&self) -> bool {
        match &self.0 {
            Repr::Small(v) => *v & 1 == 0,
            Repr::Large { mag, .. } => mag[0] & 1 == 0,
        }
    }

    /// Whether the value is odd.
    pub fn is_odd(&self) -> bool {
        !self.is_even()
    }

    /// The number of bits of `|self|` (0 for zero).
    pub fn bit_len(&self) -> u64 {
        match &self.0 {
            Repr::Small(v) => u64::from(64 - magnitude(*v).leading_zeros()),
            Repr::Large { mag, .. } => nat::bit_len(mag),
        }
    }

    /// The number of trailing zero bits of `|self|`; `None` for zero.
    pub fn trailing_zeros(&self) -> Option<u64> {
        match &self.0 {
            Repr::Small(0) => None,
            Repr::Small(v) => {
                let m = magnitude(*v);
                // The lowest set bit alone, counted from the top.
                Some(u64::from(63 - (m & 0u64.wrapping_sub(m)).leading_zeros()))
            }
            Repr::Large { mag, .. } => Some(nat::trailing_zeros(mag)),
        }
    }

    /// `|self|`.
    pub fn abs(&self) -> BigInt {
        match &self.0 {
            Repr::Small(v) => match v.checked_abs() {
                Some(a) => BigInt(Repr::Small(a)),
                None => BigInt::from(1u64 << 63),
            },
            Repr::Large { mag, .. } => BigInt(Repr::Large {
                neg: false,
                mag: mag.clone(),
            }),
        }
    }

    /// The value as an `i64`, if it fits.
    pub fn to_i64(&self) -> Option<i64> {
        self.small()
    }

    /// The value as a `u64`, if it fits.
    pub fn to_u64(&self) -> Option<u64> {
        match &self.0 {
            Repr::Small(v) => u64::try_from(*v).ok(),
            Repr::Large { neg: false, mag } => mag_u64(mag),
            Repr::Large { neg: true, .. } => None,
        }
    }

    /// The value as an `i128`, if it fits.
    pub fn to_i128(&self) -> Option<i128> {
        let (neg, mag) = self.parts();
        let m = mag_u128(mag.slice())?;
        if neg {
            if m <= i128::MAX as u128 {
                Some(-(m as i128))
            } else if m == 1u128 << 127 {
                Some(i128::MIN)
            } else {
                None
            }
        } else {
            i128::try_from(m).ok()
        }
    }

    /// The value as a `u128`, if it fits.
    pub fn to_u128(&self) -> Option<u128> {
        let (neg, mag) = self.parts();
        if neg { None } else { mag_u128(mag.slice()) }
    }

    /// Builds a value from a sign and a little-endian magnitude in bytes (independent of the digit size).
    pub fn from_le_bytes(negative: bool, bytes: &[u8]) -> BigInt {
        let per = (LIMB_BITS / 8) as usize;
        let mut mag = Vec::with_capacity(bytes.len().div_ceil(per));
        for chunk in bytes.chunks(per) {
            let mut d: Limb = 0;
            for (k, &b) in chunk.iter().enumerate() {
                d |= Limb::from(b) << (8 * k);
            }
            mag.push(d);
        }
        BigInt::from_parts(negative, mag)
    }

    /// The sign and the little-endian magnitude in bytes, without zero bytes on top (empty for zero).
    pub fn to_le_bytes(&self) -> (bool, Vec<u8>) {
        let (neg, mag) = self.parts();
        let mut out = Vec::new();
        for &d in mag.slice() {
            for k in 0..(LIMB_BITS / 8) {
                out.push((d >> (8 * k)) as u8);
            }
        }
        while out.last() == Some(&0) {
            out.pop();
        }
        (neg, out)
    }
}

fn mag_u128(mag: &[Limb]) -> Option<u128> {
    if nat::bit_len(mag) > 128 {
        return None;
    }
    let mut v: u128 = 0;
    for &d in mag.iter().rev() {
        v = (v << LIMB_BITS) | d as u128;
    }
    Some(v)
}

impl From<i64> for BigInt {
    fn from(v: i64) -> Self {
        BigInt(Repr::Small(v))
    }
}

impl From<i32> for BigInt {
    fn from(v: i32) -> Self {
        BigInt(Repr::Small(i64::from(v)))
    }
}

impl From<u32> for BigInt {
    fn from(v: u32) -> Self {
        BigInt(Repr::Small(i64::from(v)))
    }
}

impl From<u64> for BigInt {
    fn from(v: u64) -> Self {
        // A comparison, not `i64::try_from`: the same for every `u64`, and the proof tool of `rezanova-numerics` knows it.
        if v <= i64::MAX as u64 {
            return BigInt(Repr::Small(v as i64));
        }
        let (d, len) = u64_digits(v);
        BigInt::from_parts(false, d[..len].to_vec())
    }
}

impl From<u128> for BigInt {
    fn from(v: u128) -> Self {
        let mut mag = Vec::new();
        let mut x = v;
        while x != 0 {
            mag.push(x as Limb);
            x >>= LIMB_BITS;
        }
        BigInt::from_parts(false, mag)
    }
}

impl From<i128> for BigInt {
    fn from(v: i128) -> Self {
        let b = BigInt::from(v.unsigned_abs());
        if v < 0 { -b } else { b }
    }
}

impl Default for BigInt {
    fn default() -> Self {
        BigInt::ZERO
    }
}

impl PartialOrd for BigInt {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for BigInt {
    fn cmp(&self, other: &Self) -> Ordering {
        if let (Some(a), Some(b)) = (self.small(), other.small()) {
            return a.cmp(&b);
        }
        let (an, am) = self.parts();
        let (bn, bm) = other.parts();
        match (an, bn) {
            (false, true) => Ordering::Greater,
            (true, false) => Ordering::Less,
            (false, false) => nat::cmp(am.slice(), bm.slice()),
            (true, true) => nat::cmp(bm.slice(), am.slice()),
        }
    }
}

impl core::fmt::Debug for BigInt {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::fmt::Display::fmt(self, f)
    }
}
