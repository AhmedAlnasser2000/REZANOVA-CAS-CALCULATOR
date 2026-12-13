// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G2b differential vectors, written by `tools/integration-port/vectors-port4-g2b.mjs` from G0's capture of the
//! frozen TypeScript kernel's tests (`vectors/port4-g2b.jsonl`): factorization over towers, norms, resultants,
//! matrices, derivatives and tower checks, replayed under the captured limits. The replay lives in the crate's
//! `harness` module, so the WebAssembly harness build runs the same code (`rint_vectors` kind 23).

use rezanova_integration::harness::port4_g2b::replay_port4_g2b;

const VECTORS: &str = include_str!("vectors/port4-g2b.jsonl");
const PINNED: &str = include_str!("vectors/records-digest.txt");

fn pinned(key: &str) -> String {
    PINNED
        .lines()
        .find_map(|l| l.strip_prefix(key))
        .map(|v| v.trim().to_string())
        .unwrap_or_else(|| panic!("no {key} in records-digest.txt"))
}

#[test]
fn rust_matches_typescripts_factorizations_norms_resultants_matrices_and_derivatives() {
    let tally = replay_port4_g2b(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    assert_eq!(
        tally.summary(),
        pinned("port4-g2b "),
        "identical, better, both stop, skipped by kind"
    );
}
