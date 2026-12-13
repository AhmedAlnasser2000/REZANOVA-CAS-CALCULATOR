// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G4 vectors (`vectors/port4-g4r.jsonl`, written by `tools/integration-port/vectors-port4-g4.mjs`): number-field
//! presentations over Q and Q(x), coordinates, splitting fields, relative fields, minimal polynomials over a subfield,
//! reductions modulo a prime, row units and invariants, rebuilt in Rust and compared with TypeScript's answers.

use rezanova_integration::harness::port4_g4::replay_port4_g4;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g4r.jsonl");

#[test]
fn rust_matches_typescripts_number_field_presentations_g4r() {
    let tally = replay_port4_g4(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g4r "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.verifiers + tally.codec + tally.outside_scope,
        VECTORS.lines().count()
    );
}
