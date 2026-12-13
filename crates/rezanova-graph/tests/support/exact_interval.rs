// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The second interval type of the evaluator (K1 specification G5): intervals with exact rational bounds, the
//! referee of the kernel's binary64 evaluation. Nothing is rounded: each operation gives the exact range of the
//! operation over its operands, from the definitions of `support::range`. Two operations cannot be exact in
//! rationals and are enclosures instead: the square root (bounds within one part in 2^300 of the true ones, on a
//! grid that holds every double; exact for the square of a rational), and the constants π and e (within 10^-50).

use rezanova_bigint::BigInt;
use rezanova_graph::base::exact::End;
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

/// Bounds of `√value`: the root itself for the square of a fraction, and otherwise the two neighbouring multiples
/// of `2^-k` around it.
///
/// `k` is at least 1074, so the grid holds every double; a double that is not below the root is therefore not below
/// the upper bound either, and the comparison with a correctly rounded binary64 root is exact however close the
/// value lies to the square of a double. (G8 found the need: a remainder's supremum within 10^-308 of 8.265625,
/// whose root lies that close below 2.875.) `k` is also large enough for [`ROOT_BITS`] leading bits of the root.
fn root_bounds(value: &Rational) -> (Rational, Rational) {
    if value.is_zero() {
        return (Rational::zero(), Rational::zero());
    }
    let (n, d) = (value.numerator(), value.denominator());
    // The square of a fraction: its root, exactly (a fraction in lowest terms is a square when both parts are).
    let (root_n, root_d) = (n.isqrt().expect("not negative"), d.isqrt().expect("positive"));
    if &(&root_n * &root_n) == n && &(&root_d * &root_d) == d {
        let root = Rational::new(root_n, root_d).unwrap();
        return (root.clone(), root);
    }
    // The root has about (bits of n − bits of d) / 2 bits before the point.
    let before = (n.bit_len() as i64 - d.bit_len() as i64).div_euclid(2);
    let k = (ROOT_BITS as i64 - before).max(1074) as u64;
    // ⌊√(n/d)·2^k⌋ is the whole root of ⌊n·4^k/d⌋.
    let (scaled, rest) = n.shl(2 * k).div_rem_floor(d);
    let below = scaled.isqrt().expect("the operand is not negative");
    let exact = rest.is_zero() && &below * &below == scaled;
    let scale = BigInt::ONE.shl(k);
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

    fn ends(&self) -> Option<(End, End)> {
        let end = |bound: &Ext| match bound {
            Ext::Neg => End::MinusInfinity,
            Ext::Fin(value) => End::Number(value.clone()),
            Ext::Pos => End::PlusInfinity,
        };
        self.range.as_ref().map(|(lo, hi)| (end(lo), end(hi)))
    }

    /// The numbers themselves, with the claim lowered as for any result: an unbounded enclosure is at most `dac`,
    /// and the flag needs at least `dac`.
    fn between(lo: &End, hi: &End, decoration: Decoration, differentiable: bool) -> Self {
        let bound = |end: &End| match end {
            End::MinusInfinity => Ext::Neg,
            End::Number(value) => Ext::Fin(value.clone()),
            End::PlusInfinity => Ext::Pos,
        };
        let (lo, hi) = (bound(lo), bound(hi));
        assert!(lo <= hi, "the ends of an enclosure are in order");
        let decoration = if decoration == Decoration::Com && (lo == Ext::Neg || hi == Ext::Pos) {
            Decoration::Dac
        } else {
            decoration
        };
        Exact {
            range: Some((lo, hi)),
            decoration,
            differentiable: differentiable && decoration >= Decoration::Dac,
        }
    }

    fn number_pown(value: &Rational, n: i64) -> Self {
        let (lo, hi) = power_bounds(value, n);
        Exact::input(Some((lo, hi)))
    }

    fn number_sqrt(value: &Rational) -> Self {
        let (lo, hi) = root_bounds(value);
        Exact::input(Some((fin(lo), fin(hi))))
    }
}

/// How many leading bits the referee keeps of a power too long to form.
const POWER_BITS: i64 = 600;

/// `value · 2^k` for any whole `k`.
fn scaled(value: &Rational, k: i64) -> Rational {
    let power = Rational::from_integer(BigInt::ONE.shl(k.unsigned_abs()));
    if k >= 0 {
        value * &power
    } else {
        value.checked_div(&power).unwrap()
    }
}

/// A positive number kept to [`POWER_BITS`] leading bits: not above it, or with `up` not below it.
fn narrowed(value: &Rational, up: bool) -> Rational {
    let k = POWER_BITS - (value.numerator().bit_len() as i64 - value.denominator().bit_len() as i64);
    let shifted = scaled(value, k);
    let whole = if up { shifted.ceil() } else { shifted.floor() };
    scaled(&Rational::from_integer(whole), -k)
}

/// Bounds of `value^n` for a power too long to form (`value` is not zero): within one part in 2^500 of it, or, when
/// it lies beyond every double, one bound far beyond the doubles and the other at zero or at infinity.
fn power_bounds(value: &Rational, n: i64) -> (Ext, Ext) {
    let negative = value.is_negative() && n % 2 != 0;
    let signed = |lo: Ext, hi: Ext| match (negative, lo, hi) {
        (false, lo, hi) => (lo, hi),
        (true, Ext::Fin(lo), Ext::Fin(hi)) => (fin(-hi), fin(-lo)),
        (true, Ext::Fin(lo), _) => (Ext::Neg, fin(-lo)),
        (true, ..) => unreachable!("a lower bound of a magnitude is a number"),
    };
    let magnitude = value.abs();
    let count = n.unsigned_abs();
    // The magnitude lies strictly between 2^(length − 1) and 2^(length + 1).
    let length = magnitude.numerator().bit_len() as i128 - magnitude.denominator().bit_len() as i128;
    let direction = if n > 0 { 1 } else { -1 };
    let (least, most) = (
        (direction * (length - direction)) * count as i128,
        (direction * (length + direction)) * count as i128,
    );
    let two_to = |k: i64| scaled(&Rational::one(), k);
    if least >= 1100 {
        return signed(fin(two_to(1100)), Ext::Pos);
    }
    if most <= -1200 {
        return signed(zero(), fin(two_to(-1200)));
    }
    // Binary powering on a lower and an upper bound, each cut outward after every product.
    let (mut lo, mut hi) = (magnitude.clone(), magnitude.clone());
    for bit in (0..63 - count.leading_zeros()).rev() {
        lo = narrowed(&(&lo * &lo), false);
        hi = narrowed(&(&hi * &hi), true);
        if (count >> bit) & 1 == 1 {
            lo = narrowed(&(&lo * &magnitude), false);
            hi = narrowed(&(&hi * &magnitude), true);
        }
    }
    if n < 0 {
        (lo, hi) = (hi.recip().unwrap(), lo.recip().unwrap());
    }
    signed(fin(lo), fin(hi))
}
