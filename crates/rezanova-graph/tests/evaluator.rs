// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The evaluator, lists and per-cell shortening (K1 specification G5).
//!
//! One evaluator runs every tape twice: with the kernel's binary64 intervals, and with exact rational intervals
//! (`support::exact_interval`), the referee. On every box the binary64 result must contain the exact one and must
//! claim no more than it. A shortened tape must give, on its cell and on every cell inside it, the full tape's
//! enclosure, with a claim that is never stronger; on the cell itself, the same claim.

mod support;

use rezanova_graph::base::evaluate::{EvaluationError, Note, Value, Workspace, evaluate, prepare};
use rezanova_graph::base::shorten::shorten;
use rezanova_graph::base::tape::{Instruction, MAX_LIST_LENGTH, Tape, Unary};
use rezanova_graph::base::{Decoration, Enclosure, Rational};
use rezanova_graph::kernel::interval::{Decorated, Interval};
use support::by_fractions::ByFractions;
use support::exact_interval::Exact;
use support::range::{self, Exact as _, Ext};
use support::{LARGE, Rng, SMALL, boxes};

type Double = Decorated<f64>;

fn tape(symbols: &str, code: &str, result: usize) -> Tape {
    let text = format!(
        r#"{{"contract":"rezanova-graph/tape","version":1,"symbols":[{symbols}],"code":[{code}],"result":{result}}}"#
    );
    Tape::load(&text).unwrap_or_else(|error| panic!("{error:?}: {text}"))
}

const XYA: &str = r#"{"name":"x","kind":"box"},{"name":"y","kind":"box"},{"name":"a","kind":"parameter"}"#;
const N: &str = r#"{"name":"n","kind":"parameter"}"#;

fn cell(lo: f64, hi: f64) -> Double {
    Decorated::new(Interval::new(lo, hi).unwrap())
}

fn exact_box(x: Double) -> Exact {
    Exact::input(range::bounds(x.interval()))
}

/// The binary64 enclosure contains the exact one and claims no more.
fn contains(what: &str, got: &Double, exact: &Exact) {
    let inside = match (&exact.range, got.interval().is_empty()) {
        (None, _) => true,
        (Some(_), true) => false,
        (Some((lo, hi)), false) => got.interval().lo().exact() <= *lo && *hi <= got.interval().hi().exact(),
    };
    assert!(inside, "{what}: {got:?} does not contain {exact:?}");
    assert!(
        got.decoration() <= exact.decoration && (!got.is_differentiable() || exact.differentiable),
        "{what}: {got:?} claims more than {exact:?}"
    );
}

fn scalar<I>(value: &Value<I>) -> &I {
    match value {
        Value::Scalar(x) => x,
        Value::List(_) => panic!("a list where one number is expected"),
    }
}

fn list<I>(value: &Value<I>) -> &[I] {
    match value {
        Value::List(elements) => elements,
        Value::Scalar(_) => panic!("one number where a list is expected"),
    }
}

/// A tape of single numbers over x, y (the box) and a (a parameter): a few leaves, then operations on earlier
/// values, the last one the result.
fn generated_tape(rng: &mut Rng) -> Tape {
    const NUMBERS: [&str; 10] = ["0", "1", "2", "0.5", "-3", "0.1", "10", "1e-3", "-0.25", "7"];
    const UNARY: [&str; 7] = ["neg", "sqrt", "abs", "floor", "ceil", "round", "sign"];
    const BINARY: [&str; 7] = ["add", "sub", "mul", "div", "min", "max", "mod"];
    let mut code = vec![
        r#"["symbol",0]"#.to_string(),
        r#"["symbol",1]"#.into(),
        r#"["symbol",2]"#.into(),
    ];
    for _ in 0..rng.below(3) {
        code.push(format!(r#"["number","{}"]"#, NUMBERS[rng.below(10) as usize]));
    }
    if rng.below(6) == 0 {
        code.push(format!(r#"["constant","{}"]"#, if rng.flip() { "pi" } else { "e" }));
    }
    for _ in 0..1 + rng.below(14) {
        // Recent values are read more often, so that the tape is a chain with branches, not a forest.
        let any =
            |rng: &mut Rng, len: usize| len - 1 - (rng.below(len as u64) * rng.below(len as u64) / len as u64) as usize;
        let (a, b) = (any(rng, code.len()), any(rng, code.len()));
        code.push(match rng.below(20) {
            0..=6 => format!(r#"["{}",{a}]"#, UNARY[rng.below(7) as usize]),
            7..=17 => format!(r#"["{}",{a},{b}]"#, BINARY[rng.below(7) as usize]),
            _ => format!(r#"["pown",{a},{}]"#, rng.range(-3, 4)),
        });
    }
    tape(XYA, &code.join(","), code.len() - 1)
}

/// The value of a tape at one point, computed here from the instructions' meaning in exact rationals: it shares
/// nothing with the evaluator, not even the choice of operation for an instruction. `Err(())` where the value is not
/// defined; `Ok(None)` where it is not a rational this test can form (an inexact root, π or e).
fn at_a_point(tape: &Tape, x: &Rational, y: &Rational, a: &Rational) -> Vec<Result<Option<Rational>, ()>> {
    use rezanova_graph::base::tape::Binary;
    let mut values: Vec<Result<Option<Rational>, ()>> = Vec::new();
    for instruction in tape.code() {
        let one = |at: &usize, f: &dyn Fn(&Rational) -> Result<Option<Rational>, ()>| match &values[*at] {
            Ok(Some(value)) => f(value),
            other => other.clone(),
        };
        let whole = |n: rezanova_bigint::BigInt| Ok(Some(Rational::from_integer(n)));
        let value = match instruction {
            Instruction::Symbol(k) => Ok(Some([x, y, a][*k].clone())),
            Instruction::Number(number) => Ok(Some(number.clone())),
            Instruction::Constant(_) => Ok(None),
            Instruction::Unary(operation, operand) => one(operand, &|v| match operation {
                Unary::Neg => Ok(Some(-v)),
                Unary::Abs => Ok(Some(v.abs())),
                Unary::Floor => whole(v.floor()),
                Unary::Ceil => whole(v.ceil()),
                Unary::Round => whole(v.round_ties_even()),
                Unary::Sign => whole(rezanova_bigint::BigInt::from(v.signum())),
                Unary::Sqrt if v.is_negative() => Err(()),
                Unary::Sqrt => {
                    let (n, d) = (v.numerator().isqrt().unwrap(), v.denominator().isqrt().unwrap());
                    let root = Rational::new(n, d).unwrap();
                    Ok((&root * &root == *v).then_some(root))
                }
            }),
            Instruction::Pown(operand, n) => one(operand, &|v| v.pow(*n).map(Some).ok_or(())),
            Instruction::Binary(operation, left, right) => match (&values[*left], &values[*right]) {
                (Err(()), _) | (_, Err(())) => Err(()),
                (Ok(Some(u)), Ok(Some(v))) => match operation {
                    Binary::Add => Ok(Some(u + v)),
                    Binary::Sub => Ok(Some(u - v)),
                    Binary::Mul => Ok(Some(u * v)),
                    Binary::Div => u.checked_div(v).map(Some).ok_or(()),
                    Binary::Min => Ok(Some(u.clone().min(v.clone()))),
                    Binary::Max => Ok(Some(u.clone().max(v.clone()))),
                    Binary::Mod if v.is_zero() => Err(()),
                    Binary::Mod => Ok(Some(range::modulo_at(u, v))),
                },
                // A value this test cannot form: a division or remainder by it may or may not be defined.
                _ => Ok(None),
            },
            // The form scale · value + shift, from the three values it reads.
            Instruction::Affine { value, scale, shift } => match (&values[*value], &values[*scale], &values[*shift]) {
                (Err(()), ..) | (_, Err(()), _) | (.., Err(())) => Err(()),
                (Ok(Some(v)), Ok(Some(p)), Ok(Some(q))) => Ok(Some(&(p * v) + q)),
                _ => Ok(None),
            },
            other => panic!("not an instruction of a generated tape: {other:?}"),
        };
        // Once a value is unknown, whether a later one is defined is unknown too.
        let unknown_before = operands_of(instruction)
            .iter()
            .any(|at| matches!(values[*at], Ok(None)));
        values.push(if unknown_before && value.is_err() {
            Ok(None)
        } else {
            value
        });
    }
    values
}

fn operands_of(instruction: &Instruction) -> Vec<usize> {
    match instruction {
        Instruction::Unary(_, a) | Instruction::Pown(a, _) => vec![*a],
        Instruction::Binary(_, a, b) => vec![*a, *b],
        Instruction::Affine { value, scale, shift } => vec![*value, *scale, *shift],
        _ => Vec::new(),
    }
}

/// Points of a box: its finite bounds and its middle.
fn points(x: Double) -> Vec<Rational> {
    let (lo, hi) = (
        Rational::from_f64(x.interval().lo()),
        Rational::from_f64(x.interval().hi()),
    );
    let half = Rational::from_decimal("0.5").unwrap();
    let middle = match (&lo, &hi) {
        (Some(lo), Some(hi)) => Some(&(lo + hi) * &half),
        _ => None,
    };
    [lo, middle, hi].into_iter().flatten().collect()
}

/// What a claim of the evaluator means at sampled points, written from the definitions (G9): the signs that a
/// difference takes there. A minimum or maximum that is claimed differentiable has one side that is never the
/// larger at any of them; an absolute value that is claimed differentiable has an operand of one sign; a step that
/// is claimed continuous takes one value.
#[derive(Default, Clone)]
struct Seen {
    below: bool,
    above: bool,
    first: Option<Rational>,
    several: bool,
}

/// Every instruction's enclosure holds the value at every sampled point of the box, and a value that is claimed
/// defined on the whole box is defined at each of them. The claims of the instructions that decide something are
/// checked against what the points show.
fn holds_the_points(tape: &Tape, x: Double, y: Double, a: f64, values: &[Value<Double>]) {
    use rezanova_graph::base::tape::Binary;
    let a = Rational::from_f64(a).unwrap();
    let mut seen = vec![Seen::default(); tape.code().len()];
    for u in points(x) {
        for v in points(y) {
            let at_the_point = at_a_point(tape, &u, &v, &a);
            for (at, instruction) in tape.code().iter().enumerate() {
                let known = |operand: &usize| match &at_the_point[*operand] {
                    Ok(Some(value)) => Some(value.clone()),
                    _ => None,
                };
                match instruction {
                    Instruction::Binary(Binary::Min | Binary::Max, left, right) => {
                        if let (Some(l), Some(r)) = (known(left), known(right)) {
                            seen[at].below |= l < r;
                            seen[at].above |= l > r;
                        }
                    }
                    Instruction::Unary(Unary::Abs, operand) => {
                        if let Some(value) = known(operand) {
                            seen[at].below |= value.is_negative();
                            seen[at].above |= value.is_positive();
                        }
                    }
                    Instruction::Unary(Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign, _) => {
                        if let Some(value) = known(&at) {
                            match &seen[at].first {
                                None => seen[at].first = Some(value),
                                Some(first) => seen[at].several |= *first != value,
                            }
                        }
                    }
                    _ => {}
                }
            }
            for (at, value) in at_the_point.iter().enumerate() {
                let got = scalar(&values[at]);
                match value {
                    Ok(Some(value)) => {
                        let value = Ext::Fin(value.clone());
                        let inside = !got.interval().is_empty()
                            && got.interval().lo().exact() <= value
                            && value <= got.interval().hi().exact();
                        assert!(
                            inside,
                            "instruction {at} of {:?} at ({u:?}, {v:?}, {a:?}) is {value:?}, outside {got:?}",
                            tape.code()
                        );
                    }
                    Err(()) => assert!(
                        got.decoration() < Decoration::Def,
                        "instruction {at} of {:?} has no value at ({u:?}, {v:?}, {a:?}) but claims {got:?}",
                        tape.code()
                    ),
                    Ok(None) => {}
                }
            }
        }
    }
    for (at, instruction) in tape.code().iter().enumerate() {
        let got = scalar(&values[at]);
        match instruction {
            Instruction::Binary(Binary::Min | Binary::Max, ..) | Instruction::Unary(Unary::Abs, _) => assert!(
                !(got.is_differentiable() && seen[at].below && seen[at].above),
                "instruction {at} of {:?} is claimed differentiable on {x:?}, {y:?}, a = {a:?}, but its sides change places",
                tape.code()
            ),
            Instruction::Unary(Unary::Floor | Unary::Ceil | Unary::Round | Unary::Sign, _) => assert!(
                !(got.decoration() >= Decoration::Dac && seen[at].several),
                "instruction {at} of {:?} is claimed continuous on {x:?}, {y:?}, a = {a:?}, but takes several values",
                tape.code()
            ),
            _ => {}
        }
    }
}

fn a_box(rng: &mut Rng) -> Double {
    Decorated::new(if rng.below(4) == 0 {
        boxes::interval(rng)
    } else {
        boxes::cell(rng)
    })
}

fn a_parameter(rng: &mut Rng) -> f64 {
    match rng.below(4) {
        0 => boxes::finite(rng),
        _ => rng.range(-40, 40) as f64 / 8.0,
    }
}

fn tapes_against_the_referee(seed: u64, count: usize) {
    let mut rng = Rng::new(seed);
    let (mut shortened, mut shorter) = (0usize, 0usize);
    // One workspace for every evaluation of the test: its memory is used again from cell to cell and from tape to
    // tape, and must give what a new one gives.
    let mut workspace = Workspace::default();
    for _ in 0..count {
        let tape = generated_tape(&mut rng);
        for _ in 0..4 {
            let (x, y, a) = (a_box(&mut rng), a_box(&mut rng), a_parameter(&mut rng));
            let got = evaluate(&tape, &[x, y], &[a]).unwrap();
            let exact = evaluate(&tape, &[exact_box(x), exact_box(y)], &[a]).unwrap();
            for (at, (value, referee)) in got.values.iter().zip(&exact.values).enumerate() {
                contains(
                    &format!("instruction {at} of {:?} on {x:?}, {y:?}, a = {a}", tape.code()),
                    scalar(value),
                    scalar(referee),
                );
            }

            holds_the_points(&tape, x, y, a, &got.values);
            let prepared = prepare::<Double>(&tape, &[a]).unwrap();
            assert!(
                *prepared.evaluate_in(&[x, y], &mut workspace).unwrap() == got,
                "a workspace used again: {:?} on {x:?}, {y:?}, a = {a}",
                tape.code()
            );

            // Without the fast paths (K1 specification G10): every decision from the fractions. The same bits and
            // the same claims at every instruction, and the same notes.
            let slow = evaluate(&tape, &[ByFractions(x), ByFractions(y)], &[a]).unwrap();
            assert_eq!(got.notes, slow.notes);
            for (at, (value, by_fractions)) in got.values.iter().zip(&slow.values).enumerate() {
                let (value, by_fractions) = (scalar(value), scalar(by_fractions).0);
                assert!(
                    same(value, &by_fractions)
                        && value.decoration() == by_fractions.decoration()
                        && value.is_differentiable() == by_fractions.is_differentiable(),
                    "instruction {at} of {:?} on {x:?}, {y:?}, a = {a}: {value:?} by the fast paths, {by_fractions:?} by fractions",
                    tape.code()
                );
            }

            // The shortened tape: the same result on the cell, with the same claim.
            let short = shorten(&tape, &got);
            assert!(short.code().len() <= tape.code().len());
            shortened += 1;
            shorter += usize::from(short.code().len() < tape.code().len());
            let again = evaluate(&short, &[x, y], &[a]).unwrap();
            let (full, brief) = (scalar(got.result(&tape)), scalar(again.result(&short)));
            assert!(
                same(full, brief)
                    && full.decoration() == brief.decoration()
                    && full.is_differentiable() == brief.is_differentiable(),
                "shortened on its own cell: {brief:?} against {full:?}; {:?} to {:?} on {x:?}, {y:?}, a = {a}",
                tape.code(),
                short.code()
            );
            // On cells inside it: the same enclosure, a claim that is never stronger, and the referee is contained.
            for _ in 0..3 {
                let (u, v) = (
                    Decorated::new(boxes::inside(&mut rng, x.interval())),
                    Decorated::new(boxes::inside(&mut rng, y.interval())),
                );
                let full = evaluate(&tape, &[u, v], &[a]).unwrap();
                let brief = evaluate(&short, &[u, v], &[a]).unwrap();
                let (full, brief) = (scalar(full.result(&tape)), scalar(brief.result(&short)));
                assert!(
                    same(full, brief)
                        && brief.decoration() <= full.decoration()
                        && (!brief.is_differentiable() || full.is_differentiable()),
                    "shortened inside its cell: {brief:?} against {full:?}; {:?} to {:?} on {u:?}, {v:?} inside {x:?}, {y:?}, a = {a}",
                    tape.code(),
                    short.code()
                );
                let referee = evaluate(&short, &[exact_box(u), exact_box(v)], &[a]).unwrap();
                contains("the shortened tape", brief, scalar(referee.result(&short)));
            }
        }
    }
    // The generated tapes are worth shortening often enough for the test to mean something.
    assert!(
        shorter * 8 > shortened,
        "{shorter} of {shortened} evaluations gave a shorter tape"
    );
    std::println!("{count} tapes, {shortened} evaluations, {shorter} of them gave a shorter tape.");
}

fn same(a: &Double, b: &Double) -> bool {
    a.interval().lo().to_bits() == b.interval().lo().to_bits()
        && a.interval().hi().to_bits() == b.interval().hi().to_bits()
}

#[test]
fn generated_tapes_against_the_exact_referee() {
    tapes_against_the_referee(0x6735_0001, SMALL / 5);
}

#[test]
#[ignore = "large: run optimized by npm run test:rust-core"]
fn generated_tapes_against_the_exact_referee_large() {
    tapes_against_the_referee(0x6735_0002, LARGE);
}

/// A ring, max(√(x²+y²) − 1, 0.5 − √(x²+y²)): negative between the radii 0.5 and 1.
const RING: &str = r#"["symbol",0],["pown",0,2],["symbol",1],["pown",2,2],["add",1,3],["sqrt",4],["number","1"],["sub",5,6],
    ["number","0.5"],["sub",8,5],["max",7,9]"#;

#[test]
fn a_ring_is_decided_cell_by_cell_and_its_tape_shortened() {
    let ring = tape(XYA, RING, 10);
    let on = |x: (f64, f64), y: (f64, f64)| evaluate(&ring, &[cell(x.0, x.1), cell(y.0, y.1)], &[0.0]).unwrap();
    // Far outside: the outer circle's side is the larger everywhere, and positive.
    let outside = on((2.0, 3.0), (2.0, 3.0));
    let value = scalar(outside.result(&ring));
    assert!(value.interval().lo() > 0.0 && value.decoration() == Decoration::Com);
    // There the inner circle's side is decided to lose, and what only it needed is dropped.
    // x, x², y, y², their sum, its root, and the form 1·root − 1 with its two numbers.
    let short = shorten(&ring, &outside);
    assert_eq!(short.code().len(), 9, "{:?}", short.code());
    assert!(
        short
            .code()
            .iter()
            .all(|i| !matches!(i, Instruction::Binary(rezanova_graph::base::tape::Binary::Max, ..)))
    );
    // Inside the band: negative.
    assert!(scalar(on((0.7, 0.75), (0.0, 0.05)).result(&ring)).interval().hi() < 0.0);
    // Across the outer circle the sign is undecided, but the larger side is not: the inner side is still dropped.
    let across = on((0.9, 1.1), (0.0, 0.1));
    let value = scalar(across.result(&ring)).interval();
    assert!(value.lo() < 0.0 && value.hi() > 0.0);
    assert_eq!(shorten(&ring, &across).code().len(), 9);
    // Where the two sides meet (the radius 0.75) neither is the larger everywhere, and nothing can be dropped.
    let between = on((0.7, 0.8), (0.0, 0.05));
    assert_eq!(shorten(&ring, &between).code().len(), ring.code().len());
}

#[test]
fn decided_instructions_are_replaced_only_where_that_is_true() {
    let x = |lo: f64, hi: f64| [cell(lo, hi), cell(0.0, 0.0)];
    let run = |tape: &Tape, lo: f64, hi: f64| evaluate(tape, &x(lo, hi), &[0.0]).unwrap();
    // |x| where x is not negative is x; where it is not positive, −x; across zero it stays.
    let abs = tape(XYA, r#"["symbol",0],["abs",0]"#, 1);
    assert_eq!(shorten(&abs, &run(&abs, 1.0, 2.0)).code(), [Instruction::Symbol(0)]);
    assert_eq!(
        shorten(&abs, &run(&abs, -2.0, 0.0)).code(),
        [Instruction::Symbol(0), Instruction::Unary(Unary::Neg, 0)]
    );
    assert_eq!(shorten(&abs, &run(&abs, -1.0, 2.0)).code().len(), 2);
    // floor(x) on a cell inside one step is that number; the claim recorded on the cell travels with it.
    let floor = tape(XYA, r#"["symbol",0],["floor",0]"#, 1);
    let inside = shorten(&floor, &run(&floor, 2.25, 2.75));
    assert!(
        matches!(inside.code(), [Instruction::Decided { number, cap: Decoration::Com, differentiable: true }] if *number == Rational::from(2))
    );
    let at_the_jump = shorten(&floor, &run(&floor, 2.0, 2.75));
    assert!(matches!(
        at_the_jump.code(),
        [Instruction::Decided {
            cap: Decoration::Dac,
            ..
        }]
    ));
    assert_eq!(shorten(&floor, &run(&floor, 1.5, 2.5)).code().len(), 2);
    // min(x, √(x − 3)) on [1, 2]: the root has no value there, so the minimum has none; nothing is replaced.
    let partly = tape(
        XYA,
        r#"["symbol",0],["number","3"],["sub",0,1],["sqrt",2],["min",0,3]"#,
        4,
    );
    let nowhere = run(&partly, 1.0, 2.0);
    assert!(scalar(nowhere.result(&partly)).interval().is_empty());
    assert_eq!(shorten(&partly, &nowhere).code().len(), partly.code().len());
    // min(x, 10 + √(x − 3)) on [2, 4]: x is the smaller wherever the root exists, but the root is missing on part of
    // the cell, so the minimum is not x there and the tape is kept whole.
    let half = tape(
        XYA,
        r#"["symbol",0],["number","3"],["sub",0,1],["sqrt",2],["number","10"],["add",3,4],["min",0,5]"#,
        6,
    );
    let partly_defined = run(&half, 2.0, 4.0);
    assert_eq!(scalar(partly_defined.result(&half)).decoration(), Decoration::Trv);
    assert_eq!(shorten(&half, &partly_defined).code().len(), half.code().len());
    // On [4, 5] the root exists everywhere: x is kept, and nothing of the root remains.
    let defined = shorten(&half, &run(&half, 4.0, 5.0));
    assert_eq!(defined.code(), [Instruction::Symbol(0)]);
    // min(x, floor(x) + 10): the dropped side is only "defined" across a jump, and the kept x carries that cap.
    let capped = tape(
        XYA,
        r#"["symbol",0],["floor",0],["number","10"],["add",1,2],["min",0,3]"#,
        4,
    );
    let over_a_jump = run(&capped, 1.5, 2.5);
    assert_eq!(scalar(over_a_jump.result(&capped)).decoration(), Decoration::Def);
    let short = shorten(&capped, &over_a_jump);
    assert!(matches!(
        short.code(),
        [
            Instruction::Symbol(0),
            Instruction::Keep {
                value: 0,
                cap: Decoration::Def,
                differentiable: false
            }
        ]
    ));
    let again = evaluate(&short, &x(1.5, 2.5), &[0.0]).unwrap();
    assert_eq!(scalar(again.result(&short)).decoration(), Decoration::Def);
    // The same with the sides the other way round: the kept side is the second operand.
    let mirrored = tape(
        XYA,
        r#"["symbol",0],["number","3"],["sub",0,1],["sqrt",2],["number","10"],["add",3,4],["min",5,0]"#,
        6,
    );
    assert_eq!(
        shorten(&mirrored, &run(&mirrored, 2.0, 4.0)).code().len(),
        mirrored.code().len()
    );
    assert_eq!(
        shorten(&mirrored, &run(&mirrored, 4.0, 5.0)).code(),
        [Instruction::Symbol(0)]
    );
    // The partly defined side first and losing: min(100 + √(x − 3), −x) on [2, 4] is −x only where the root exists.
    let losing_first = tape(
        XYA,
        r#"["symbol",0],["number","3"],["sub",0,1],["sqrt",2],["number","100"],["add",3,4],["neg",0],["min",5,6]"#,
        7,
    );
    let evaluated = run(&losing_first, 2.0, 4.0);
    assert_eq!(scalar(evaluated.result(&losing_first)).decoration(), Decoration::Trv);
    assert_eq!(
        shorten(&losing_first, &evaluated).code().len(),
        losing_first.code().len()
    );
    assert_eq!(shorten(&losing_first, &run(&losing_first, 4.0, 5.0)).code().len(), 2);
    // floor(√x) on [−1, 0.5] is 0 wherever it has a value, but it has none below zero: it is not replaced, and on
    // the part of the cell below zero the shortened tape is still empty, as the full one.
    let rooted = tape(XYA, r#"["symbol",0],["sqrt",0],["floor",1]"#, 2);
    let partly_rooted = run(&rooted, -1.0, 0.5);
    assert!(
        scalar(partly_rooted.result(&rooted)).interval().is_point()
            && scalar(partly_rooted.result(&rooted)).decoration() == Decoration::Trv
    );
    let short = shorten(&rooted, &partly_rooted);
    assert_eq!(short.code().len(), rooted.code().len());
    let below_zero = evaluate(&short, &x(-1.0, -0.5), &[0.0]).unwrap();
    assert!(scalar(below_zero.result(&short)).interval().is_empty());
    // The remainder is never replaced.
    let remainder = tape(XYA, r#"["symbol",0],["number","2"],["mod",0,1]"#, 2);
    assert_eq!(shorten(&remainder, &run(&remainder, 5.0, 5.5)).code().len(), 3);
}

#[test]
fn every_operator_does_what_its_name_says() {
    // Each operator on single values with exact results, chosen so that exchanging any two operators of one kind
    // changes a result: −2.5, 8 and 2.25.
    let code = r#"["number","-2.5"],["number","8"],["number","2.25"],
        ["neg",1],["sqrt",2],["abs",0],["sign",0],["floor",0],["ceil",0],["round",0],["floor",2],["ceil",2],["round",2],
        ["add",0,1],["sub",0,1],["mul",0,1],["div",0,1],["min",0,1],["max",0,1],["mod",1,0],["pown",0,3],["pown",1,-2],
        ["list",[3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21]]"#;
    let operators = tape(XYA, code, 22);
    let got = evaluate(&operators, &[cell(0.0, 0.0), cell(0.0, 0.0)], &[0.0]).unwrap();
    let values: Vec<f64> = list(got.result(&operators))
        .iter()
        .map(|v| {
            if v.interval().is_point() {
                v.interval().lo()
            } else {
                panic!("{v:?}")
            }
        })
        .collect();
    let unary = [-8.0, 1.5, 2.5, -1.0, -3.0, -2.0, -2.0, 2.0, 3.0, 2.0];
    let binary = [5.5, -10.5, -20.0, -0.3125, -2.5, 8.0, -2.0, -15.625, 0.015625];
    assert_eq!(values, [&unary[..], &binary[..]].concat());
}

#[test]
fn numbers_and_constants_are_enclosed_once() {
    // The result is a list of everything, so that the loader keeps every instruction.
    let code = r#"["number","0.1"],["number","0.2"],["add",0,1],["constant","pi"],["constant","e"],["symbol",2],["list",[0,1,2,3,4,5]]"#;
    let numbers = tape(XYA, code, 6);
    let got = evaluate(&numbers, &[cell(0.0, 0.0), cell(0.0, 0.0)], &[0.1]).unwrap();
    let interval = |at: usize| scalar(&got.values[at]).interval();
    // 0.1 is not a double: the two doubles around one tenth. The parameter 0.1 is the double itself.
    assert_eq!((interval(0).lo(), interval(0).hi()), (0.09999999999999999, 0.1));
    assert!(interval(5).is_point() && interval(5).lo() == 0.1);
    // One tenth plus one fifth contains three tenths exactly.
    let three_tenths = Ext::Fin(Rational::from_decimal("0.3").unwrap());
    assert!(interval(2).lo().exact() < three_tenths && three_tenths < interval(2).hi().exact());
    // π and e lie strictly between two neighbouring doubles (50 digits, read as exact rationals).
    let strictly_inside = |at: usize, digits: &str| {
        let value = Ext::Fin(Rational::from_decimal(digits).unwrap());
        interval(at).lo().exact() < value
            && value < interval(at).hi().exact()
            && interval(at).hi() == f64::from_bits(interval(at).lo().to_bits() + 1)
    };
    assert!(strictly_inside(
        3,
        "3.14159265358979323846264338327950288419716939937510"
    ));
    assert!(strictly_inside(
        4,
        "2.71828182845904523536028747135266249775724709369995"
    ));
    // A number beyond the largest double is an unbounded interval.
    let huge = tape(XYA, r#"["number","1e400"]"#, 0);
    let got = evaluate(&huge, &[cell(0.0, 0.0), cell(0.0, 0.0)], &[0.0]).unwrap();
    assert!(
        scalar(got.result(&huge)).interval().lo() == f64::MAX
            && scalar(got.result(&huge)).interval().hi() == f64::INFINITY
    );
}

/// The constant rule (K1 specification G5, added in G7a): a value that is defined on the whole cell and is one number
/// there is the value of a function that is constant on the cell, so it is continuous and differentiable on it,
/// whatever jumps the operations behind it have elsewhere.
#[test]
fn a_value_that_is_one_number_on_the_whole_cell_is_a_constant_there() {
    let claim = |value: &Double| (value.decoration(), value.is_differentiable());
    let both = |tape: &Tape, x: Double, a: f64| {
        let y = cell(0.0, 0.0);
        let got = evaluate(tape, &[x, y], &[a]).unwrap();
        let exact = evaluate(tape, &[exact_box(x), exact_box(y)], &[a]).unwrap();
        // The referee has the same rule: on these cases its claim is the kernel's.
        for (value, truth) in got.values.iter().zip(&exact.values) {
            let (value, truth) = (scalar(value), scalar(truth));
            assert_eq!(claim(value), (truth.decoration, truth.differentiable));
        }
        got
    };

    // √a·x with the slider at 0: the root is not differentiable at 0 as a function of a, but a does not move on the
    // cell, so the root is the number 0 there and the line is smooth.
    let line = tape(XYA, r#"["symbol",2],["sqrt",0],["symbol",0],["mul",1,2]"#, 3);
    let got = both(&line, cell(-2.0, 3.0), 0.0);
    assert_eq!(claim(scalar(&got.values[1])), (Decoration::Com, true));
    assert_eq!(claim(scalar(got.result(&line))), (Decoration::Com, true));

    // floor(√x) on a cell that starts at 0: √x is not differentiable at 0, the floor of it is 0 on the whole cell.
    let stair = tape(XYA, r#"["symbol",0],["sqrt",0],["floor",1]"#, 2);
    let got = both(&stair, cell(0.0, 0.5), 0.0);
    assert_eq!(claim(scalar(&got.values[1])), (Decoration::Com, false));
    assert_eq!(claim(scalar(got.result(&stair))), (Decoration::Dac, true));

    // 0·floor(x) across a jump of the floor: the floor itself is not continuous there, the product is zero everywhere.
    let zero_times = tape(XYA, r#"["symbol",0],["floor",0],["number","0"],["mul",2,1]"#, 3);
    let got = both(&zero_times, cell(0.5, 1.5), 0.0);
    assert_eq!(claim(scalar(&got.values[1])), (Decoration::Def, false));
    assert!(scalar(got.result(&zero_times)).interval().is_point());
    assert_eq!(claim(scalar(got.result(&zero_times))), (Decoration::Dac, true));

    // Not without a value at every point: 0·√x on a cell that reaches below zero is zero only where the root exists.
    let zero_times_root = tape(XYA, r#"["symbol",0],["sqrt",0],["number","0"],["mul",2,1]"#, 3);
    let got = both(&zero_times_root, cell(-1.0, 1.0), 0.0);
    assert!(scalar(got.result(&zero_times_root)).interval().is_point());
    assert_eq!(claim(scalar(got.result(&zero_times_root))), (Decoration::Trv, false));
    // And nothing where there is no value at all.
    let got = both(&zero_times_root, cell(-2.0, -1.0), 0.0);
    assert!(scalar(got.result(&zero_times_root)).interval().is_empty());
    assert_eq!(claim(scalar(got.result(&zero_times_root))), (Decoration::Trv, false));

    // Not for two values: the floor across its jump keeps its claim.
    let floor = tape(XYA, r#"["symbol",0],["floor",0]"#, 1);
    let got = both(&floor, cell(0.5, 1.5), 0.0);
    assert_eq!(claim(scalar(got.result(&floor))), (Decoration::Def, false));
    // On a cell that ends at the jump the floor is one number, so it is a constant there.
    let got = both(&floor, cell(1.0, 1.5), 0.0);
    assert_eq!(claim(scalar(got.result(&floor))), (Decoration::Dac, true));

    // Element by element in a list: 0·[floor(x), x] across a jump of the floor.
    let in_a_list = tape(
        XYA,
        r#"["symbol",0],["floor",0],["list",[1,0]],["number","0"],["mul",3,2]"#,
        4,
    );
    let got = evaluate(&in_a_list, &[cell(0.5, 1.5), cell(0.0, 0.0)], &[0.0]).unwrap();
    let claims: Vec<_> = list(got.result(&in_a_list)).iter().map(claim).collect();
    assert_eq!(claims, [(Decoration::Dac, true), (Decoration::Com, true)]);
}

#[test]
fn lists_work_element_by_element() {
    let no_boxes: [Double; 0] = [];
    let run = |code: &str, result: usize, n: f64| {
        let tape = tape(N, code, result);
        let evaluation = evaluate(&tape, &no_boxes, &[n]).unwrap();
        let exact = evaluate(&tape, &[] as &[Exact], &[n]).unwrap();
        // Every element against the referee.
        if let (Value::List(got), Value::List(referee)) = (evaluation.result(&tape), exact.result(&tape)) {
            assert_eq!(got.len(), referee.len());
            got.iter()
                .zip(referee)
                .for_each(|(got, referee)| contains("a list element", got, referee));
        }
        (evaluation.result(&tape).clone(), evaluation.notes)
    };
    let point = |value: &Double| (value.interval().is_point()).then(|| value.interval().lo());
    let points = |value: &Value<Double>| list(value).iter().map(|x| point(x).unwrap()).collect::<Vec<_>>();

    // A range from 0 to 1 in steps of 0.1 has exactly 11 elements, each the enclosure of k/10, not a sum of steps.
    let (range, _) = run(
        r#"["number","0"],["number","0.1"],["number","1"],["range",0,1,2]"#,
        3,
        0.0,
    );
    assert_eq!(list(&range).len(), 11);
    for (k, element) in list(&range).iter().enumerate() {
        let tenth = Double::number(&Rational::from_decimal(&format!("{}e-1", k)).unwrap());
        assert!(same(element, &tenth), "element {k}: {element:?}");
    }
    // The end is a parameter: n = 3.5 gives 1, 2, 3; a range that goes the other way is empty.
    let counting = r#"["number","1"],["symbol",0],["range",0,0,1]"#;
    assert_eq!(points(&run(counting, 2, 3.5).0), [1.0, 2.0, 3.0]);
    assert_eq!(points(&run(counting, 2, 0.5).0), [] as [f64; 0]);
    assert_eq!(
        points(
            &run(
                r#"["number","3"],["number","-1"],["number","1"],["range",0,1,2]"#,
                3,
                0.0
            )
            .0
        ),
        [3.0, 2.0, 1.0]
    );
    // An operation on two lists goes up to the shorter one; a single number goes with every element.
    let lists = r#"["numbers",["1","2","3"]],["numbers",["10","20"]],["add",0,1],["number","2"],["mul",0,3],["pown",4,2],["neg",5]"#;
    assert_eq!(points(&run(lists, 2, 0.0).0), [11.0, 22.0]);
    assert_eq!(points(&run(lists, 4, 0.0).0), [2.0, 4.0, 6.0]);
    assert_eq!(points(&run(lists, 6, 0.0).0), [-4.0, -16.0, -36.0]);
    // The sum of the two lists has the shorter one's length, for its length and for a position in it alike.
    let shorter =
        r#"["numbers",["1","2","3"]],["numbers",["10","20"]],["add",0,1],["length",2],["symbol",0],["index",2,4]"#;
    assert_eq!(point(scalar(&run(shorter, 3, 0.0).0)), Some(2.0));
    assert_eq!(point(scalar(&run(shorter, 5, 2.0).0)), Some(22.0));
    let (beyond, notes) = run(shorter, 5, 3.0);
    assert!(scalar(&beyond).interval().is_empty());
    assert!(matches!(notes[..], [(_, Note::IndexOutOfRange)]), "{notes:?}");
    // A single number first: 100 − [1, 2, 3], and the result is a list (it has a length).
    let first = r#"["number","100"],["numbers",["1","2","3"]],["sub",0,1],["length",2]"#;
    assert_eq!(points(&run(first, 2, 0.0).0), [99.0, 98.0, 97.0]);
    assert_eq!(point(scalar(&run(first, 3, 0.0).0)), Some(3.0));
    // A list of values, its length, and an element by its position, counted from 1.
    let indexed = r#"["numbers",["10","20","30"]],["symbol",0],["index",0,1],["length",0],["list",[2,3]]"#;
    assert_eq!(point(scalar(&run(indexed, 2, 2.0).0)), Some(20.0));
    assert_eq!(point(scalar(&run(indexed, 3, 2.0).0)), Some(3.0));
    assert_eq!(points(&run(indexed, 4, 3.0).0), [30.0, 3.0]);
    // A position that is not a whole number, or outside the list, has no value; the reason is noted for the caller.
    for (n, note) in [
        (2.5, Note::IndexNotWhole),
        (0.0, Note::IndexOutOfRange),
        (4.0, Note::IndexOutOfRange),
        (-1.0, Note::IndexOutOfRange),
    ] {
        let (value, notes) = run(indexed, 2, n);
        assert!(scalar(&value).interval().is_empty() && scalar(&value).decoration() == Decoration::Trv);
        assert_eq!(notes, [(2, note)], "n = {n}");
    }
    assert!(run(indexed, 2, 1.0).1.is_empty());
}

/// A workspace keeps nothing of the cell before: not a value, not a list's elements, not a note.
#[test]
fn a_workspace_used_again_gives_what_a_new_one_gives() {
    let noted = tape(
        XYA,
        r#"["symbol",0],["symbol",1],["list",[0,1]],["symbol",2],["index",2,3],["numbers",["1","2","3"]],["mul",5,0],["length",6],["add",4,7]"#,
        8,
    );
    let mut workspace = Workspace::default();
    // Positions 1 and 2 name an element; 3 is outside the list and 1.5 is not whole, and each is noted once.
    for (a, notes) in [(1.0, 0), (3.0, 1), (2.0, 0), (1.5, 1), (3.0, 1)] {
        let prepared = prepare::<Double>(&noted, &[a]).unwrap();
        for boxes in [[cell(0.0, 1.0), cell(2.0, 3.0)], [cell(-4.0, -4.0), cell(0.5, 0.75)]] {
            let fresh = prepared.evaluate(&boxes).unwrap();
            assert_eq!(fresh.notes.len(), notes, "a = {a}");
            assert!(
                *prepared.evaluate_in(&boxes, &mut workspace).unwrap() == fresh,
                "a = {a}"
            );
        }
    }
}

#[test]
fn an_evaluation_that_cannot_be_done_is_refused_with_its_reason() {
    let ranged = tape(
        N,
        r#"["number","1"],["symbol",0],["number","1000000"],["range",0,1,2]"#,
        3,
    );
    let run =
        |n: f64| evaluate(&ranged, &[] as &[Double], &[n]).map(|evaluation| list(evaluation.result(&ranged)).len());
    assert_eq!(run(0.0), Err(EvaluationError::RangeStep(3)));
    // 1, 1 + n, … up to a million: within the limit for a step of 100, beyond it for a step of 99.
    assert_eq!(run(100.0), Ok(MAX_LIST_LENGTH));
    assert_eq!(run(99.0), Err(EvaluationError::ListLength(3)));
    // 0, 1, …, n: exactly the limit for n one below it, one too many for n at it.
    let counted = tape(N, r#"["number","0"],["number","1"],["symbol",0],["range",0,1,2]"#, 3);
    let count = |n: usize| {
        evaluate(&counted, &[] as &[Double], &[n as f64]).map(|evaluation| list(evaluation.result(&counted)).len())
    };
    assert_eq!(count(MAX_LIST_LENGTH - 1), Ok(MAX_LIST_LENGTH));
    assert_eq!(count(MAX_LIST_LENGTH), Err(EvaluationError::ListLength(3)));
    assert_eq!(run(f64::NAN), Err(EvaluationError::Parameter(0)));
    assert_eq!(run(f64::INFINITY), Err(EvaluationError::Parameter(0)));
    assert_eq!(
        evaluate(&ranged, &[cell(0.0, 1.0)], &[1.0]).err(),
        Some(EvaluationError::Inputs)
    );
    assert_eq!(
        evaluate(&ranged, &[] as &[Double], &[]).err(),
        Some(EvaluationError::Inputs)
    );
    // The tape is usable after a refusal.
    assert_eq!(run(1000.0), Ok(1000));
}
