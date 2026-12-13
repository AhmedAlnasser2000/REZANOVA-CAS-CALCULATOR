// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The interval operations on every interval of small formats (K1 specification G4). The kernel's intervals are
//! written once for any binary format, so what holds here for every input is the code the kernel runs on doubles.
//!
//! For each operation and each box, the result must be the tightest interval of the format that contains the exact
//! range, and its decoration and "differentiable" flag must be what the definitions give (`support::range`, which
//! shares nothing with the kernel's interval code). The ordinary run takes every pair of intervals of a format with
//! 19 values; the format with 47 values (1,224 intervals, 1.5 million pairs) and every interval of a 4-bit format
//! with the full exponent range run with `--include-ignored` (optimized).

mod support;

use core::ops::Add;

use rezanova_graph::kernel::interval::{Decorated, Decoration, Interval};
use support::check;
use support::small::Small;

/// Every interval of a small format: the empty one, and every pair of bounds in order, infinite bounds included.
fn intervals<const P: u32, const EMIN: i32, const EMAX: i32>() -> Vec<Interval<Small<P, EMIN, EMAX>>> {
    let count = Small::<P, EMIN, EMAX>::COUNT;
    let mut values: Vec<Small<P, EMIN, EMAX>> = Vec::new();
    values.push(Small::infinite(true));
    values.extend(
        (1..count)
            .rev()
            .map(|i| Small::finite(true, Small::<P, EMIN, EMAX>::value(i))),
    );
    values.extend((0..count).map(|i| Small::finite(false, Small::<P, EMIN, EMAX>::value(i))));
    values.push(Small::infinite(false));
    let mut all = vec![Interval::empty()];
    for (i, &lo) in values.iter().enumerate() {
        all.extend(values[i..].iter().filter_map(|&hi| Interval::new(lo, hi)));
    }
    all
}

fn every_interval<const P: u32, const EMIN: i32, const EMAX: i32>(powers: i64) {
    for x in intervals::<P, EMIN, EMAX>() {
        check::one_interval(x, powers);
    }
}

fn every_pair<const P: u32, const EMIN: i32, const EMAX: i32>() {
    let all = intervals::<P, EMIN, EMAX>();
    for &x in &all {
        for &y in &all {
            check::one_pair(x, y);
        }
    }
}
// The formats for pairs have a largest value of at least 2^P, as every real format has: the remainder's exact
// bounds for a single divisor rest on that (`kernel::interval`, the remainder).

#[test]
fn every_pair_of_intervals_of_a_format_with_19_values() {
    every_pair::<2, -1, 2>();
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn every_pair_of_intervals_of_a_format_with_47_values() {
    every_pair::<3, -1, 3>();
}

#[test]
fn every_interval_of_two_small_formats() {
    every_interval::<3, -2, 2>(6);
    every_interval::<3, -4, 5>(4);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn every_interval_of_a_format_with_4_bits() {
    every_interval::<4, -14, 15>(4);
}

/// IEEE 1788's rule of propagation, for every pair of input decorations: the result carries the weakest of the
/// inputs' decorations and the operation's own, lowered for an unbounded or an empty result.
#[test]
fn the_weakest_decoration_is_passed_on() {
    use Decoration::{Com, Dac, Def, Ill, Trv};
    type T = Small<3, -2, 2>;
    let value = |units: u64| T::finite(false, units << T::ONE);
    let (x, y) = (
        Interval::new(value(1), value(2)).unwrap(),
        Interval::new(value(1), value(3)).unwrap(),
    );
    for dx in [Ill, Trv, Def, Dac, Com] {
        for dy in [Ill, Trv, Def, Dac, Com] {
            for (flag_x, flag_y) in [(true, true), (true, false), (false, true)] {
                let got = Decorated::with(x, dx, flag_x).add(Decorated::with(y, dy, flag_y));
                if dx == Ill || dy == Ill {
                    assert!(got.is_nai() && got.interval().is_empty() && !got.is_differentiable());
                    continue;
                }
                assert_eq!(got.decoration(), dx.min(dy));
                assert_eq!(got.is_differentiable(), flag_x && flag_y && dx.min(dy) >= Dac);
            }
        }
    }
    // An overflow leaves a bounded input with an unbounded result: no longer common.
    let largest = T::finite(false, T::value(T::COUNT - 1));
    let top = Decorated::new(Interval::new(value(1), largest).unwrap());
    assert_eq!(top.decoration(), Com);
    let sum = top.add(top);
    assert!(sum.decoration() == Dac && sum.is_differentiable() && !sum.interval().is_bounded());
    // What an input can carry: an empty interval nothing, an unbounded one not "common".
    assert_eq!(Decorated::new(Interval::<T>::empty()).decoration(), Trv);
    assert_eq!(Decorated::new(Interval::<T>::entire()).decoration(), Dac);
    assert_eq!(Decorated::with(Interval::<T>::entire(), Com, true).decoration(), Dac);
    assert!(!Decorated::with(x, Def, true).is_differentiable());
    // What is not an interval.
    for (lo, hi) in [
        (value(2), value(1)),
        (T::infinite(false), T::infinite(false)),
        (T::infinite(true), T::infinite(true)),
    ] {
        assert!(Interval::new(lo, hi).is_none());
    }
    assert!(Interval::<f64>::new(f64::NAN, 1.0).is_none() && Interval::<f64>::new(0.0, f64::NAN).is_none());
    assert!(Interval::point(f64::INFINITY).is_none());
    let zero = Interval::new(-0.0f64, -0.0).unwrap();
    assert!(
        zero.lo().to_bits() == 0 && zero.hi().to_bits() == 0,
        "a zero bound is +0"
    );
}
