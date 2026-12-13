// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decimal text, read and written exactly (K1 specification G2; the tape carries numbers as decimal text, §1).

use alloc::string::String;
use core::fmt;

use rezanova_bigint::BigInt;

use super::Rational;

/// The largest power of ten, in either direction, that decimal text may name with its exponent: `1e100000` is read
/// and `1e100001` is refused. A limit on the document, not on work: reading stays exact below it, and a typed number
/// cannot ask for an unbounded amount of memory.
pub const MAX_DECIMAL_EXPONENT: u32 = 100_000;

/// Why decimal text was not read. Nothing is guessed or dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DecimalError {
    /// No digits where the number, its fraction or its exponent needs them; the byte index where they were expected.
    MissingDigits(usize),
    /// A character that is not part of a decimal number, at this byte index.
    InvalidCharacter(usize),
    /// The exponent names a power of ten beyond [`MAX_DECIMAL_EXPONENT`].
    ExponentTooLarge,
}

impl fmt::Display for DecimalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DecimalError::MissingDigits(i) => write!(f, "digits expected at byte {i}"),
            DecimalError::InvalidCharacter(i) => write!(f, "not part of a decimal number, at byte {i}"),
            DecimalError::ExponentTooLarge => write!(f, "the exponent is beyond 10^{MAX_DECIMAL_EXPONENT}"),
        }
    }
}

/// The end of the run of ASCII digits that starts at `from`.
fn digits_end(bytes: &[u8], from: usize) -> usize {
    let mut i = from;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    i
}

/// The whole number written by ASCII digits (possibly none: zero).
fn whole(digits: &str) -> BigInt {
    if digits.is_empty() {
        BigInt::ZERO
    } else {
        BigInt::from_str_decimal(digits).unwrap_or(BigInt::ZERO)
    }
}

/// 10ⁿ.
fn ten_to(n: u64) -> BigInt {
    BigInt::from(10u32).pow(n)
}

impl Rational {
    /// Reads `[+|-] digits [. digits] [e|E [+|-] digits]` exactly: `0.1` is one tenth, not the double next to it.
    ///
    /// Digits are required before the point, after a point, and after an exponent mark. No spaces, no digit
    /// separators, no other bases, no `inf` or `nan`. `-0` is zero, and zero is read whatever its exponent. A value
    /// whose leading digit stands beyond 10^±[`MAX_DECIMAL_EXPONENT`] is refused.
    pub fn from_decimal(text: &str) -> Result<Rational, DecimalError> {
        let bytes = text.as_bytes();
        let (negative, start) = match bytes.first() {
            Some(b'-') => (true, 1),
            Some(b'+') => (false, 1),
            _ => (false, 0),
        };
        let int_end = digits_end(bytes, start);
        if int_end == start {
            return Err(DecimalError::MissingDigits(start));
        }
        let mut at = int_end;
        let (frac_start, frac_end) = if bytes.get(at) == Some(&b'.') {
            let end = digits_end(bytes, at + 1);
            if end == at + 1 {
                return Err(DecimalError::MissingDigits(at + 1));
            }
            let range = (at + 1, end);
            at = end;
            range
        } else {
            (at, at)
        };
        let mut exponent: i64 = 0;
        if matches!(bytes.get(at), Some(b'e' | b'E')) {
            let (exp_negative, exp_start) = match bytes.get(at + 1) {
                Some(b'-') => (true, at + 2),
                Some(b'+') => (false, at + 2),
                _ => (false, at + 1),
            };
            let exp_end = digits_end(bytes, exp_start);
            if exp_end == exp_start {
                return Err(DecimalError::MissingDigits(exp_start));
            }
            // Saturating: a long run of digits cannot overflow, and the limit below then refuses it.
            let mut magnitude: i64 = 0;
            for &digit in &bytes[exp_start..exp_end] {
                magnitude = magnitude.saturating_mul(10).saturating_add(i64::from(digit - b'0'));
            }
            exponent = if exp_negative { -magnitude } else { magnitude };
            at = exp_end;
        }
        if at != bytes.len() {
            return Err(DecimalError::InvalidCharacter(at));
        }

        // digits·10^(exponent − fraction length), as one whole number over or times a power of ten.
        let fraction_len = (frac_end - frac_start) as i64;
        let mut digits = String::with_capacity(int_end - start + (frac_end - frac_start));
        digits.push_str(&text[start..int_end]);
        digits.push_str(&text[frac_start..frac_end]);
        let mantissa = whole(&digits);
        if mantissa.is_zero() {
            return Ok(Rational::zero());
        }
        let mantissa = if negative { -mantissa } else { mantissa };
        let power = exponent.saturating_sub(fraction_len);
        // The value's own decimal exponent: the power of ten of its leading digit.
        let leading = power.saturating_add(digits.trim_start_matches('0').len() as i64 - 1);
        if leading.unsigned_abs() > u64::from(MAX_DECIMAL_EXPONENT) {
            return Err(DecimalError::ExponentTooLarge);
        }
        Ok(if power >= 0 {
            Rational::from_integer(&mantissa * &ten_to(power as u64))
        } else {
            Rational::new(mantissa, ten_to(power.unsigned_abs())).unwrap_or_default()
        })
    }

    /// The value as exact decimal text (`-12.5`, `0.001`, `300`), or `None` when its decimal expansion does not end
    /// (the denominator has a prime factor other than 2 and 5). Reading the text back gives the same value.
    pub fn to_decimal(&self) -> Option<String> {
        // den = 2^a·5^b: scale by 10^max(a, b) to a whole number, then place the point.
        let twos = self.den.trailing_zeros().unwrap_or(0);
        let mut rest = self.den.shr_floor(twos);
        let five = BigInt::from(5u32);
        let mut fives: u64 = 0;
        while !rest.is_one() {
            let (q, r) = rest.checked_div_rem_trunc(&five)?;
            if !r.is_zero() {
                return None;
            }
            rest = q;
            fives += 1;
        }
        let places = twos.max(fives);
        // num·10^places / den = num·2^(places − a)·5^(places − b), a whole number.
        let scaled = &self.num.abs() * &(&BigInt::ONE.shl(places - twos) * &five.pow(places - fives));
        let digits = scaled.to_string_decimal();
        let places = places as usize;
        let mut out = String::with_capacity(digits.len() + places + 3);
        if self.is_negative() {
            out.push('-');
        }
        if places == 0 {
            out.push_str(&digits);
        } else if digits.len() > places {
            out.push_str(&digits[..digits.len() - places]);
            out.push('.');
            out.push_str(&digits[digits.len() - places..]);
        } else {
            out.push_str("0.");
            for _ in digits.len()..places {
                out.push('0');
            }
            out.push_str(&digits);
        }
        Some(out)
    }
}
