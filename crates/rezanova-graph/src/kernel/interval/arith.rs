// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The arithmetic operations on intervals: each bound is one exactly rounded operation on bounds of the inputs
//! (`kernel::round`), so each result is the tightest interval of the format that contains the range.
//!
//! An operation on an empty input is empty. A division, and a negative power, are taken where they are defined: the
//! points where the divisor is zero are left out, as IEEE 1788's set-based flavor says.

use crate::kernel::round::{self, Format, negate, one, zero};

use super::decorated::Decoration::{Com, Trv};
use super::decorated::Outcome;
use super::set::Interval;

pub(super) fn finite<F: Format>(x: F) -> bool {
    x.parts().is_some()
}

pub(super) fn least<F: Format>(a: F, b: F) -> F {
    if b < a { b } else { a }
}

pub(super) fn greatest<F: Format>(a: F, b: F) -> F {
    if b > a { b } else { a }
}

/// A bound of `a + b`, where neither is the infinity of the other sign.
fn sum<F: Format>(a: F, b: F, up: bool) -> F {
    if !finite(a) {
        a
    } else if !finite(b) {
        b
    } else if up {
        round::add(a, b).hi
    } else {
        round::add(a, b).lo
    }
}

/// A bound of `a · b`, where zero times an infinite bound is zero (the bound is never reached).
fn product<F: Format>(a: F, b: F, up: bool) -> F {
    if a == zero() || b == zero() {
        zero()
    } else if !finite(a) || !finite(b) {
        F::infinity((a < zero()) != (b < zero()))
    } else if up {
        round::mul(a, b).hi
    } else {
        round::mul(a, b).lo
    }
}

/// A bound of `a / b` for `b ≠ 0`, never with both infinite.
fn quotient<F: Format>(a: F, b: F, up: bool) -> F {
    if a == zero() || !finite(b) {
        return zero();
    }
    if !finite(a) {
        return F::infinity((a < zero()) != (b < zero()));
    }
    let q = round::div(a, b).expect("the divisor is not zero");
    if up { q.hi } else { q.lo }
}

/// A bound of `x^n` for `n ≠ 0`, never with `x = 0` and `n < 0`.
fn power<F: Format>(x: F, n: i64, up: bool) -> F {
    if !finite(x) {
        return if n < 0 {
            zero()
        } else {
            F::infinity(x < zero() && n % 2 != 0)
        };
    }
    let p = round::pown(x, n).expect("zero is not raised to a negative power");
    if up { p.hi } else { p.lo }
}

/// The interval `[−hi, −lo]`.
pub(super) fn negated<F: Format>(x: Interval<F>) -> Interval<F> {
    if x.is_empty() {
        x
    } else {
        Interval::of(negate(x.hi()), negate(x.lo()))
    }
}

pub(super) fn neg<F: Format>(x: Interval<F>) -> Outcome<F> {
    Outcome::of(negated(x), if x.is_empty() { Trv } else { Com }, true)
}

pub(super) fn add<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    Outcome::of(
        Interval::of(sum(x.lo(), y.lo(), false), sum(x.hi(), y.hi(), true)),
        Com,
        true,
    )
}

pub(super) fn sub<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    add(x, negated(y))
}

/// By the signs of the two intervals: nine cases, of which only "both contain zero inside" needs four products.
pub(super) fn mul<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    let (a, b, c, d, z) = (x.lo(), x.hi(), y.lo(), y.hi(), zero::<F>());
    let (lo, hi) = if a >= z {
        if c >= z {
            (product(a, c, false), product(b, d, true))
        } else if d <= z {
            (product(b, c, false), product(a, d, true))
        } else {
            (product(b, c, false), product(b, d, true))
        }
    } else if b <= z {
        if c >= z {
            (product(a, d, false), product(b, c, true))
        } else if d <= z {
            (product(b, d, false), product(a, c, true))
        } else {
            (product(a, d, false), product(a, c, true))
        }
    } else if c >= z {
        (product(a, d, false), product(b, d, true))
    } else if d <= z {
        (product(b, c, false), product(a, c, true))
    } else {
        (
            least(product(a, d, false), product(b, c, false)),
            greatest(product(a, c, true), product(b, d, true)),
        )
    };
    Outcome::of(Interval::of(lo, hi), Com, true)
}

/// `x / y` over the points where `y ≠ 0`. With zero in `y` the result is unbounded (or empty for `y = [0, 0]`) and
/// nothing is claimed of it.
pub(super) fn div<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    let (a, b, c, d, z) = (x.lo(), x.hi(), y.lo(), y.hi(), zero::<F>());
    let (down, up) = (F::infinity(true), F::infinity(false));
    if c > z || d < z {
        let (lo, hi) = match (c > z, a >= z, b <= z) {
            (true, true, _) => (quotient(a, d, false), quotient(b, c, true)),
            (true, _, true) => (quotient(a, c, false), quotient(b, d, true)),
            (true, ..) => (quotient(a, c, false), quotient(b, c, true)),
            (false, true, _) => (quotient(b, d, false), quotient(a, c, true)),
            (false, _, true) => (quotient(b, c, false), quotient(a, d, true)),
            (false, ..) => (quotient(b, d, false), quotient(a, d, true)),
        };
        return Outcome::of(Interval::of(lo, hi), Com, true);
    }
    if c == z && d == z {
        return Outcome::empty();
    }
    // Zero is in y, and y has other points.
    let (lo, hi) = if a == z && b == z {
        (z, z)
    } else if c < z && d > z {
        (down, up)
    } else if c == z {
        // y is (0, d].
        if a >= z {
            (quotient(a, d, false), up)
        } else if b <= z {
            (down, quotient(b, d, true))
        } else {
            (down, up)
        }
    } else if a >= z {
        // y is [c, 0).
        (down, quotient(a, c, true))
    } else if b <= z {
        (quotient(b, c, false), up)
    } else {
        (down, up)
    };
    Outcome::of(Interval::of(lo, hi), Trv, false)
}

/// `√x` over the points where `x ≥ 0`. Differentiable only away from zero.
pub(super) fn sqrt<F: Format>(x: Interval<F>) -> Outcome<F> {
    let (a, b, z) = (x.lo(), x.hi(), zero::<F>());
    if x.is_empty() || b < z {
        return Outcome::empty();
    }
    let root = |v: F| round::sqrt(v).expect("the operand is not negative");
    let lo = if a <= z { z } else { root(a).lo };
    let hi = if finite(b) { root(b).hi } else { b };
    Outcome::of(Interval::of(lo, hi), if a >= z { Com } else { Trv }, a > z)
}

/// `x^n` for a whole `n`. `x^0` is 1 for every `x`. A negative power is taken where `x ≠ 0`.
pub(super) fn pown<F: Format>(x: Interval<F>, n: i64) -> Outcome<F> {
    if x.is_empty() {
        return Outcome::empty();
    }
    let (a, b, z) = (x.lo(), x.hi(), zero::<F>());
    if n == 0 {
        return Outcome::of(Interval::of(one(), one()), Com, true);
    }
    let even = n % 2 == 0;
    // The bound of larger size, for an even power of an interval with zero inside.
    let far = if negate(a) > b { a } else { b };
    if n > 0 {
        let (lo, hi) = if !even || a >= z {
            (power(a, n, false), power(b, n, true))
        } else if b <= z {
            (power(b, n, false), power(a, n, true))
        } else {
            (z, power(far, n, true))
        };
        return Outcome::of(Interval::of(lo, hi), Com, true);
    }
    if a == z && b == z {
        return Outcome::empty();
    }
    if a > z || b < z {
        // 1/|x|^|n| falls as |x| grows; an odd power keeps the sign, which reverses the order on the negative side.
        let (lo, hi) = if even && b < z {
            (power(a, n, false), power(b, n, true))
        } else {
            (power(b, n, false), power(a, n, true))
        };
        return Outcome::of(Interval::of(lo, hi), Com, true);
    }
    // Zero is in x, and x has other points: unbounded beside zero.
    let (down, up) = (F::infinity(true), F::infinity(false));
    let (lo, hi) = if even {
        (power(far, n, false), up)
    } else if a == z {
        (power(b, n, false), up)
    } else if b == z {
        (down, power(a, n, true))
    } else {
        (down, up)
    };
    Outcome::of(Interval::of(lo, hi), Trv, false)
}

/// `|x|`. Differentiable when zero is not inside `x`.
pub(super) fn abs<F: Format>(x: Interval<F>) -> Outcome<F> {
    if x.is_empty() {
        return Outcome::empty();
    }
    let (a, b, z) = (x.lo(), x.hi(), zero::<F>());
    let interval = if a >= z {
        x
    } else if b <= z {
        negated(x)
    } else {
        Interval::of(z, greatest(negate(a), b))
    };
    Outcome::of(interval, Com, a >= z || b <= z)
}

/// The smaller of two values. Differentiable when one input is the smaller on the whole box.
pub(super) fn min<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    let interval = Interval::of(least(x.lo(), y.lo()), least(x.hi(), y.hi()));
    Outcome::of(interval, Com, x.hi() <= y.lo() || y.hi() <= x.lo())
}

/// The larger of two values. Differentiable when one input is the larger on the whole box.
pub(super) fn max<F: Format>(x: Interval<F>, y: Interval<F>) -> Outcome<F> {
    if x.is_empty() || y.is_empty() {
        return Outcome::empty();
    }
    let interval = Interval::of(greatest(x.lo(), y.lo()), greatest(x.hi(), y.hi()));
    Outcome::of(interval, Com, x.hi() <= y.lo() || y.hi() <= x.lo())
}
