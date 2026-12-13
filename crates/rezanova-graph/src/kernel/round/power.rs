// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whole powers with both bounds exact.
//!
//! Write `|x| = m · 2^e` with `m` odd, so that `|x|^n = m^n · 2^(e·n)`.
//!
//! - `m = 1`: the result is a power of two, known at once.
//! - `n > 0` and `n · (bitlen(m) − 1) < P`: `m^n` has fewer than `2P` bits and is formed exactly.
//! - Every other case has a result that is **not** a value of the format: for `n > 0`, `m^n ≥ 2^(n·(bitlen(m)−1))`
//!   is an odd number of more than `P` bits; for `n < 0`, `1/m^|n|` with `m ≥ 3` is not a whole number over a power
//!   of two. Its two bounds are therefore neighbours, and they are found from an enclosure of the result by whole
//!   numbers over powers of two, made narrower until its two ends round to neighbours.
//!
//! **Termination.** The result is not a value of the format, so it has a positive distance to the nearest one, and
//! an enclosure narrower than that distance ends the loop. No bound on how narrow it must become is proved, and the
//! work has no limit. Each end of the first enclosure is within about `2^-(P+30)` of the result, relatively, so a
//! second round needs a result that close to a value of the format.

use core::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::base::Rational;

use super::arith::mul;
use super::format::{Bounds, Format, Parts, negate, one, pred, succ, zero};
use super::sum::{divide_two_by_one, wide};

/// The values of the format around the positive number `m · 2^e`, or around a number above it by less than one unit
/// of `m` when `more` is set: the largest not above it and the smallest not below it. `m` is not zero.
pub(super) fn enclose<F: Format>(m: u128, e: i128, more: bool) -> (F, F) {
    // The number lies in [2^top, 2^(top+1)).
    let top = i128::from(127 - m.leading_zeros()) + e;
    if top > i128::from(F::EMAX) {
        return (pred(F::infinity(false)), F::infinity(false));
    }
    // The last place of the result: P places below the leading one, or the last place of the subnormals.
    let q = (top - i128::from(F::P - 1)).max(i128::from(F::QMIN));
    let (kept, inexact) = if q <= e {
        ((m << (e - q)) as u64, more)
    } else if q - e >= 128 {
        (0, true)
    } else {
        let dropped = (q - e) as u32;
        ((m >> dropped) as u64, more || m & ((1 << dropped) - 1) != 0)
    };
    let below = F::from_parts(Parts {
        neg: false,
        m: kept,
        q: q as i32,
    });
    (below, if inexact { succ(below) } else { below })
}

/// The bounds of a result from the bounds of its magnitude and its sign.
pub(super) fn signed<F: Format>(neg: bool, (below, above): (F, F)) -> Bounds<F> {
    if neg {
        Bounds {
            lo: negate(above),
            hi: negate(below),
        }
    } else {
        Bounds { lo: below, hi: above }
    }
}

/// A positive whole number over a power of two: `m · 2^e`.
struct Dyadic {
    m: BigInt,
    e: i128,
}

impl Dyadic {
    /// `m · 2^e` kept to `precision` leading bits: not above it, or with `up` not below it.
    fn cut(m: BigInt, e: i128, precision: u64, up: bool) -> Dyadic {
        let extra = m.bit_len().saturating_sub(precision);
        if extra == 0 {
            return Dyadic { m, e };
        }
        let kept = m.shr_floor(extra);
        Dyadic {
            m: if up { kept + BigInt::ONE } else { kept },
            e: e + i128::from(extra),
        }
    }

    /// A number not above `1 / self`, or with `up` not below it, with more than `precision` bits.
    fn reciprocal(&self, precision: u64, up: bool) -> Dyadic {
        let k = self.m.bit_len() + precision;
        let (quotient, _) = BigInt::ONE.shl(k).div_rem_floor(&self.m);
        Dyadic {
            m: if up { quotient + BigInt::ONE } else { quotient },
            e: -i128::from(k) - self.e,
        }
    }

    /// The values of the format around `self · 2^scale`.
    fn enclose<F: Format>(&self, scale: i128) -> (F, F) {
        self.enclose_above(scale, false)
    }

    /// The values of the format around `self · 2^scale`, or around a number above it by less than one unit of
    /// `self.m` when `more` is set.
    fn enclose_above<F: Format>(&self, scale: i128, more: bool) -> (F, F) {
        let extra = self.m.bit_len().saturating_sub(128);
        let top = self.m.shr_floor(extra).to_u128().expect("at most 128 bits are left");
        let more = more || self.m.trailing_zeros().is_some_and(|zeros| zeros < extra);
        enclose(top, self.e + scale + i128::from(extra), more)
    }

    /// The product of two such numbers, exactly.
    fn times(&self, other: &Dyadic) -> Dyadic {
        Dyadic {
            m: &self.m * &other.m,
            e: self.e + other.e,
        }
    }
}

/// A lower and an upper bound of `m^count`, each kept to `precision` leading bits after every multiplication.
fn power_bounds(m: u64, count: u64, precision: u64) -> (Dyadic, Dyadic) {
    power_bounds_of(&BigInt::from(m), count, precision)
}

/// [`power_bounds`] for a base of any length; `count` is not zero.
fn power_bounds_of(base: &BigInt, count: u64, precision: u64) -> (Dyadic, Dyadic) {
    let mut low = Dyadic { m: base.clone(), e: 0 };
    let mut high = Dyadic { m: base.clone(), e: 0 };
    for bit in (0..63 - count.leading_zeros()).rev() {
        low = Dyadic::cut(low.m.square(), 2 * low.e, precision, false);
        high = Dyadic::cut(high.m.square(), 2 * high.e, precision, true);
        if (count >> bit) & 1 == 1 {
            low = Dyadic::cut(&low.m * base, low.e, precision, false);
            high = Dyadic::cut(&high.m * base, high.e, precision, true);
        }
    }
    (low, high)
}

/// A positive number `m · 2^e` whose whole number fits one machine word: an end of an enclosure of a power, in the
/// first round (K1 specification G10).
#[derive(Clone, Copy)]
struct Word {
    m: u64,
    e: i128,
}

impl Word {
    /// `m · 2^e` kept to 64 leading bits: not above it, or with `up` not below it.
    fn cut(m: u128, e: i128, up: bool) -> Word {
        let extra = (128 - m.leading_zeros()).saturating_sub(64);
        if extra == 0 {
            return Word { m: m as u64, e };
        }
        let kept = (m >> extra) as u64;
        match (up, kept.checked_add(1)) {
            (false, _) => Word {
                m: kept,
                e: e + i128::from(extra),
            },
            (true, Some(above)) => Word {
                m: above,
                e: e + i128::from(extra),
            },
            // One above the largest word is a power of two.
            (true, None) => Word {
                m: 1 << 63,
                e: e + i128::from(extra) + 1,
            },
        }
    }

    fn times(self, other: Word, up: bool) -> Word {
        Word::cut(wide(self.m, other.m), self.e + other.e, up)
    }

    /// A number not above `1 / self`, or with `up` not below it.
    fn reciprocal(self, up: bool) -> Word {
        // With `d = m · 2^s` the word whose leading bit is at the top: `1/m = (2^127 / d) · 2^(s − 127)`.
        let s = self.m.leading_zeros();
        let d = self.m << s;
        let e = i128::from(s) - 127 - self.e;
        if d == 1 << 63 {
            // A power of two: its reciprocal is one, exactly.
            return Word { m: 1 << 63, e: e + 1 };
        }
        let (quotient, _) = divide_two_by_one(1 << 63, 0, d);
        // The division is never exact here: `d` has an odd factor above one, and the dividend is a power of two.
        Word::cut(u128::from(quotient) + u128::from(up), e, up)
    }
}

/// The values of the format around `m^count · 2^scale` for an odd `m` above one, or around its reciprocal for
/// `inverse`, where one round with ends of 64 bits finds them: the two ends of the enclosure round to neighbours.
/// The power is not a value of the format, so those neighbours are its bounds. `None` where the enclosure is too
/// wide for that: the caller then goes on with longer ends.
fn power_in_words<F: Format>(m: u64, count: u64, inverse: bool, scale: i128) -> Option<(F, F)> {
    let base = Word { m, e: 0 };
    let (mut low, mut high) = (base, base);
    for bit in (0..63 - count.leading_zeros()).rev() {
        (low, high) = (low.times(low, false), high.times(high, true));
        if (count >> bit) & 1 == 1 {
            (low, high) = (low.times(base, false), high.times(base, true));
        }
    }
    if inverse {
        (low, high) = (high.reciprocal(false), low.reciprocal(true));
    }
    let below = enclose::<F>(u128::from(low.m), low.e + scale, false).0;
    let above = enclose::<F>(u128::from(high.m), high.e + scale, false).1;
    (succ(below).partial_cmp(&above) == Some(Ordering::Equal)).then_some((below, above))
}

/// Both bounds of `x^n` for a whole `n`. `x^0` is 1 for every `x`, zero included; `None` for zero to a negative
/// power.
pub fn pown<F: Format>(x: F, n: i64) -> Option<Bounds<F>> {
    // Each multiplication loses less than one part in 2^(precision−1), and a squaring doubles what was lost before
    // it, so after the power n each end is within about n·2^(2−precision) of the result, relatively: 2^-(P+30) here.
    pown_from(
        x,
        n,
        u64::from(F::P) + u64::from(64 - n.unsigned_abs().leading_zeros()) + 32,
    )
}

/// [`pown`] with the number of bits its first enclosure keeps, at least 1. The result is the same for every such
/// number; it decides only how much work is done.
pub fn pown_from<F: Format>(x: F, n: i64, first_precision: u64) -> Option<Bounds<F>> {
    let px = x.parts().expect("the base of a power is finite");
    if n == 0 {
        return Some(Bounds::exact(one()));
    }
    if px.m == 0 {
        return if n > 0 { Some(Bounds::exact(zero())) } else { None };
    }
    if n == 1 {
        return Some(Bounds::exact(x));
    }
    if n == 2 {
        return Some(mul(x, x));
    }
    let neg = px.neg && n % 2 != 0;
    let count = n.unsigned_abs();
    // |x| = m · 2^e with m odd, so |x|^n = m^n · 2^scale.
    let twos = px.m.trailing_zeros();
    let m = px.m >> twos;
    let e = i128::from(px.q) + i128::from(twos);
    let scale = e * i128::from(n);
    if m == 1 {
        return Some(signed(neg, enclose(1, scale, false)));
    }
    // |x| lies strictly between 2^floor and 2^(floor+1), so |x|^n lies strictly between these two powers of two.
    let width = 64 - m.leading_zeros();
    let floor = e + i128::from(width) - 1;
    let (a, b) = (floor * i128::from(n), (floor + 1) * i128::from(n));
    if a.min(b) > i128::from(F::EMAX) {
        return Some(signed(neg, (pred(F::infinity(false)), F::infinity(false))));
    }
    if a.max(b) <= i128::from(F::QMIN) {
        return Some(signed(neg, (zero(), succ(zero()))));
    }
    if n > 0 && u128::from(count) * u128::from(width - 1) < u128::from(F::P) {
        // m^n < 2^(n·width) ≤ 2^(2n·(width−1)) < 2^(2P).
        let power = (0..count).fold(1u128, |power, _| power * u128::from(m));
        return Some(signed(neg, enclose(power, scale, false)));
    }
    // The result is not a value of the format (module documentation): its bounds are neighbours. One round in
    // machine words finds them nearly always; the rounds with longer ends below find them in every case.
    if let Some(found) = power_in_words(m, count, n < 0, scale) {
        return Some(signed(neg, found));
    }
    let mut precision = first_precision.max(1);
    loop {
        let (low, high) = power_bounds(m, count, precision);
        let (low, high) = if n < 0 {
            (high.reciprocal(precision, false), low.reciprocal(precision, true))
        } else {
            (low, high)
        };
        let (below, above) = (low.enclose::<F>(scale).0, high.enclose::<F>(scale).1);
        if succ(below).partial_cmp(&above) == Some(Ordering::Equal) {
            return Some(signed(neg, (below, above)));
        }
        precision *= 2;
    }
}

/// A whole number as an odd number times a power of two: the odd number and the exponent. The number is not zero.
fn odd_part(value: &BigInt) -> (BigInt, u64) {
    let twos = value.trailing_zeros().expect("the number is not zero");
    (value.shr_floor(twos), twos)
}

/// Both bounds of `c^n` for a fraction `c` and a whole `n` (K1 specification G8): the power of an exact number that
/// is too long to be formed. `c^0` is 1; `None` for zero to a negative power.
///
/// Write `|c|^n = (t/b)^|n|` with `t/b` the fraction or its reciprocal, and take the powers of two out of `t` and
/// `b`: `|c|^n = (s/d)^|n| · 2^scale` with `s` and `d` odd.
///
/// - Out of the format's range by the lengths of `s` and `d` alone: answered at once.
/// - `d = 1` and `s^|n|` short: formed exactly.
/// - Otherwise the result is **not** a value of the format: for `d ≥ 3` it is not a whole number over a power of
///   two, and for `d = 1` its odd part `s^|n|` has more than 127 bits. Its bounds are neighbours, found from
///   outward bounds of `s^|n|` and of `d^|n|` that are made narrower until the two ends round to neighbours.
///
/// **Termination, with a bound.** The result is `U/V` in lowest terms with `U = s^|n|` and `V = d^|n|`, each times
/// a power of two. Its distance from a value `k·2^e` of the format is a fraction that is not zero, with a
/// denominator that divides `d^|n|` times a power of two: at least `1/(d^|n|·2^max(t, −e))` for `e < 0`, where `2^t`
/// is the power of two in `V`, and at least `1/V` otherwise. Relative to the result that is at least
/// `2^-(|n|·log2(d) + P + 2)` or `2^-(|n|·log2(s) + 2)` in the first case and `1/U`, at least
/// `2^-(|n|·log2(d) + EMAX + 2)`, in the second. An enclosure narrower than that decides, so a precision of about
/// `|n|·log2(max(s, d)) + EMAX + 4` bits always does. In practice the first round decides.
pub fn pown_rational<F: Format>(c: &Rational, n: i64) -> Option<Bounds<F>> {
    if n == 0 {
        return Some(Bounds::exact(one()));
    }
    if c.is_zero() {
        return if n > 0 { Some(Bounds::exact(zero())) } else { None };
    }
    let neg = c.is_negative() && n % 2 != 0;
    let count = n.unsigned_abs();
    let magnitude = c.abs();
    let (top, bottom) = if n > 0 {
        (magnitude.numerator(), magnitude.denominator())
    } else {
        (magnitude.denominator(), magnitude.numerator())
    };
    let ((s, top_twos), (d, bottom_twos)) = (odd_part(top), odd_part(bottom));
    let scale = (i128::from(top_twos) - i128::from(bottom_twos)) * i128::from(count);
    if s.is_one() && d.is_one() {
        return Some(signed(neg, enclose(1, scale, false)));
    }
    // s/d lies strictly between 2^(ls − ld − 1) and 2^(ls − ld + 1), where ls and ld are the lengths of s and d.
    let (ls, ld) = (i128::from(s.bit_len()), i128::from(d.bit_len()));
    let count_wide = i128::from(count);
    if count_wide * (ls - ld - 1) + scale > i128::from(F::EMAX) {
        return Some(signed(neg, (pred(F::infinity(false)), F::infinity(false))));
    }
    if count_wide * (ls - ld + 1) + scale <= i128::from(F::QMIN) {
        return Some(signed(neg, (zero(), succ(zero()))));
    }
    if d.is_one() && count_wide * ls <= 127 {
        let power = s.pow(count).to_u128().expect("at most 127 bits");
        return Some(signed(neg, enclose(power, scale, false)));
    }
    let mut precision = u64::from(F::P) + u64::from(64 - count.leading_zeros()) + 32;
    loop {
        let (low, high) = power_bounds_of(&s, count, precision);
        let (low, high) = if d.is_one() {
            (low, high)
        } else {
            let (d_low, d_high) = power_bounds_of(&d, count, precision);
            (
                low.times(&d_high.reciprocal(precision, false)),
                high.times(&d_low.reciprocal(precision, true)),
            )
        };
        let (below, above) = (low.enclose::<F>(scale).0, high.enclose::<F>(scale).1);
        if succ(below).partial_cmp(&above) == Some(Ordering::Equal) {
            return Some(signed(neg, (below, above)));
        }
        precision *= 2;
    }
}

/// Both bounds of `√c` for a fraction `c` that is not negative (K1 specification G8).
///
/// `⌊√(u/v)·2^k⌋` is the whole square root of `⌊u·4^k/v⌋`, for every whole `k`; `k` is taken so that this whole
/// number has two bits more than the format keeps, and not finer than the format's smallest step. The root is exact
/// only when the division and the whole square root both come out even.
pub fn sqrt_rational<F: Format>(c: &Rational) -> Bounds<F> {
    assert!(!c.is_negative(), "the root of a negative number has no value");
    if c.is_zero() {
        return Bounds::exact(zero());
    }
    let (u, v) = (c.numerator(), c.denominator());
    // u/v has about (lu − lv) bits before the point, its root half of that.
    let length = i128::from(u.bit_len()) - i128::from(v.bit_len());
    let wanted = (2 * i128::from(F::P) + 6 - length).div_euclid(2);
    let k = wanted.clamp(0, -i128::from(F::QMIN)) as u64;
    let (scaled, rest) = u.shl(2 * k).div_rem_floor(v);
    let root = scaled.isqrt().expect("the operand is not negative");
    let inexact = !rest.is_zero() || &root * &root != scaled;
    if root.is_zero() {
        // Above zero and below the format's smallest step.
        return Bounds {
            lo: zero(),
            hi: succ(zero()),
        };
    }
    let (below, above) = Dyadic { m: root, e: 0 }.enclose_above::<F>(-i128::from(k), inexact);
    Bounds { lo: below, hi: above }
}
