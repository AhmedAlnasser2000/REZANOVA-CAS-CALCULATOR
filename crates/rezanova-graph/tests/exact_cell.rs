// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact on the cell (K1 specification G9): a value that the evaluation has decided on a cell stays what it is, an
//! exact number or a line of an earlier value, for the operations after it.
//!
//! The named cases, through whole tapes: each source of an identity, what must not get one, the three
//! counterexamples of the outside review, and lists. The general statements (every enclosure contains the exact
//! one; a shortened tape gives the full tape's bits and never a stronger claim; a claim of the deciding
//! instructions holds at sampled points) are checked on generated tapes in `tests/evaluator.rs`.

mod support;

use rezanova_graph::base::evaluate::{Value, evaluate};
use rezanova_graph::base::shorten::shorten;
use rezanova_graph::base::tape::{Binary, Instruction, Tape, Unary};
use rezanova_graph::base::{Decoration, Enclosure, Rational};
use rezanova_graph::kernel::interval::{Decorated, Interval};
use support::q;

type Double = Decorated<f64>;

fn decimal(text: &str) -> Rational {
    Rational::from_decimal(text).unwrap()
}

fn cell(lo: f64, hi: f64) -> Double {
    Decorated::new(Interval::new(lo, hi).unwrap())
}

fn tape(symbols: &str, code: &str, result: usize) -> Tape {
    let text = format!(
        r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{symbols}],"code":[{code}],"result":{result}}}"#
    );
    Tape::load(&text).unwrap_or_else(|error| panic!("{error:?}: {text}"))
}

const X: &str = r#"{"name":"x","kind":"box"}"#;
const XY: &str = r#"{"name":"x","kind":"box"},{"name":"y","kind":"box"}"#;

fn scalar(value: &Value<Double>) -> Double {
    match value {
        Value::Scalar(value) => *value,
        Value::List(_) => panic!("a list"),
    }
}

/// The result of a tape of one box symbol on a cell.
fn on(tape: &Tape, x: (f64, f64)) -> Double {
    scalar(evaluate(tape, &[cell(x.0, x.1)], &[]).unwrap().result(tape))
}

fn is(value: Double, lo: f64, hi: f64, decoration: Decoration, differentiable: bool) -> bool {
    value.interval().lo() == lo
        && value.interval().hi() == hi
        && value.decoration() == decoration
        && value.is_differentiable() == differentiable
}

/// The doubles around a fraction: the largest not above it and the smallest not below it.
fn around(value: &Rational) -> (f64, f64) {
    let enclosure = Double::number(value);
    (enclosure.interval().lo(), enclosure.interval().hi())
}

/// The shortened tape of a cell gives the full tape's result there and on a cell inside it: the same bits; the
/// same claim on the cell itself.
fn shortened_as_full(tape: &Tape, boxes: &[Double]) -> Tape {
    let full = evaluate(tape, boxes, &[]).unwrap();
    let short = shorten(tape, &full);
    let again = evaluate(&short, boxes, &[]).unwrap();
    assert_eq!(
        again.result(&short),
        full.result(tape),
        "{:?} to {:?}",
        tape.code(),
        short.code()
    );
    let inside: Vec<Double> = boxes
        .iter()
        .map(|b| {
            let (lo, hi) = (b.interval().lo(), b.interval().hi());
            cell(lo + (hi - lo) / 4.0, hi - (hi - lo) / 4.0)
        })
        .collect();
    let (full, again) = (
        evaluate(tape, &inside, &[]).unwrap(),
        evaluate(&short, &inside, &[]).unwrap(),
    );
    let (full, again) = (scalar(full.result(tape)), scalar(again.result(&short)));
    assert!(
        full.interval() == again.interval()
            && again.decoration() <= full.decoration()
            && (!again.is_differentiable() || full.is_differentiable()),
        "inside: {again:?} against {full:?}; {:?} to {:?}",
        tape.code(),
        short.code()
    );
    short
}

#[test]
fn a_decided_maximum_is_the_typed_number_it_is() {
    // mod(max(6.8, x), y) where x < 6.8: the maximum is 6.8 itself, and the remainder by the double 0.1 is on the
    // 68th tooth (6.8 / 0.1000000000000000055… is just below 68), smooth. With two doubles for 6.8 the tooth
    // cannot be told. (The corpus's last lost decisions were of this kind.)
    let remainder = tape(
        XY,
        r#"["number","6.8"],["symbol",0],["max",0,1],["symbol",1],["mod",2,3]"#,
        4,
    );
    let got = scalar(
        evaluate(&remainder, &[cell(0.0, 1.0), cell(0.1, 0.1)], &[])
            .unwrap()
            .result(&remainder),
    );
    let exact = &decimal("6.8") - &(&q(67, 1) * &Rational::from_f64(0.1).unwrap());
    let (below, above) = around(&exact);
    assert!(is(got, below, above, Decoration::Com, true), "{got:?}");
    // x / min(0.3, x)^(−3) where x > 0.3 is 0.027·x: one rounding per end.
    let power = tape(
        X,
        r#"["symbol",0],["number","0.3"],["min",1,0],["pown",2,-3],["div",0,3]"#,
        4,
    );
    let got = on(&power, (7.5, 10.0));
    let (lo, hi) = (around(&decimal("0.2025")).0, around(&decimal("0.27")).1);
    assert!(is(got, lo, hi, Decoration::Com, true), "{got:?}");
    // max(x, 0.1) − 0.1 left of 0.1 is exactly 0.
    let zero = tape(X, r#"["symbol",0],["number","0.1"],["max",0,1],["sub",2,1]"#, 3);
    assert!(is(on(&zero, (-1.0, 0.0625)), 0.0, 0.0, Decoration::Com, true));
    // Across 0.1 nothing is decided: the hull of 0 and x − 0.1, with a corner.
    assert!(!on(&zero, (0.0, 1.0)).is_differentiable());
}

#[test]
fn a_decided_maximum_is_the_line_it_is() {
    // 1 / max(y, 0.001 − y) where y < 0: the maximum is the line 0.001 − y, and the quotient is rounded once.
    let quotient = tape(
        X,
        r#"["symbol",0],["number","0.001"],["sub",1,0],["max",0,2],["number","1"],["div",4,3]"#,
        5,
    );
    let got = on(&quotient, (-8.515625, -0.515625));
    let at = |x: f64| {
        Rational::one()
            .checked_div(&(&decimal("0.001") - &Rational::from_f64(x).unwrap()))
            .unwrap()
    };
    let (lo, hi) = (around(&at(-8.515625)).0, around(&at(-0.515625)).1);
    assert!(is(got, lo, hi, Decoration::Com, true), "{got:?}");
    // max(x, 0.001 − x) − x left of zero is 0.001 − 2x, and |x| + x right of zero is 2x; left of zero it is 0.
    let less = tape(
        X,
        r#"["symbol",0],["number","0.001"],["sub",1,0],["max",0,2],["sub",3,0]"#,
        4,
    );
    let got = on(&less, (-2.0, -1.0));
    let (lo, hi) = (around(&decimal("2.001")).0, around(&decimal("4.001")).1);
    assert!(is(got, lo, hi, Decoration::Com, true), "{got:?}");
    // Two lines that are born on the cell, each with an addend: max(x + 1, 0) − max(x + 3, 0) right of zero is
    // (x + 1) − (x + 3), the number −2.
    let both = tape(
        X,
        r#"["symbol",0],["number","1"],["add",0,1],["number","0"],["max",2,3],["number","3"],["add",0,5],["max",6,3],
           ["sub",4,7]"#,
        8,
    );
    assert!(is(on(&both, (1.0, 2.0)), -2.0, -2.0, Decoration::Com, true));
    // A number that is born on the cell, less a line: max(0.5, x − 10) − x left of 10 is 0.5 − x.
    let less_a_line = tape(
        X,
        r#"["symbol",0],["number","10"],["sub",0,1],["number","0.5"],["max",3,2],["sub",4,0]"#,
        5,
    );
    assert!(is(on(&less_a_line, (1.0, 2.0)), -1.5, -0.5, Decoration::Com, true));
    let sum = tape(X, r#"["symbol",0],["abs",0],["add",1,0]"#, 2);
    assert!(is(on(&sum, (1.0, 2.0)), 2.0, 4.0, Decoration::Com, true));
    assert!(is(on(&sum, (-2.0, -1.0)), 0.0, 0.0, Decoration::Com, true));
}

#[test]
fn two_lines_of_one_value_are_compared_exactly() {
    // min(x, 2x) on [1, 2]: the enclosures [1, 2] and [2, 4] touch, but x is the smaller everywhere.
    let least = tape(X, r#"["symbol",0],["number","2"],["mul",0,1],["min",0,2]"#, 3);
    assert!(is(on(&least, (1.0, 2.0)), 1.0, 2.0, Decoration::Com, true));
    // On [−2, −1] it is 2x; across zero the two change places.
    assert!(is(on(&least, (-2.0, -1.0)), -4.0, -2.0, Decoration::Com, true));
    assert!(!on(&least, (-1.0, 1.0)).is_differentiable());
    // max(x + 0.1, x + 0.2) is x + 0.2, with 0.2 itself.
    let most = tape(
        X,
        r#"["symbol",0],["number","0.1"],["add",0,1],["number","0.2"],["add",0,3],["max",2,4]"#,
        5,
    );
    let got = on(&most, (0.0, 0.0));
    let (lo, hi) = around(&decimal("0.2"));
    assert!(is(got, lo, hi, Decoration::Com, true), "{got:?}");
    // The ring's two sides are lines of one root: max(r − 1, 0.5 − r) is decided on every cell that does not hold
    // the radius 0.75, also where the two enclosures overlap by a last digit.
    let ring = tape(
        XY,
        r#"["symbol",0],["pown",0,2],["symbol",1],["pown",2,2],["add",1,3],["sqrt",4],["number","1"],["sub",5,6],
           ["number","0.5"],["sub",8,5],["max",7,9]"#,
        10,
    );
    let outside = scalar(
        evaluate(&ring, &[cell(0.75, 0.875), cell(0.0, 0.0)], &[])
            .unwrap()
            .result(&ring),
    );
    assert!(is(outside, -0.25, -0.125, Decoration::Com, true), "{outside:?}");
}

#[test]
fn a_step_and_a_tooth_are_what_they_are() {
    // floor(x + 10^23) − 10^23 on [0.25, 0.75] is exactly 0: the floor is 10^23, which no double holds.
    let floor = tape(
        X,
        r#"["symbol",0],["number","1e23"],["add",0,1],["floor",2],["sub",3,1]"#,
        4,
    );
    assert!(is(on(&floor, (0.25, 0.75)), 0.0, 0.0, Decoration::Com, true));
    // mod(x, 0.1) − x on one tooth is exactly −0.3: the remainder there is the line x − 0.3.
    let tooth = tape(X, r#"["symbol",0],["number","0.1"],["mod",0,1],["sub",2,0]"#, 3);
    let (lo, hi) = around(&decimal("-0.3"));
    assert!(is(on(&tooth, (0.3125, 0.375)), lo, hi, Decoration::Com, true));
    // Across a tooth's edge it is not a line.
    let across = on(&tooth, (0.375, 0.4375));
    assert!(across.decoration() == Decoration::Def && across.interval().hi() - across.interval().lo() > 0.05);
    // floor(mod(x, 0.1) · 30) on that tooth: the remainder runs from 0.0125 to 0.075, times 30 from 0.375 to 2.25.
    let steps = tape(
        X,
        r#"["symbol",0],["number","0.1"],["mod",0,1],["number","30"],["mul",2,3],["floor",4]"#,
        5,
    );
    assert!(is(on(&steps, (0.3125, 0.375)), 0.0, 2.0, Decoration::Def, false));
    assert!(is(on(&steps, (0.3125, 0.328125)), 0.0, 0.0, Decoration::Com, true));
}

/// The outside review's first counterexample: a shortened tape must not claim more than the full one. A step on its
/// jump is `dac`, and the number that replaces it carries that; a maximum that drops a side that is only defined
/// carries that side's claim.
#[test]
fn a_shortened_tape_keeps_the_claim_of_what_it_dropped() {
    let floor = tape(X, r#"["symbol",0],["floor",0]"#, 1);
    let boxes = [cell(0.0, 0.5)];
    let full = evaluate(&floor, &boxes, &[]).unwrap();
    assert!(is(scalar(full.result(&floor)), 0.0, 0.0, Decoration::Dac, true));
    let short = shortened_as_full(&floor, &boxes);
    assert!(matches!(
        short.code(),
        [Instruction::Decided {
            cap: Decoration::Dac,
            ..
        }]
    ));
    // max(floor(x), 5) on [0.5, 1.5]: the floor jumps inside the cell (`def`), the maximum is 5 everywhere. It is a
    // constant of the cell, so `dac` and differentiable, in the full tape and in the shortened one.
    let most = tape(X, r#"["symbol",0],["floor",0],["number","5"],["max",1,2]"#, 3);
    let boxes = [cell(0.5, 1.5)];
    let full = evaluate(&most, &boxes, &[]).unwrap();
    assert!(is(scalar(full.result(&most)), 5.0, 5.0, Decoration::Dac, true));
    let short = shortened_as_full(&most, &boxes);
    assert!(short.code().iter().any(|i| matches!(
        i,
        Instruction::Keep {
            cap: Decoration::Def,
            ..
        }
    )));
}

/// The second: a value is a number on a cell only where it is defined on all of it.
#[test]
fn a_step_of_a_partly_defined_value_is_not_a_number() {
    // floor(√x) on [−1, 0.5] is 0 where the root exists and has no value left of zero.
    let floor = tape(X, r#"["symbol",0],["sqrt",0],["floor",1]"#, 2);
    let boxes = [cell(-1.0, 0.5)];
    let full = evaluate(&floor, &boxes, &[]).unwrap();
    assert!(is(scalar(full.result(&floor)), 0.0, 0.0, Decoration::Trv, false));
    // Shortening leaves it: nothing may replace a step that is not defined everywhere.
    assert_eq!(shorten(&floor, &full).code(), floor.code());
    // max(0.1, √x − 5) − 0.1 there: the maximum is 0.1 where the root exists, and the difference is not claimed to
    // be the number 0 on the cell.
    let most = tape(
        X,
        r#"["symbol",0],["sqrt",0],["number","5"],["sub",1,2],["number","0.1"],["max",4,3],["sub",5,4]"#,
        6,
    );
    let got = on(&most, (-1.0, 1.0));
    assert!(
        got.decoration() == Decoration::Trv && !got.is_differentiable(),
        "{got:?}"
    );
    // Where the root exists on the whole cell it is the number: exactly 0.
    assert!(is(on(&most, (0.25, 1.0)), 0.0, 0.0, Decoration::Com, true));
}

/// The third: the full tape and the shortened one read a decided value as the same line, also when the winner is a
/// plain value.
#[test]
fn a_plain_winner_is_a_line_of_itself() {
    // r1 = x², r2 = |r1|, r3 = r2 + 0.1, r4 = r1 + 0.10000000000000001, r5 = min(r3, r4), on [1, 2]. In the
    // shortened tape r2 is r1, so r3 and r4 are lines of one value and r3 wins by 10^-17. The full tape must see
    // the same.
    let least = tape(
        X,
        r#"["symbol",0],["pown",0,2],["abs",1],["number","0.1"],["add",2,3],["number","0.10000000000000001"],
           ["add",1,5],["min",4,6]"#,
        7,
    );
    let boxes = [cell(1.0, 2.0)];
    let full = scalar(evaluate(&least, &boxes, &[]).unwrap().result(&least));
    let (lo, hi) = (around(&decimal("1.1")).0, around(&decimal("4.1")).1);
    assert!(is(full, lo, hi, Decoration::Com, true), "{full:?}");
    let short = shortened_as_full(&least, &boxes);
    let decided = |instruction: &Instruction| {
        matches!(
            instruction,
            Instruction::Unary(Unary::Abs, _) | Instruction::Binary(Binary::Min, ..)
        )
    };
    assert!(
        short.code().iter().filter(|i| decided(i)).count() <= 1,
        "{:?}",
        short.code()
    );
    // 0.3 / max(x, 0.1) left of 0.1 is exactly 3, in both.
    let by_a_number = tape(
        X,
        r#"["symbol",0],["number","0.1"],["max",0,1],["number","0.3"],["div",3,2]"#,
        4,
    );
    let boxes = [cell(-1.0, 0.0625)];
    let full = scalar(evaluate(&by_a_number, &boxes, &[]).unwrap().result(&by_a_number));
    assert!(is(full, 3.0, 3.0, Decoration::Com, true), "{full:?}");
    shortened_as_full(&by_a_number, &boxes);
}

/// Rules that the large generated sets found (K1 specification G9): each makes the full tape know what the
/// shortened tape knows.
#[test]
fn what_the_large_sets_found() {
    let a = r#"{"name":"x","kind":"box"},{"name":"a","kind":"parameter"}"#;
    let with = |tape: &Tape, x: (f64, f64), value: f64| {
        scalar(evaluate(tape, &[cell(x.0, x.1)], &[value]).unwrap().result(tape))
    };
    // A constant whose enclosure is one number is that number: sign(√a/√a) is 1, so its remainder by itself is
    // the exact 0 (`com`), not the interval remainder of 1 by 1, which sits on a jump (`dac`).
    let one = tape(
        a,
        r#"["symbol",0],["symbol",1],["sqrt",1],["div",2,2],["sign",3],["mod",4,4],["add",0,5]"#,
        6,
    );
    assert!(is(with(&one, (1.0, 2.0), 5.125), 1.0, 2.0, Decoration::Com, true));
    // A minimum among numbers is decided before anything else: max(1/500, min(√(1/500), min(x, 1/500)))^(−1) is
    // exactly 500 where x > 1/500, in the full tape as in the shortened one.
    let among = tape(
        X,
        r#"["symbol",0],["number","0.002"],["sqrt",1],["min",0,1],["min",2,3],["max",1,4],["pown",5,-1]"#,
        6,
    );
    let boxes = [cell(0.25, 0.75)];
    let full = scalar(evaluate(&among, &boxes, &[]).unwrap().result(&among));
    assert!(is(full, 500.0, 500.0, Decoration::Com, true), "{full:?}");
    shortened_as_full(&among, &boxes);
    // A value known to be a constant has the constant's claim wherever it is kept: |max(round(x), √0.001)| where
    // the rounding jumps (`def`) is the constant √0.001, `dac` and differentiable, in both tapes.
    let kept = tape(
        X,
        r#"["symbol",0],["round",0],["number","0.001"],["sqrt",2],["max",1,3],["abs",4]"#,
        5,
    );
    let boxes = [cell(-20.0, -11.0)];
    let full = scalar(evaluate(&kept, &boxes, &[]).unwrap().result(&kept));
    assert!(
        full.decoration() == Decoration::Dac && full.is_differentiable(),
        "{full:?}"
    );
    shortened_as_full(&kept, &boxes);
    // A one-valued step is its number also where the exact ends cannot say so: on a cell without a lower end,
    // sign(−x) is 1, and max(−x, −x + sign(−x)) is its second side everywhere.
    let unbounded = tape(X, r#"["symbol",0],["neg",0],["sign",1],["add",1,2],["max",1,3]"#, 4);
    let boxes = [Decorated::new(Interval::new(f64::NEG_INFINITY, -1.0e308).unwrap())];
    let full = scalar(evaluate(&unbounded, &boxes, &[]).unwrap().result(&unbounded));
    assert!(full.is_differentiable(), "{full:?}");
    let short = shorten(&unbounded, &evaluate(&unbounded, &boxes, &[]).unwrap());
    let again = scalar(evaluate(&short, &boxes, &[]).unwrap().result(&short));
    assert_eq!(again, full, "{:?}", short.code());
    // What a kept value is passes through the cap that holds a dropped side's claim: 0.3 / max(floor(x), 0.1)
    // across a jump of the floor on [−1.5, −0.5] is exactly 3, in both tapes.
    let through = tape(
        X,
        r#"["symbol",0],["floor",0],["number","0.1"],["max",1,2],["number","0.3"],["div",4,3]"#,
        5,
    );
    let boxes = [cell(-1.5, -0.5)];
    let full = scalar(evaluate(&through, &boxes, &[]).unwrap().result(&through));
    assert!(is(full, 3.0, 3.0, Decoration::Dac, true), "{full:?}");
    let short = shortened_as_full(&through, &boxes);
    assert!(short.code().iter().any(|i| matches!(i, Instruction::Keep { .. })));
}

#[test]
fn typed_numbers_in_a_list_are_exact() {
    let elements = |tape: &Tape, x: (f64, f64)| match evaluate(tape, &[cell(x.0, x.1)], &[]).unwrap().result(tape) {
        Value::List(elements) => elements.clone(),
        Value::Scalar(_) => panic!("one number"),
    };
    // mod(x, [0.1, 0.25]) at the double just below 0.3: with 0.1 itself it is on the third tooth, as mod(x, 0.1)
    // is; with two doubles for 0.1 the tooth could not be told.
    let teeth = tape(X, r#"["symbol",0],["numbers",["0.1","0.25"]],["mod",0,1]"#, 2);
    let below = around(&decimal("0.3")).0;
    let got = elements(&teeth, (below, below));
    assert!(got[0].decoration() == Decoration::Com && got[0].interval().lo() > 0.0999 && got[0].interval().hi() < 0.1);
    assert!(got[1].decoration() == Decoration::Com && got[1].interval().hi() < 0.05);
    // [0.1, 0.2] · 3 − [0.3, 0.6] is exactly [0, 0]; with x added it is x.
    let zeros = tape(
        X,
        r#"["symbol",0],["numbers",["0.1","0.2"]],["number","3"],["mul",1,2],["numbers",["0.3","0.6"]],["sub",3,4],
           ["add",0,5]"#,
        6,
    );
    for element in elements(&zeros, (1.0, 2.0)) {
        assert!(is(element, 1.0, 2.0, Decoration::Com, true), "{element:?}");
    }
    // The elements of a range are the numbers themselves: the fourth of 0, 0.1, …, 1 is 0.3, and 0.3 less it is 0.
    let range = tape(
        X,
        r#"["symbol",0],["number","0"],["number","0.1"],["number","1"],["range",1,2,3],["number","4"],["index",4,5],
           ["number","0.3"],["sub",7,6],["add",0,8]"#,
        9,
    );
    assert!(is(on(&range, (1.0, 2.0)), 1.0, 2.0, Decoration::Com, true));
    // A list built from values keeps what each of them is: [x, x + 0.1] + 0.2 has the element x + 0.3.
    let built = tape(
        X,
        r#"["symbol",0],["number","0.1"],["add",0,1],["list",[0,2]],["number","0.2"],["add",3,4]"#,
        5,
    );
    let got = elements(&built, (0.0, 0.0));
    let (lo, hi) = around(&decimal("0.3"));
    assert!(is(got[1], lo, hi, Decoration::Com, true), "{:?}", got[1]);
    // And what a decision made of them: [max(x, 0.1), x] − 0.1 left of 0.1 has the first element exactly 0.
    let decided = tape(
        X,
        r#"["symbol",0],["number","0.1"],["max",0,1],["list",[2,0]],["sub",3,1]"#,
        4,
    );
    let got = elements(&decided, (-1.0, 0.0625));
    assert!(is(got[0], 0.0, 0.0, Decoration::Com, true), "{:?}", got[0]);
}

/// Two numbers between the same two doubles are told apart by the fractions (K1 specification G10): their
/// enclosures are the same two doubles, so the enclosures decide nothing, and nothing may be taken from them.
#[test]
fn two_numbers_between_the_same_doubles_are_compared_exactly() {
    // 0.5·x + 0.05 against the typed 0.1, on cells that end at the two doubles around 0.1.
    let smaller = tape(
        X,
        r#"["symbol",0],["number","0.5"],["mul",0,1],["number","0.05"],["add",2,3],["number","0.1"],["min",4,5]"#,
        6,
    );
    let (below, above) = around(&decimal("0.1"));
    assert!(below < above);
    // At the double below 0.1 the line ends below 0.1 by less than a double's step: the minimum is the line, on
    // the whole cell, and it has a slope.
    let line = on(&smaller, (0.0, below));
    assert!(line.is_differentiable() && line.interval().hi() == above, "{line:?}");
    // At the double above 0.1 it ends above 0.1, between the same two doubles: the minimum has a corner.
    let corner = on(&smaller, (0.0, above));
    assert!(
        !corner.is_differentiable() && corner.interval().hi() == above,
        "{corner:?}"
    );
    // The same for the maximum, the other way round.
    let larger = tape(
        X,
        r#"["symbol",0],["number","0.5"],["mul",0,1],["number","0.05"],["add",2,3],["number","0.1"],["max",4,5]"#,
        6,
    );
    let number = on(&larger, (0.0, below));
    assert!(
        number.is_differentiable() && number.interval().lo() == below,
        "{number:?}"
    );
    assert!(!on(&larger, (0.0, above)).is_differentiable());
}

#[test]
fn what_does_not_become_exact() {
    // A variable on a cell that is a single point stays an interval: (y + 0.41)² at y = −0.3 is the square of the
    // two doubles around 0.11, not the two doubles around 0.0121.
    let square = tape(X, r#"["symbol",0],["number","0.41"],["add",0,1],["pown",2,2]"#, 3);
    let got = on(&square, (-0.3, -0.3));
    let tight = around(
        &(&(&Rational::from_f64(-0.3).unwrap() + &decimal("0.41"))
            * &(&Rational::from_f64(-0.3).unwrap() + &decimal("0.41"))),
    );
    assert!(got.interval().lo() <= tight.0 && got.interval().hi() >= tight.1);
    assert!(
        got.interval().hi() > tight.1 || got.interval().lo() < tight.0,
        "{got:?}"
    );
    // A product and a quotient of two lines of one value are not lines: x·x and x/x are interval operations.
    let ratio = tape(X, r#"["symbol",0],["div",0,0]"#, 1);
    let got = on(&ratio, (1.0, 2.0));
    assert!(is(got, 0.5, 2.0, Decoration::Com, true), "{got:?}");
    // π is a value, not a number: π less the double nearest to it is the doubles from 0 to the next one above,
    // not the single number 1.22…·10^-16. (π − π is 0 all the same: any value less itself is.)
    let pi = tape(
        X,
        r#"["symbol",0],["constant","pi"],["number","3.141592653589793"],["sub",1,2],["add",0,3]"#,
        4,
    );
    let got = on(&pi, (1.0, 2.0));
    assert!(got.interval().lo() == 1.0 && got.interval().hi() > 2.0, "{got:?}");
    let itself = tape(X, r#"["symbol",0],["constant","pi"],["sub",1,1],["add",0,2]"#, 3);
    assert!(is(on(&itself, (1.0, 2.0)), 1.0, 2.0, Decoration::Com, true));
}
