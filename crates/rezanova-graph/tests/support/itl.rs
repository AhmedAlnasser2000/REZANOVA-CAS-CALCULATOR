// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A reader for the part of ITL, the Interval Test Language of ITF1788, that the working group's test cases for the
//! kernel's operations use: `testcase name { operation input… = output; … }` with interval literals `[lo, hi]`,
//! `[x]`, `[empty]`, `[entire]`, `[nai]`, an optional decoration `_com`, `_dac`, `_def`, `_trv`, and whole numbers
//! (the exponent of `pown`). Numbers are decimal, `infinity`, or hexadecimal with a binary exponent.

use rezanova_bigint::BigInt;
use rezanova_graph::base::{Rational, Round};
use rezanova_graph::kernel::interval::{Decoration, Interval};

/// One operand or result of a test case.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    /// An interval, with its decoration when the case has one.
    Interval(Interval<f64>, Option<Decoration>),
    /// Not an interval.
    Nai,
    /// A whole number.
    Whole(i64),
}

/// One test case: `operation inputs = output`.
#[derive(Clone, Debug)]
pub struct Case {
    pub block: String,
    pub operation: String,
    pub inputs: Vec<Value>,
    pub output: Value,
    pub text: String,
}

fn without_comments(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("/*").into_iter().chain(rest.find("//")).min() {
        out.push_str(&rest[..at]);
        rest = if rest[at..].starts_with("/*") {
            &rest[at + rest[at..].find("*/").expect("a comment is closed") + 2..]
        } else {
            rest[at..].find('\n').map_or("", |end| &rest[at + end..])
        };
    }
    out + rest
}

/// A hexadecimal number with a binary exponent, exactly: `[sign] 0x h… [. h…] p [sign] d…`.
fn hexadecimal(text: &str) -> f64 {
    let lower = text.to_ascii_lowercase();
    let (negative, digits) = match lower.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, lower.strip_prefix('+').unwrap_or(&lower)),
    };
    let (mantissa, exponent) = digits
        .strip_prefix("0x")
        .and_then(|rest| rest.split_once('p'))
        .expect("0x…p…");
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let significand = u64::from_str_radix(&format!("{whole}{fraction}"), 16).expect("hexadecimal digits");
    let power = exponent.parse::<i64>().expect("a binary exponent") - 4 * fraction.len() as i64;
    let value = &Rational::from_integer(BigInt::from(significand)) * &Rational::from(2).pow(power).unwrap();
    let rounded = value.to_f64(Round::Nearest);
    assert!(Rational::from_f64(rounded) == Some(value), "{text} is not a double");
    if negative { -rounded } else { rounded }
}

fn number(text: &str) -> f64 {
    match text.trim().to_ascii_lowercase().as_str() {
        "infinity" | "+infinity" => f64::INFINITY,
        "-infinity" => f64::NEG_INFINITY,
        hex if hex.contains("0x") => hexadecimal(hex),
        decimal => decimal.parse().unwrap_or_else(|_| panic!("{text} is not a number")),
    }
}

fn decoration(name: &str) -> Decoration {
    match name {
        "com" => Decoration::Com,
        "dac" => Decoration::Dac,
        "def" => Decoration::Def,
        "trv" => Decoration::Trv,
        "ill" => Decoration::Ill,
        other => panic!("{other} is not a decoration"),
    }
}

/// The values of one side of a case, in order.
fn values(text: &str) -> Vec<Value> {
    let mut out = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        if let Some(inside) = rest.strip_prefix('[') {
            let (literal, after) = inside.split_once(']').expect("an interval literal is closed");
            let (name, after) = match after.strip_prefix('_') {
                Some(tail) => {
                    let end = tail.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(tail.len());
                    (Some(&tail[..end]), &tail[end..])
                }
                None => (None, after),
            };
            let interval = match literal.trim().to_ascii_lowercase().as_str() {
                "nai" => None,
                "empty" => Some(Interval::empty()),
                "entire" => Some(Interval::entire()),
                bounds => {
                    let (lo, hi) = bounds.split_once(',').unwrap_or((bounds, bounds));
                    Some(Interval::new(number(lo), number(hi)).unwrap_or_else(|| panic!("[{literal}] is no interval")))
                }
            };
            out.push(interval.map_or(Value::Nai, |interval| Value::Interval(interval, name.map(decoration))));
            rest = after.trim_start();
        } else {
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            out.push(Value::Whole(
                rest[..end].parse().unwrap_or_else(|_| panic!("{rest} is not a value")),
            ));
            rest = rest[end..].trim_start();
        }
    }
    out
}

/// Every test case of an ITL file.
pub fn cases(text: &str) -> Vec<Case> {
    let text = without_comments(text);
    let mut out = Vec::new();
    for block in text.split("testcase").skip(1) {
        let (name, body) = block.split_once('{').expect("a test case opens");
        let body = body.rsplit_once('}').expect("a test case closes").0;
        for statement in body.split(';').map(str::trim).filter(|statement| !statement.is_empty()) {
            let (left, right) = statement.split_once('=').expect("a case has a result");
            let (operation, inputs) = left.trim().split_once(char::is_whitespace).expect("a case has inputs");
            let output = values(right);
            assert!(output.len() == 1, "one result: {statement}");
            out.push(Case {
                block: name.trim().to_string(),
                operation: operation.to_string(),
                inputs: values(inputs),
                output: output[0].clone(),
                text: statement.split_whitespace().collect::<Vec<_>>().join(" "),
            });
        }
    }
    out
}
