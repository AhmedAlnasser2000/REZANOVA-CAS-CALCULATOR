// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G5 vectors (`vectors/port4-g5.jsonl`, written by `tools/integration-port/vectors-port4-g5.mjs`): Cantor's
//! arithmetic on ramified models and the balanced divisor arithmetic on split models, over Q and number fields, every
//! proof object and function factor compared exactly with TypeScript's answers.

use rezanova_integration::harness::port4_g5::replay_port4_g5;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g5.jsonl");

#[test]
fn rust_matches_typescripts_cantor_and_balanced_arithmetic_g5() {
    let tally = replay_port4_g5(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g5 "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.adapter + tally.ownership,
        VECTORS.lines().count()
    );
}
