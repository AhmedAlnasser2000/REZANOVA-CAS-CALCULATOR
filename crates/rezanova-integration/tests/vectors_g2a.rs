// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G2a differential vectors, written by `tools/integration-port/vectors-g2a.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g2a.tsv`): positive integer roots, the rational factorization in
//! TypeScript's order, the RDE with its resonance branch, limited integration, the parametric RDE and the logarithmic
//! relations, on every input PORT3's kernel tests pass them (captured by temporary hooks) and on seeded inputs.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g2a::replay_g2a;

const VECTORS: &str = include_str!("vectors/g2a.tsv");

#[test]
fn rust_matches_the_typescript_q_x_building_blocks_byte_for_byte() {
    let checked = replay_g2a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 406, "only {checked} vectors");
}
