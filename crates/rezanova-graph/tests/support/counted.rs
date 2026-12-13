// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's binary64 intervals, counting how often the evaluator reads an enclosure's exact ends: that is how
//! every decision and every line that the fast paths of K1 specification G10 did not answer is answered, from
//! fractions. A test can so say that the usual cases of a graph are answered without them, which no result shows.

use std::cell::Cell;

use rezanova_graph::base::exact::End;
use rezanova_graph::base::interval::Of;
use rezanova_graph::base::{Constant, Decoration, Enclosure, Rational};
use rezanova_graph::kernel::interval::Decorated;

thread_local! {
    static READ: Cell<u64> = const { Cell::new(0) };
}

/// How often exact ends were read on this thread since the last call, which sets the count to zero.
pub fn exact_ends_read() -> u64 {
    READ.with(|read| read.replace(0))
}

/// A binary64 interval of the kernel that counts how often its exact ends are read.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Counted(pub Decorated<f64>);

type Double = Decorated<f64>;

impl Enclosure for Counted {
    fn number(value: &Rational) -> Self {
        Counted(Double::number(value))
    }
    fn constant(constant: Constant) -> Self {
        Counted(Double::constant(constant))
    }
    fn nowhere() -> Self {
        Counted(Double::nowhere())
    }

    fn neg(&self) -> Self {
        Counted(Enclosure::neg(&self.0))
    }
    fn sqrt(&self) -> Self {
        Counted(Enclosure::sqrt(&self.0))
    }
    fn abs(&self) -> Self {
        Counted(Enclosure::abs(&self.0))
    }
    fn floor(&self) -> Self {
        Counted(Enclosure::floor(&self.0))
    }
    fn ceil(&self) -> Self {
        Counted(Enclosure::ceil(&self.0))
    }
    fn round(&self) -> Self {
        Counted(Enclosure::round(&self.0))
    }
    fn sign(&self) -> Self {
        Counted(Enclosure::sign(&self.0))
    }
    fn pown(&self, n: i64) -> Self {
        Counted(Enclosure::pown(&self.0, n))
    }
    fn add(&self, other: &Self) -> Self {
        Counted(Enclosure::add(&self.0, &other.0))
    }
    fn sub(&self, other: &Self) -> Self {
        Counted(Enclosure::sub(&self.0, &other.0))
    }
    fn mul(&self, other: &Self) -> Self {
        Counted(Enclosure::mul(&self.0, &other.0))
    }
    fn div(&self, other: &Self) -> Self {
        Counted(Enclosure::div(&self.0, &other.0))
    }
    fn min(&self, other: &Self) -> Self {
        Counted(Enclosure::min(&self.0, &other.0))
    }
    fn max(&self, other: &Self) -> Self {
        Counted(Enclosure::max(&self.0, &other.0))
    }
    fn modulo(&self, other: &Self) -> Self {
        Counted(Enclosure::modulo(&self.0, &other.0))
    }

    fn decoration(&self) -> Decoration {
        Enclosure::decoration(&self.0)
    }
    fn is_differentiable(&self) -> bool {
        Enclosure::is_differentiable(&self.0)
    }
    fn capped(&self, decoration: Decoration, differentiable: bool) -> Self {
        Counted(self.0.capped(decoration, differentiable))
    }
    fn is_one_value(&self) -> bool {
        self.0.is_one_value()
    }
    fn as_constant(&self) -> Self {
        Counted(self.0.as_constant())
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
        READ.with(|read| read.set(read.get() + 1));
        self.0.ends()
    }
    fn between(lo: &End, hi: &End, decoration: Decoration, differentiable: bool) -> Self {
        Counted(Double::between(lo, hi, decoration, differentiable))
    }
    fn is_nowhere(&self) -> bool {
        self.0.is_nowhere()
    }
    fn span(lo: &Self, hi: &Self, decoration: Decoration, differentiable: bool) -> Self {
        Counted(Double::span(&lo.0, &hi.0, decoration, differentiable))
    }
    fn tight_ends(&self, p: &Rational, q: &Rational, of: Of<'_>) -> Option<(Self, Self)> {
        let (lo, hi) = self.0.tight_ends(p, q, of)?;
        Some((Counted(lo), Counted(hi)))
    }
    fn whole_quotient_guess(&self, divisor: &Self) -> Option<Rational> {
        self.0.whole_quotient_guess(&divisor.0)
    }
    fn number_pown(value: &Rational, n: i64) -> Self {
        Counted(Double::number_pown(value, n))
    }
    fn number_sqrt(value: &Rational) -> Self {
        Counted(Double::number_sqrt(value))
    }
}
