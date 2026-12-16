// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G17's canonical records (`vectors/records-alg.jsonl`): Rust's algebraic decisions frozen, one per problem
//! (G13's recorded and captured problems, G13's named test integrals, G16's six review vectors).
//!
//! - **The pin:** the canon's summary (problems, elementary, not elementary, the FNV-1a 64 digest of every record),
//!   from its text, each problem once, equals `port4-g17` in `vectors/records-digest.txt`.
//! - **Every record unchanged:** each recomputed (the decision verified, its proof exported, replayed with every
//!   producer refused and re-encoded) must equal its line. The records are split into eight parts by their number
//!   modulo eight, run in parallel threads (owner decision of 2026-12-15: unoptimized, one test took 10½ minutes).
//!
//! `tools/integration-port/wasm-parity.mjs` replays the whole canon in both WebAssembly builds (`kind` 53).

use rezanova_integration::harness::port4_g17::{check_records_port4_g17, summary_port4_g17};

const CANON: &str = include_str!("vectors/records-alg.jsonl");
const PINNED: &str = include_str!("vectors/records-digest.txt");
const PARTS: usize = 8;

#[test]
fn the_canon_matches_its_pin() {
    let summary = summary_port4_g17(CANON).unwrap_or_else(|e| panic!("{e}"));
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g17 "))
        .expect("port4-g17 in records-digest.txt");
    assert_eq!(summary, pinned.trim(), "problems, elementary, not elementary, digest");
}

fn part(i: usize) {
    let n = check_records_port4_g17(CANON, i, PARTS).unwrap_or_else(|e| panic!("{e}"));
    assert!(n > 0, "part {i} holds records");
}

#[test]
fn records_part_0() {
    part(0);
}

#[test]
fn records_part_1() {
    part(1);
}

#[test]
fn records_part_2() {
    part(2);
}

#[test]
fn records_part_3() {
    part(3);
}

#[test]
fn records_part_4() {
    part(4);
}

#[test]
fn records_part_5() {
    part(5);
}

#[test]
fn records_part_6() {
    part(6);
}

#[test]
fn records_part_7() {
    part(7);
}
