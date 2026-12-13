// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Intervals and decorations (K1 specification G4), on the exact directed rounding of [`super::round`].
//!
//! - [`Interval`] is a closed interval of real numbers: it may be unbounded, and it may be empty. An operation gives
//!   the tightest interval of the format that contains the range of the operation over its inputs, taken where the
//!   operation is defined (IEEE 1788's set-based flavor).
//! - [`Decorated`] adds what is proved about the function computed so far: IEEE 1788's five decorations
//!   ([`Decoration`]), and one flag of this kernel's own, "differentiable".
//!
//! Every operation exists on both types under the same name; the four operations of arithmetic and the opposite are
//! the operators `+ − × ÷` and unary `−`. Like the rounding below it, the code is written once for any binary format.

mod arith;
mod decorated;
mod enclosure;
mod set;
mod steps;

pub use decorated::{Decorated, Decoration};
pub use set::Interval;

use crate::kernel::round::Format;
use decorated::combine;

macro_rules! unary {
    ($($(#[$doc:meta])* $name:ident => $operation:path;)*) => {
        impl<F: Format> Interval<F> {
            $($(#[$doc])* pub fn $name(self) -> Self { $operation(self).interval })*
        }
        impl<F: Format> Decorated<F> {
            $($(#[$doc])* pub fn $name(self) -> Self { combine(&[self], $operation(self.interval())) })*
        }
    };
}

macro_rules! binary {
    ($($(#[$doc:meta])* $name:ident => $operation:path;)*) => {
        impl<F: Format> Interval<F> {
            $($(#[$doc])* pub fn $name(self, other: Self) -> Self { $operation(self, other).interval })*
        }
        impl<F: Format> Decorated<F> {
            $($(#[$doc])* pub fn $name(self, other: Self) -> Self {
                combine(&[self, other], $operation(self.interval(), other.interval()))
            })*
        }
    };
}

/// The four operations of arithmetic as operators: `x + y`, `x − y`, `x · y`, and `x / y` over the part of `y` that is
/// not zero.
macro_rules! operators {
    ($($trait:ident::$name:ident => $operation:path;)*) => {$(
        impl<F: Format> core::ops::$trait for Interval<F> {
            type Output = Self;
            fn $name(self, other: Self) -> Self {
                $operation(self, other).interval
            }
        }
        impl<F: Format> core::ops::$trait for Decorated<F> {
            type Output = Self;
            fn $name(self, other: Self) -> Self {
                combine(&[self, other], $operation(self.interval(), other.interval()))
            }
        }
    )*};
}

operators! {
    Add::add => arith::add;
    Sub::sub => arith::sub;
    Mul::mul => arith::mul;
    Div::div => arith::div;
}

impl<F: Format> core::ops::Neg for Interval<F> {
    type Output = Self;
    fn neg(self) -> Self {
        arith::neg(self).interval
    }
}

impl<F: Format> core::ops::Neg for Decorated<F> {
    type Output = Self;
    fn neg(self) -> Self {
        combine(&[self], arith::neg(self.interval()))
    }
}

unary! {
    /// `√x`, over the part of `x` that is not negative.
    sqrt => arith::sqrt;
    /// `|x|`.
    abs => arith::abs;
    /// `⌊x⌋`.
    floor => steps::floor;
    /// `⌈x⌉`.
    ceil => steps::ceil;
    /// `x` without its fraction.
    trunc => steps::trunc;
    /// The nearest whole number, a tie going to the even one.
    round => steps::round;
    /// The sign of `x`: −1, 0 or 1.
    sign => steps::sign;
}

binary! {
    /// The smaller of `x` and `y`.
    min => arith::min;
    /// The larger of `x` and `y`.
    max => arith::max;
    /// The floored remainder `x − y·⌊x/y⌋`, with the sign of `y`, over the part of `y` that is not zero.
    modulo => steps::modulo;
}

impl<F: Format> Interval<F> {
    /// `x^n` for a whole `n`; `x^0` is 1, and a negative power is taken over the part of `x` that is not zero.
    pub fn pown(self, n: i64) -> Self {
        arith::pown(self, n).interval
    }
}

impl<F: Format> Decorated<F> {
    /// `x^n` for a whole `n`; `x^0` is 1, and a negative power is taken over the part of `x` that is not zero.
    pub fn pown(self, n: i64) -> Self {
        combine(&[self], arith::pown(self.interval(), n))
    }
}
