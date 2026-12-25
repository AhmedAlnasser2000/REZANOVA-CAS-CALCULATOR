// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The one rounding function of the crate (gate N2; `docs/architecture/numerics/n2-spec.md` §2), and the exact numbers it
//! rounds: a sum, a product or a quotient that has not been rounded yet.
//!
//! **A number of p bits** is one whose shortest form has at most p bits. Rounding goes to the nearest one, and in a tie
//! to the one with an even last place; or up or down in size.
//!
//! **A tail:** what lies below every digit that can decide a rounding is replaced by one more bit. That is why adding
//! numbers 2^(10^12) apart costs no more than adding close ones, and why a quotient needs only p + 2 bits.

use rezanova_bigint::BigInt;

use crate::cost::{self, Cost};
use crate::dyadic::{Dyadic, EXP_LIMIT, MAX_BITS, shortest, signed_sum};
use crate::meter::Refusal;

/// The highest precision in bits: half of [`MAX_BITS`].
pub const MAX_PRECISION: u64 = MAX_BITS / 2;

/// Rounded operations keep the exponents this far away from [`EXP_LIMIT`], so that no step in between can leave it.
const MARGIN: i64 = 1 << 30;

/// Where a number between two neighbours goes.
#[derive(Clone, Copy)]
#[expect(dead_code, reason = "the bounds of log2 round up and down (N2, part 2)")]
pub(crate) enum Way {
    /// To the nearest one; in a tie to the even one.
    Near,
    /// To the larger one in size.
    Up,
    /// To the smaller one in size.
    Down,
}

/// An exact number `mant · 2^exp` that is still to be rounded. It need not be in the shortest form.
pub(crate) struct Exact {
    pub(crate) mant: BigInt,
    pub(crate) exp: i64,
}

/// Whether an exponent is far enough from the limit for a rounded operation.
pub(crate) fn in_range(exp: i64) -> bool {
    exp > MARGIN - EXP_LIMIT && exp < EXP_LIMIT - MARGIN
}

/// Whether numbers can have this precision.
#[allow(clippy::manual_range_contains, reason = "the proof tool cannot read `contains`")]
pub(crate) fn is_precision(precision: u64) -> bool {
    precision >= 2 && precision <= MAX_PRECISION
}

/// Of the two even neighbours of an odd number the upper one, or, in a tie, the one that 4 divides. An even number stays.
fn to_even(half: BigInt, tie: bool) -> BigInt {
    if !half.is_odd() {
        return half;
    }
    let up = &half + &BigInt::ONE;
    if !tie {
        return up;
    }
    match up.trailing_zeros() {
        Some(1) => &half - &BigInt::ONE,
        _ => up,
    }
}

/// `mant · 2^exp` rounded to `precision` bits, and whether nothing was lost.
pub(crate) fn round(mant: &BigInt, exp: i64, precision: u64, way: Way) -> (Dyadic, bool) {
    let bits = mant.bit_len();
    let zeros = match mant.trailing_zeros() {
        None => return (Dyadic::ZERO, true),
        Some(zeros) => zeros,
    };
    if bits - zeros <= precision {
        return (shortest(mant.clone(), exp), true);
    }
    // At least one bit that is set gets lost.
    let drop = bits - precision;
    let positive = mant.signum() > 0;
    let (kept, moved) = match way {
        // One bit more than is kept. The rest below it cannot be 0, except in a tie.
        Way::Near => (to_even(mant.shr_floor(drop - 1), zeros == drop - 1), drop - 1),
        Way::Up => (away(mant.shr_floor(drop), positive), drop),
        Way::Down => (away(mant.shr_floor(drop), !positive), drop),
    };
    (shortest(kept, exp + moved as i64), false)
}

/// The integer nearest to `mant / 2^shift`, and the even one in a tie; `mant` is odd and `shift` is not 0.
pub(crate) fn to_integer(mant: &BigInt, shift: u64) -> BigInt {
    to_even(mant.shr_floor(shift - 1), shift == 1).shr_floor(1)
}

/// The floor of a number that is no integer, or its ceiling.
fn away(floor: BigInt, ceiling: bool) -> BigInt {
    if ceiling { &floor + &BigInt::ONE } else { floor }
}

/// The position just above the highest bit of a number that is not 0.
pub(crate) fn top(x: &Exact) -> i64 {
    x.exp + x.mant.bit_len() as i64
}

/// Whether the smaller of two numbers lies below every digit that can decide a rounding: `top` and `exp` belong to the
/// larger one, `low` is the smaller one's top.
fn is_far(top: i64, exp: i64, low: i64, precision: u64) -> bool {
    let decides = top - precision as i64 - 2;
    low <= if exp <= decides { exp } else { decides }
}

/// Whether a number is 0 or far enough from the limit.
fn is_central(x: &Dyadic) -> bool {
    if x.is_zero() { true } else { in_range(x.top()) }
}

/// The length in bits of [`sum`], at most; 0 when both numbers are 0.
///
/// # Errors
/// `Range` when the sum would be too long, or an exponent is too near the limit.
pub(crate) fn sum_bits(a: &Dyadic, b: &Dyadic, precision: u64) -> Result<u64, Refusal> {
    if !is_central(a) {
        return Err(Refusal::Range);
    }
    if !is_central(b) {
        return Err(Refusal::Range);
    }
    let span = if a.is_zero() {
        b.mantissa().bit_len()
    } else if b.is_zero() {
        a.mantissa().bit_len()
    } else if a.top() >= b.top() {
        span(a, b, precision)
    } else {
        span(b, a, precision)
    };
    if span > MAX_BITS {
        return Err(Refusal::Range);
    }
    Ok(span)
}

/// The length of the sum of two numbers that are not 0; `high` has the higher top, or the same.
fn span(high: &Dyadic, low: &Dyadic, precision: u64) -> u64 {
    if is_far(high.top(), high.exponent(), low.top(), precision) {
        let bits = high.mantissa().bit_len();
        return if bits >= precision + 2 { bits + 2 } else { precision + 4 };
    }
    let bottom = if high.exponent() <= low.exponent() {
        high.exponent()
    } else {
        low.exponent()
    };
    // The two tops are close here, so the difference is small.
    (high.top() - bottom) as u64 + 1
}

/// `a − b` or `a + b`, or a number that rounds like it to `precision` bits, in every way. The caller has checked
/// [`sum_bits`].
pub(crate) fn sum(a: &Dyadic, b: &Dyadic, minus: bool, precision: u64) -> Exact {
    if b.is_zero() {
        return exact(a, false);
    }
    if a.is_zero() {
        return exact(b, minus);
    }
    if a.top() >= b.top() {
        if is_far(a.top(), a.exponent(), b.top(), precision) {
            with_tail(a, false, (b.signum() > 0) != minus, precision)
        } else {
            aligned(a, b, minus)
        }
    } else if is_far(b.top(), b.exponent(), a.top(), precision) {
        with_tail(b, minus, a.signum() > 0, precision)
    } else {
        aligned(a, b, minus)
    }
}

/// `a − b` or `a + b`, exactly.
fn aligned(a: &Dyadic, b: &Dyadic, minus: bool) -> Exact {
    if a.exponent() == b.exponent() {
        Exact {
            mant: signed_sum(a.mantissa(), b.mantissa(), minus),
            exp: a.exponent(),
        }
    } else if a.exponent() > b.exponent() {
        let long = a.mantissa().shl((a.exponent() - b.exponent()) as u64);
        Exact {
            mant: signed_sum(&long, b.mantissa(), minus),
            exp: b.exponent(),
        }
    } else {
        let long = b.mantissa().shl((b.exponent() - a.exponent()) as u64);
        Exact {
            mant: signed_sum(a.mantissa(), &long, minus),
            exp: a.exponent(),
        }
    }
}

/// The number itself or its negative.
pub(crate) fn exact(x: &Dyadic, minus: bool) -> Exact {
    Exact {
        mant: if minus { -x.mantissa() } else { x.mantissa().clone() },
        exp: x.exponent(),
    }
}

/// `x`, or its negative, and a tiny positive or negative number: at least `precision + 2` bits, then one more bit for it.
fn with_tail(x: &Dyadic, minus: bool, tail_is_positive: bool, precision: u64) -> Exact {
    let bits = x.mantissa().bit_len();
    let wanted = precision + 2;
    let shift = 1 + wanted.saturating_sub(bits);
    let long = x.mantissa().shl(shift);
    let long = if minus { -&long } else { long };
    Exact {
        mant: signed_sum(&long, &BigInt::ONE, !tail_is_positive),
        exp: x.exponent() - shift as i64,
    }
}

/// The exact product.
pub(crate) fn product(a: &Dyadic, b: &Dyadic) -> Exact {
    if a.is_zero() || b.is_zero() {
        return Exact {
            mant: BigInt::ZERO,
            exp: 0,
        };
    }
    Exact {
        mant: a.mantissa() * b.mantissa(),
        exp: a.exponent() + b.exponent(),
    }
}

/// How far the numerator is shifted, so that the quotient of the mantissas has at least `precision + 2` bits.
pub(crate) fn quotient_shift(num: u64, den: u64, precision: u64) -> u64 {
    let wanted = den + precision + 2;
    wanted.saturating_sub(num)
}

/// A number that rounds like `a / b` to `precision` bits, in every way; `b` is not 0. With a remainder, one more bit
/// stands for it.
pub(crate) fn quotient(a: &Dyadic, b: &Dyadic, precision: u64) -> Exact {
    if a.is_zero() {
        return Exact {
            mant: BigInt::ZERO,
            exp: 0,
        };
    }
    let shift = quotient_shift(a.mantissa().bit_len(), b.mantissa().bit_len(), precision);
    let num = a.mantissa().shl(shift);
    let exp = a.exponent() - b.exponent() - shift as i64;
    match num.checked_div_rem_trunc(b.mantissa()) {
        Some((mant, rest)) if rest.is_zero() => Exact { mant, exp },
        Some((mant, _)) => Exact {
            mant: signed_sum(&mant.shl(1), &BigInt::ONE, mant.signum() < 0),
            exp: exp - 1,
        },
        // Not reached: `b` is not 0.
        None => Exact {
            mant: BigInt::ZERO,
            exp: 0,
        },
    }
}

/// The cost of adding two numbers and rounding the sum.
///
/// # Errors
/// `Range`: the precision, the length of the sum or an exponent.
pub(crate) fn sum_cost(a: &Dyadic, b: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
    if !is_precision(precision) {
        return Err(Refusal::Range);
    }
    let bits = sum_bits(a, b, precision)?;
    Ok(cost::plus(cost::sum(bits), cost::rounding(bits)))
}

/// The cost of a product and its rounding.
///
/// # Errors
/// `Range`: the precision, the length of the product or an exponent.
pub(crate) fn product_cost(a: &Dyadic, b: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
    if !is_precision(precision) {
        return Err(Refusal::Range);
    }
    let (m, n) = (a.mantissa().bit_len(), b.mantissa().bit_len());
    if m + n > MAX_BITS {
        return Err(Refusal::Range);
    }
    // The exponent of 0 is 0, so a product with it is always in range.
    let fits = if m == 0 || n == 0 {
        true
    } else {
        in_range(a.exponent() + b.exponent())
    };
    if !fits {
        return Err(Refusal::Range);
    }
    Ok(cost::plus(cost::product(m, n), cost::rounding(m + n)))
}

/// The cost of a quotient and its rounding.
///
/// # Errors
/// `Range`: the precision, the length of the shifted numerator or an exponent. `ZeroDivisor` for `b` = 0.
pub(crate) fn quotient_cost(a: &Dyadic, b: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
    if !is_precision(precision) {
        return Err(Refusal::Range);
    }
    let (m, n) = (a.mantissa().bit_len(), b.mantissa().bit_len());
    if n == 0 {
        return Err(Refusal::ZeroDivisor);
    }
    let long = m + quotient_shift(m, n, precision);
    if long > MAX_BITS {
        return Err(Refusal::Range);
    }
    let fits = if m == 0 {
        true
    } else {
        in_range(a.exponent() - b.exponent())
    };
    if !fits {
        return Err(Refusal::Range);
    }
    Ok(cost::plus(cost::exact_division(long, n), cost::rounding(precision + 3)))
}

/// The cost of rounding a number.
///
/// # Errors
/// `Range`: the precision or the exponent.
pub(crate) fn round_cost(x: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
    if !is_precision(precision) {
        return Err(Refusal::Range);
    }
    if !is_central(x) {
        return Err(Refusal::Range);
    }
    Ok(cost::plus(cost::fixed(), cost::rounding(x.mantissa().bit_len())))
}
