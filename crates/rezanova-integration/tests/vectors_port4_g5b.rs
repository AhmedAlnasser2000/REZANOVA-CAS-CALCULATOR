// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G5b vectors (`vectors/port4-g5b.jsonl`, written by `tools/integration-port/vectors-port4-g5.mjs`): the
//! bounded polynomial Pell solver over Q and number fields, every decision compared whole (each step of the continued
//! fraction included) with TypeScript's answers.

use rezanova_integration::harness::port4_g5::replay_port4_g5;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g5b.jsonl");

#[test]
fn rust_matches_typescripts_bounded_pell_decisions_g5b() {
    let tally = replay_port4_g5(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g5b "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.adapter + tally.ownership,
        VECTORS.lines().count()
    );
}
