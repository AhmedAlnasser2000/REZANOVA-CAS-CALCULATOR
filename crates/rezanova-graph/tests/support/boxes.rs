// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Generated intervals of doubles for the tests, placed where the operations change behaviour: zero inside and at a
//! bound, infinite bounds, single values, whole numbers and halves, the ends of the range.

use rezanova_graph::kernel::interval::Interval;

use super::{Rng, next_up};

pub fn bound(rng: &mut Rng) -> f64 {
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

pub fn finite(rng: &mut Rng) -> f64 {
    loop {
        let x = bound(rng);
        if x.is_finite() {
            return x;
        }
    }
}

/// `x` moved up by a few doubles.
pub fn a_little_above(rng: &mut Rng, x: f64) -> f64 {
    let mut y = x;
    for _ in 0..rng.below(4) {
        if next_up(y).is_finite() {
            y = next_up(y);
        }
    }
    y
}

pub fn interval(rng: &mut Rng) -> Interval<f64> {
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

/// An interval as a view of a graph has them: bounds of moderate size, from a single value to a few units wide.
pub fn cell(rng: &mut Rng) -> Interval<f64> {
    let centre = rng.range(-640, 640) as f64 / 64.0;
    let width = [0.0, 0.015625, 0.25, 1.0, 4.0][rng.below(5) as usize];
    Interval::new(centre - width, centre + width).unwrap()
}

/// An interval inside a given one.
pub fn inside(rng: &mut Rng, outer: Interval<f64>) -> Interval<f64> {
    if outer.is_empty() {
        return outer;
    }
    let pick = |rng: &mut Rng| {
        let lo = if outer.lo().is_finite() { outer.lo() } else { -1e6 };
        let hi = if outer.hi().is_finite() { outer.hi() } else { 1e6 };
        // A point between the bounds, formed without their difference (which can overflow).
        let t = rng.below(1025) as f64 / 1024.0;
        let x = lo * (1.0 - t) + hi * t;
        // The rounded point may leave the interval by a hair.
        if x >= outer.lo() && x <= outer.hi() {
            x
        } else if x > outer.hi() {
            outer.hi()
        } else {
            outer.lo()
        }
    };
    let (a, b) = (pick(rng), pick(rng));
    Interval::new(if a <= b { a } else { b }, if a <= b { b } else { a }).unwrap()
}
