// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3c differential vectors, written by `tools/integration-port/vectors-g3b2.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g3c.tsv`): recursive and structured admission of a new level over a
//! certified tower, on every admission PORT3's kernel tests make (captured by temporary hooks) and generated ones, in
//! the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g3c::replay_g3c;

const VECTORS: &str = include_str!("vectors/g3c.tsv");

#[test]
fn rust_matches_the_typescript_tower_admission_byte_for_byte() {
    let checked = replay_g3c(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 70, "only {checked} vectors");
}
