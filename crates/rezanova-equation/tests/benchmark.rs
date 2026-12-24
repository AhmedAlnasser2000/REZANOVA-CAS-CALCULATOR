// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W1b: the Equation benchmark (docs/architecture/equation/w1-spec.md §4). Every case in
//! `benchmarks/equation/cases.jsonl` was answered by hand, independently of the engine; its request, read as the page
//! reads it, is in `benchmarks/equation/requests.jsonl` (written by `tools/equation-benchmark/requests.ts`). This test
//! answers every case that is not parked with the page's limits and product mode, reads the answer's rung on the ladder
//! from the document, and grades it:
//!
//! - **pass**: the page's exact text equals the expected answer (or an accepted alternative form), at the reference rung;
//! - **weaker form**: the text is one the user accepted as a correct but weaker form;
//! - **gap**: a typed refusal or a stop on the work limit (rung 5) where the reference is an answer;
//! - **fail**: a wrong answer the user confirmed, or rung 6 (an internal error);
//! - **review**: any other answer. It is never a pass: the user reads it and it becomes an alternative, a weaker form
//!   or a wrong answer.
//!
//! A case with a solution count (`count`, W2e: w2-spec.md §8.2) must have exactly that many points in a finite answer,
//! and none in an empty one, in its domain; any other number is a fail, whatever the text.
//!
//! Cases whose answer schema 7 cannot write yet (`form: pending`) are graded on the rung only. Time is reported, never
//! graded. The grades are pinned in `benchmarks/equation/grades.tsv`: any change, better or worse, fails until the
//! pin is reviewed.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::time::Instant;

use rezanova_contract::json::{Json, parse};
use rezanova_equation::service::service::execute_equation;

const CASES: &str = include_str!("../../../benchmarks/equation/cases.jsonl");
const REQUESTS: &str = include_str!("../../../benchmarks/equation/requests.jsonl");
const GRADES: &str = include_str!("../../../benchmarks/equation/grades.tsv");
const CROSSCHECK: &str = include_str!("../../../benchmarks/equation/crosscheck.jsonl");

/// The cross-check's verdicts, in the report's column order (`tools/equation-benchmark/crosscheck.py`).
const VERDICTS: [&str; 5] = ["agree", "partial", "cannot", "disagree", "unread"];

/// One graded case: its grade, the rung its answer reached, the page's exact text and the native time.
struct Graded {
    id: String,
    grade: &'static str,
    rung: u8,
    text: String,
    ms: f64,
}

fn strings(v: Option<&Json>) -> Vec<String> {
    v.and_then(Json::as_array)
        .map(|a| a.iter().filter_map(Json::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}

/// The weakest rung among a solved set's roots: certified numerics are rung 4, a root kept as the root of a
/// polynomial (no radical or closed form) rung 3, anything else exact (rung 1).
fn roots_rung(primary: &Json) -> u8 {
    let mut rung = 1;
    for root in primary.get("roots").and_then(Json::as_array).unwrap_or(&[]) {
        let kind = root.get("kind").and_then(Json::as_str).unwrap_or("");
        let r = match kind {
            k if k.starts_with("isolated-") => 4,
            "indexed-real-root" => 3,
            "real-algebraic" | "complex-algebraic" if root.get("form").is_none() => 3,
            _ => 1,
        };
        rung = rung.max(r);
    }
    rung
}

/// The rung of a response's document on the outcome ladder (1 exact, 2 proof of impossibility, 3 exact
/// representation, 4 certified numeric, 5 typed refusal or a stop on a limit, 6 an internal error).
fn rung(document: &Json) -> u8 {
    if let Some(primary) = document.get("primary") {
        return match primary
            .get("outcome")
            .and_then(|o| o.get("kind"))
            .and_then(Json::as_str)
        {
            Some("empty") => 2,
            Some("undecided" | "unsupported" | "incomplete" | "stopped") => 5,
            Some("solved") => roots_rung(primary),
            _ => 6,
        };
    }
    // An error document: a stop on a limit, an answer too large to show and rows refused as entered are typed (rung 5);
    // anything else is rung 6.
    let title = document.get("title").and_then(Json::as_str).unwrap_or("");
    let error = document.get("error").and_then(Json::as_str).unwrap_or("");
    if ["Stopped", "Solved, but too large to show", "Check the rows"].contains(&title)
        || error == "No answer (stopped)."
    {
        5
    } else {
        6
    }
}

/// The number of points of a finite answer (0 for an empty one); `None` for any other answer.
fn point_count(document: &Json) -> Option<usize> {
    let outcome = document.get("primary")?.get("outcome")?;
    match outcome.get("kind").and_then(Json::as_str)? {
        "empty" => Some(0),
        "solved" => {
            let set = outcome.get("set")?;
            (set.get("kind").and_then(Json::as_str) == Some("finite"))
                .then(|| set.get("points").and_then(Json::as_array).map_or(0, |p| p.len()))
        }
        _ => None,
    }
}

/// A case's grade from the rung its answer reached, the number of its points and the page's text.
fn grade(case: &Json, got: u8, points: Option<usize>, text: &str) -> &'static str {
    let reference = case.get("rung").and_then(Json::as_f64).unwrap_or(1.0) as u8;
    if got == 6 {
        return "fail";
    }
    if got == 5 {
        return if reference == 5 { "pass" } else { "gap" };
    }
    if let Some(count) = case.get("count") {
        let key = if case.get("domain").and_then(Json::as_str) == Some("complex") {
            "complex"
        } else {
            "real"
        };
        let expected = count.get(key).and_then(Json::as_f64).map(|c| c as usize);
        // A counted case's answer is a finite set of exactly that many points (an empty set when the count is 0).
        if points.is_none() || points != expected {
            return "fail";
        }
    }
    if strings(case.get("wrong")).iter().any(|w| w == text) {
        return "fail";
    }
    // A pending form has no expected text: only an answer the user accepted as an alternative can pass.
    let exact = case.get("expected").and_then(Json::as_str) == Some(text)
        || strings(case.get("alternatives")).iter().any(|a| a == text);
    if exact && got == reference {
        return "pass";
    }
    if strings(case.get("weaker")).iter().any(|w| w == text) {
        return "weaker form";
    }
    "review"
}

fn grade_all() -> Vec<Graded> {
    let requests: BTreeMap<String, Json> = REQUESTS
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let j = parse(l).expect("a request line is JSON");
            (j.get("id").and_then(Json::as_str).unwrap_or("").to_string(), j)
        })
        .collect();
    let mut out = Vec::new();
    for line in CASES.lines().filter(|l| !l.is_empty()) {
        let case = parse(line).expect("a case line is JSON");
        let id = case
            .get("id")
            .and_then(Json::as_str)
            .expect("a case has an id")
            .to_string();
        let stored = requests.get(&id).unwrap_or_else(|| panic!("{id}: no stored request"));
        // A case over 10 s natively is marked `"lane": "weekly"` and runs in the weekly workflow only; elsewhere its
        // pinned grade stands (user, 2026-12-10: up to 10 s per case on every pull request, longer cases weekly).
        if case.get("lane").and_then(Json::as_str) == Some("weekly")
            && std::env::var("REZANOVA_BENCHMARK_WEEKLY").is_err()
        {
            let pinned = GRADES
                .lines()
                .find(|l| l.split('\t').next() == Some(id.as_str()))
                .unwrap_or("");
            let mut fields = pinned.split('\t').skip(1);
            let grade = match fields.next() {
                Some("pass") => "pass",
                Some("weaker form") => "weaker form",
                Some("gap") => "gap",
                Some("fail") => "fail",
                _ => "review",
            };
            let rung = fields.next().and_then(|r| r.parse().ok()).unwrap_or(0);
            out.push(Graded {
                id,
                grade,
                rung,
                text: String::from("(weekly lane: not run here)"),
                ms: 0.0,
            });
            continue;
        }
        if case.get("parked").is_some() {
            out.push(Graded {
                id,
                grade: "parked",
                rung: 0,
                text: String::new(),
                ms: 0.0,
            });
            continue;
        }
        if let Some(reasons) = stored.get("refused") {
            let text = format!("Refused by the page: {}", strings(Some(reasons)).join("; "));
            let reference = case.get("rung").and_then(Json::as_f64).unwrap_or(1.0) as u8;
            let grade = if reference == 5 { "pass" } else { "gap" };
            out.push(Graded {
                id,
                grade,
                rung: 5,
                text,
                ms: 0.0,
            });
            continue;
        }
        let request = stored.get("request").expect("a stored request");
        let start = Instant::now();
        let response = execute_equation(request, &mut |_| {});
        let ms = start.elapsed().as_secs_f64() * 1000.0;
        let document = response.get("document").expect("a response has a document");
        let got = rung(document);
        let text = response
            .get("presentations")
            .and_then(|p| p.get("exact"))
            .and_then(|e| e.get("plainText"))
            .and_then(Json::as_str)
            .map(str::to_string)
            .or_else(|| document.get("error").and_then(Json::as_str).map(str::to_string))
            .unwrap_or_default();
        out.push(Graded {
            id,
            grade: grade(&case, got, point_count(document), &text),
            rung: got,
            text,
            ms,
        });
    }
    out
}

fn grades_text(graded: &[Graded]) -> String {
    graded
        .iter()
        .map(|g| format!("{}\t{}\t{}\n", g.id, g.grade, g.rung))
        .collect()
}

/// The report's cross-check section: each tool with its version and its verdicts on the cases it was given. The
/// tools never grade (w1-spec.md §4).
fn crosscheck_section() -> String {
    let mut tools: BTreeMap<String, (String, BTreeMap<String, usize>)> = BTreeMap::new();
    for c in CROSSCHECK
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| parse(l).ok())
    {
        let field = |k: &str| c.get(k).and_then(Json::as_str).unwrap_or("").to_string();
        if field("status") == "not-attempted" {
            continue;
        }
        let entry = tools
            .entry(field("tool"))
            .or_insert_with(|| (field("version"), BTreeMap::new()));
        *entry.1.entry(field("verdict")).or_default() += 1;
    }
    let mut s = String::from(
        "## Cross-check\n\n**Giac, SymPy, Maxima, PARI/GP and QEPCAD B were used only as black boxes, through their \
         public commands: no internals were inspected, and no code was copied or linked. They never grade; every \
         disagreement is read by hand.** Their programs and outputs are in `crosscheck.jsonl`, the verdicts in \
         `crosscheck-verdicts.tsv`; a verdict marked `auto:` there comes from a numeric comparison with the \
         hand-derived answer, and an unread output is left for review.\n\n| Tool | Version |",
    );
    for v in VERDICTS {
        let _ = write!(s, " {v} |");
    }
    s.push_str("\n| --- | --- |");
    s.push_str(&" --- |".repeat(VERDICTS.len()));
    s.push('\n');
    for (tool, (version, counts)) in &tools {
        let _ = write!(s, "| {tool} | {version} |");
        for v in VERDICTS {
            let _ = write!(s, " {} |", counts.get(v).copied().unwrap_or(0));
        }
        s.push('\n');
    }
    s
}

fn report(graded: &[Graded]) -> String {
    let waves: BTreeMap<String, String> = CASES
        .lines()
        .filter(|l| !l.is_empty())
        .filter_map(|l| parse(l).ok())
        .map(|c| {
            let field = |k: &str| c.get(k).and_then(Json::as_str).unwrap_or("").to_string();
            (field("id"), field("wave"))
        })
        .collect();
    let mut tally: BTreeMap<&str, usize> = BTreeMap::new();
    let mut by_wave: BTreeMap<String, BTreeMap<&str, usize>> = BTreeMap::new();
    for g in graded {
        *tally.entry(g.grade).or_default() += 1;
        let wave = waves.get(&g.id).cloned().unwrap_or_default();
        *by_wave.entry(wave).or_default().entry(g.grade).or_default() += 1;
    }
    let line = |t: &BTreeMap<&str, usize>| t.iter().map(|(k, v)| format!("{k} {v}")).collect::<Vec<_>>().join(", ");
    let mut s = String::from(
        "# Equation benchmark: report\n\nWritten by `crates/rezanova-equation/tests/benchmark.rs` \
         (REZANOVA_BENCHMARK_REPORT); the cases are in `cases.jsonl`, the pinned grades in `grades.tsv`. Times are \
         native, on the machine that wrote this file: they are published, never a grade.\n\n",
    );
    let _ = writeln!(
        s,
        "**All cases:** {}.\n\n| Wave | Grades |\n| --- | --- |",
        line(&tally)
    );
    for (wave, t) in &by_wave {
        let _ = writeln!(s, "| {wave} | {} |", line(t));
    }
    s.push('\n');
    s.push_str(&crosscheck_section());
    s.push_str("\n| Case | Grade | Rung | Native ms | The page's text |\n| --- | --- | --- | --- | --- |\n");
    for g in graded {
        let text = g.text.replace('\n', " ⏎ ").replace('|', "\\|");
        let _ = writeln!(s, "| {} | {} | {} | {:.1} | {} |", g.id, g.grade, g.rung, g.ms, text);
    }
    s
}

/// Every case graded, and the grades equal to the pinned ones.
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn benchmark_grades_hold() {
    let graded = grade_all();
    if let Ok(path) = std::env::var("REZANOVA_BENCHMARK_REPORT") {
        std::fs::write(path, report(&graded)).expect("the report is writable");
    }
    if let Ok(path) = std::env::var("REZANOVA_BENCHMARK_JSON") {
        let lines: Vec<String> = graded
            .iter()
            .map(|g| {
                Json::object(vec![
                    ("id", Json::str(g.id.clone())),
                    ("grade", Json::str(g.grade)),
                    ("rung", Json::int(i64::from(g.rung))),
                    ("ms", Json::str(format!("{:.1}", g.ms))),
                    ("text", Json::str(g.text.clone())),
                ])
                .to_text()
            })
            .collect();
        std::fs::write(path, lines.join("\n") + "\n").expect("the JSON report is writable");
    }
    if let Ok(path) = std::env::var("REZANOVA_BENCHMARK_GRADES") {
        std::fs::write(path, grades_text(&graded)).expect("the grades are writable");
    }
    assert_eq!(
        grades_text(&graded),
        GRADES,
        "the benchmark's grades differ from benchmarks/equation/grades.tsv"
    );
}
