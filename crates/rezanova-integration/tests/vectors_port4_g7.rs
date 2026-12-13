// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G7 vectors (`vectors/port4-g7.jsonl`, written by `tools/integration-port/vectors-port4-g7.mjs`): Cantor's
//! and the balanced arithmetic, the bounded Pell solver and the class orders over finite fields, every proof object
//! and function factor compared exactly with TypeScript's answers.

use rezanova_integration::harness::port4_g7::replay_port4_g7;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g7.jsonl");

#[test]
fn rust_matches_typescripts_finite_field_jacobian_orders_g7() {
    let tally = replay_port4_g7(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g7 "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.adapter + tally.ownership,
        VECTORS.lines().count()
    );
}
