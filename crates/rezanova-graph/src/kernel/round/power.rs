// SPDX-License-Identifier: MIT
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

use super::arith::mul;
use super::format::{Bounds, Format, Parts, canonical, negate, pred, succ, zero};

/// The values of the format around the positive number `m · 2^e`, or around a number above it by less than one unit
/// of `m` when `more` is set: the largest not above it and the smallest not below it. `m` is not zero.
fn enclose<F: Format>(m: u128, e: i128, more: bool) -> (F, F) {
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
fn signed<F: Format>(neg: bool, (below, above): (F, F)) -> Bounds<F> {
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
        let extra = self.m.bit_len().saturating_sub(128);
        let top = self.m.shr_floor(extra).to_u128().expect("at most 128 bits are left");
        let more = self.m.trailing_zeros().is_some_and(|zeros| zeros < extra);
        enclose(top, self.e + scale + i128::from(extra), more)
    }
}

/// A lower and an upper bound of `m^count`, each kept to `precision` leading bits after every multiplication.
fn power_bounds(m: u64, count: u64, precision: u64) -> (Dyadic, Dyadic) {
    let base = BigInt::from(m);
    let mut low = Dyadic { m: base.clone(), e: 0 };
    let mut high = Dyadic { m: base.clone(), e: 0 };
    for bit in (0..63 - count.leading_zeros()).rev() {
        low = Dyadic::cut(low.m.square(), 2 * low.e, precision, false);
        high = Dyadic::cut(high.m.square(), 2 * high.e, precision, true);
        if (count >> bit) & 1 == 1 {
            low = Dyadic::cut(&low.m * &base, low.e, precision, false);
            high = Dyadic::cut(&high.m * &base, high.e, precision, true);
        }
    }
    (low, high)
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
        return Some(Bounds::exact(F::from_parts(canonical::<F>(false, 1, 0))));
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
    // The result is not a value of the format (module documentation): its bounds are neighbours.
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
