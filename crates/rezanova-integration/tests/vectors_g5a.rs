// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5a evidence vectors, written by `tools/integration-port/vectors-g5a.ts` from the frozen TypeScript kernel
//! (`vectors/g5a.tsv`): on the inputs of the G3 vectors, Rust's evidence (tower terms; Rust's own certificates left out
//! on both sides) equals TypeScript's byte for byte, and Rust's verifiers accept it with every producer forbidden.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g5a::replay_g5a;

const VECTORS: &str = include_str!("vectors/g5a.tsv");

#[test]
fn rust_evidence_matches_typescript_and_verifies_without_producers() {
    let checked = replay_g5a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 1200, "only {checked} vectors");
}
