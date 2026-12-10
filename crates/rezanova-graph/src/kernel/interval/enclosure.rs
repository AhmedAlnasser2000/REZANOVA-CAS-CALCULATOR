// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's decorated binary64 intervals as an interval type of the evaluator (K1 specification G5).

use crate::base::exact::End;
use crate::base::{Constant, Decoration, Enclosure, Rational, Round};
use crate::kernel::round::{Bounds, pown_rational, sqrt_rational, zero};

use super::{Decorated, Interval};

/// The doubles on each side of π: 3.141592653589793115… < π < 3.141592653589793560….
const PI: (u64, u64) = (0x4009_21FB_5444_2D18, 0x4009_21FB_5444_2D19);
/// The doubles on each side of e: 2.718281828459045090… < e < 2.718281828459045534….
const E: (u64, u64) = (0x4005_BF0A_8B14_5769, 0x4005_BF0A_8B14_576A);

/// A constant from its two bounds: defined, continuous and differentiable, unless it is unbounded.
fn constant(bounds: Bounds<f64>) -> Decorated<f64> {
    let interval = Interval::new(bounds.lo, bounds.hi).expect("the bounds of a number are in order");
    Decorated::with(interval, Decoration::Com, true)
}

impl Enclosure for Decorated<f64> {
    /// The value rounded once down and once up. A number beyond the largest double gives an unbounded interval.
    fn number(value: &Rational) -> Self {
        let interval = Interval::new(value.to_f64(Round::Down), value.to_f64(Round::Up));
        Decorated::new(interval.expect("a number rounded down is not above the number rounded up"))
    }

    fn constant(constant: Constant) -> Self {
        let (lo, hi) = match constant {
            Constant::Pi => PI,
            Constant::E => E,
        };
        Decorated::new(Interval::new(f64::from_bits(lo), f64::from_bits(hi)).expect("two neighbouring doubles"))
    }

    fn nowhere() -> Self {
        Decorated::new(Interval::empty())
    }

    fn neg(&self) -> Self {
        -*self
    }
    fn sqrt(&self) -> Self {
        Decorated::sqrt(*self)
    }
    fn abs(&self) -> Self {
        Decorated::abs(*self)
    }
    fn floor(&self) -> Self {
        Decorated::floor(*self)
    }
    fn ceil(&self) -> Self {
        Decorated::ceil(*self)
    }
    fn round(&self) -> Self {
        Decorated::round(*self)
    }
    fn sign(&self) -> Self {
        Decorated::sign(*self)
    }
    fn pown(&self, n: i64) -> Self {
        Decorated::pown(*self, n)
    }
    fn add(&self, other: &Self) -> Self {
        *self + *other
    }
    fn sub(&self, other: &Self) -> Self {
        *self - *other
    }
    fn mul(&self, other: &Self) -> Self {
        *self * *other
    }
    fn div(&self, other: &Self) -> Self {
        *self / *other
    }
    fn min(&self, other: &Self) -> Self {
        Decorated::min(*self, *other)
    }
    fn max(&self, other: &Self) -> Self {
        Decorated::max(*self, *other)
    }
    fn modulo(&self, other: &Self) -> Self {
        Decorated::modulo(*self, *other)
    }

    fn decoration(&self) -> Decoration {
        Decorated::decoration(*self)
    }
    fn is_differentiable(&self) -> bool {
        Decorated::is_differentiable(*self)
    }
    fn capped(&self, decoration: Decoration, differentiable: bool) -> Self {
        let lowered = Decorated::decoration(*self).min(decoration);
        Decorated::with(
            self.interval(),
            lowered,
            Decorated::is_differentiable(*self) && differentiable,
        )
    }

    fn is_one_value(&self) -> bool {
        self.interval().is_point()
    }
    fn as_constant(&self) -> Self {
        Decorated::with(self.interval(), Decorated::decoration(*self).max(Decoration::Dac), true)
    }

    fn is_not_negative(&self) -> bool {
        !self.interval().is_empty() && self.interval().lo() >= zero()
    }
    fn is_not_positive(&self) -> bool {
        !self.interval().is_empty() && self.interval().hi() <= zero()
    }
    fn is_never_above(&self, other: &Self) -> bool {
        !self.interval().is_empty() && !other.interval().is_empty() && self.interval().hi() <= other.interval().lo()
    }
    fn single_value(&self) -> Option<Rational> {
        if self.interval().is_point() {
            Rational::from_f64(self.interval().lo())
        } else {
            None
        }
    }

    fn ends(&self) -> Option<(End, End)> {
        if self.interval().is_empty() {
            return None;
        }
        let end = |x: f64| match Rational::from_f64(x) {
            Some(number) => End::Number(number),
            None if x < zero() => End::MinusInfinity,
            None => End::PlusInfinity,
        };
        Some((end(self.interval().lo()), end(self.interval().hi())))
    }

    /// The lower end rounded down and the upper end rounded up, each once.
    fn between(lo: &End, hi: &End, decoration: Decoration, differentiable: bool) -> Self {
        let bound = |end: &End, direction: Round| match end {
            End::Number(number) => number.to_f64(direction),
            End::MinusInfinity => f64::NEG_INFINITY,
            End::PlusInfinity => f64::INFINITY,
        };
        let interval = Interval::new(bound(lo, Round::Down), bound(hi, Round::Up));
        Decorated::with(
            interval.expect("the ends of an enclosure are in order"),
            decoration,
            differentiable,
        )
    }

    fn number_pown(value: &Rational, n: i64) -> Self {
        constant(pown_rational(value, n).expect("the base of this power is not zero"))
    }

    fn number_sqrt(value: &Rational) -> Self {
        constant(sqrt_rational(value))
    }
}
