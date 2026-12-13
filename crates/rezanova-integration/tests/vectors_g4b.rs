// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G4b differential vectors, written by `tools/integration-port/vectors-g4.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g4b.tsv`): the transcendental decision over certified towers (kind,
//! stage, obstruction, the parent chain, the antiderivative and the conditions), on every decision PORT3's kernel tests
//! make (captured by temporary hooks) and generated ones, in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g4b::replay_g4b;

const VECTORS: &str = include_str!("vectors/g4b.tsv");

#[test]
fn rust_matches_the_typescript_transcendental_decision_byte_for_byte() {
    let checked = replay_g4b(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 80, "only {checked} vectors");
}
