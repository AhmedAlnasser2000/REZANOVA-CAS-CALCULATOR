// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The kernel's intervals and decorations against the test cases of the IEEE 1788 working group's reference library
//! (K1 specification G4): `tests/vectors/itf1788/libieeep1788_elem.k1.itl`, Apache-2.0, a part of ITF1788 reduced to
//! the kernel's operations (see the README beside it). An outside check: the expectations were written by others.
//!
//! The kernel's own flag, "differentiable", is not part of the standard and is not checked here.

mod support;

use core::ops::{Add, Div, Mul, Neg, Sub};
use std::collections::BTreeMap;

use rezanova_graph::kernel::interval::{Decorated, Decoration, Interval};
use support::itl::{self, Case, Value};

const CASES: &str = include_str!("vectors/itf1788/libieeep1788_elem.k1.itl");

/// How many cases the file holds for each operation (985 in all, counted apart from the reader, by a text search):
/// a case that is silently skipped would change a count.
const COUNTS: [(&str, usize); 18] = [
    ("abs", 20),
    ("add", 37),
    ("ceil", 29),
    ("div", 347),
    ("floor", 25),
    ("max", 19),
    ("min", 19),
    ("mul", 122),
    ("neg", 15),
    ("pos", 15),
    ("pown", 174),
    ("recip", 26),
    ("roundTiesToEven", 24),
    ("sign", 18),
    ("sqr", 16),
    ("sqrt", 17),
    ("sub", 37),
    ("trunc", 25),
];

/// An input as the case gives it: undecorated cases get the strongest decoration, which the check then ignores.
fn input(value: &Value) -> Decorated<f64> {
    match value {
        Value::Nai => Decorated::nai(),
        Value::Interval(interval, None) => Decorated::new(*interval),
        Value::Interval(interval, Some(decoration)) => {
            Decorated::with(*interval, *decoration, *decoration >= Decoration::Dac)
        }
        Value::Whole(n) => panic!("{n} is not an interval"),
    }
}

fn one() -> Decorated<f64> {
    Decorated::new(Interval::point(1.0).unwrap())
}

fn run(case: &Case) -> Decorated<f64> {
    let x = input(&case.inputs[0]);
    let second = || input(&case.inputs[1]);
    match (case.operation.as_str(), case.inputs.len()) {
        ("pos", 1) => x,
        ("neg", 1) => x.neg(),
        ("add", 2) => x.add(second()),
        ("sub", 2) => x.sub(second()),
        ("mul", 2) => x.mul(second()),
        ("div", 2) => x.div(second()),
        // The kernel has no reciprocal and no square of their own: they are 1/x and the second power.
        ("recip", 1) => one().div(x),
        ("sqr", 1) => x.pown(2),
        ("sqrt", 1) => x.sqrt(),
        ("pown", 2) => match case.inputs[1] {
            Value::Whole(n) => x.pown(n),
            _ => panic!("the exponent of pown is a whole number: {}", case.text),
        },
        ("sign", 1) => x.sign(),
        ("ceil", 1) => x.ceil(),
        ("floor", 1) => x.floor(),
        ("trunc", 1) => x.trunc(),
        ("roundTiesToEven", 1) => x.round(),
        ("abs", 1) => x.abs(),
        ("min", 2) => x.min(second()),
        ("max", 2) => x.max(second()),
        _ => panic!("an operation the kernel does not have: {}", case.text),
    }
}

#[test]
fn the_working_groups_cases_hold() {
    let cases = itl::cases(CASES);
    let mut counts = BTreeMap::new();
    let mut decorated = 0;
    for case in &cases {
        *counts.entry(case.operation.as_str()).or_insert(0usize) += 1;
        let got = run(case);
        match &case.output {
            Value::Nai => assert!(got.is_nai(), "{} ({}): got {got:?}", case.text, case.block),
            Value::Interval(interval, wanted) => {
                assert!(
                    got.interval() == *interval,
                    "{} ({}): got {got:?}",
                    case.text,
                    case.block
                );
                if let Some(wanted) = wanted {
                    decorated += 1;
                    assert!(
                        got.decoration() == *wanted,
                        "{} ({}): got {got:?}",
                        case.text,
                        case.block
                    );
                }
            }
            Value::Whole(n) => panic!("{n} is not an interval: {}", case.text),
        }
    }
    let counts: Vec<(&str, usize)> = counts.into_iter().collect();
    assert_eq!(counts, COUNTS, "the number of cases per operation");
    std::println!(
        "{} cases of the working group hold, {decorated} of them with a decoration.",
        cases.len()
    );
}

#[test]
fn the_reader_reads_the_language() {
    let text = "/* a comment */ testcase t { add [1.0, 0X1.8P+1]_com [ -infinity , -0x0.0000000000001p-1022 ]_dac \
                = [entire]_trv; // the rest\n pown [empty] -3 = [nai]; sign [0X1P+0] = [1.0,1.0]; }";
    let cases = itl::cases(text);
    assert_eq!(cases.len(), 3);
    let interval = |lo, hi| Interval::new(lo, hi).unwrap();
    assert_eq!(
        cases[0].inputs[0],
        Value::Interval(interval(1.0, 3.0), Some(Decoration::Com))
    );
    let tiny = -f64::from_bits(1);
    assert_eq!(
        cases[0].inputs[1],
        Value::Interval(interval(f64::NEG_INFINITY, tiny), Some(Decoration::Dac))
    );
    assert_eq!(
        cases[0].output,
        Value::Interval(Interval::entire(), Some(Decoration::Trv))
    );
    assert_eq!(
        cases[1].inputs,
        [Value::Interval(Interval::empty(), None), Value::Whole(-3)]
    );
    assert_eq!(cases[1].output, Value::Nai);
    assert_eq!(cases[2].inputs, [Value::Interval(interval(1.0, 1.0), None)]);
}
