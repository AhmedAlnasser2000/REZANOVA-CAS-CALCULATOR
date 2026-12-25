// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Conversions from and to every integer type and bytes in every order (BIGINT9 part B).

use alloc::vec::Vec;
use core::fmt;

use crate::radix::ParseBigIntError;
use crate::repr::{BigInt, Repr};

/// The integer does not fit the type it was to be converted to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TryFromBigIntError;

impl fmt::Display for TryFromBigIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the integer is out of range for the type")
    }
}

impl core::error::Error for TryFromBigIntError {}
impl core::error::Error for ParseBigIntError {}

macro_rules! from_through {
    ($($t:ty as $wide:ty)*) => { $(
        impl From<$t> for BigInt {
            fn from(v: $t) -> Self {
                BigInt::from(v as $wide)
            }
        }
    )* };
}

from_through!(u8 as i64 i8 as i64 u16 as i64 i16 as i64 isize as i64 usize as u64 bool as i64);

macro_rules! try_into_type {
    ($($t:ty: $to:ident)*) => { $(
        impl TryFrom<&BigInt> for $t {
            type Error = TryFromBigIntError;
            fn try_from(v: &BigInt) -> Result<$t, TryFromBigIntError> {
                v.$to().and_then(|w| <$t>::try_from(w).ok()).ok_or(TryFromBigIntError)
            }
        }
        impl TryFrom<BigInt> for $t {
            type Error = TryFromBigIntError;
            fn try_from(v: BigInt) -> Result<$t, TryFromBigIntError> {
                <$t>::try_from(&v)
            }
        }
    )* };
}

try_into_type! {
    u8: to_i64 i8: to_i64 u16: to_i64 i16: to_i64 u32: to_i64 i32: to_i64 i64: to_i64 isize: to_i64
    u64: to_u64 usize: to_u64 u128: to_u128 i128: to_i128
}

impl BigInt {
    /// Builds a value from a sign and a magnitude in bytes, the highest first.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from_be_bytes(true, &[1, 0]), BigInt::from(-256));
    /// ```
    pub fn from_be_bytes(negative: bool, bytes: &[u8]) -> BigInt {
        BigInt::from_le_bytes(negative, &reversed(bytes))
    }

    /// The sign and the magnitude in bytes, the highest first, without zero bytes on top (empty for 0).
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(-256).to_be_bytes(), (true, vec![1, 0]));
    /// ```
    pub fn to_be_bytes(&self) -> (bool, Vec<u8>) {
        let (negative, mut bytes) = self.to_le_bytes();
        bytes.reverse();
        (negative, bytes)
    }

    /// Reads two's complement, the lowest byte first: the top bit of the last byte is the sign. No bytes are 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from_signed_le_bytes(&(-300_i16).to_le_bytes()), BigInt::from(-300));
    /// ```
    pub fn from_signed_le_bytes(bytes: &[u8]) -> BigInt {
        let negative = bytes.last().is_some_and(|&top| top >= 0x80);
        if !negative {
            return BigInt::from_le_bytes(false, bytes);
        }
        // −x − 1 has every bit the other way round.
        let turned: Vec<u8> = bytes.iter().map(|b| !b).collect();
        -(BigInt::from_le_bytes(false, &turned) + BigInt::ONE)
    }

    /// Two's complement in as few bytes as hold the value and its sign, the lowest first; one zero byte for 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(255).to_signed_le_bytes(), [0xff, 0]);
    /// assert_eq!(BigInt::from(-1).to_signed_le_bytes(), [0xff]);
    /// ```
    pub fn to_signed_le_bytes(&self) -> Vec<u8> {
        let negative = self.is_negative();
        let mut bytes = if negative {
            let (_, mut b) = (-self - BigInt::ONE).to_le_bytes();
            for x in &mut b {
                *x = !*x;
            }
            b
        } else {
            self.to_le_bytes().1
        };
        // The top bit must show the sign.
        if bytes.last().is_none_or(|&top| (top >= 0x80) != negative) {
            bytes.push(if negative { 0xff } else { 0 });
        }
        bytes
    }

    /// Reads two's complement, the highest byte first: the top bit of the first byte is the sign. No bytes are 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from_signed_be_bytes(&(-300_i16).to_be_bytes()), BigInt::from(-300));
    /// ```
    pub fn from_signed_be_bytes(bytes: &[u8]) -> BigInt {
        BigInt::from_signed_le_bytes(&reversed(bytes))
    }

    /// Two's complement in as few bytes as hold the value and its sign, the highest first; one zero byte for 0.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(255).to_signed_be_bytes(), [0, 0xff]);
    /// ```
    pub fn to_signed_be_bytes(&self) -> Vec<u8> {
        let mut bytes = self.to_signed_le_bytes();
        bytes.reverse();
        bytes
    }

    /// Gives back memory that the number does not need. A number that was calculated in place may hold more than its
    /// value takes, and never gives it back by itself.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// let mut x = BigInt::ONE.shl(100_000);
    /// x -= &BigInt::ONE.shl(99_999);
    /// x.shrink_to_fit();
    /// assert_eq!(x, BigInt::ONE.shl(99_999));
    /// ```
    pub fn shrink_to_fit(&mut self) {
        if let Repr::Large { mag, .. } = &mut self.0 {
            mag.shrink_to_fit();
        }
    }
}

fn reversed(bytes: &[u8]) -> Vec<u8> {
    bytes.iter().rev().copied().collect()
}
