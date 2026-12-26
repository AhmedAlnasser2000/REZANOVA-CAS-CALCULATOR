// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Error bounds of 30 bits (gate N2; `docs/architecture/numerics/n2-spec.md` §3).
//!
//! A [`Radius`] is 0, or k·2^f with 2^29 ≤ k < 2^30. Every operation gives the smallest such number that is not below the
//! exact result, so a bound stays a bound. For divisors there is also the largest one that is not above.

use core::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::dyadic::{Dyadic, shortest};
use crate::meter::Refusal;
use crate::round::in_range;

/// The bits of a radius.
const BITS: u32 = 30;

/// A size of 30 bits: 0, or k·2^f with 2^29 ≤ k < 2^30.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius {
    exp: i64,
    mant: u32,
}

/// The smallest radius not below `mant · 2^exp`.
fn from_word(mant: u64, exp: i64) -> Radius {
    if mant == 0 {
        return Radius::ZERO;
    }
    let bits = 64 - mant.leading_zeros();
    if bits <= BITS {
        let shift = BITS - bits;
        return Radius {
            exp: exp - shift as i64,
            mant: (mant << shift) as u32,
        };
    }
    let drop = bits - BITS;
    let kept = mant >> drop;
    let lost = kept << drop != mant;
    let exp = exp + drop as i64;
    if !lost {
        return Radius { exp, mant: kept as u32 };
    }
    if kept + 1 == 1 << BITS {
        Radius {
            exp: exp + 1,
            mant: 1 << (BITS - 1),
        }
    } else {
        Radius {
            exp,
            mant: (kept + 1) as u32,
        }
    }
}

impl Radius {
    /// Zero.
    pub const ZERO: Radius = Radius { exp: 0, mant: 0 };

    /// The smallest radius that is not below `|x|`.
    ///
    /// # Errors
    /// `Range` when the exponent of `x` is too near the limit.
    pub fn not_below(x: &Dyadic) -> Result<Radius, Refusal> {
        if !x.is_zero() && !in_range(x.top()) {
            return Err(Refusal::Range);
        }
        Ok(above(x))
    }

    /// The mantissa: 0, or from 2^29 to 2^30 − 1.
    pub fn mantissa(&self) -> u32 {
        self.mant
    }

    /// The exponent; 0 for zero.
    pub fn exponent(&self) -> i64 {
        self.exp
    }

    /// Whether the radius is zero.
    pub fn is_zero(&self) -> bool {
        self.mant == 0
    }

    /// The same number as an exact one.
    pub fn to_dyadic(&self) -> Dyadic {
        shortest(BigInt::from(self.mant as i64), self.exp)
    }

    /// `self + other`, rounded up.
    pub(crate) fn add_up(self, other: Radius) -> Radius {
        if self.mant == 0 {
            return other;
        }
        if other.mant == 0 {
            return self;
        }
        let (high, low) = if self.exp >= other.exp {
            (self, other)
        } else {
            (other, self)
        };
        let gap = high.exp - low.exp;
        // The low one as a multiple of the high one's unit, rounded up.
        let part = if gap > BITS as i64 {
            1
        } else {
            ((u64::from(low.mant) - 1) >> gap as u32) + 1
        };
        from_word(u64::from(high.mant) + part, high.exp)
    }

    /// `self · other`, rounded up.
    pub(crate) fn mul_up(self, other: Radius) -> Radius {
        from_word(u64::from(self.mant) * u64::from(other.mant), self.exp + other.exp)
    }

    /// The position just above the highest bit; meaningless for 0.
    pub(crate) fn top(self) -> i64 {
        self.exp + BITS as i64
    }

    /// `self · other` in units of 2^unit, rounded up to a whole number: at least 1 unless one of them is 0. The caller has
    /// chosen the unit so that this has at most 35 bits.
    pub(crate) fn units(self, other: Radius, unit: i64) -> u64 {
        if self.mant == 0 || other.mant == 0 {
            return 0;
        }
        // Two tiny radii may have a sum below every `i64`; it is far below the unit all the same.
        let exp = self.exp.saturating_add(other.exp);
        if exp < unit - 63 {
            return 1;
        }
        let product = u64::from(self.mant) * u64::from(other.mant);
        ((product - 1) >> (unit - exp) as u32) + 1
    }

    /// `units` · 2^unit, rounded up.
    pub(crate) fn from_units(units: u64, unit: i64) -> Radius {
        from_word(units, unit)
    }

    /// `self / other`, rounded up; `other` is not 0.
    pub(crate) fn div_up(self, other: Radius) -> Radius {
        if self.mant == 0 || other.mant == 0 {
            return Radius::ZERO;
        }
        // The quotient has 33 or 34 bits; a remainder counts as one more unit.
        let num = u64::from(self.mant) << 33;
        let den = u64::from(other.mant);
        let quotient = num / den;
        let quotient = if quotient * den == num { quotient } else { quotient + 1 };
        from_word(quotient, self.exp - other.exp - 33)
    }

    /// `self · 2^k`.
    pub(crate) fn mul_pow2(self, k: i64) -> Radius {
        if self.mant == 0 {
            return self;
        }
        Radius {
            exp: self.exp + k,
            mant: self.mant,
        }
    }

    /// Which of the two is larger.
    pub fn compare(&self, other: &Radius) -> Ordering {
        if self.mant == 0 || other.mant == 0 || self.exp == other.exp {
            return self.mant.cmp(&other.mant);
        }
        self.exp.cmp(&other.exp)
    }
}

/// The size of `mant · 2^exp` in 30 bits, rounded up or down, and whether nothing was lost. No new number is made.
pub(crate) fn size(mant: &BigInt, exp: i64, up: bool) -> (Radius, bool) {
    let (top, below) = mant.top_bits();
    if top == 0 {
        return (Radius::ZERO, true);
    }
    let kept = top >> (64 - BITS);
    let exp = exp + mant.bit_len() as i64 - BITS as i64;
    // Something is lost if one of the other 34 bits is set, or one below them.
    if below || top << BITS != 0 {
        let word = if up { kept + 1 } else { kept };
        return (from_word(word, exp), false);
    }
    (from_word(kept, exp), true)
}

/// The size of an exact number, rounded up.
pub(crate) fn above(x: &Dyadic) -> Radius {
    size(x.mantissa(), x.exponent(), true).0
}

/// The bound of the rounding error of a number with this top: half a unit of its last kept place; 0 if nothing was lost.
pub(crate) fn error(top: i64, precision: u64, exact: bool) -> Radius {
    if exact {
        Radius::ZERO
    } else {
        Radius {
            exp: top - precision as i64 - 1 - (BITS - 1) as i64,
            mant: 1 << (BITS - 1),
        }
    }
}
