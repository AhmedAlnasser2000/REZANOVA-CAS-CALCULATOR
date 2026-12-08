// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W0C-1 PORT1: the base layers against the TypeScript referee (`tests/vectors/base.tsv`, written by
//! `tools/equation-port/referee.ts`): every corpus polynomial (rows and answers) through square-free decomposition,
//! factorization, gcds, resultants, real and complex roots, refinement, decimals, signs, comparisons and root
//! arithmetic; seeded integers, linear systems, cyclotomic polynomials and the guesses' float functions. How each
//! kind must match is in `rezanova_equation::harness`; the counts are pinned in `vectors/base-tally.txt`.

use rezanova_equation::harness::{Outcome, Tally, check_line};

#[test]
fn base_layers_match_the_referee() {
    let text = include_str!("vectors/base.tsv");
    let mut failures = Vec::new();
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        match check_line(line) {
            Ok(Outcome::Exact) => tally.exact += 1,
            Ok(Outcome::Meaning) => tally.meaning += 1,
            Ok(Outcome::V8NotCorrectlyRounded) => tally.v8_not_correctly_rounded += 1,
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
fn polynomial_decisions_match_the_referee() {
    let text = include_str!("vectors/polynomial.tsv");
    let mut failures = Vec::new();
    let mut by_meaning = Vec::new();
    let mut tally = Tally::default();
    for line in text.lines().filter(|l| !l.is_empty()) {
        match check_line(line) {
            Ok(Outcome::Exact) => tally.exact += 1,
            Ok(Outcome::Meaning) => {
                tally.meaning += 1;
                by_meaning.push(line.split('\t').next().unwrap_or("?").to_string());
            }
            Ok(Outcome::V8NotCorrectlyRounded) => tally.v8_not_correctly_rounded += 1,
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
fn polynomial_outputs_are_the_same_everywhere() {
    let text = include_str!("vectors/polynomial.tsv");
    let got = rezanova_equation::harness::outputs(text).expect("outputs").text();
    if let Ok(path) = std::env::var("REZANOVA_DECISION_OUTPUTS_REPORT") {
        std::fs::write(path, &got).expect("the report is writable");
    }
    assert_eq!(got, include_str!("vectors/polynomial-outputs.txt").trim());
}
