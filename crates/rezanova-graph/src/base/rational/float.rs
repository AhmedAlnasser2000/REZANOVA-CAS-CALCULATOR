// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Doubles: read exactly, and written with one rounding in a stated direction (K1 specification G2). Only integer
//! operations decide a result; no float arithmetic is used.

use rezanova_bigint::{BigInt, Round};

use super::Rational;

const FRACTION_BITS: u32 = 52;
const FRACTION_MASK: u64 = (1 << FRACTION_BITS) - 1;
const EXPONENT_MASK: u64 = 0x7FF;
/// The power of two of a subnormal's last bit, and of a normal's last bit at the smallest exponent.
const MIN_POWER: i64 = -1074;
/// Bits of the quotient kept before the one rounding: two more than a double holds, so the rounding is decided by
/// the quotient and one sticky bit.
const QUOTIENT_BITS: u64 = 55;

impl Rational {
    /// The exact value of a finite double (every finite double is a whole number times a power of two), or `None`
    /// for an infinity or a NaN. Both zeros give zero.
    pub fn from_f64(x: f64) -> Option<Rational> {
        let bits = x.to_bits();
        let negative = bits >> 63 == 1;
        let exponent = (bits >> FRACTION_BITS) & EXPONENT_MASK;
        let fraction = bits & FRACTION_MASK;
        if exponent == EXPONENT_MASK {
            return None;
        }
        // value = significand·2^power
        let (significand, power) = if exponent == 0 {
            (fraction, MIN_POWER)
        } else {
            (fraction | (1 << FRACTION_BITS), exponent as i64 + MIN_POWER - 1)
        };
        if significand == 0 {
            return Some(Rational::zero());
        }
        let m = if negative {
            -BigInt::from(significand)
        } else {
            BigInt::from(significand)
        };
        Some(if power >= 0 {
            Rational::from_integer(m.shl(power as u64))
        } else {
            // Cancel the twos by hand: the significand has at most 52 of them.
            let twos = u64::from(significand.trailing_zeros()).min(power.unsigned_abs());
            Rational {
                num: m.shr_floor(twos),
                den: BigInt::ONE.shl(power.unsigned_abs() - twos),
            }
        })
    }

    /// The double next to the value in direction `dir`, rounded once: `Down` is the largest double not above the
    /// value, `Up` the smallest not below it, `TowardZero` the one of the two nearer zero, `Nearest` the nearer of
    /// the two with ties to even. A value beyond the largest finite double goes to that double or to the infinity,
    /// as `dir` says; a value nearer zero than the smallest subnormal goes to it or to a zero. Zero gives `+0.0`; a
    /// negative value that rounds to zero gives `-0.0`.
    pub fn to_f64(&self, dir: Round) -> f64 {
        if self.is_zero() {
            return 0.0;
        }
        // A quotient of at least 55 bits, and whether anything is left under it (K1 specification G2).
        let shift = (QUOTIENT_BITS + self.den.bit_len()).saturating_sub(self.num.bit_len());
        let scaled = self.num.abs().shl(shift);
        let (quotient, remainder) = scaled
            .checked_div_rem_trunc(&self.den)
            .unwrap_or((BigInt::ZERO, BigInt::ZERO));
        let signed = if self.is_negative() { -quotient } else { quotient };
        // Never `None`: the quotient has at least 55 bits (the big integers' contract for this recipe).
        signed
            .to_f64_scaled(-(shift as i64), !remainder.is_zero(), dir)
            .unwrap_or(f64::NAN)
    }
}
