// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal text: parsing and printing in chunks of one digit's worth of decimal digits, by the word-at-a-time loops
//! for short values and by divide and conquer above a measured length (`radix_dc`, W0A-3 BIGINT2 part 2b).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

use crate::limb::Limb;
use crate::radix_dc::{CHUNK_DIGITS, ConvTier, choose_in, choose_out, from_chunks, to_chunks};
use crate::repr::BigInt;

/// Why decimal text could not be read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseBigIntError {
    /// No digits (an empty string or a lone sign).
    Empty,
    /// A character other than an ASCII digit, at this byte index (an optional leading `+` or `-` is allowed).
    InvalidDigit(usize),
}

impl fmt::Display for ParseBigIntError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseBigIntError::Empty => f.write_str("no digits"),
            ParseBigIntError::InvalidDigit(i) => write!(f, "invalid decimal digit at byte {i}"),
        }
    }
}

impl FromStr for BigInt {
    type Err = ParseBigIntError;

    /// Reads `[+|-]digits` with no spaces, underscores or other bases; leading zeros are allowed and `-0` is 0.
    fn from_str(s: &str) -> Result<BigInt, ParseBigIntError> {
        let bytes = s.as_bytes();
        let (neg, start) = match bytes.first() {
            Some(b'-') => (true, 1),
            Some(b'+') => (false, 1),
            _ => (false, 0),
        };
        let digits = &bytes[start..];
        if digits.is_empty() {
            return Err(ParseBigIntError::Empty);
        }
        if let Some(i) = digits.iter().position(|b| !b.is_ascii_digit()) {
            return Err(ParseBigIntError::InvalidDigit(start + i));
        }
        let chunks = read_chunks(digits);
        let mag = from_chunks(&chunks, choose_in(chunks.len()));
        Ok(BigInt::from_parts(neg, mag))
    }
}

/// The base-`10^CHUNK_DIGITS` chunks of an ASCII digit string, highest first (the first may hold fewer digits).
fn read_chunks(digits: &[u8]) -> Vec<Limb> {
    let first = match digits.len() % CHUNK_DIGITS {
        0 => CHUNK_DIGITS,
        r => r,
    };
    let mut chunks = Vec::with_capacity(digits.len().div_ceil(CHUNK_DIGITS));
    let mut pos = 0;
    let mut len = first;
    while pos < digits.len() {
        let chunk = digits[pos..pos + len]
            .iter()
            .fold(0 as Limb, |c, &b| c * 10 + Limb::from(b - b'0'));
        chunks.push(chunk);
        pos += len;
        len = CHUNK_DIGITS;
    }
    chunks
}

/// The decimal digits of a magnitude by the given tier (no sign; `"0"` for zero).
pub(crate) fn decimal_with(tier: ConvTier, mag: &[Limb]) -> String {
    let chunks = to_chunks(mag, tier);
    if chunks.is_empty() {
        return String::from("0");
    }
    let mut s = String::with_capacity(chunks.len() * CHUNK_DIGITS);
    let mut buf = [0u8; 20];
    for (i, &c) in chunks.iter().rev().enumerate() {
        let mut x = c;
        let mut k = buf.len();
        while x != 0 {
            k -= 1;
            buf[k] = b'0' + (x % 10) as u8;
            x /= 10;
        }
        if i > 0 {
            for _ in (buf.len() - k)..CHUNK_DIGITS {
                s.push('0');
            }
        }
        for &b in &buf[k..] {
            s.push(b as char);
        }
    }
    s
}

/// Reads unsigned decimal digits by the given tier (diagnostics and tests; see `tiers`).
pub(crate) fn parse_with(tier: ConvTier, digits: &str) -> Result<BigInt, ParseBigIntError> {
    let bytes = digits.as_bytes();
    if bytes.is_empty() {
        return Err(ParseBigIntError::Empty);
    }
    if let Some(i) = bytes.iter().position(|b| !b.is_ascii_digit()) {
        return Err(ParseBigIntError::InvalidDigit(i));
    }
    Ok(BigInt::from_parts(false, from_chunks(&read_chunks(bytes), tier)))
}

impl BigInt {
    /// Reads decimal text (see [`FromStr`]).
    pub fn from_str_decimal(s: &str) -> Result<BigInt, ParseBigIntError> {
        s.parse()
    }

    /// The value in decimal, with a leading `-` for negative values.
    pub fn to_string_decimal(&self) -> String {
        alloc::format!("{self}")
    }
}

impl fmt::Display for BigInt {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(v) = self.small() {
            return fmt::Display::fmt(&v, f);
        }
        let (neg, mag) = self.parts();
        let x = mag.slice();
        let s = decimal_with(choose_out(x.len()), x);
        f.pad_integral(!neg, "", &s)
    }
}
