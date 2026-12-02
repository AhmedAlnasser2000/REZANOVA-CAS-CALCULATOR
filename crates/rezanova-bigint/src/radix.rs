//! Decimal text: printing by repeated division by a power of ten that fits one digit, and parsing by repeated
//! multiply-and-add (the simple quadratic methods; divide-and-conquer conversion is step 2).

use alloc::string::String;
use alloc::vec::Vec;
use core::fmt;
use core::str::FromStr;

use crate::limb::Limb;
use crate::nat;
use crate::repr::BigInt;

/// Decimal digits per chunk: the largest `k` with `10^k` below the digit base.
const CHUNK_DIGITS: usize = if crate::limb::LIMB_BITS == 64 { 19 } else { 9 };

const fn chunk_base() -> Limb {
    let mut p: Limb = 1;
    let mut i = 0;
    while i < CHUNK_DIGITS {
        p *= 10;
        i += 1;
    }
    p
}

const CHUNK_BASE: Limb = chunk_base();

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
        let mut mag: Vec<Limb> = Vec::new();
        let first = match digits.len() % CHUNK_DIGITS {
            0 => CHUNK_DIGITS,
            r => r,
        };
        let mut pos = 0;
        let mut len = first;
        while pos < digits.len() {
            let mut chunk: Limb = 0;
            let mut scale: Limb = 1;
            for &b in &digits[pos..pos + len] {
                chunk = chunk * 10 + Limb::from(b - b'0');
                scale *= 10;
            }
            let shifted = if mag.is_empty() {
                Vec::new()
            } else {
                nat::mul::mul_limb(&mag, scale)
            };
            mag = nat::add::add_limb(&shifted, chunk);
            pos += len;
            len = CHUNK_DIGITS;
        }
        Ok(BigInt::from_parts(neg, mag))
    }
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
        let divisor = nat::div::LimbDivisor::new(CHUNK_BASE);
        let mut chunks: Vec<Limb> = Vec::new();
        let mut rest = mag.slice().to_vec();
        while !rest.is_empty() {
            let (q, r) = divisor.div_rem(&rest);
            chunks.push(r);
            rest = q;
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
        f.pad_integral(!neg, "", &s)
    }
}
