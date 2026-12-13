// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Conversion to and from IEEE 754 binary64, built bit by bit with integer arithmetic only.
//!
//! `to_f64` rounds to nearest with ties to even and overflows to ±∞, exactly like JavaScript's `Number(bigint)`.
//! `from_f64` accepts only finite integral values and converts them exactly. No floating-point operation is
//! performed, so the platform's rounding modes can never affect a result.

use crate::nat;
use crate::repr::BigInt;
use crate::round::{Round, magnitude_rounds_up};

const MANTISSA_BITS: u64 = 52;
const EXP_BIAS: u64 = 1023;
const SIGN: u64 = 1 << 63;
const INF_BITS: u64 = 0x7FF0_0000_0000_0000;

impl BigInt {
    /// The nearest `f64` (ties to even); ±∞ beyond the largest finite value. Zero gives `+0.0`.
    pub fn to_f64(&self) -> f64 {
        let (neg, mag) = self.parts();
        let mag = mag.slice();
        let len = nat::bit_len(mag);
        if len == 0 {
            return 0.0;
        }
        let sign = if neg { SIGN } else { 0 };
        // 53 significant bits: the leading 53 bits of |self|, rounded.
        let (mut m, mut top) = if len <= 53 {
            (crate::repr::mag_u64(mag).unwrap_or(0) << (53 - len), len - 1)
        } else {
            let shift = len - 53;
            let kept = crate::repr::mag_u64(&nat::shift::shr(mag, shift)).unwrap_or(0);
            let half = nat::bit(mag, shift - 1);
            let sticky = shift >= 2 && nat::shift::low_bits_nonzero(mag, shift - 1);
            let round_up = half && (sticky || kept & 1 == 1);
            (kept + u64::from(round_up), len - 1)
        };
        if m == 1 << 53 {
            m >>= 1;
            top += 1;
        }
        if top > EXP_BIAS {
            return f64::from_bits(sign | INF_BITS);
        }
        let exp = (top + EXP_BIAS) << MANTISSA_BITS;
        f64::from_bits(sign | exp | (m & ((1 << MANTISSA_BITS) - 1)))
    }

    /// The exact integer value of a finite, integral `f64`; `None` for NaN, ±∞ and non-integral values.
    /// Both zeros give 0.
    pub fn from_f64(x: f64) -> Option<BigInt> {
        let bits = x.to_bits();
        let neg = bits & SIGN != 0;
        let exp_field = (bits >> MANTISSA_BITS) & 0x7FF;
        let frac = bits & ((1 << MANTISSA_BITS) - 1);
        if exp_field == 0x7FF {
            return None;
        }
        if exp_field == 0 {
            // Zero or subnormal: only zero is integral.
            return if frac == 0 { Some(BigInt::ZERO) } else { None };
        }
        let m = frac | (1 << MANTISSA_BITS);
        let e = exp_field as i64 - EXP_BIAS as i64 - MANTISSA_BITS as i64;
        let magnitude = if e >= 0 {
            BigInt::from(m).shl(e as u64)
        } else {
            let drop = (-e) as u64;
            if drop > MANTISSA_BITS || m & ((1 << drop) - 1) != 0 {
                return None;
            }
            BigInt::from(m >> drop)
        };
        Some(if neg { -magnitude } else { magnitude })
    }
}

/// The largest finite `f64`'s bits.
const MAX_FINITE_BITS: u64 = 0x7FEF_FFFF_FFFF_FFFF;

impl BigInt {
    /// The `f64` next to `(|self| + δ)·2^exp2`, with the sign of `self`, in direction `dir` (W0A-9 BIGINT4):
    /// δ = 0 when `sticky` is false; 0 < δ < 1 when it is true (the true magnitude lies strictly between
    /// `|self|·2^exp2` and `(|self| + 1)·2^exp2`). Rounded once, with integer operations only; subnormal results,
    /// overflow (`Down` of a positive value stops at the largest finite double, `Up` goes to +∞, mirrored for
    /// negative values) and underflow follow `dir`. Zero results keep the sign of `self`; zero itself gives `+0.0`.
    ///
    /// `None` only when `sticky` is set and `self` is too short to decide the rounding: `self = 0`, or the value is
    /// below 2^1024 and `self` has fewer bits than the result can hold there (53, or fewer for a subnormal result),
    /// or exactly that many with `Nearest`.
    ///
    /// To convert a fraction n/d, take `s = max(0, 55 + bitlen(d) − bitlen(n))`, `q = ⌊|n|·2^s / |d|⌋` with the sign
    /// of n/d, and call `q.to_f64_scaled(−s, remainder ≠ 0, dir)`: never `None`. Charge `cost::float`.
    pub fn to_f64_scaled(&self, exp2: i64, sticky: bool, dir: Round) -> Option<f64> {
        let (neg, mag) = self.parts();
        let mag = mag.slice();
        let len = nat::bit_len(mag);
        if len == 0 {
            return if sticky { None } else { Some(0.0) };
        }
        let sign = if neg { SIGN } else { 0 };
        let l = i128::from(len);
        let top = l - 1 + i128::from(exp2);
        if top >= 1024 {
            // At least 2^1024: past every finite double, so only the direction decides.
            let away = magnitude_rounds_up(dir, neg, true, true, true);
            return Some(f64::from_bits(sign | if away { INF_BITS } else { MAX_FINITE_BITS }));
        }
        // Bits the result can hold at this magnitude (≤ 0 far below the smallest subnormal).
        let precision = if top >= -1022 { 53 } else { top + 1075 };
        if sticky && (l < precision || (l == precision && dir == Round::Nearest)) {
            return None;
        }
        let drop = l - precision;
        let (kept, half, rest) = if drop <= 0 {
            // Exact (or, with `sticky`, decided by `sticky` alone): fewer bits than the precision, padded.
            let m = crate::repr::mag_u64(mag).unwrap_or(0);
            (m << (-drop) as u32, false, sticky)
        } else if drop > l {
            (0, false, true)
        } else {
            let d = drop as u64;
            let kept = crate::repr::mag_u64(&nat::shift::shr(mag, d)).unwrap_or(0);
            let half = nat::bit(mag, d - 1);
            let rest = sticky || (d >= 2 && nat::shift::low_bits_nonzero(mag, d - 1));
            (kept, half, rest)
        };
        let mut m = kept + u64::from(magnitude_rounds_up(dir, neg, half, rest, kept & 1 == 1));
        if top < -1022 {
            // Subnormal: `m` counts units of 2^−1074, and a carry to 2^52 is the smallest normal's encoding.
            return Some(f64::from_bits(sign | m));
        }
        let mut exp = top;
        if m == 1 << 53 {
            m >>= 1;
            exp += 1;
        }
        if exp > 1023 {
            return Some(f64::from_bits(sign | INF_BITS));
        }
        let biased = (exp + EXP_BIAS as i128) as u64;
        Some(f64::from_bits(
            sign | (biased << MANTISSA_BITS) | (m & ((1 << MANTISSA_BITS) - 1)),
        ))
    }

    /// The `f64` next to `self` in direction `dir`; `to_f64_round(Round::Nearest)` equals [`BigInt::to_f64`].
    /// Charge `cost::float`.
    pub fn to_f64_round(&self, dir: Round) -> f64 {
        self.to_f64_scaled(0, false, dir)
            .expect("an integer without a sticky bit always converts")
    }
}
