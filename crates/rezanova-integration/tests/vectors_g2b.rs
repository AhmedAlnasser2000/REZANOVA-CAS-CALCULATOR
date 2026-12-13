// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G2b differential vectors, written by `tools/integration-port/vectors-g2b.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g2b.tsv`): the admission of t = log a over Q(x) and the one-level
//! logarithmic decision (Hermite reduction, residues, the polynomial part, the candidate and its conditions), on every
//! input PORT3's kernel tests pass them (captured by temporary hooks), on structured families and on seeded inputs.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g2b::replay_g2b;

const VECTORS: &str = include_str!("vectors/g2b.tsv");

#[test]
fn rust_matches_the_typescript_logarithmic_decision_byte_for_byte() {
    let checked = replay_g2b(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 295, "only {checked} vectors");
}
