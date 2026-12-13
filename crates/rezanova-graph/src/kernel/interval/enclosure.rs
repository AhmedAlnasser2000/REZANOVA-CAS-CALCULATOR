// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's decorated binary64 intervals as an interval type of the evaluator (K1 specification G5).

use crate::base::exact::End;
use crate::base::interval::Of;
use crate::base::{Constant, Decoration, Enclosure, Rational, Round};
use crate::kernel::round::{Bounds, Line, Scaled, Short, floor, pown_rational, sqrt_rational, zero};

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

/// A fraction whose numerator and denominator each fit 64 bits, for the arithmetic of a fixed size.
fn short(value: &Rational) -> Option<Short> {
    let numerator = value.numerator();
    let magnitude = match numerator.to_i64() {
        Some(small) => small.unsigned_abs(),
        None if numerator.bit_len() <= 64 => numerator.abs().to_u64()?,
        None => return None,
    };
    Some(Short {
        neg: numerator.is_negative(),
        num: magnitude,
        den: value.denominator().to_u64()?,
    })
}

impl Enclosure for Decorated<f64> {
    /// The value rounded once down and once up. A number beyond the largest double gives an unbounded interval.
    fn number(value: &Rational) -> Self {
        // A short fraction is rounded in whole numbers of a fixed size, to the same two doubles.
        if let Some(value) = short(value) {
            let Bounds { lo, hi } = Scaled::from(value).bounds::<f64>();
            let interval = Interval::new(lo, hi);
            return Decorated::new(interval.expect("the bounds of a number are in order"));
        }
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

    fn is_nowhere(&self) -> bool {
        self.interval().is_empty()
    }

    fn span(lo: &Self, hi: &Self, decoration: Decoration, differentiable: bool) -> Self {
        let interval = Interval::new(lo.interval().lo(), hi.interval().hi());
        Decorated::with(
            interval.expect("the ends of a span are in order"),
            decoration,
            differentiable,
        )
    }

    /// The same numbers as through fractions, each as an exact sum of products rounded once in whole numbers of a
    /// fixed size (K1 specification G10); `None` where they do not fit it.
    fn tight_ends(&self, p: &Rational, q: &Rational, of: Of<'_>) -> Option<(Self, Self)> {
        let x = self.interval();
        if x.is_empty() {
            return None;
        }
        // The form `x` itself: its ends are the ends of `x`, each a value of the type.
        if matches!(of, Of::Itself) && p == Rational::ONE && q.is_zero() {
            let end = |value: f64| Some(Decorated::new(Interval::point(value)?));
            return Some((end(x.lo())?, end(x.hi())?));
        }
        let (p, q) = (short(p)?, short(q)?);
        let line = Line::new(p, q)?;
        let c = match of {
            Of::Itself => None,
            Of::Under(c) => Some(short(c)?),
        };
        let at = |end: f64| {
            let form = line.at(end)?;
            let asked = match c {
                Some(c) => form.under(c)?,
                None => form,
            };
            Some(constant(asked.bounds()))
        };
        // The form falls where its factor is negative: its lower end is then at the upper end of `x`.
        let (first, second) = if p.neg && p.num != 0 {
            (x.hi(), x.lo())
        } else {
            (x.lo(), x.hi())
        };
        Some((at(first)?, at(second)?))
    }

    /// The quotient of the two lower bounds, rounded to nearest and then down to a whole number.
    fn whole_quotient_guess(&self, divisor: &Self) -> Option<Rational> {
        if self.interval().is_empty() || divisor.interval().is_empty() {
            return None;
        }
        let guess = floor(self.interval().lo() / divisor.interval().lo());
        // A whole number that a machine number holds; a NaN and an infinity fail the comparison.
        (guess.abs() < 9.0e15).then(|| Rational::from(guess as i64))
    }

    fn number_pown(value: &Rational, n: i64) -> Self {
        constant(pown_rational(value, n).expect("the base of this power is not zero"))
    }

    fn number_sqrt(value: &Rational) -> Self {
        constant(sqrt_rational(value))
    }
}
