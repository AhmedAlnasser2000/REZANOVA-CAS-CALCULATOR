// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G2 differential vectors: each line of `vectors/g2.tsv` holds a corpus integrand as the TypeScript lowering
//! produced it (flat post-order nodes, root, supplied restrictions) and the frozen TypeScript kernel's normalization
//! and rational candidate (written by `tools/integration-port/vectors-g2.ts`). Rust recomputes them, prints them in
//! the same canonical text, and must match byte for byte. The replay lives in the crate's `harness` module, shared
//! with the WebAssembly harness build.

use rezanova_integration::harness::replay_g2;

const VECTORS: &str = include_str!("vectors/g2.tsv");

#[test]
fn rust_matches_the_typescript_rational_decision_byte_for_byte() {
    let checked = replay_g2(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 100, "only {checked} vectors");
}
