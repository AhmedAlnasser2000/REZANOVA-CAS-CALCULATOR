// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The interval itself: a closed, connected set of real numbers.

use crate::kernel::round::{Format, plus_zero};

/// A closed interval of real numbers: empty, or every real `t` with `lo ≤ t ≤ hi`.
///
/// A bound may be infinite (`lo = −∞`, `hi = +∞`); an infinity is never a member. A zero bound is `+0`. The empty
/// interval is stored as `lo = +∞`, `hi = −∞`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Interval<F> {
    lo: F,
    hi: F,
}

impl<F: Format> Interval<F> {
    /// The empty interval.
    pub fn empty() -> Self {
        Interval {
            lo: F::infinity(false),
            hi: F::infinity(true),
        }
    }

    /// The whole real line.
    pub fn entire() -> Self {
        Interval {
            lo: F::infinity(true),
            hi: F::infinity(false),
        }
    }

    /// The interval from `lo` to `hi`, or `None` when they do not bound a nonempty interval: `lo > hi`, `lo = +∞`,
    /// `hi = −∞`, or a NaN.
    pub fn new(lo: F, hi: F) -> Option<Self> {
        // A NaN fails every comparison.
        (lo <= hi && lo < F::infinity(false) && hi > F::infinity(true)).then(|| Self::of(lo, hi))
    }

    /// The interval that holds the one finite value `x`; `None` for an infinity or a NaN.
    pub fn point(x: F) -> Option<Self> {
        Self::new(x, x)
    }

    /// Bounds already known to be valid.
    pub(super) fn of(lo: F, hi: F) -> Self {
        Interval {
            lo: plus_zero(lo),
            hi: plus_zero(hi),
        }
    }

    /// Whether the interval has no member.
    pub fn is_empty(self) -> bool {
        self.lo > self.hi
    }

    /// The lower bound; `+∞` for the empty interval.
    pub fn lo(self) -> F {
        self.lo
    }

    /// The upper bound; `−∞` for the empty interval.
    pub fn hi(self) -> F {
        self.hi
    }

    /// Whether the interval is not empty and both its bounds are finite.
    pub fn is_bounded(self) -> bool {
        !self.is_empty() && self.lo.parts().is_some() && self.hi.parts().is_some()
    }

    /// Whether the interval is one value.
    pub fn is_point(self) -> bool {
        self.lo == self.hi
    }

    /// Whether the finite value `x` is a member.
    pub fn contains(self, x: F) -> bool {
        self.lo <= x && x <= self.hi
    }
}
