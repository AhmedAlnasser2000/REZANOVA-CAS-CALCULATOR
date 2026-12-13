// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's binary64 intervals with every fast path of K1 specification G10 taken away: a number is rounded
//! from its fraction, and no tightest enclosure of an end is given at once, so every decision of the evaluator is
//! answered from the fractions. An evaluation with this type is what the evaluation with the kernel's type must
//! equal, bit for bit.

use rezanova_graph::base::exact::End;
use rezanova_graph::base::interval::Of;
use rezanova_graph::base::{Constant, Decoration, Enclosure, Rational, Round};
use rezanova_graph::kernel::interval::{Decorated, Interval};

/// A binary64 interval of the kernel, computed without its fast paths.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ByFractions(pub Decorated<f64>);

type Double = Decorated<f64>;

impl Enclosure for ByFractions {
    fn number(value: &Rational) -> Self {
        let interval = Interval::new(value.to_f64(Round::Down), value.to_f64(Round::Up));
        ByFractions(Decorated::new(interval.unwrap()))
    }
    fn constant(constant: Constant) -> Self {
        ByFractions(Double::constant(constant))
    }
    fn nowhere() -> Self {
        ByFractions(Double::nowhere())
    }

    fn neg(&self) -> Self {
        ByFractions(Enclosure::neg(&self.0))
    }
    fn sqrt(&self) -> Self {
        ByFractions(Enclosure::sqrt(&self.0))
    }
    fn abs(&self) -> Self {
        ByFractions(Enclosure::abs(&self.0))
    }
    fn floor(&self) -> Self {
        ByFractions(Enclosure::floor(&self.0))
    }
    fn ceil(&self) -> Self {
        ByFractions(Enclosure::ceil(&self.0))
    }
    fn round(&self) -> Self {
        ByFractions(Enclosure::round(&self.0))
    }
    fn sign(&self) -> Self {
        ByFractions(Enclosure::sign(&self.0))
    }
    fn pown(&self, n: i64) -> Self {
        ByFractions(Enclosure::pown(&self.0, n))
    }
    fn add(&self, other: &Self) -> Self {
        ByFractions(Enclosure::add(&self.0, &other.0))
    }
    fn sub(&self, other: &Self) -> Self {
        ByFractions(Enclosure::sub(&self.0, &other.0))
    }
    fn mul(&self, other: &Self) -> Self {
        ByFractions(Enclosure::mul(&self.0, &other.0))
    }
    fn div(&self, other: &Self) -> Self {
        ByFractions(Enclosure::div(&self.0, &other.0))
    }
    fn min(&self, other: &Self) -> Self {
        ByFractions(Enclosure::min(&self.0, &other.0))
    }
    fn max(&self, other: &Self) -> Self {
        ByFractions(Enclosure::max(&self.0, &other.0))
    }
    fn modulo(&self, other: &Self) -> Self {
        ByFractions(Enclosure::modulo(&self.0, &other.0))
    }

    fn decoration(&self) -> Decoration {
        Enclosure::decoration(&self.0)
    }
    fn is_differentiable(&self) -> bool {
        Enclosure::is_differentiable(&self.0)
    }
    fn capped(&self, decoration: Decoration, differentiable: bool) -> Self {
        ByFractions(self.0.capped(decoration, differentiable))
    }
    fn is_one_value(&self) -> bool {
        self.0.is_one_value()
    }
    fn as_constant(&self) -> Self {
        ByFractions(self.0.as_constant())
    }
    fn is_not_negative(&self) -> bool {
        self.0.is_not_negative()
    }
    fn is_not_positive(&self) -> bool {
        self.0.is_not_positive()
    }
    fn is_never_above(&self, other: &Self) -> bool {
        self.0.is_never_above(&other.0)
    }
    fn single_value(&self) -> Option<Rational> {
        self.0.single_value()
    }

    fn ends(&self) -> Option<(End, End)> {
        self.0.ends()
    }
    fn between(lo: &End, hi: &End, decoration: Decoration, differentiable: bool) -> Self {
        let bound = |end: &End, direction: Round| match end {
            End::Number(number) => number.to_f64(direction),
            End::MinusInfinity => f64::NEG_INFINITY,
            End::PlusInfinity => f64::INFINITY,
        };
        let interval = Interval::new(bound(lo, Round::Down), bound(hi, Round::Up));
        ByFractions(Decorated::with(interval.unwrap(), decoration, differentiable))
    }
    /// Never answered here: the caller takes the exact ends.
    fn tight_ends(&self, _: &Rational, _: &Rational, _: Of<'_>) -> Option<(Self, Self)> {
        None
    }
    fn number_pown(value: &Rational, n: i64) -> Self {
        ByFractions(Double::number_pown(value, n))
    }
    fn number_sqrt(value: &Rational) -> Self {
        ByFractions(Double::number_sqrt(value))
    }
}
