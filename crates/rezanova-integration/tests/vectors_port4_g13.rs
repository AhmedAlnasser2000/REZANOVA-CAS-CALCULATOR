// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G13 vectors (`vectors/port4-g13.jsonl` from G0's capture and the G13 referee, `vectors/port4-g13r.jsonl` from
//! TypeScript's recorded solves of the 47 saved problems; written by `tools/integration-port/vectors-port4-g13.mjs`):
//! the algebraic decision through TypeScript's three entry points, rebuilt as Rust's one decision and compared by
//! results (owner, 2026-12-12: kind, reason, the answer up to a constant).

use rezanova_integration::harness::port4_g13::{answer_text, replay_port4_g13};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g13(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.verifiers,
        vectors.lines().count()
    );
    assert!(tally.checked > 0, "Rust's verifiers ran");
}

#[test]
fn rust_matches_typescripts_results_g13() {
    replay(include_str!("vectors/port4-g13.jsonl"), "port4-g13 ");
}

#[test]
fn rust_matches_typescripts_recorded_results_g13r() {
    replay(include_str!("vectors/port4-g13r.jsonl"), "port4-g13r ");
}

#[test]
#[ignore = "diagnosis: Rust's answer to each vector of a file (G13_FILE)"]
fn answers_g13() {
    let file = std::env::var("G13_FILE").expect("G13_FILE");
    for line in std::fs::read_to_string(file).unwrap().lines() {
        println!("{}", answer_text(line).unwrap_or_else(|e| e));
    }
}

#[test]
#[ignore = "measurement: Rust's time per vector of a file (G13_FILE), its verifier included"]
fn timing_g13() {
    let file = std::env::var("G13_FILE").expect("G13_FILE");
    let mut total = 0.0;
    for line in std::fs::read_to_string(file).unwrap().lines() {
        let started = std::time::Instant::now();
        let answer = answer_text(line).unwrap_or_else(|e| e);
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        total += ms;
        let case = line
            .split("\"case\":\"")
            .nth(1)
            .and_then(|s| s.split('"').next())
            .unwrap_or("");
        println!("{ms:9.1} ms  {case}  {}", &answer[..answer.len().min(100)]);
    }
    println!("total {total:.1} ms");
}

#[test]
#[ignore = "diagnosis: every disagreement of a file (G13_FILE)"]
fn report_g13() {
    let file = std::env::var("G13_FILE").expect("G13_FILE");
    for (i, line) in std::fs::read_to_string(file).unwrap().lines().enumerate() {
        match replay_port4_g13(line) {
            Ok(t) => println!("{:3} ok {}", i + 1, t.summary()),
            Err(e) => println!("{:3} {}", i + 1, &e[..e.len().min(300)]),
        }
    }
}
