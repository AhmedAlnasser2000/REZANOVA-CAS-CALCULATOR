// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The interval interface (K1 specification G5): what the evaluator asks of an interval type. The evaluator and the
//! shortening are written once against it. The kernel implements it with binary64 intervals; the tests implement it
//! with exact rational intervals, the referee; the exact tier will implement it with any-precision intervals.

use super::exact::End;
use super::rational::Rational;

/// A decoration of IEEE 1788's set-based flavor, in the standard's order: a larger one says more.
///
/// For the function `f` that a computation has evaluated on the input box `x`:
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Decoration {
    /// Not an interval: the result of an invalid construction.
    Ill,
    /// Trivial: nothing is claimed. `f` may be undefined on part or on all of `x`.
    Trv,
    /// Defined: `x` is not empty and `f` is defined at every point of it.
    Def,
    /// Defined and continuous: as [`Decoration::Def`], and the restriction of `f` to `x` is continuous.
    Dac,
    /// Common: `x` is bounded, `f` is defined and continuous at each point of `x`, and the computed enclosure is
    /// bounded (nothing overflowed on the way).
    Com,
}

/// A constant that a tape names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Constant {
    /// The ratio of a circle's circumference to its diameter.
    Pi,
    /// The base of the natural logarithm.
    E,
}

/// What is asked at an end `v` of a form ([`Enclosure::tight_ends`]).
#[derive(Clone, Copy, Debug)]
pub enum Of<'a> {
    /// The end itself.
    Itself,
    /// `c / v` for this number `c`.
    Under(&'a Rational),
}

/// An enclosure of a real quantity over an input box, with what is proved about the function that produced it: its
/// decoration and the "differentiable" flag (K1 specification G4).
///
/// Every operation must return an enclosure of the operation's range over its operands, taken where the operation is
/// defined, with a decoration and a flag that are never stronger than the truth.
pub trait Enclosure: Clone {
    /// An enclosure of one exact number, as tight as the type allows.
    fn number(value: &Rational) -> Self;
    /// An enclosure of a named constant.
    fn constant(constant: Constant) -> Self;
    /// The result that has no value anywhere.
    fn nowhere() -> Self;

    /// `−x`.
    fn neg(&self) -> Self;
    /// `√x`.
    fn sqrt(&self) -> Self;
    /// `|x|`.
    fn abs(&self) -> Self;
    /// `⌊x⌋`.
    fn floor(&self) -> Self;
    /// `⌈x⌉`.
    fn ceil(&self) -> Self;
    /// The nearest whole number, a tie going to the even one.
    fn round(&self) -> Self;
    /// The sign: −1, 0 or 1.
    fn sign(&self) -> Self;
    /// `x^n` for a whole `n`.
    fn pown(&self, n: i64) -> Self;
    /// `x + y`.
    fn add(&self, other: &Self) -> Self;
    /// `x − y`.
    fn sub(&self, other: &Self) -> Self;
    /// `x · y`.
    fn mul(&self, other: &Self) -> Self;
    /// `x / y`.
    fn div(&self, other: &Self) -> Self;
    /// The smaller of `x` and `y`.
    fn min(&self, other: &Self) -> Self;
    /// The larger of `x` and `y`.
    fn max(&self, other: &Self) -> Self;
    /// The floored remainder `x − y·⌊x/y⌋`.
    fn modulo(&self, other: &Self) -> Self;

    /// The decoration.
    fn decoration(&self) -> Decoration;
    /// Whether the function is proved continuously differentiable on the whole input box.
    fn is_differentiable(&self) -> bool;
    /// The same enclosure with a claim no stronger than the given decoration and flag.
    fn capped(&self, decoration: Decoration, differentiable: bool) -> Self;
    /// Whether the enclosure is one number.
    fn is_one_value(&self) -> bool;
    /// The same enclosure with the claim of a function that is constant on the input box: defined and continuous on
    /// it (`dac`, or the enclosure's own decoration if that is stronger) and differentiable. For the caller that has
    /// shown the function to be defined on the whole box and to take one value there.
    fn as_constant(&self) -> Self;

    /// Whether the enclosure has a value and none of its values is negative.
    fn is_not_negative(&self) -> bool;
    /// Whether the enclosure has a value and none of its values is positive.
    fn is_not_positive(&self) -> bool;
    /// Whether both enclosures have a value and no value of `self` is above any value of `other`.
    fn is_never_above(&self, other: &Self) -> bool;
    /// The one value of an enclosure that is a single number.
    fn single_value(&self) -> Option<Rational>;

    /// The two ends of the enclosure, exactly (K1 specification G8); `None` for the enclosure that has no value.
    fn ends(&self) -> Option<(End, End)>;
    /// The tightest enclosure of every number from `lo` to `hi`, which are in this order, with a claim no stronger
    /// than the given decoration and flag (lowered to what can be true of the enclosure, as for any result).
    fn between(lo: &End, hi: &End, decoration: Decoration, differentiable: bool) -> Self;
    /// Whether the enclosure has no value.
    fn is_nowhere(&self) -> bool {
        self.ends().is_none()
    }

    /// The enclosure from the lower end of `lo` to the upper end of `hi`, which are in this order and have values,
    /// with a claim no stronger than the given decoration and flag (lowered as for [`Enclosure::between`]).
    fn span(lo: &Self, hi: &Self, decoration: Decoration, differentiable: bool) -> Self {
        let ends = lo.ends().zip(hi.ends());
        let ((lo, _), (_, hi)) = ends.expect("the two enclosures of a span have values");
        Self::between(&lo, &hi, decoration, differentiable)
    }

    /// The tightest enclosures of two single numbers (K1 specification G10): for the form `p·x + q` over this
    /// enclosure `x`, what `of` asks at the form's exact lower end and at its exact upper end, in this order. Each is
    /// what [`Enclosure::number`] gives for that number, so a number that is a value of the type is enclosed by
    /// itself alone.
    ///
    /// `None` where it is not answered here: `x` has no value, an end of the form is unbounded, a division is by
    /// zero, or an implementation that computes in a fixed size does not hold the numbers. The caller then takes the
    /// exact ends ([`exact::form_ends`](super::exact::form_ends)), which answer every case.
    ///
    /// An implementation may compute these faster than through fractions; it must give the same enclosures.
    fn tight_ends(&self, p: &Rational, q: &Rational, of: Of<'_>) -> Option<(Self, Self)> {
        let (End::Number(lo), End::Number(hi)) = super::exact::form_ends(self, p, q)? else {
            return None;
        };
        let at = |end: Rational| match of {
            Of::Itself => Some(end),
            Of::Under(c) => c.checked_div(&end),
        };
        Some((Self::number(&at(lo)?), Self::number(&at(hi)?)))
    }

    /// A whole number that may be `⌊u/v⌋` for the lower end `u` of this enclosure and a number `v` of `divisor`: a
    /// guess from the type's ordinary arithmetic (K1 specification G10), or `None` where the type makes none.
    /// **Nothing may be concluded from it.** The caller checks it exactly, and a wrong guess costs only time.
    fn whole_quotient_guess(&self, _divisor: &Self) -> Option<Rational> {
        None
    }

    /// The tightest enclosure of `value^n`, as a constant, for a power too long to be formed exactly. `value` is
    /// not zero.
    fn number_pown(value: &Rational, n: i64) -> Self;
    /// The tightest enclosure of `√value`, as a constant, for a positive `value`.
    fn number_sqrt(value: &Rational) -> Self;
}
