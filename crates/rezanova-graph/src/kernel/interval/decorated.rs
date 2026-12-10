// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Decorations: what is proved about a function on its input box, beside the enclosure of its range.

use crate::kernel::round::Format;

use super::set::Interval;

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

/// An interval with what is proved about the function that produced it.
///
/// Beside the standard's decoration it carries one flag of this kernel's own, **differentiable**: `x` is not empty,
/// `f` is defined on all of it, and the restriction of `f` to `x` is continuously differentiable. It holds only with
/// [`Decoration::Dac`] or [`Decoration::Com`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Decorated<F> {
    interval: Interval<F>,
    decoration: Decoration,
    differentiable: bool,
}

impl<F: Format> Decorated<F> {
    /// An input: the interval with the strongest decoration that is true of it (the function is the identity).
    pub fn new(interval: Interval<F>) -> Self {
        Self::with(interval, Decoration::Com, true)
    }

    /// Not an interval.
    pub fn nai() -> Self {
        Decorated {
            interval: Interval::empty(),
            decoration: Decoration::Ill,
            differentiable: false,
        }
    }

    /// The interval with at most the given decoration and flag, lowered to what can be true of it: an empty interval
    /// is [`Decoration::Trv`], an unbounded one is at most [`Decoration::Dac`], and the flag needs at least
    /// [`Decoration::Dac`]. [`Decoration::Ill`] gives [`Decorated::nai`].
    pub fn with(interval: Interval<F>, decoration: Decoration, differentiable: bool) -> Self {
        let decoration = match decoration {
            Decoration::Ill => return Self::nai(),
            _ if interval.is_empty() => Decoration::Trv,
            Decoration::Com if !interval.is_bounded() => Decoration::Dac,
            other => other,
        };
        Decorated {
            interval,
            decoration,
            differentiable: differentiable && decoration >= Decoration::Dac,
        }
    }

    /// The enclosure. Empty for [`Decorated::nai`].
    pub fn interval(self) -> Interval<F> {
        self.interval
    }

    /// The decoration.
    pub fn decoration(self) -> Decoration {
        self.decoration
    }

    /// Whether the function is proved continuously differentiable on the whole input box.
    pub fn is_differentiable(self) -> bool {
        self.differentiable
    }

    /// Whether this is not an interval.
    pub fn is_nai(self) -> bool {
        self.decoration == Decoration::Ill
    }
}

/// What one operation gives on undecorated inputs: the enclosure of its range, and what holds of the operation itself
/// on the input box.
pub(super) struct Outcome<F> {
    pub(super) interval: Interval<F>,
    /// [`Decoration::Com`] when the operation is defined and continuous at each point of the box, [`Decoration::Dac`]
    /// when only its restriction to the box is continuous, [`Decoration::Def`] when it is defined everywhere there,
    /// [`Decoration::Trv`] otherwise.
    pub(super) local: Decoration,
    /// The restriction of the operation to the box is continuously differentiable.
    pub(super) differentiable: bool,
}

impl<F: Format> Outcome<F> {
    pub(super) fn of(interval: Interval<F>, local: Decoration, differentiable: bool) -> Self {
        Outcome {
            interval,
            local,
            differentiable,
        }
    }

    /// No input has a point where the operation is defined.
    pub(super) fn empty() -> Self {
        Outcome {
            interval: Interval::empty(),
            local: Decoration::Trv,
            differentiable: false,
        }
    }
}

/// The decorated result of an operation: the weakest of the inputs' decorations and the operation's own (IEEE 1788's
/// rule of propagation), lowered when the enclosure is empty or unbounded; differentiable when every input is and the
/// operation is.
pub(super) fn combine<F: Format>(inputs: &[Decorated<F>], outcome: Outcome<F>) -> Decorated<F> {
    let mut decoration = outcome.local;
    let mut differentiable = outcome.differentiable;
    for input in inputs {
        decoration = decoration.min(input.decoration);
        differentiable = differentiable && input.differentiable;
    }
    Decorated::with(outcome.interval, decoration, differentiable)
}
