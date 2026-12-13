// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The referee of the interval tests (K1 specification G4): for each operation, the exact range over a box and what
//! is true of the operation there, written from the definitions in exact rationals. It shares nothing with the
//! kernel's interval code: no case analysis by signs, no rounding. A range is rounded once, outward, at the end.

use rezanova_bigint::BigInt;
use rezanova_graph::base::{Rational, Round};
use rezanova_graph::kernel::interval::Decoration::{self, Com, Dac, Def, Trv};
use rezanova_graph::kernel::interval::Interval;
use rezanova_graph::kernel::round::Format;

use super::small::Small;

/// A bound of an exact range: a rational, or an infinity.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Ext {
    Neg,
    Fin(Rational),
    Pos,
}
use Ext::{Fin, Neg, Pos};

/// The closed hull of an exact range, or `None` for the empty set.
pub type Range = Option<(Ext, Ext)>;

/// What is true of one operation on one box.
pub struct Truth {
    pub range: Range,
    /// `Com`: defined and continuous at each point of the box. `Dac`: its restriction to the box is continuous.
    /// `Def`: defined on all of the box. `Trv`: not defined on all of it.
    pub local: Decoration,
    /// The restriction to the box is continuously differentiable.
    pub differentiable: bool,
}

fn truth(lo: Ext, hi: Ext, local: Decoration, differentiable: bool) -> Truth {
    Truth {
        range: Some((lo, hi)),
        local,
        differentiable,
    }
}

const NOWHERE: Truth = Truth {
    range: None,
    local: Trv,
    differentiable: false,
};

/// A format whose values the referee can read exactly and round to.
pub trait Exact: Format {
    fn exact(self) -> Ext;
    /// The largest value not above `value` (a zero is `+0`).
    fn down(value: &Rational) -> Self;
    /// The smallest value not below `value` (a zero is `+0`).
    fn up(value: &Rational) -> Self;
    /// The same value with the same sign of zero.
    fn same(self, other: Self) -> bool;
}

impl Exact for f64 {
    fn exact(self) -> Ext {
        match Rational::from_f64(self) {
            Some(value) => Fin(value),
            None if self > 0.0 => Pos,
            None => Neg,
        }
    }
    fn down(value: &Rational) -> Self {
        let x = value.to_f64(Round::Down);
        if x == 0.0 { 0.0 } else { x }
    }
    fn up(value: &Rational) -> Self {
        let x = value.to_f64(Round::Up);
        if x == 0.0 { 0.0 } else { x }
    }
    fn same(self, other: Self) -> bool {
        self.to_bits() == other.to_bits()
    }
}

impl<const P: u32, const EMIN: i32, const EMAX: i32> Exact for Small<P, EMIN, EMAX> {
    fn exact(self) -> Ext {
        match (self.is_finite(), self.neg) {
            (true, _) => Fin(Small::exact(self)),
            (false, false) => Pos,
            (false, true) => Neg,
        }
    }
    fn down(value: &Rational) -> Self {
        Self::bounds_of(value).0
    }
    fn up(value: &Rational) -> Self {
        Self::bounds_of(value).1
    }
    fn same(self, other: Self) -> bool {
        Small::same(self, other)
    }
}

/// The exact bounds of an interval, or `None` for the empty one.
pub fn bounds<F: Exact>(x: Interval<F>) -> Range {
    (!x.is_empty()).then(|| (x.lo().exact(), x.hi().exact()))
}

/// The tightest interval of the format that contains a range.
pub fn hull<F: Exact>(range: &Range) -> Interval<F> {
    let Some((lo, hi)) = range else {
        return Interval::empty();
    };
    let lo = match lo {
        Neg => F::infinity(true),
        Fin(value) => F::down(value),
        Pos => panic!("a range starts at +∞"),
    };
    let hi = match hi {
        Pos => F::infinity(false),
        Fin(value) => F::up(value),
        Neg => panic!("a range ends at −∞"),
    };
    Interval::new(lo, hi).expect("a range's bounds are in order")
}

fn zero() -> Ext {
    Fin(Rational::zero())
}

fn whole(n: BigInt) -> Ext {
    Fin(Rational::from_integer(n))
}

fn opposite(a: &Ext) -> Ext {
    match a {
        Neg => Pos,
        Pos => Neg,
        Fin(value) => Fin(-value),
    }
}

fn sign(a: &Ext) -> i32 {
    match a {
        Neg => -1,
        Pos => 1,
        Fin(value) => value.signum(),
    }
}

/// `a + b`, never of opposite infinities.
fn plus(a: &Ext, b: &Ext) -> Ext {
    match (a, b) {
        (Fin(a), Fin(b)) => Fin(a + b),
        (Neg, Pos) | (Pos, Neg) => panic!("−∞ + ∞"),
        (Neg, _) | (_, Neg) => Neg,
        (Pos, _) | (_, Pos) => Pos,
    }
}

/// `a · b` as a bound: zero times an infinite bound is zero, because the infinity is never reached.
fn times(a: &Ext, b: &Ext) -> Ext {
    match (a, b) {
        (Fin(a), Fin(b)) => Fin(a * b),
        _ => match sign(a) * sign(b) {
            0 => zero(),
            1 => Pos,
            _ => Neg,
        },
    }
}

fn span(candidates: &[Ext]) -> (Ext, Ext) {
    (
        candidates.iter().min().unwrap().clone(),
        candidates.iter().max().unwrap().clone(),
    )
}

fn union(parts: &[(Ext, Ext)]) -> Range {
    let lo = parts.iter().map(|part| &part.0).min()?.clone();
    let hi = parts.iter().map(|part| &part.1).max()?.clone();
    Some((lo, hi))
}

pub fn neg(x: &(Ext, Ext)) -> Truth {
    truth(opposite(&x.1), opposite(&x.0), Com, true)
}

pub fn add(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    truth(plus(&x.0, &y.0), plus(&x.1, &y.1), Com, true)
}

pub fn sub(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    truth(plus(&x.0, &opposite(&y.1)), plus(&x.1, &opposite(&y.0)), Com, true)
}

/// A product is monotone in each factor, so its extremes are at the corners of the box.
pub fn mul(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    let (lo, hi) = span(&[
        times(&x.0, &y.0),
        times(&x.0, &y.1),
        times(&x.1, &y.0),
        times(&x.1, &y.1),
    ]);
    truth(lo, hi, Com, true)
}

/// One end of a range of positive divisors: the limit at zero, a value, or the limit at +∞.
enum End {
    Zero,
    At(Rational),
    Infinite,
}

/// `x / y` at one bound of `x` and one end of the divisors; `None` for an infinity over an infinity, whose values
/// lie between those of the other corners.
fn over(x: &Ext, y: &End) -> Option<Ext> {
    Some(match (x, y) {
        (Fin(x), End::At(y)) => Fin(x.checked_div(y).unwrap()),
        (_, End::At(_)) => x.clone(),
        (_, End::Zero) => match sign(x) {
            0 => zero(),
            1 => Pos,
            _ => Neg,
        },
        (Fin(_), End::Infinite) => zero(),
        (_, End::Infinite) => return None,
    })
}

/// The quotients of `[a, b]` by the positive divisors between two ends: monotone in each, so at the corners.
fn quotients(a: &Ext, b: &Ext, low: &End, high: &End) -> (Ext, Ext) {
    let corners = [over(a, low), over(a, high), over(b, low), over(b, high)];
    span(&corners.into_iter().flatten().collect::<Vec<_>>())
}

fn end(value: &Ext) -> End {
    match value {
        Fin(value) => End::At(value.clone()),
        _ => End::Infinite,
    }
}

/// `x / y` over the divisors that are not zero: the positive ones and the negative ones apart.
pub fn div(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    let (c, d) = y;
    if *c == zero() && *d == zero() {
        return NOWHERE;
    }
    let mut parts = Vec::new();
    if *d > zero() {
        let low = if *c > zero() { end(c) } else { End::Zero };
        parts.push(quotients(&x.0, &x.1, &low, &end(d)));
    }
    if *c < zero() {
        // x / y = (−x) / (−y).
        let low = if *d < zero() { end(&opposite(d)) } else { End::Zero };
        parts.push(quotients(&opposite(&x.1), &opposite(&x.0), &low, &end(&opposite(c))));
    }
    let everywhere = *c > zero() || *d < zero();
    Truth {
        range: union(&parts),
        local: if everywhere { Com } else { Trv },
        differentiable: everywhere,
    }
}

fn power(x: &Ext, n: i64) -> Ext {
    match x {
        Fin(value) => Fin(value.pow(n).expect("zero is not raised to a negative power")),
        _ if n < 0 => zero(),
        Neg if n % 2 != 0 => Neg,
        _ => Pos,
    }
}

/// `x^n`: monotone on each side of zero.
pub fn pown(x: &(Ext, Ext), n: i64) -> Truth {
    let (a, b) = x;
    if n == 0 {
        return truth(whole(BigInt::ONE), whole(BigInt::ONE), Com, true);
    }
    let inside = *a < zero() && *b > zero();
    if n > 0 {
        let mut candidates = vec![power(a, n), power(b, n)];
        if inside {
            candidates.push(zero());
        }
        let (lo, hi) = span(&candidates);
        return truth(lo, hi, Com, true);
    }
    if *a == zero() && *b == zero() {
        return NOWHERE;
    }
    if *a > zero() || *b < zero() {
        let (lo, hi) = span(&[power(a, n), power(b, n)]);
        return truth(lo, hi, Com, true);
    }
    // Zero is in x: beside it the power is unbounded.
    let mut parts = Vec::new();
    if *b > zero() {
        parts.push((power(b, n), Pos));
    }
    if *a < zero() {
        parts.push(if n % 2 == 0 {
            (power(a, n), Pos)
        } else {
            (Neg, power(a, n))
        });
    }
    Truth {
        range: union(&parts),
        local: Trv,
        differentiable: false,
    }
}

pub fn abs(x: &(Ext, Ext)) -> Truth {
    let (a, b) = x;
    let (lo, hi) = if *a >= zero() {
        (a.clone(), b.clone())
    } else if *b <= zero() {
        (opposite(b), opposite(a))
    } else {
        (zero(), opposite(a).max(b.clone()))
    };
    truth(lo, hi, Com, *a >= zero() || *b <= zero())
}

pub fn min(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    let one_everywhere = x.1 <= y.0 || y.1 <= x.0;
    truth(
        x.0.clone().min(y.0.clone()),
        x.1.clone().min(y.1.clone()),
        Com,
        one_everywhere,
    )
}

pub fn max(x: &(Ext, Ext), y: &(Ext, Ext)) -> Truth {
    let one_everywhere = x.1 <= y.0 || y.1 <= x.0;
    truth(
        x.0.clone().max(y.0.clone()),
        x.1.clone().max(y.1.clone()),
        Com,
        one_everywhere,
    )
}

#[derive(Clone, Copy, Debug)]
pub enum Step {
    Floor,
    Ceil,
    Trunc,
    Round,
}

/// A step function: its values at the bounds, and whether one of its jump points lies in the box.
pub fn step(x: &(Ext, Ext), kind: Step) -> Truth {
    let value = |bound: &Ext| match bound {
        Fin(value) => whole(match kind {
            Step::Floor => value.floor(),
            Step::Ceil => value.ceil(),
            Step::Trunc => value.trunc(),
            Step::Round => value.round_ties_even(),
        }),
        infinite => infinite.clone(),
    };
    let (lo, hi) = (value(&x.0), value(&x.1));
    let (Fin(a), Fin(b)) = x else {
        return truth(lo, hi, Def, false);
    };
    if lo != hi {
        return truth(lo, hi, Def, false);
    }
    let half = Rational::new(BigInt::ONE, BigInt::from(2)).unwrap();
    let jump_inside = match kind {
        // The whole numbers in [a, b] are ⌈a⌉ to ⌊b⌋.
        Step::Floor | Step::Ceil => a.ceil() <= b.floor(),
        // Truncation jumps at every whole number but zero.
        Step::Trunc => a.ceil() <= b.floor() && !(a.ceil().is_zero() && b.floor().is_zero()),
        // Rounding jumps at the halves: k + 1/2 in [a, b].
        Step::Round => (a - &half).ceil() <= (b - &half).floor(),
    };
    truth(lo, hi, if jump_inside { Dac } else { Com }, true)
}

pub fn sign_of(x: &(Ext, Ext)) -> Truth {
    let (lo, hi) = (sign(&x.0), sign(&x.1));
    let local = if lo != hi {
        Def
    } else if lo == 0 {
        Dac
    } else {
        Com
    };
    truth(whole(BigInt::from(lo)), whole(BigInt::from(hi)), local, lo == hi)
}

/// `x − y·⌊x/y⌋` at one point.
pub fn modulo_at(x: &Rational, y: &Rational) -> Rational {
    let quotient = Rational::from_integer(x.checked_div(y).expect("the divisor is not zero").floor());
    x - &(y * &quotient)
}

/// The floored remainder on a box. Its exact range is given where the divisor is one value; for an interval of
/// divisors only what is true of it is given (`range` is then the whole of `[0, y)` as an outer bound).
pub struct ModuloTruth {
    pub truth: Truth,
    pub range_is_exact: bool,
}

pub fn modulo(x: &(Ext, Ext), y: &(Ext, Ext)) -> ModuloTruth {
    let (c, d) = y;
    if *c == zero() && *d == zero() {
        return ModuloTruth {
            truth: NOWHERE,
            range_is_exact: true,
        };
    }
    if *c <= zero() && *d >= zero() {
        let outer = Truth {
            range: Some(y.clone()),
            local: Trv,
            differentiable: false,
        };
        return ModuloTruth {
            truth: outer,
            range_is_exact: false,
        };
    }
    // Between zero and y, on y's side.
    let all = if *c > zero() {
        (zero(), d.clone())
    } else {
        (c.clone(), zero())
    };
    let jumps = |exact: bool| ModuloTruth {
        truth: truth(all.0.clone(), all.1.clone(), Def, false),
        range_is_exact: exact,
    };
    let point = c == d;
    let (Fin(a), Fin(b), Fin(c), Fin(d)) = (&x.0, &x.1, c, d) else {
        // An unbounded box crosses every multiple of y, unless y itself is unbounded.
        return jumps(point);
    };
    // x/y is monotone in x and in y, so its extremes over the box are at corners.
    let corners = [a.checked_div(c), a.checked_div(d), b.checked_div(c), b.checked_div(d)].map(Option::unwrap);
    let (least, most) = (corners.iter().min().unwrap(), corners.iter().max().unwrap());
    if least.floor() != most.floor() {
        return jumps(point);
    }
    // One whole quotient q on the box: the remainder is x − q·y there. It jumps where x/y is a whole number.
    let local = if least.is_integer() { Dac } else { Com };
    let (lo, hi) = (modulo_at(a, c), modulo_at(b, c));
    ModuloTruth {
        truth: truth(Fin(lo), Fin(hi), local, true),
        range_is_exact: point,
    }
}
