// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The comparisons of the interval tests (K1 specification G4), for any format the referee can read: the kernel's
//! result for a box against what the definitions give (`support::range`).

use core::ops::{Add, Div, Mul, Neg, Sub};

use rezanova_bigint::BigInt;
use rezanova_graph::base::Rational;
use rezanova_graph::kernel::interval::{Decorated, Decoration, Interval};
use rezanova_graph::kernel::round;

use super::range::{self, Exact, Ext, Step, Truth};

/// What the kernel must return for inputs that carry their strongest decoration.
pub fn expected<F: Exact>(inputs: &[Interval<F>], truth: &Truth) -> (Interval<F>, Decoration, bool) {
    let interval = range::hull::<F>(&truth.range);
    let mut decoration = truth.local;
    for input in inputs {
        decoration = decoration.min(Decorated::new(*input).decoration());
    }
    if interval.is_empty() {
        decoration = Decoration::Trv;
    } else if decoration == Decoration::Com && !interval.is_bounded() {
        decoration = Decoration::Dac;
    }
    (
        interval,
        decoration,
        truth.differentiable && decoration >= Decoration::Dac,
    )
}

pub fn same<F: Exact>(a: Interval<F>, b: Interval<F>) -> bool {
    a.lo().same(b.lo()) && a.hi().same(b.hi())
}

pub fn agree<F: Exact>(what: &str, inputs: &[Interval<F>], bare: Interval<F>, got: Decorated<F>, truth: &Truth) {
    let want = expected(inputs, truth);
    assert!(
        same(got.interval(), want.0) && got.decoration() == want.1 && got.is_differentiable() == want.2,
        "{what} of {inputs:?}: got {got:?}, expected {want:?}"
    );
    assert!(
        same(bare, want.0),
        "{what} of {inputs:?} without decorations: got {bare:?}, expected {:?}",
        want.0
    );
}

/// The square root has no rational range: its bounds are checked by squaring them.
pub fn root_agrees<F: Exact>(x: Interval<F>) {
    let got = Decorated::new(x).sqrt();
    let (lo, hi) = (got.interval().lo(), got.interval().hi());
    let Some((a, b)) = range::bounds(x) else {
        assert!(
            got.interval().is_empty() && got.decoration() == Decoration::Trv,
            "the root of the empty interval"
        );
        return;
    };
    let zero = Ext::Fin(Rational::zero());
    if b < zero {
        assert!(
            got.interval().is_empty() && got.decoration() == Decoration::Trv,
            "the root of {x:?}: got {got:?}"
        );
        return;
    }
    let square = |v: F| match v.exact() {
        Ext::Fin(v) => Ext::Fin(&v * &v),
        infinite => infinite,
    };
    let low = a.clone().max(zero.clone());
    // lo is the largest value whose square is not above the lower bound; hi the smallest whose square is not below.
    let lo_is_tight = square(lo) <= low && square(round::succ(lo)) > low && lo >= round::zero();
    let hi_is_tight = square(hi) >= b && (hi == round::zero() || square(round::pred(hi)) < b);
    let mut decoration = if a >= zero {
        Decorated::new(x).decoration()
    } else {
        Decoration::Trv
    };
    if decoration == Decoration::Com && !got.interval().is_bounded() {
        decoration = Decoration::Dac;
    }
    let differentiable = a > zero && decoration >= Decoration::Dac;
    assert!(
        lo_is_tight && hi_is_tight && got.decoration() == decoration && got.is_differentiable() == differentiable,
        "the root of {x:?}: got {got:?}"
    );
    assert!(same(x.sqrt(), got.interval()), "the root of {x:?} without decorations");
}

/// Points of a box for the containment check of the remainder: the bounds, points between them, and for an infinite
/// bound a few values far out.
pub fn samples(bounds: &(Ext, Ext)) -> Vec<Rational> {
    let far = Rational::from(1 << 20);
    let finite = |bound: &Ext, other: &Ext| match (bound, other) {
        (Ext::Fin(value), _) => value.clone(),
        (Ext::Neg, Ext::Fin(other)) => other - &far,
        (Ext::Pos, Ext::Fin(other)) => other + &far,
        (Ext::Neg, _) => -&far,
        (Ext::Pos, _) => far.clone(),
    };
    let (a, b) = (finite(&bounds.0, &bounds.1), finite(&bounds.1, &bounds.0));
    let step = &(&b - &a) * &Rational::new(BigInt::ONE, BigInt::from(8)).unwrap();
    (0..=8).map(|k| &a + &(&step * &Rational::from(k))).collect()
}

/// Whether `x / y` reaches `limit` in size at a corner of a bounded box.
pub fn quotient_beyond(x: &(Ext, Ext), y: &(Ext, Ext), limit: i64) -> bool {
    let (Ext::Fin(a), Ext::Fin(b), Ext::Fin(c), Ext::Fin(d)) = (&x.0, &x.1, &y.0, &y.1) else {
        return false;
    };
    let limit = Rational::from(limit);
    [(a, c), (a, d), (b, c), (b, d)]
        .iter()
        .any(|(u, v)| u.checked_div(v).is_some_and(|q| q.abs() >= limit))
}

pub fn remainder_agrees<F: Exact>(x: Interval<F>, y: Interval<F>, bx: &(Ext, Ext), by: &(Ext, Ext)) {
    let (bare, got) = (x.modulo(y), Decorated::new(x).modulo(Decorated::new(y)));
    let referee = range::modulo(bx, by);
    let want = expected(&[x, y], &referee.truth);
    assert!(
        same(bare, got.interval()),
        "the remainder of {x:?} by {y:?} without decorations"
    );
    if referee.range_is_exact {
        agree("the remainder", &[x, y], bare, got, &referee.truth);
        return;
    }
    // An interval of divisors: the enclosure is checked to contain, and the decoration and the flag are exact,
    // unless a quotient at a corner of the box is too large for the format to hold its whole part (2^P or more):
    // there the kernel may claim less, never more.
    let as_claimed = got.decoration() == want.1 && got.is_differentiable() == want.2;
    let claims_less = got.decoration() == Decoration::Def && !got.is_differentiable() && want.1 > Decoration::Def;
    assert!(
        as_claimed || (claims_less && quotient_beyond(bx, by, 1 << F::P)),
        "the remainder of {x:?} by {y:?}: got {got:?}, expected {:?} and {}",
        want.1,
        want.2
    );
    let (lo, hi) = (got.interval().lo().exact(), got.interval().hi().exact());
    // A remainder lies between zero and the divisor, on the divisor's side.
    let zero = Ext::Fin(Rational::zero());
    assert!(
        lo >= by.0.clone().min(zero.clone()) && hi <= by.1.clone().max(zero),
        "the remainder of {x:?} by {y:?} leaves the divisor's range: {got:?}"
    );
    for u in samples(bx) {
        for v in samples(by).iter().filter(|v| !v.is_zero()) {
            let value = Ext::Fin(range::modulo_at(&u, v));
            assert!(
                lo <= value && value <= hi,
                "the remainder of {u:?} by {v:?} is outside {got:?} ({x:?}, {y:?})"
            );
        }
    }
}

/// Every operation of one interval, against the referee.
pub fn one_interval<F: Exact>(x: Interval<F>, powers: i64) {
    let dx = Decorated::new(x);
    root_agrees(x);
    let Some(bounds) = range::bounds(x) else {
        for got in [
            dx.neg(),
            dx.abs(),
            dx.floor(),
            dx.ceil(),
            dx.trunc(),
            dx.round(),
            dx.sign(),
            dx.pown(3),
        ] {
            assert!(got.interval().is_empty() && got.decoration() == Decoration::Trv && !got.is_differentiable());
        }
        return;
    };
    agree("the opposite", &[x], x.neg(), dx.neg(), &range::neg(&bounds));
    agree("the absolute value", &[x], x.abs(), dx.abs(), &range::abs(&bounds));
    agree(
        "the floor",
        &[x],
        x.floor(),
        dx.floor(),
        &range::step(&bounds, Step::Floor),
    );
    agree(
        "the ceiling",
        &[x],
        x.ceil(),
        dx.ceil(),
        &range::step(&bounds, Step::Ceil),
    );
    agree(
        "the truncation",
        &[x],
        x.trunc(),
        dx.trunc(),
        &range::step(&bounds, Step::Trunc),
    );
    agree(
        "the rounding",
        &[x],
        x.round(),
        dx.round(),
        &range::step(&bounds, Step::Round),
    );
    agree("the sign", &[x], x.sign(), dx.sign(), &range::sign_of(&bounds));
    for n in -powers..=powers {
        agree(
            &format!("the power {n}"),
            &[x],
            x.pown(n),
            dx.pown(n),
            &range::pown(&bounds, n),
        );
    }
}

/// Every operation of two intervals, against the referee.
pub fn one_pair<F: Exact>(x: Interval<F>, y: Interval<F>) {
    let (dx, dy) = (Decorated::new(x), Decorated::new(y));
    let (Some(bx), Some(by)) = (range::bounds(x), range::bounds(y)) else {
        for got in [
            dx.add(dy),
            dx.sub(dy),
            dx.mul(dy),
            dx.div(dy),
            dx.min(dy),
            dx.max(dy),
            dx.modulo(dy),
        ] {
            assert!(
                got.interval().is_empty() && got.decoration() == Decoration::Trv,
                "{x:?}, {y:?}"
            );
        }
        return;
    };
    agree("the sum", &[x, y], x.add(y), dx.add(dy), &range::add(&bx, &by));
    agree("the difference", &[x, y], x.sub(y), dx.sub(dy), &range::sub(&bx, &by));
    agree("the product", &[x, y], x.mul(y), dx.mul(dy), &range::mul(&bx, &by));
    agree("the quotient", &[x, y], x.div(y), dx.div(dy), &range::div(&bx, &by));
    agree("the smaller", &[x, y], x.min(y), dx.min(dy), &range::min(&bx, &by));
    agree("the larger", &[x, y], x.max(y), dx.max(dy), &range::max(&bx, &by));
    remainder_agrees(x, y, &bx, &by);
}
