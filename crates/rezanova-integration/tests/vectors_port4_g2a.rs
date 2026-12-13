// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G2a differential vectors, written by `tools/integration-port/vectors-port4-g2a.mjs` from G0's capture of the
//! frozen TypeScript kernel's tests (`vectors/port4-g2a.jsonl`): the number-field GCD, the rational modular GCD and
//! the construction of algebraic extensions over Q and Q(x), replayed under the captured limits. The replay lives in
//! the crate's `harness` module, so the WebAssembly harness build runs the same code (`rint_vectors` kind 22), and
//! `tools/integration-port/wasm-parity.mjs` compares its counts with the ones pinned in `vectors/records-digest.txt`.

use rezanova_integration::harness::port4_g2a::replay_port4_g2a;

const VECTORS: &str = include_str!("vectors/port4-g2a.jsonl");
const PINNED: &str = include_str!("vectors/records-digest.txt");

fn pinned(key: &str) -> usize {
    PINNED
        .lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or_else(|| panic!("no {key} in records-digest.txt"))
}

#[test]
fn rust_matches_typescripts_number_field_gcds_and_constructions() {
    let tally = replay_port4_g2a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    let want = [
        pinned("port4-g2a-identical "),
        pinned("port4-g2a-better "),
        pinned("port4-g2a-both-stop "),
        pinned("port4-g2a-deferred "),
    ];
    assert_eq!(
        [tally.identical, tally.better, tally.both_stop, tally.deferred],
        want,
        "identical, better, both stop, deferred to G2b"
    );
    // Not replayed, by kind: TypeScript's owner registry, its evidence format, and a base both kernels decline.
    assert_eq!([tally.ownership, tally.evidence, tally.declined], [1, 1, 5]);
}
