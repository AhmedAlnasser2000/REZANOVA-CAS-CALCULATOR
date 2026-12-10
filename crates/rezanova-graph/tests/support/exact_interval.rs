// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The second interval type of the evaluator (K1 specification G5): intervals with exact rational bounds, the
//! referee of the kernel's binary64 evaluation. Nothing is rounded: each operation gives the exact range of the
//! operation over its operands, from the definitions of `support::range`. Two operations cannot be exact in
//! rationals and are enclosures instead: the square root (bounds within one part in 2^300 of the true ones, exact
//! for the square of a rational), and the constants π and e (within 10^-50).

use rezanova_bigint::BigInt;
use rezanova_graph::base::{Constant, Decoration, Enclosure, Rational};

use super::range::{self, Ext, Range, Step, Truth};

/// An exact interval with what is proved about the function that produced it.
#[derive(Clone, Debug, PartialEq)]
pub struct Exact {
    pub range: Range,
    pub decoration: Decoration,
    pub differentiable: bool,
}

/// How many bits of a square root are kept beyond its leading one.
const ROOT_BITS: u64 = 300;

fn fin(value: Rational) -> Ext {
    Ext::Fin(value)
}

fn zero() -> Ext {
    fin(Rational::zero())
}

/// The rule of propagation, as the kernel's: the weakest claim, lowered for an empty or an unbounded result.
fn combine(inputs: &[&Exact], truth: Truth) -> Exact {
    let mut decoration = truth.local;
    let mut differentiable = truth.differentiable;
    for input in inputs {
        decoration = decoration.min(input.decoration);
        differentiable = differentiable && input.differentiable;
    }
    decoration = match &truth.range {
        None => Decoration::Trv,
        Some((lo, hi)) if decoration == Decoration::Com && (*lo == Ext::Neg || *hi == Ext::Pos) => Decoration::Dac,
        Some(_) => decoration,
    };
    Exact {
        range: truth.range,
        decoration,
        differentiable: differentiable && decoration >= Decoration::Dac,
    }
}

impl Exact {
    /// An input box: the interval with the strongest claim that is true of it.
    pub fn input(range: Range) -> Exact {
        let truth = Truth {
            range,
            local: Decoration::Com,
            differentiable: true,
        };
        combine(&[], truth)
    }

    fn one(&self, truth: impl FnOnce(&(Ext, Ext)) -> Truth) -> Exact {
        match &self.range {
            Some(x) => combine(&[self], truth(x)),
            None => Exact::nowhere(),
        }
    }

    fn two(&self, other: &Exact, truth: impl FnOnce(&(Ext, Ext), &(Ext, Ext)) -> Truth) -> Exact {
        match (&self.range, &other.range) {
            (Some(x), Some(y)) => combine(&[self, other], truth(x, y)),
            _ => Exact::nowhere(),
        }
    }
}

/// `⌊√(n/d)·2^k⌋ / 2^k`-style bounds: the largest and the smallest rational of the chosen fineness around `√value`,
/// equal when `value` is the square of a rational.
fn root_bounds(value: &Rational) -> (Rational, Rational) {
    if value.is_zero() {
        return (Rational::zero(), Rational::zero());
    }
    // √(n/d) = √(n·d) / d, and √(n·d·4^k) is taken as a whole number.
    let product = value.numerator() * value.denominator();
    let k = ROOT_BITS.saturating_sub(product.bit_len() / 2);
    let scaled = product.shl(2 * k);
    let below = scaled.isqrt().expect("the operand is not negative");
    let exact = &below * &below == scaled;
    let scale = value.denominator().shl(k);
    let bound = |whole: BigInt| Rational::new(whole, scale.clone()).unwrap();
    let above = if exact {
        below.clone()
    } else {
        below.clone() + BigInt::ONE
    };
    (bound(below), bound(above))
}

fn square_root(x: &(Ext, Ext)) -> Truth {
    let (a, b) = x;
    if *b < zero() {
        return Truth {
            range: None,
            local: Decoration::Trv,
            differentiable: false,
        };
    }
    let lo = match a {
        Ext::Fin(a) if a.is_positive() => fin(root_bounds(a).0),
        _ => zero(),
    };
    let hi = match b {
        Ext::Fin(b) => fin(root_bounds(b).1),
        _ => Ext::Pos,
    };
    let defined = *a >= zero();
    Truth {
        range: Some((lo, hi)),
        local: if defined { Decoration::Com } else { Decoration::Trv },
        differentiable: *a > zero(),
    }
}

/// The floored remainder, with the same enclosures as the kernel takes, in exact arithmetic: `x − q·y` where one
/// whole quotient covers the box, all of `[0, y)` elsewhere (and not above a dividend that is not negative).
fn remainder(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    let referee = range::modulo(x, y);
    if referee.range_is_exact && referee.truth.local != Decoration::Def {
        return referee.truth;
    }
    let (c, d) = y;
    if *c <= zero() && *d >= zero() {
        return referee.truth;
    }
    if *d < zero() {
        // mod(x, y) = −mod(−x, −y).
        let mirrored = remainder(&opposite(x), &opposite(y));
        return Truth {
            range: mirrored.range.map(|r| opposite(&r)),
            ..mirrored
        };
    }
    let (a, b) = x;
    let top = if *a >= zero() {
        b.clone().min(d.clone())
    } else {
        d.clone()
    };
    if referee.truth.local == Decoration::Def {
        return Truth {
            range: Some((zero(), top)),
            ..referee.truth
        };
    }
    // One whole quotient q on a box with an interval of divisors.
    let (Ext::Fin(a), Ext::Fin(d)) = (a, d) else {
        unreachable!("one quotient needs a bounded box")
    };
    let Ext::Fin(c) = c else {
        unreachable!("a positive divisor has a finite lower bound")
    };
    let at_least = if a.is_negative() { c } else { d };
    let q = fin(Rational::from_integer(a.checked_div(at_least).unwrap().floor()));
    let difference = range::sub(x, &range::mul(&(q.clone(), q), y).range.unwrap())
        .range
        .unwrap();
    let clipped = (difference.0.max(zero()), difference.1.min(top));
    Truth {
        range: Some(clipped),
        ..referee.truth
    }
}

fn opposite(x: &(Ext, Ext)) -> (Ext, Ext) {
    range::neg(x).range.unwrap()
}

fn decimal(text: &str) -> Rational {
    Rational::from_decimal(text).unwrap()
}

impl Enclosure for Exact {
    fn number(value: &Rational) -> Self {
        Exact::input(Some((fin(value.clone()), fin(value.clone()))))
    }

    fn constant(constant: Constant) -> Self {
        let digits = match constant {
            Constant::Pi => "3.14159265358979323846264338327950288419716939937510",
            Constant::E => "2.71828182845904523536028747135266249775724709369995",
        };
        let (value, slack) = (decimal(digits), decimal("1e-50"));
        Exact::input(Some((fin(&value - &slack), fin(&value + &slack))))
    }

    fn nowhere() -> Self {
        Exact {
            range: None,
            decoration: Decoration::Trv,
            differentiable: false,
        }
    }

    fn neg(&self) -> Self {
        self.one(range::neg)
    }
    fn sqrt(&self) -> Self {
        self.one(square_root)
    }
    fn abs(&self) -> Self {
        self.one(range::abs)
    }
    fn floor(&self) -> Self {
        self.one(|x| range::step(x, Step::Floor))
    }
    fn ceil(&self) -> Self {
        self.one(|x| range::step(x, Step::Ceil))
    }
    fn round(&self) -> Self {
        self.one(|x| range::step(x, Step::Round))
    }
    fn sign(&self) -> Self {
        self.one(range::sign_of)
    }
    fn pown(&self, n: i64) -> Self {
        self.one(|x| range::pown(x, n))
    }
    fn add(&self, other: &Self) -> Self {
        self.two(other, range::add)
    }
    fn sub(&self, other: &Self) -> Self {
        self.two(other, range::sub)
    }
    fn mul(&self, other: &Self) -> Self {
        self.two(other, range::mul)
    }
    fn div(&self, other: &Self) -> Self {
        self.two(other, range::div)
    }
    fn min(&self, other: &Self) -> Self {
        self.two(other, range::min)
    }
    fn max(&self, other: &Self) -> Self {
        self.two(other, range::max)
    }
    fn modulo(&self, other: &Self) -> Self {
        self.two(other, remainder)
    }

    fn decoration(&self) -> Decoration {
        self.decoration
    }
    fn is_differentiable(&self) -> bool {
        self.differentiable
    }
    fn capped(&self, decoration: Decoration, differentiable: bool) -> Self {
        let lowered = self.decoration.min(decoration);
        let differentiable = self.differentiable && differentiable && lowered >= Decoration::Dac;
        Exact {
            range: self.range.clone(),
            decoration: lowered,
            differentiable,
        }
    }

    fn is_one_value(&self) -> bool {
        matches!(&self.range, Some((Ext::Fin(lo), Ext::Fin(hi))) if lo == hi)
    }
    fn as_constant(&self) -> Self {
        Exact {
            range: self.range.clone(),
            decoration: self.decoration.max(Decoration::Dac),
            differentiable: true,
        }
    }

    fn is_not_negative(&self) -> bool {
        self.range.as_ref().is_some_and(|(lo, _)| *lo >= zero())
    }
    fn is_not_positive(&self) -> bool {
        self.range.as_ref().is_some_and(|(_, hi)| *hi <= zero())
    }
    fn is_never_above(&self, other: &Self) -> bool {
        match (&self.range, &other.range) {
            (Some((_, hi)), Some((lo, _))) => hi <= lo,
            _ => false,
        }
    }
    fn single_value(&self) -> Option<Rational> {
        match &self.range {
            Some((Ext::Fin(lo), Ext::Fin(hi))) if lo == hi => Some(lo.clone()),
            _ => None,
        }
    }
}
