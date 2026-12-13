// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The operations with jumps: rounding to a whole number, the sign, and the floored remainder.
//!
//! Each is defined everywhere (the remainder: wherever the divisor is not zero). On a box where the operation takes
//! one whole value (the remainder: one whole quotient) its restriction to the box is continuous, which is
//! `Decoration::Dac`; it is `Decoration::Com` only when no jump point lies in the box, since at a jump point the
//! operation itself is not continuous (IEEE 1788: `ceil [1.1, 2] = [2, 2]_dac`, `floor [−1.2, −1.1] = [−2, −2]_com`).

use crate::kernel::round::{self, Format, one, zero};

use super::arith::{finite, greatest, least, mul, negated, sub};
use super::decorated::Decoration::{Com, Dac, Def, Trv};
use super::decorated::Outcome;
use super::set::Interval;

/// A monotone step function: `value` at a finite bound, and whether a jump point of it lies in `[a, b]`, on which it
/// takes the one value `n`.
fn step<F: Format>(x: Interval<F>, value: fn(F) -> F, jump_in: impl Fn(F, F, F) -> bool) -> Outcome<F> {
    if x.is_empty() {
        return Outcome::empty();
    }
    let (a, b) = (x.lo(), x.hi());
    let at = |v: F| if finite(v) { value(v) } else { v };
    let (lo, hi) = (at(a), at(b));
    let interval = Interval::of(lo, hi);
    if !finite(a) || !finite(b) || lo != hi {
        Outcome::of(interval, Def, false)
    } else {
        Outcome::of(interval, if jump_in(a, b, lo) { Dac } else { Com }, true)
    }
}

/// `⌊x⌋`: jumps at the whole numbers; on `[n, n + 1)` the jump point `n` is the lower bound.
pub(super) fn floor<F: Format>(x: Interval<F>) -> Outcome<F> {
    step(x, round::floor, |a, _, n| a == n)
}

/// `⌈x⌉`: on `(n − 1, n]` the jump point `n` is the upper bound.
pub(super) fn ceil<F: Format>(x: Interval<F>) -> Outcome<F> {
    step(x, round::ceil, |_, b, n| b == n)
}

/// `x` without its fraction: the floor above zero, the ceiling below it, and no jump at zero.
pub(super) fn trunc<F: Format>(x: Interval<F>) -> Outcome<F> {
    step(x, round::trunc, |a, b, n| {
        (n > zero() && a == n) || (n < zero() && b == n)
    })
}

/// Whether `x` lies halfway between two whole numbers: its distances to the one below and to the one above are
/// equal. Both distances are values of the format, so the comparison is exact.
fn halfway<F: Format>(x: F) -> bool {
    let (below, above) = (round::floor(x), round::ceil(x));
    below != above && round::sub(x, below).lo == round::sub(above, x).lo
}

/// The nearest whole number, a tie going to the even one: jumps at the halves, which round to the even side, so a
/// box of one value may end at one.
pub(super) fn round<F: Format>(x: Interval<F>) -> Outcome<F> {
    step(x, round::round, |a, b, _| halfway(a) || halfway(b))
}

/// The sign: −1, 0 or 1. One value on a box that does not hold zero; `[0, 0]` alone is the jump point itself.
pub(super) fn sign<F: Format>(x: Interval<F>) -> Outcome<F> {
    if x.is_empty() {
        return Outcome::empty();
    }
    let z = zero::<F>();
    let of = |v: F| {
        if v > z {
            one()
        } else if v < z {
            round::negate(one::<F>())
        } else {
            z
        }
    };
    let (lo, hi) = (of(x.lo()), of(x.hi()));
    let interval = Interval::of(lo, hi);
    if lo != hi {
        Outcome::of(interval, Def, false)
    } else {
        Outcome::of(interval, if lo == z { Dac } else { Com }, true)
    }
}

/// `⌊a / y⌋` for finite `a` and `y ≠ 0`, when the quotient decides it: it is exact, or it lies strictly between two
/// neighbouring finite values of spacing at most one, between which there is no whole number. (Beyond the largest
/// value there are whole numbers, so an overflowed quotient decides nothing.)
fn floor_quotient<F: Format>(a: F, y: F) -> Option<F> {
    let q = round::div(a, y)?;
    let (below, above) = (q.lo.parts()?, q.hi.parts()?);
    (q.lo == q.hi || below.q <= 0 || above.q <= 0).then(|| round::floor(q.lo))
}

/// The floored remainder `x − y·⌊x/y⌋`, which has the sign of `y`, over the points where `y ≠ 0`.
///
/// Where one whole quotient `q` covers the box, it is `x − q·y`: exact bounds for a single `y`, and for an interval
/// `y` an enclosure that may be one place wider than the tightest at each end (two rounded operations). Elsewhere it
/// jumps, and its range is all of `[0, y)`.
///
/// "One whole quotient" is decided from the rounded quotients at two corners of the box, which is possible while
/// they are below `2^P` in size. For a single `y` nothing is lost by that in a format whose largest value is at
/// least `2^P` (every real one): two different values of `x` with a quotient that large differ by more than `y`. For
/// an interval `y` a box with a larger quotient is reported as jumping, which claims less than may be true.
pub(super) fn modulo<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    let z = zero::<F>();
    if y.lo() == z && y.hi() == z {
        return Outcome::empty();
    }
    if y.lo() <= z && y.hi() >= z {
        // The result lies between zero and y, on either side.
        return Outcome::of(y, Trv, false);
    }
    if y.hi() < z {
        // mod(x, y) = −mod(−x, −y).
        let mirrored = modulo_by_positive(negated(x), negated(y));
        return Outcome {
            interval: negated(mirrored.interval),
            ..mirrored
        };
    }
    modulo_by_positive(x, y)
}

fn modulo_by_positive<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    let (a, b, c, d, z) = (x.lo(), x.hi(), y.lo(), y.hi(), zero::<F>());
    // In [0, y); and not above x where x is not negative.
    let top = if a >= z { least(b, d) } else { d };
    let jumps = Outcome::of(Interval::of(z, top), Def, false);
    if !finite(a) || !finite(b) || !finite(d) {
        return jumps;
    }
    if a == b && c == d {
        let exact = round::modulo(a, c).expect("the divisor is not zero");
        let whole_quotient = round::rem(a, c) == Some(z);
        return Outcome::of(
            Interval::of(exact.lo, exact.hi),
            if whole_quotient { Dac } else { Com },
            true,
        );
    }
    // x/y is smallest and largest at these corners of the box.
    let (at_least, at_most) = (if a >= z { d } else { c }, if b >= z { c } else { d });
    let (Some(q), Some(q_most)) = (floor_quotient(a, at_least), floor_quotient(b, at_most)) else {
        return jumps;
    };
    if q != q_most {
        return jumps;
    }
    let interval = if c == d {
        let (low, high) = (round::modulo(a, c), round::modulo(b, c));
        Interval::of(
            low.expect("the divisor is not zero").lo,
            high.expect("the divisor is not zero").hi,
        )
    } else {
        let quotient = Interval::of(q, q);
        let difference = sub(x, mul(quotient, y).interval).interval;
        Interval::of(greatest(difference.lo(), z), least(difference.hi(), top))
    };
    // The remainder jumps where x/y is a whole number, which on this box can only be q, at the smallest quotient.
    let touches_jump = round::rem(a, at_least) == Some(z);
    Outcome::of(interval, if touches_jump { Dac } else { Com }, true)
}
