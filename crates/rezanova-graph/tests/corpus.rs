// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The corpus of the repository's formulas against today's TypeScript evaluator (K1 specification G7a).
//!
//! `tests/vectors/corpus/k1-corpus.json` is written by `tools/graph-kernel/corpus.ts`: every formula of the
//! repository that Graphing reads, as a tape in two readings, with fixed boxes and TypeScript's recorded answer on
//! each. Three evaluations meet here on every box: the kernel's binary64 intervals, TypeScript's answer, and the
//! exact rational referee (`support::exact_interval`).
//!
//! - **Containment** (both readings, every instruction): the kernel's enclosure contains the exact one and claims
//!   no more. This is asserted outright.
//! - **The TypeScript reading** (numbers and constants as TypeScript's doubles, so both compute one function):
//!   the kernel is never wider than TypeScript, and no decision is worse, unless the referee shows that
//!   TypeScript's own answer does not enclose the exact result.
//! - **The true reading** (numbers as typed, π and e themselves): every difference is sorted by the referee.
//! - **The tape is its formula** (both readings): at every point box the corpus records the formula's exact value,
//!   computed from its MathJSON by `tools/graph-kernel/exact-point.ts`, which shares nothing with the tape writer;
//!   the referee's result on the tape at that point is this very number, or nothing where the formula has no value.
//!
//! The sorted counts and every listed case are pinned in `tests/vectors/corpus/expected.txt`, so a change of any
//! bound anywhere shows as a difference of that file. Run with `REZANOVA_GRAPH_WRITE_EXPECTED=1` to rewrite it.
//! Before G8 every loss on the true reading was in a formula with a typed number that is not a double: a formula
//! without one has the same tape in both readings, and on TypeScript's reading there is no loss (asserted here).
//! Since G8 the operations use the typed number itself, and no decision is lost on a box that has width (asserted
//! here too).
//!
//! "TypeScript does not enclose the exact result" is decided on the exact interval evaluation of the same
//! expression. At a point box that result is the value itself, so TypeScript's answer is then wrong; on a wider box
//! it shows that one of TypeScript's operations returned less than the operation's range.

mod support;

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::sync::LazyLock;

use rezanova_graph::base::evaluate::{Value, evaluate};
use rezanova_graph::base::json::{self, Json};
use rezanova_graph::base::tape::{Part, SymbolKind, Tape, TapeError};
use rezanova_graph::base::{Decoration, Rational};
use rezanova_graph::kernel::interval::{Decorated, Interval};
use support::exact_interval::Exact;
use support::range::{self, Exact as _, Ext};

type Double = Decorated<f64>;

const CORPUS: &str = include_str!("vectors/corpus/k1-corpus.json");
const EXPECTED_FILE: &str = "tests/vectors/corpus/expected.txt";
const READINGS: [&str; 2] = ["typescript", "true"];
/// The kinds of finding that are written out case by case, in this order.
const KINDS: [&str; 6] = [
    "kernel wider though typescript encloses the exact result",
    "kernel loses the decision excluded",
    "kernel loses the decision usable in a proof",
    "kernel loses the decision usable with the slope",
    "typescript does not enclose the exact result",
    "typescript decides what the referee does not",
];

fn double(hex: &str) -> f64 {
    f64::from_bits(u64::from_str_radix(hex, 16).unwrap_or_else(|_| panic!("{hex} is not a double's bits")))
}

fn text<'a>(value: &'a Json, key: &str) -> &'a str {
    value
        .get(key)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("no text member {key}"))
}

fn array<'a>(value: &'a Json, key: &str) -> &'a [Json] {
    value
        .get(key)
        .and_then(Json::as_array)
        .unwrap_or_else(|| panic!("no array member {key}"))
}

/// A box of the corpus: two ranges; `x` and `t` take the first, `y` and `theta` the second.
#[derive(Clone, Copy)]
struct Cell([f64; 4]);

impl Cell {
    fn read(text: &str) -> Cell {
        let bounds: Vec<f64> = text.split(' ').map(double).collect();
        Cell(bounds.try_into().expect("a box has four bounds"))
    }

    fn of(self, symbol: &str) -> Double {
        let (lo, hi) = if symbol == "x" || symbol == "t" {
            (self.0[0], self.0[1])
        } else {
            (self.0[2], self.0[3])
        };
        Decorated::new(Interval::new(lo, hi).expect("a box of the corpus is an interval"))
    }
}

/// TypeScript's recorded answer on one box.
#[derive(Clone, Copy, Debug)]
struct Recorded {
    /// The bounds, or none when TypeScript answers that the formula is defined nowhere on the box.
    bounds: Option<(f64, f64)>,
    /// Defined on all of the box (TypeScript's `defined === 2`).
    everywhere: bool,
    continuous: bool,
    smooth: bool,
}

impl Recorded {
    fn read(text: &str) -> Recorded {
        if text == "nowhere" {
            return Recorded {
                bounds: None,
                everywhere: false,
                continuous: false,
                smooth: false,
            };
        }
        let parts: Vec<&str> = text.split(' ').collect();
        let flags = parts[2].as_bytes();
        Recorded {
            bounds: Some((double(parts[0]), double(parts[1]))),
            everywhere: flags[0] == b'2',
            continuous: flags[1] == b'1',
            smooth: flags[2] == b'1',
        }
    }
}

/// The three decisions that Graphing's samplers and provers take from an enclosure
/// (`sampling/implicit-interval.ts`, `sampling/explicit.ts`, `ptx/prove.ts`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Decisions {
    /// The cell holds no zero: the formula is defined nowhere on it, or defined everywhere and of one sign.
    excluded: bool,
    /// Defined and continuous on the cell with finite bounds: usable in a proof.
    usable: bool,
    /// Usable, and differentiable: usable in a proof that needs the slope.
    smooth: bool,
}

fn decisions_of_typescript(answer: &Recorded) -> Decisions {
    let Some((lo, hi)) = answer.bounds else {
        return Decisions {
            excluded: true,
            usable: false,
            smooth: false,
        };
    };
    let usable = answer.everywhere && answer.continuous && lo.is_finite() && hi.is_finite();
    Decisions {
        excluded: answer.everywhere && (lo > 0.0 || hi < 0.0),
        usable,
        smooth: usable && answer.smooth,
    }
}

fn decisions_of_kernel(answer: &Double) -> Decisions {
    let interval = answer.interval();
    if interval.is_empty() {
        return Decisions {
            excluded: true,
            usable: false,
            smooth: false,
        };
    }
    let usable = answer.decoration() >= Decoration::Dac && interval.is_bounded();
    Decisions {
        excluded: answer.decoration() >= Decoration::Def && (interval.lo() > 0.0 || interval.hi() < 0.0),
        usable,
        smooth: usable && answer.is_differentiable(),
    }
}

fn decisions_of_referee(answer: &Exact) -> Decisions {
    let Some((lo, hi)) = &answer.range else {
        return Decisions {
            excluded: true,
            usable: false,
            smooth: false,
        };
    };
    let zero = 0.0f64.exact();
    let bounded = !matches!(lo, Ext::Neg) && !matches!(hi, Ext::Pos);
    let usable = answer.decoration >= Decoration::Dac && bounded;
    Decisions {
        excluded: answer.decoration >= Decoration::Def && (*lo > zero || *hi < zero),
        usable,
        smooth: usable && answer.differentiable,
    }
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

/// How the kernel's enclosure stands to TypeScript's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Width {
    Tighter,
    Same,
    Wider,
}

fn width(kernel: &Double, typescript: &Recorded) -> Width {
    let interval = kernel.interval();
    match (interval.is_empty(), typescript.bounds) {
        (true, None) => Width::Same,
        (true, Some(_)) => Width::Tighter,
        (false, None) => Width::Wider,
        (false, Some((lo, hi))) => {
            // Compared as numbers: a zero is the same bound whatever its sign.
            if interval.lo() < lo || interval.hi() > hi {
                Width::Wider
            } else if interval.lo() == lo && interval.hi() == hi {
                Width::Same
            } else {
                Width::Tighter
            }
        }
    }
}

/// Whether TypeScript's answer encloses the exact result.
fn typescript_encloses(typescript: &Recorded, exact: &Exact) -> bool {
    match (&exact.range, typescript.bounds) {
        (None, _) => true,
        (Some(_), None) => false,
        (Some((lo, hi)), Some((ts_lo, ts_hi))) => ts_lo.exact() <= *lo && *hi <= ts_hi.exact(),
    }
}

#[derive(Default)]
struct Sorted {
    tighter: usize,
    same: usize,
    wider_typescript_short: usize,
    wider_loss: usize,
    typescript_short: usize,
    /// Per decision (excluded, usable, smooth): gained by the kernel, lost where TypeScript's decision is not the
    /// referee's, lost where it is.
    gained: [usize; 3],
    lost_unjustified: [usize; 3],
    lost: [usize; 3],
    /// Of `lost`: on a box that has width (not a single point of a formula with variables).
    lost_on_a_cell: [usize; 3],
    /// Per kind of finding and case: how many answers, and the first of them.
    listed: BTreeMap<(usize, String), (usize, String)>,
}

impl Sorted {
    fn list(&mut self, kind: usize, id: &str, first: impl FnOnce() -> String) {
        let entry = self
            .listed
            .entry((kind, id.to_string()))
            .or_insert_with(|| (0, first()));
        entry.0 += 1;
    }
}

fn show(answer: &Double) -> String {
    if answer.interval().is_empty() {
        return "nowhere".into();
    }
    format!(
        "[{:e}, {:e}] {:?}{}",
        answer.interval().lo(),
        answer.interval().hi(),
        answer.decoration(),
        if answer.is_differentiable() { " d" } else { "" }
    )
}

fn show_recorded(answer: &Recorded) -> String {
    match answer.bounds {
        None => "nowhere".into(),
        Some((lo, hi)) => format!(
            "[{lo:e}, {hi:e}] {}{}{}",
            if answer.everywhere { "everywhere" } else { "partly" },
            if answer.continuous { " c" } else { "" },
            if answer.smooth { " s" } else { "" }
        ),
    }
}

fn later(case: &Json, reading: &str) -> Option<Part> {
    match case.get("later").and_then(|later| later.get(reading)) {
        Some(Json::Null) => None,
        Some(Json::String(part)) if part == "K2" => Some(Part::K2),
        Some(Json::String(part)) if part == "K4" => Some(Part::K4),
        other => panic!("later.{reading} is {other:?}"),
    }
}

/// What a run of the corpus gives: the sorted summary as text, and the losses on TypeScript's reading (answers where
/// the kernel is wider although TypeScript encloses the exact result, and decisions that only TypeScript takes
/// although the referee takes them too).
struct Outcome {
    summary: String,
    wider_on_typescripts_reading: usize,
    decisions_lost_on_typescripts_reading: [usize; 3],
    /// On the true reading: decisions that TypeScript and the referee take and the kernel does not, on a box that
    /// has width.
    decisions_lost_on_a_cell_of_the_true_reading: [usize; 3],
}

/// The corpus, run once for both tests.
static OUTCOME: LazyLock<Outcome> = LazyLock::new(run);

fn run() -> Outcome {
    let corpus = json::read(CORPUS).expect("the corpus is JSON");
    let shared: Vec<Cell> = array(&corpus, "boxes")
        .iter()
        .map(|b| Cell::read(b.as_str().unwrap()))
        .collect();
    let parameter_values: Vec<f64> = array(&corpus, "parameters")
        .iter()
        .map(|p| double(p.as_str().unwrap()))
        .collect();
    let point_boxes = corpus
        .get("pointBoxes")
        .and_then(Json::as_index)
        .expect("the number of point boxes");
    let first_point = shared.len() - point_boxes;
    let mut points_checked = [0usize; 2];
    let cases = array(&corpus, "cases");
    let mut sorted = [Sorted::default(), Sorted::default()];
    let (mut evaluated, mut refusals, mut answers) = (0usize, [0usize; 2], 0usize);

    for case in cases {
        let id = text(case, "id");
        let formula: String = text(case, "mathJson").chars().take(90).collect();
        let recorded: Vec<Recorded> = array(case, "results")
            .iter()
            .map(|r| Recorded::read(r.as_str().unwrap()))
            .collect();
        for (r, reading) in READINGS.iter().enumerate() {
            let loaded = Tape::load(text(case, reading));
            if let Some(part) = later(case, reading) {
                assert!(
                    matches!(loaded, Err(TapeError::NotYet(_, refused)) if refused == part),
                    "{id} ({reading}): expected a refusal for {part:?}, got {loaded:?}"
                );
                if r == 0 {
                    refusals[part as usize] += 1;
                }
                continue;
            }
            let tape = loaded.unwrap_or_else(|error| panic!("{id} ({reading}): {error:?}"));
            if later(case, "typescript").is_some() {
                // Whole in the true reading only cannot happen: a whole power as typed is whole as a double.
                panic!("{id}: evaluated in the true reading and refused in TypeScript's");
            }
            if r == 0 {
                evaluated += 1;
            }
            let box_names: Vec<&str> = tape
                .symbols()
                .iter()
                .filter(|s| s.kind == SymbolKind::Box)
                .map(|s| s.name.as_str())
                .collect();
            let parameters = tape.count(SymbolKind::Parameter);
            let cells: Vec<Cell> = if box_names.is_empty() {
                vec![shared[0]]
            } else {
                shared
                    .iter()
                    .copied()
                    .chain(array(case, "boxes").iter().map(|b| Cell::read(b.as_str().unwrap())))
                    .collect()
            };
            let values: &[f64] = if parameters > 0 { &parameter_values } else { &[0.0] };
            assert_eq!(recorded.len(), values.len() * cells.len(), "{id}: recorded answers");
            let points: Vec<&str> = array(case.get("points").expect("points"), reading)
                .iter()
                .map(|point| point.as_str().unwrap())
                .collect();
            let points_per_value = if box_names.is_empty() { 1 } else { point_boxes };
            assert_eq!(
                points.len(),
                values.len() * points_per_value,
                "{id}: recorded point values"
            );
            for (p, value) in values.iter().enumerate() {
                for (c, cell) in cells.iter().enumerate() {
                    let what = format!("{id} ({reading}) parameter {p} box {c}");
                    let place = format!("parameter {p} box {c}");
                    let inputs: Vec<Double> = box_names.iter().map(|name| cell.of(name)).collect();
                    let exact_inputs: Vec<Exact> = inputs
                        .iter()
                        .map(|x| Exact::input(range::bounds(x.interval())))
                        .collect();
                    let given = vec![*value; parameters];
                    let kernel = evaluate(&tape, &inputs, &given).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    let exact = evaluate(&tape, &exact_inputs, &given).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                    for (at, (got, truth)) in kernel.values.iter().zip(&exact.values).enumerate() {
                        match (got, truth) {
                            (Value::Scalar(got), Value::Scalar(truth)) => {
                                contains(&format!("{what} instruction {at}"), got, truth)
                            }
                            _ => panic!("{what}: a list in a formula of today's engine"),
                        }
                    }
                    let (Value::Scalar(kernel), Value::Scalar(exact)) = (kernel.result(&tape), exact.result(&tape))
                    else {
                        unreachable!("checked above");
                    };
                    // The tape is its formula: at a point box the referee's result is the formula's exact value.
                    let point = if box_names.is_empty() {
                        Some(0)
                    } else {
                        (first_point..shared.len()).contains(&c).then(|| c - first_point)
                    };
                    match point.map(|k| points[p * points_per_value + k]) {
                        None | Some("-") => {}
                        Some("undefined") => {
                            assert!(
                                exact.range.is_none(),
                                "{what}: the formula has no value here, the tape has {exact:?}"
                            );
                            points_checked[r] += 1;
                        }
                        Some(value) => {
                            let (n, d) = value.split_once('/').expect("a fraction");
                            let value = Rational::from_decimal(n)
                                .unwrap()
                                .checked_div(&Rational::from_decimal(d).unwrap())
                                .expect("a denominator that is not zero");
                            assert!(
                                exact.range == Some((Ext::Fin(value.clone()), Ext::Fin(value.clone()))),
                                "{what}: the formula's value is {value:?}, the tape's {exact:?}"
                            );
                            points_checked[r] += 1;
                        }
                    }
                    let typescript = &recorded[p * cells.len() + c];
                    if r == 0 {
                        answers += 1;
                    }
                    let into = &mut sorted[r];
                    let encloses = typescript_encloses(typescript, exact);
                    let first = || {
                        format!(
                            "{place}: kernel {} typescript {} formula {formula}",
                            show(kernel),
                            show_recorded(typescript)
                        )
                    };
                    if !encloses {
                        into.typescript_short += 1;
                        into.list(4, id, first);
                    }
                    match width(kernel, typescript) {
                        Width::Tighter => into.tighter += 1,
                        Width::Same => into.same += 1,
                        Width::Wider if !encloses => into.wider_typescript_short += 1,
                        Width::Wider => {
                            into.wider_loss += 1;
                            into.list(0, id, first);
                        }
                    }
                    let (k, t, e) = (
                        decisions_of_kernel(kernel),
                        decisions_of_typescript(typescript),
                        decisions_of_referee(exact),
                    );
                    for (d, (k, t, e)) in [
                        (k.excluded, t.excluded, e.excluded),
                        (k.usable, t.usable, e.usable),
                        (k.smooth, t.smooth, e.smooth),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        if k && !t {
                            into.gained[d] += 1;
                        } else if t && !k && !e {
                            into.lost_unjustified[d] += 1;
                            into.list(5, id, first);
                        } else if t && !k {
                            into.lost[d] += 1;
                            into.lost_on_a_cell[d] += usize::from(point.is_none() || box_names.is_empty());
                            into.list(1 + d, id, first);
                        }
                    }
                }
            }
        }
    }

    let mut out = String::new();
    writeln!(
        out,
        "cases {}: evaluated {evaluated}, refused for K2 {}, refused for K4 {}; answers compared {answers}",
        evaluated + refusals[0] + refusals[1],
        refusals[0],
        refusals[1]
    )
    .unwrap();
    writeln!(
        out,
        "exact values at points reproduced by the tapes: typescript reading {}, true reading {}",
        points_checked[0], points_checked[1]
    )
    .unwrap();
    for (reading, s) in READINGS.iter().zip(&sorted) {
        writeln!(out, "\n{reading} reading").unwrap();
        writeln!(
            out,
            "  width: kernel tighter {}, same {}, wider where typescript does not enclose the exact result {}, wider though it does {}",
            s.tighter, s.same, s.wider_typescript_short, s.wider_loss
        )
        .unwrap();
        writeln!(
            out,
            "  typescript does not enclose the exact result: {}",
            s.typescript_short
        )
        .unwrap();
        for (d, name) in ["excluded", "usable in a proof", "usable with the slope"]
            .iter()
            .enumerate()
        {
            writeln!(
                out,
                "  decision {name}: kernel only {}, typescript only and not the referee's {}, typescript only and the referee's {}",
                s.gained[d], s.lost_unjustified[d], s.lost[d]
            )
            .unwrap();
        }
        for (kind, name) in KINDS.iter().enumerate() {
            let cases: Vec<_> = s.listed.iter().filter(|((k, _), _)| *k == kind).collect();
            if cases.is_empty() {
                continue;
            }
            writeln!(out, "  {name}, by case (answers, then the first of them):").unwrap();
            for ((_, id), (count, first)) in cases {
                writeln!(out, "    {id} x{count}: {first}").unwrap();
            }
        }
    }
    Outcome {
        summary: out,
        wider_on_typescripts_reading: sorted[0].wider_loss,
        decisions_lost_on_typescripts_reading: sorted[0].lost,
        decisions_lost_on_a_cell_of_the_true_reading: sorted[1].lost_on_a_cell,
    }
}

/// The exit rule of K1 on the corpus (specification §6, 3 and 4). Containment and the refusals are asserted while
/// the corpus runs. On TypeScript's reading, where both engines compute one function, the kernel is never wider
/// than TypeScript and takes every decision that TypeScript takes, wherever TypeScript's answer is right.
#[test]
fn the_kernel_is_never_wider_and_no_decision_is_worse_on_typescripts_reading() {
    assert_eq!(OUTCOME.wider_on_typescripts_reading, 0, "{}", OUTCOME.summary);
    assert_eq!(
        OUTCOME.decisions_lost_on_typescripts_reading,
        [0, 0, 0],
        "{}",
        OUTCOME.summary
    );
}

/// The exit rule of G8 (specification G8): on the true reading, with the numbers as typed, the kernel loses no
/// decision on any box that has width. What remains is at single points, where a variable is still an interval
/// (exact arithmetic at points is X3a's); it is listed in the pinned file.
#[test]
fn no_decision_is_lost_on_a_cell_of_the_true_reading() {
    assert_eq!(
        OUTCOME.decisions_lost_on_a_cell_of_the_true_reading,
        [0, 0, 0],
        "{}",
        OUTCOME.summary
    );
}

/// The whole sorting, count by count and case by case, as pinned.
#[test]
fn the_corpus_is_sorted_as_pinned() {
    let summary = &OUTCOME.summary;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(EXPECTED_FILE);
    if std::env::var_os("REZANOVA_GRAPH_WRITE_EXPECTED").is_some() {
        std::fs::write(&path, summary).expect("the expected file is written");
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        *summary == expected,
        "the corpus is sorted differently from {EXPECTED_FILE}:\n{summary}"
    );
}

/// The constants of the true reading are the numbers themselves, not TypeScript's doubles: at a point, the kernel's
/// enclosure of a named formula holds the value to forty digits strictly inside, and is narrow.
#[test]
fn the_true_reading_has_the_constants_themselves() {
    let corpus = json::read(CORPUS).expect("the corpus is JSON");
    let cases = array(&corpus, "cases");
    for (name, x, digits) in [
        // π − 3, φ·1 and e²·1.
        ("named: pi minus x", 3.0, "0.1415926535897932384626433832795028841972"),
        (
            "named: golden ratio times x",
            1.0,
            "1.6180339887498948482045868343656381177203",
        ),
        (
            "named: e squared times x",
            1.0,
            "7.3890560989306502272304274605750078131803",
        ),
    ] {
        let case = cases
            .iter()
            .find(|case| {
                array(case, "sources")
                    .iter()
                    .any(|source| source.as_str() == Some(name))
            })
            .unwrap_or_else(|| panic!("no case {name}"));
        let tape = Tape::load(text(case, "true")).expect("a named tape loads");
        let point = Decorated::new(Interval::new(x, x).unwrap());
        let got = evaluate(&tape, &[point], &[]).expect("a named tape is evaluated");
        let Value::Scalar(got) = got.result(&tape) else {
            panic!("{name}: a list");
        };
        let value = Ext::Fin(Rational::from_decimal(digits).unwrap());
        let (lo, hi) = (got.interval().lo(), got.interval().hi());
        assert!(
            lo.exact() < value && value < hi.exact(),
            "{name}: {got:?} does not hold {digits}"
        );
        // π − 3 loses its leading digits, so its enclosure is as wide as π's own: sixteen doubles at that size.
        assert!(hi - lo < 1e-14, "{name}: {got:?} is wide");
        assert_eq!(got.decoration(), Decoration::Com, "{name}");
    }
}
