// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G12 vectors (`vectors/port4-g12r.jsonl` from TypeScript's recorded solves of the 47 saved problems,
//! `vectors/port4-g12.jsonl` from the G12 referee; written by `tools/integration-port/vectors-port4-g12.mjs`): divisor
//! specialization at a good reduction and torsion on every route, rebuilt in Rust and compared with TypeScript's results
//! (owner, 2026-12-12: results, not steps; TypeScript's witness compared by its divisor).

use rezanova_integration::harness::port4_g12::{answer_text, replay_port4_g12};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g12(vectors).unwrap_or_else(|e| panic!("{e}"));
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
fn rust_matches_typescripts_results_g12() {
    replay(include_str!("vectors/port4-g12.jsonl"), "port4-g12 ");
}

#[test]
fn rust_matches_typescripts_recorded_results_g12r() {
    replay(include_str!("vectors/port4-g12r.jsonl"), "port4-g12r ");
}

#[test]
#[ignore = "diagnosis: Rust's answer to each vector of a file (G12_FILE)"]
fn answers_g12() {
    let file = std::env::var("G12_FILE").expect("G12_FILE");
    for line in std::fs::read_to_string(file).unwrap().lines() {
        println!("{}", answer_text(line).unwrap_or_else(|e| e));
    }
}

#[test]
#[ignore = "measurement: Rust's time per vector of a file (G12_FILE), its verifier and the witness check included"]
fn timing_g12() {
    let file = std::env::var("G12_FILE").expect("G12_FILE");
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
        println!("{ms:9.1} ms  {case}  {}", &answer[..answer.len().min(80)]);
    }
    println!("total {total:.1} ms");
}
