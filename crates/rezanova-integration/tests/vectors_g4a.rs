// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G4a differential vectors, written by `tools/integration-port/vectors-g4.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g4a.tsv`): the transcendental decision's pieces at one level
//! (residues, the polynomial and Laurent reductions, the conditions, the bridge) and the hyperexponential decision, on
//! every call PORT3's kernel tests make (captured by temporary hooks) and generated ones, in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g4a::replay_g4a;

const VECTORS: &str = include_str!("vectors/g4a.tsv");

#[test]
fn rust_matches_the_typescript_decision_pieces_byte_for_byte() {
    let checked = replay_g4a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 200, "only {checked} vectors");
}
