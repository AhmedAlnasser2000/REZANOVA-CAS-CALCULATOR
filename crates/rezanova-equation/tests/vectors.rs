// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W0C-1 PORT1: the base layers against the TypeScript referee (`tests/vectors/base.tsv`, written by
//! `tools/equation-port/referee.ts`): every corpus polynomial (rows and answers) through square-free decomposition,
//! factorization, gcds, resultants, real and complex roots, refinement, decimals, signs, comparisons and root
//! arithmetic; seeded integers, linear systems, cyclotomic polynomials and the guesses' float functions. How each
//! kind must match is in `rezanova_equation::harness`; the counts are pinned in `vectors/base-tally.txt`.

use rezanova_equation::harness::{Outcome, Tally, check_line};

#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn base_layers_match_the_referee() {
    let text = include_str!("vectors/base.tsv");
    let mut failures = Vec::new();
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        match check_line(line) {
            Ok(outcome) => tally.add(outcome),
            Err(e) => failures.push(e),
        }
    }
    if let Ok(path) = std::env::var("REZANOVA_VECTOR_REPORT") {
        std::fs::write(path, format!("{}\n{}", tally.text(), failures.join("\n"))).expect("the report is writable");
    }
    assert!(
        failures.is_empty(),
        "{} vectors differ:\n{}",
        failures.len(),
        failures.iter().take(12).cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!(tally.text(), include_str!("vectors/base-tally.txt").trim());
}

/// The same outputs and work everywhere: work is counted in 64-bit words from bit lengths, so the totals and the
/// digest of every output with its usage are the same for both digit sizes here and in WebAssembly
/// (`tools/equation-port/wasm-parity.mjs` compares the module's with this file).
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn outputs_and_work_counts_are_the_same_everywhere() {
    let text = include_str!("vectors/base.tsv");
    let got = rezanova_equation::harness::outputs(text).expect("outputs").text();
    if let Ok(path) = std::env::var("REZANOVA_OUTPUTS_REPORT") {
        std::fs::write(path, &got).expect("the report is writable");
    }
    assert_eq!(got, include_str!("vectors/base-outputs.txt").trim());
}

/// W0C-1 PORT2a: every corpus run that reaches the polynomial decision (`tests/vectors/polynomial.tsv`, written by
/// `tools/equation-port/outcomes.ts`), decided and verified with the app's default limits: byte for byte in the referee
/// mode (V8's floats, then this crate's), and by meaning in the product mode. The counts are pinned in
/// `vectors/polynomial-tally.txt`.
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn polynomial_decisions_match_the_referee() {
    let text = include_str!("vectors/polynomial.tsv");
    let mut failures = Vec::new();
    let mut by_meaning = Vec::new();
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        match check_line(line) {
            Ok(outcome) => {
                if outcome == Outcome::Meaning {
                    by_meaning.push(line.split('\t').next().unwrap_or("?").to_string());
                }
                tally.add(outcome);
            }
            Err(e) => failures.push(e),
        }
    }
    if let Ok(path) = std::env::var("REZANOVA_DECISION_REPORT") {
        let report = format!(
            "{}\nby meaning: {}\n{}",
            tally.text(),
            by_meaning.join(", "),
            failures.join("\n")
        );
        std::fs::write(path, report).expect("the report is writable");
    }
    assert!(
        failures.is_empty(),
        "{} decisions differ:\n{}",
        failures.len(),
        failures.iter().take(6).cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!(tally.text(), include_str!("vectors/polynomial-tally.txt").trim());
}

/// The decisions' outputs, work and allocation, the same everywhere (as `outputs_and_work_counts_are_the_same_everywhere`).
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn polynomial_outputs_are_the_same_everywhere() {
    let text = include_str!("vectors/polynomial.tsv");
    let got = rezanova_equation::harness::outputs(text).expect("outputs").text();
    if let Ok(path) = std::env::var("REZANOVA_DECISION_OUTPUTS_REPORT") {
        std::fs::write(path, &got).expect("the report is writable");
    }
    assert_eq!(got, include_str!("vectors/polynomial-outputs.txt").trim());
}

/// Checks every line of a vector file: the tally, the names matched by meaning, and every mismatch.
fn check_file(text: &str) -> (Tally, Vec<String>, Vec<String>) {
    let mut failures = Vec::new();
    let mut by_meaning = Vec::new();
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        match check_line(line) {
            Ok(outcome) => {
                if outcome == Outcome::Meaning {
                    by_meaning.push(line.split('\t').next().unwrap_or("?").to_string());
                }
                tally.add(outcome);
            }
            Err(e) => failures.push(e),
        }
    }
    (tally, by_meaning, failures)
}

/// W0C-1 PORT2b–PORT4: every corpus run (every route since PORT4), the request checks, INPUT1's group 8 and the
/// certified square systems, answered as whole responses (`tests/vectors/responses.tsv`, written by
/// `tools/equation-port/responses.ts`): the document, the row notes, the three presentations, the domain conditions
/// and the preview, byte for byte in the referee mode and by meaning in the product mode. The counts are pinned in
/// `vectors/responses-tally.txt`.
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn responses_match_the_referee() {
    let (tally, by_meaning, failures) = check_file(include_str!("vectors/responses.tsv"));
    if let Ok(path) = std::env::var("REZANOVA_RESPONSE_REPORT") {
        let report = format!(
            "{}\nby meaning: {}\n{}",
            tally.text(),
            by_meaning.join(", "),
            failures.join("\n")
        );
        std::fs::write(path, report).expect("the report is writable");
    }
    assert!(
        failures.is_empty(),
        "{} responses differ:\n{}",
        failures.len(),
        failures.iter().take(4).cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!(tally.text(), include_str!("vectors/responses-tally.txt").trim());
}

/// W0C-1 PORT3 and PORT4: the runs over a second in TypeScript (`tests/vectors/responses-slow.tsv`, a fixed list in
/// the referee), checked as `responses_match_the_referee` checks the rest. They run in no lane until their gate (user,
/// 2026-12-09; spec §13, §14): this test is kept for that gate, and passed when last run (2026-12-09, the `vectors`
/// profile, 64-bit and 32-bit digits). The counts are pinned in `vectors/responses-slow-tally.txt`. After W0C-2 PARITY1
/// the file holds the 56 runs still parked: PORT3's 10 that take under a second in WebAssembly moved to the ordinary
/// file (the slow runs' plan), and the tally was reduced by them (all 10 were byte for byte).
#[test]
#[ignore = "not run until the slow runs' gate (spec §13)"]
fn slow_responses_match_the_referee() {
    let (tally, by_meaning, failures) = check_file(include_str!("vectors/responses-slow.tsv"));
    if let Ok(path) = std::env::var("REZANOVA_SLOW_RESPONSE_REPORT") {
        let report = format!(
            "{}\nby meaning: {}\n{}",
            tally.text(),
            by_meaning.join(", "),
            failures.join("\n")
        );
        std::fs::write(path, report).expect("the report is writable");
    }
    assert!(
        failures.is_empty(),
        "{} slow responses differ:\n{}",
        failures.len(),
        failures.iter().take(4).cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!(tally.text(), include_str!("vectors/responses-slow-tally.txt").trim());
}

/// The slow responses' outputs, work and allocation, the same everywhere (not run until their gate, as above). The pin
/// in `vectors/responses-slow-outputs.txt` is the 66 runs' of 2026-12-09: the gate that next runs the 56 still parked
/// re-pins it (W0C-2 PARITY1; running them to re-pin it now would break the rule that they run nowhere until then).
#[test]
#[ignore = "not run until the slow runs' gate (spec §13)"]
fn slow_response_outputs_are_the_same_everywhere() {
    let got = rezanova_equation::harness::outputs(include_str!("vectors/responses-slow.tsv"))
        .expect("outputs")
        .text();
    if let Ok(path) = std::env::var("REZANOVA_SLOW_RESPONSE_OUTPUTS_REPORT") {
        std::fs::write(path, &got).expect("the report is writable");
    }
    assert_eq!(got, include_str!("vectors/responses-slow-outputs.txt").trim());
}

/// The responses' outputs, work and allocation, the same everywhere (as `outputs_and_work_counts_are_the_same_everywhere`).
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn response_outputs_are_the_same_everywhere() {
    let got = rezanova_equation::harness::outputs(include_str!("vectors/responses.tsv"))
        .expect("outputs")
        .text();
    if let Ok(path) = std::env::var("REZANOVA_RESPONSE_OUTPUTS_REPORT") {
        std::fs::write(path, &got).expect("the report is writable");
    }
    assert_eq!(got, include_str!("vectors/responses-outputs.txt").trim());
}

/// W0C-1 PORT2b: every corpus run that reaches the solver takes TypeScript's route (`tests/vectors/routes.tsv`); since
/// PORT4 the CAD check is ported, so every route is TypeScript's exactly. The counts are pinned in
/// `vectors/routes-tally.txt`.
#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn routes_match_the_referee() {
    let (tally, _, failures) = check_file(include_str!("vectors/routes.tsv"));
    if let Ok(path) = std::env::var("REZANOVA_ROUTE_REPORT") {
        std::fs::write(path, format!("{}\n{}", tally.text(), failures.join("\n"))).expect("the report is writable");
    }
    assert!(
        failures.is_empty(),
        "{} routes differ:\n{}",
        failures.len(),
        failures.iter().take(8).cloned().collect::<Vec<_>>().join("\n")
    );
    assert_eq!(tally.text(), include_str!("vectors/routes-tally.txt").trim());
}
