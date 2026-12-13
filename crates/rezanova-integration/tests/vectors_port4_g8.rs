// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G8 vectors (`vectors/port4-g8.jsonl` from G0's capture and the G8 referee, `vectors/port4-g8r.jsonl` from
//! TypeScript's recorded solves of the 47 saved problems; written by `tools/integration-port/vectors-port4-g8.mjs`):
//! Hermite forms, integral models, Round 2 closures, constant spaces and constant fields with their conditions,
//! rebuilt in Rust and compared with TypeScript's answers (certifications by the digest of their normalized record);
//! every certified level also passes the independent checks (both charts' discriminants, the genus, Trager's
//! divisibility tests, the rounds' known outcomes).

use rezanova_integration::harness::port4_g8::replay_port4_g8;

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn replay(vectors: &str, key: &str) {
    let tally = replay_port4_g8(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.verifiers,
        vectors.lines().count()
    );
    assert!(tally.checked > 0, "independent checks ran");
}

#[test]
fn rust_matches_typescripts_function_fields_g8() {
    replay(include_str!("vectors/port4-g8.jsonl"), "port4-g8 ");
}

#[test]
fn rust_matches_typescripts_recorded_function_fields_g8r() {
    replay(include_str!("vectors/port4-g8r.jsonl"), "port4-g8r ");
}
