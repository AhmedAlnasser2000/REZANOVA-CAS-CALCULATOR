// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G3 differential vectors, written by `tools/integration-port/vectors-port4-g3.mjs` from G0's capture of the
//! frozen TypeScript kernel's tests (`vectors/port4-g3.jsonl`): curves over finite fields, replayed under the
//! captured limits. The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same
//! code.

use rezanova_integration::harness::port4_g3::replay_port4_g3;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g3.jsonl");

#[test]
fn rust_matches_typescripts_finite_field_answers() {
    let tally = replay_port4_g3(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g3 "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop, deferred");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.deferred,
        VECTORS.lines().count()
    );
}
