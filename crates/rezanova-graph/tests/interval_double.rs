// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's intervals on doubles (K1 specification G4), against the exact rationals: for generated boxes, each
//! result is the tightest interval that contains the exact range, and its decoration and "differentiable" flag are
//! what the definitions give (`support::range`). The boxes are generated from fixed seeds and placed where the
//! operations change behaviour: zero inside and at a bound, infinite bounds, single values, whole numbers and halves
//! (where the step functions jump), multiples of the divisor (where the remainder jumps), the ends of the range.

mod support;

use core::f64::consts::TAU;
use core::ops::{Add, Div, Mul};

use rezanova_graph::kernel::interval::{Decorated, Decoration, Interval};
use support::{LARGE, Rng, SMALL, check, next_down, next_up};

fn bound(rng: &mut Rng) -> f64 {
    let sign = if rng.flip() { 1.0 } else { -1.0 };
    match rng.below(12) {
        0..=3 => rng.double(),
        4 | 5 => rng.range(-40, 40) as f64 / 2.0,
        6 => rng.range(-2000, 2000) as f64 / 64.0,
        7 => rng.range(-12, 12) as f64,
        8 => sign * f64::INFINITY,
        9 => sign * 0.0,
        10 => sign * f64::MAX,
        _ => sign * f64::from_bits(rng.below(4)),
    }
}

fn finite(rng: &mut Rng) -> f64 {
    loop {
        let x = bound(rng);
        if x.is_finite() {
            return x;
        }
    }
}

/// `x` moved up by a few doubles.
fn a_little_above(rng: &mut Rng, x: f64) -> f64 {
    let mut y = x;
    for _ in 0..rng.below(4) {
        if next_up(y).is_finite() {
            y = next_up(y);
        }
    }
    y
}

fn interval(rng: &mut Rng) -> Interval<f64> {
    match rng.below(40) {
        0 => Interval::empty(),
        1..=7 => Interval::point(finite(rng)).unwrap(),
        8..=15 => {
            let a = finite(rng);
            Interval::new(a, a_little_above(rng, a)).unwrap()
        }
        _ => loop {
            let (a, b) = (bound(rng), bound(rng));
            if let Some(interval) = Interval::new(if a <= b { a } else { b }, if a <= b { b } else { a }) {
                return interval;
            }
        },
    }
}

/// A box for the remainder: a divisor of one value or a narrow one, and a dividend next to a multiple of it.
fn around_a_multiple(rng: &mut Rng) -> (Interval<f64>, Interval<f64>) {
    let divisors = [1.0, 2.0, 0.5, 3.0, 0.1, TAU, 1e-3, 360.0, 7.25];
    let c = divisors[rng.below(9) as usize] * if rng.below(4) == 0 { -1.0 } else { 1.0 };
    let d = if rng.below(3) == 0 { a_little_above(rng, c) } else { c };
    let multiple = rng.range(-50, 50) as f64 * c;
    let mut a = multiple;
    for _ in 0..rng.below(3) {
        a = next_down(a);
    }
    let width = [0.0, 0.25, 0.75, 1.5][rng.below(4) as usize] * c.abs();
    let b = a_little_above(rng, a + width);
    (Interval::new(a, b).unwrap(), Interval::new(c, d).unwrap())
}

fn boxes(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    for _ in 0..count {
        let (x, y) = (interval(&mut rng), interval(&mut rng));
        check::one_interval(x, 3);
        check::one_pair(x, y);
        let (x, y) = around_a_multiple(&mut rng);
        check::one_pair(x, y);
    }
}

#[test]
fn generated_boxes_against_the_definitions() {
    boxes(0x6734_0001, SMALL / 3);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn generated_boxes_against_the_definitions_large() {
    boxes(0x6734_0002, LARGE / 3);
}

#[test]
fn named_cases() {
    use Decoration::{Com, Dac, Def, Trv};
    let i = |lo: f64, hi: f64| Decorated::new(Interval::new(lo, hi).unwrap());
    let is = |got: Decorated<f64>, lo: f64, hi: f64, decoration: Decoration, differentiable: bool| {
        let same = got.interval().lo().to_bits() == lo.to_bits() && got.interval().hi().to_bits() == hi.to_bits();
        assert!(
            same && got.decoration() == decoration && got.is_differentiable() == differentiable,
            "got {got:?}, expected [{lo:e}, {hi:e}] {decoration:?} {differentiable}"
        );
    };
    let (inf, tiny) = (f64::INFINITY, f64::from_bits(1));
    // Exact results keep zero width; inexact ones are one place wide.
    is(i(1.0, 2.0).add(i(3.0, 4.0)), 4.0, 6.0, Com, true);
    is(i(0.1, 0.1).add(i(0.2, 0.2)), 0.3, 0.30000000000000004, Com, true);
    is(i(-1.0, 2.0).mul(i(-3.0, 0.5)), -6.0, 3.0, Com, true);
    // Overflow: unbounded, so no longer "common"; still defined, continuous and differentiable.
    is(i(1.0, f64::MAX).add(i(1.0, f64::MAX)), 2.0, inf, Dac, true);
    // Division: defined where the divisor is not zero.
    is(i(1.0, 2.0).div(i(4.0, 8.0)), 0.125, 0.5, Com, true);
    is(i(1.0, 2.0).div(i(0.0, 4.0)), 0.25, inf, Trv, false);
    is(i(1.0, 2.0).div(i(-1.0, 1.0)), -inf, inf, Trv, false);
    assert!(i(1.0, 2.0).div(i(0.0, 0.0)).interval().is_empty());
    // The square root: defined where the operand is not negative; no slope at zero.
    is(i(1.0, 4.0).sqrt(), 1.0, 2.0, Com, true);
    is(i(0.0, 4.0).sqrt(), 0.0, 2.0, Com, false);
    is(i(-1.0, 4.0).sqrt(), 0.0, 2.0, Trv, false);
    assert!(i(-2.0, -1.0).sqrt().interval().is_empty());
    // Whole powers: x^0 is 1 everywhere; an even power of a box across zero starts at zero.
    is(i(-5.0, 10.0).pown(0), 1.0, 1.0, Com, true);
    is(i(-3.0, 2.0).pown(2), 0.0, 9.0, Com, true);
    is(i(-3.0, 2.0).pown(3), -27.0, 8.0, Com, true);
    // 1/25 is not a double: the bound is the double just below it.
    is(i(-5.0, 3.0).pown(-2), 0.039999999999999994, inf, Trv, false);
    // The absolute value, the smaller and the larger: continuous everywhere, a kink where the box holds one.
    is(i(-1.0, 2.0).abs(), 0.0, 2.0, Com, false);
    is(i(0.0, 2.0).abs(), 0.0, 2.0, Com, true);
    is(i(1.0, 5.0).min(i(2.0, 4.0)), 1.0, 4.0, Com, false);
    is(i(1.0, 2.0).max(i(2.0, 4.0)), 2.0, 4.0, Com, true);
    // Steps: one value inside a step; "defined and continuous" when the box ends at the jump; "defined" across it.
    is(i(1.5, 1.75).floor(), 1.0, 1.0, Com, true);
    is(i(1.0, 1.75).floor(), 1.0, 1.0, Dac, true);
    is(i(1.5, 2.0).floor(), 1.0, 2.0, Def, false);
    is(i(1.5, 2.0).ceil(), 2.0, 2.0, Dac, true);
    is(i(-0.5, 0.5).trunc(), 0.0, 0.0, Com, true);
    is(i(1.5, 2.5).round(), 2.0, 2.0, Dac, true);
    is(i(2.5, 3.5).round(), 2.0, 4.0, Def, false);
    is(i(-1.0, 2.0).sign(), -1.0, 1.0, Def, false);
    is(i(tiny, 2.0).sign(), 1.0, 1.0, Com, true);
    // The floored remainder: exact inside one period, all of [0, y) across a multiple of y.
    is(i(5.0, 5.5).modulo(i(2.0, 2.0)), 1.0, 1.5, Com, true);
    is(i(4.0, 5.5).modulo(i(2.0, 2.0)), 0.0, 1.5, Dac, true);
    is(i(3.5, 4.5).modulo(i(2.0, 2.0)), 0.0, 2.0, Def, false);
    is(i(-0.5, -0.25).modulo(i(2.0, 2.0)), 1.5, 1.75, Com, true);
    is(i(5.0, 5.5).modulo(i(-2.0, -2.0)), -1.0, -0.5, Com, true);
    is(i(0.25, 0.5).modulo(i(2.0, 3.0)), 0.25, 0.5, Com, true);
    is(i(7.0, 7.5).modulo(i(2.0, 2.25)), 0.25, 1.5, Com, true);
    is(i(1.0, 2.0).modulo(i(-1.0, 3.0)), -1.0, 3.0, Trv, false);
    assert!(i(1.0, 2.0).modulo(i(0.0, 0.0)).interval().is_empty());
    // A single huge value: exact however far apart the operands are. The double written 1e300 is a multiple of
    // 3 (a jump point of the remainder) and leaves 1 when divided by 7 (computed apart, with whole numbers).
    is(i(1e300, 1e300).modulo(i(3.0, 3.0)), 0.0, 0.0, Dac, true);
    is(i(1e300, 1e300).modulo(i(7.0, 7.0)), 1.0, 1.0, Com, true);
    // A flag is lost for good: |x| has a kink, and what is built on it has no proved slope.
    let kinked = i(-1.0, 2.0).abs().add(i(1.0, 1.0)).mul(i(2.0, 2.0));
    is(kinked, 2.0, 6.0, Com, false);
    // A partly defined step: nothing is claimed after it.
    is(i(-1.0, 4.0).sqrt().add(i(1.0, 1.0)), 1.0, 3.0, Trv, false);
}
