// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Text in every base from 2 to 36 (BIGINT9 part B). A power of two takes its digits straight from the bits; every other
//! base goes by chunks of as many digits as fit one machine digit, with the divide and conquer of `radix_dc` for long
//! numbers. So the time grows like a multiplication's in every base, never with the square of the length.

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;

use crate::limb::{LIMB_BITS, Limb};
use crate::nat;
use crate::radix::ParseBigIntError;
use crate::radix_dc::{choose_in, choose_out, from_chunks_of, to_chunks_of};
use crate::repr::BigInt;

const LOWER: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const UPPER: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

fn check(radix: u32) {
    assert!((2..=36).contains(&radix), "a base from 2 to 36, not {radix}");
}

/// The most digits of the base that fit one machine digit, and the base to that power.
fn chunk_of(radix: Limb) -> (usize, Limb) {
    let (mut digits, mut base) = (1, radix);
    while let Some(next) = base.checked_mul(radix) {
        digits += 1;
        base = next;
    }
    (digits, base)
}

/// The digits of a magnitude, `"0"` for zero.
fn write(mag: &[Limb], radix: u32, names: &[u8; 36]) -> String {
    if mag.is_empty() {
        return String::from("0");
    }
    // Lowest digit first, turned round at the end.
    let mut out: Vec<u8> = Vec::new();
    if radix.is_power_of_two() {
        let per = u64::from(radix.trailing_zeros());
        let count = nat::bit_len(mag).div_ceil(per);
        out.reserve(count as usize);
        for i in 0..count {
            let mut d = 0;
            for k in (0..per).rev() {
                d = 2 * d + usize::from(nat::bit(mag, i * per + k));
            }
            out.push(names[d]);
        }
    } else {
        let radix = radix as Limb;
        let (digits, base) = chunk_of(radix);
        let chunks = to_chunks_of(mag, choose_out(mag.len()), base);
        out.reserve(chunks.len() * digits);
        for (i, &chunk) in chunks.iter().enumerate() {
            let mut x = chunk;
            // Every chunk but the highest has all its digits, zeros included.
            for _ in 0..digits {
                if x == 0 && i + 1 == chunks.len() {
                    break;
                }
                out.push(names[(x % radix) as usize]);
                x /= radix;
            }
        }
    }
    out.iter().rev().map(|&b| char::from(b)).collect()
}

/// The magnitude of digits given highest first, each below the base.
fn read(digits: &[u8], radix: u32) -> Vec<Limb> {
    if radix.is_power_of_two() {
        let per = radix.trailing_zeros();
        let mut mag = Vec::with_capacity(digits.len() * per as usize / LIMB_BITS as usize + 1);
        let (mut limb, mut filled) = (0 as Limb, 0);
        for &d in digits.iter().rev() {
            limb |= Limb::from(d) << filled;
            filled += per;
            if filled >= LIMB_BITS {
                mag.push(limb);
                filled -= LIMB_BITS;
                // What of the digit did not fit; nothing when it ended with the limb.
                limb = Limb::from(d) >> (per - filled);
            }
        }
        mag.push(limb);
        mag
    } else {
        let radix = radix as Limb;
        let (per, base) = chunk_of(radix);
        let first = digits.len() % per;
        let value = |c: &[u8]| c.iter().fold(0 as Limb, |v, &d| v * radix + Limb::from(d));
        let mut chunks = Vec::with_capacity(digits.len() / per + 1);
        if first > 0 {
            chunks.push(value(&digits[..first]));
        }
        chunks.extend(digits[first..].chunks(per).map(value));
        from_chunks_of(&chunks, choose_in(chunks.len()), base)
    }
}

impl BigInt {
    /// The value in a base from 2 to 36, with lowercase letters and a leading `-` for a negative value.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from(-255).to_string_radix(16), "-ff");
    /// ```
    ///
    /// # Panics
    /// When `radix` is not from 2 to 36.
    pub fn to_string_radix(&self, radix: u32) -> String {
        check(radix);
        if radix == 10 {
            return self.to_string_decimal();
        }
        let (negative, mag) = self.parts();
        let digits = write(mag.slice(), radix, LOWER);
        if negative { alloc::format!("-{digits}") } else { digits }
    }

    /// Reads `[+|-]digits` in a base from 2 to 36, with letters of either case. Spaces, underscores and prefixes such as
    /// `0x` are not allowed; zeros in front are.
    ///
    /// ```
    /// use rezanova_bigint::BigInt;
    /// assert_eq!(BigInt::from_str_radix("-Ff", 16), Ok(BigInt::from(-255)));
    /// ```
    ///
    /// # Errors
    /// Without a digit, or with a character that is no digit of the base.
    ///
    /// # Panics
    /// When `radix` is not from 2 to 36.
    pub fn from_str_radix(s: &str, radix: u32) -> Result<BigInt, ParseBigIntError> {
        check(radix);
        let (negative, digits) = match s.as_bytes() {
            [b'-', rest @ ..] => (true, rest),
            [b'+', rest @ ..] => (false, rest),
            all => (false, all),
        };
        if digits.is_empty() {
            return Err(ParseBigIntError::Empty);
        }
        let start = s.len() - digits.len();
        let mut values = Vec::with_capacity(digits.len());
        for (i, &b) in digits.iter().enumerate() {
            match char::from(b).to_digit(radix) {
                Some(d) => values.push(d as u8),
                None => return Err(ParseBigIntError::InvalidDigit(start + i)),
            }
        }
        Ok(BigInt::from_parts(negative, read(&values, radix)))
    }
}

macro_rules! in_base {
    ($($trait:ident $radix:literal $prefix:literal $names:ident)*) => { $(
        /// With a minus sign for a negative value, and every flag as for Rust's own numbers.
        impl fmt::$trait for BigInt {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                let (negative, mag) = self.parts();
                f.pad_integral(!negative, $prefix, &write(mag.slice(), $radix, $names))
            }
        }
    )* };
}

in_base! {
    Binary 2 "0b" LOWER
    Octal 8 "0o" LOWER
    LowerHex 16 "0x" LOWER
    UpperHex 16 "0x" UPPER
}
