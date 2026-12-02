//! Conversion to and from IEEE 754 binary64, built bit by bit with integer arithmetic only.
//!
//! `to_f64` rounds to nearest with ties to even and overflows to ±∞, exactly like JavaScript's `Number(bigint)`.
//! `from_f64` accepts only finite integral values and converts them exactly. No floating-point operation is
//! performed, so the platform's rounding modes can never affect a result.

use crate::nat;
use crate::repr::BigInt;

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
