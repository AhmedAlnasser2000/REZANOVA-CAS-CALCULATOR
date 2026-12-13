// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Equation parity corpus (`tools/equation-parity/corpus.json`, 1,540 rows): every row either reads or gives a
//! typed error, nothing panics, and every row that reads survives the round trip. The error classes are counted and
//! pinned, so any change in what the reader accepts is a visible, reviewed change. Every row that reads also binds
//! (part 4b-1), with its ranges and fixes checked, and the rows each binder rule occurs in are counted and pinned.

mod common;

use std::collections::BTreeMap;

use common::{check_bound, parse_json, round_trip};
use rezanova_input::bind::{RowInput, bind};
use rezanova_input::parse_math;

fn corpus() -> Vec<String> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/equation-parity/corpus.json");
    let json = parse_json(&std::fs::read_to_string(path).expect("corpus.json"));
    let cases = json.get("cases").expect("cases").as_array();
    cases
        .iter()
        .map(|c| c.get("latex").and_then(|l| l.as_str()).expect("latex").to_string())
        .collect()
}

#[test]
fn every_corpus_row_reads_or_gives_a_typed_error() {
    let rows = corpus();
    assert_eq!(rows.len(), 1540);
    let mut errors: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut read = 0;
    for row in &rows {
        match parse_math(row) {
            Ok(_) => {
                round_trip(row);
                read += 1;
            }
            Err(e) => {
                assert!(e.start <= e.end && e.end <= row.len(), "{row:?}: span {e:?}");
                errors.entry(e.kind.class().to_string()).or_default().push(row.clone());
            }
        }
    }
    for (class, rows) in &errors {
        println!("{class}: {}", rows.len());
        for row in rows {
            println!("    {row}");
        }
    }
    let counts: Vec<(&str, usize)> = errors.iter().map(|(k, v)| (k.as_str(), v.len())).collect();
    println!("read {read} of {}", rows.len());
    assert_eq!(counts, EXPECTED_ERRORS, "error classes changed");
}

/// The corpus rows the reader rejects, by class (reviewed; INPUT1 spec §8): rows typed only partly (`x=`, `=b`,
/// `\sqrt[3]`), placeholders and outputs that are not inputs (`\sin(\cdot)`, `\substack{…`, `Factor z-a=0 has
/// multiplicity 3.`), ASCII relations that are not LaTeX (`<=`, `=<`), seven unbalanced bars, and command names
/// that TeX reads as one word (`\quadx`, `\imaginaryIx`).
const EXPECTED_ERRORS: &[(&str, usize)] = &[
    ("expected-operand", 36),
    ("missing-argument", 2),
    ("unclosed", 1),
    ("unexpected", 2),
    ("unknown-command", 13),
];

#[test]
fn every_readable_corpus_row_binds() {
    let mut by_rule: BTreeMap<&str, usize> = BTreeMap::new();
    let (mut bound, mut clean, mut blocked) = (0, 0, 0);
    for row in corpus() {
        if parse_math(&row).is_err() {
            continue;
        }
        let input = [RowInput::Math(row.clone())];
        let b = bind(&input);
        check_bound(&input, &b);
        bound += 1;
        let mut rules: Vec<&str> = b.readings.iter().map(|r| r.rule.id()).collect();
        rules.extend(b.diagnostics.iter().map(|d| d.rule.id()));
        rules.sort_unstable();
        rules.dedup();
        clean += usize::from(rules.is_empty());
        blocked += usize::from(b.blocked());
        for r in rules {
            *by_rule.entry(r).or_default() += 1;
        }
    }
    let counts: Vec<(&str, usize)> = by_rule.into_iter().collect();
    println!("bound {bound}, clean {clean}, blocked {blocked}: {counts:?}");
    assert_eq!((bound, clean, blocked), EXPECTED_BINDING, "binding outcomes changed");
    assert_eq!(counts, EXPECTED_RULES, "binding rules changed");
}

/// Rows bound, rows with no reading or diagnostic, and rows an error blocks: 14 are the app's own
/// `\text{Conditions: …}` and `\text{Exclusions: …}` output rows (text in a math row), 8 name an unknown operator (the
/// app's output forms `\operatorname{cis}`, `PrincipalRoot`, `Cardano`, …), `\ln_{3}` has a subscript ln has no slot
/// for, and `t = \sin` has no argument. Nothing is left pending: part 4b-2b deleted `read-in-4b-2`.
const EXPECTED_BINDING: (usize, usize, usize) = (1486, 1239, 24);

/// The rows each binder rule occurs in (a row counts once per rule; reviewed). Words typed as letters (`abs(z)`,
/// `mass`, `Start`) are products with the chip "make … one name": there is no dictionary (spec §6). The app's output
/// rows `x<-2\;\cup\;x>2` read x < (−2 ∪ x) > 2, a chain pointing both ways (fix: ∨ for ∪). Spacing such as their
/// `\;` is not reported (user decision 2026-12-06), and the corpus has no display commands; `K+k=8` and `A=\frac{b}{a}` use names that differ only in case; `\int x\,dx+x=3` binds
/// x and uses it outside.
const EXPECTED_RULES: &[(&str, usize)] = &[
    ("adjacent-letters", 75),
    ("bound-and-free", 1),
    ("case-only", 8),
    ("default-meaning", 134),
    ("indexed-name", 2),
    ("leibniz", 3),
    ("letter-before-brackets", 16),
    ("missing-argument", 1),
    ("no-such-slot", 1),
    ("relation-both-ways", 9),
    ("text-in-math", 14),
    ("unknown-function", 8),
    ("upright-word", 3),
];
