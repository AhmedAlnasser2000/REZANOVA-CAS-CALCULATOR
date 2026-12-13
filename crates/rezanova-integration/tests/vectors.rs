// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT1 G1 differential vectors: each line of `vectors/g1.tsv` holds inputs and the frozen TypeScript kernel's
//! results (written by `tools/integration-port/vectors.ts`). Rust recomputes them, prints them in the same
//! canonical text, and must match byte for byte. The replay lives in the crate's `harness` module, so the
//! WebAssembly harness build runs the same code on the same file.

use rezanova_integration::harness::replay_g1;

const VECTORS: &str = include_str!("vectors/g1.tsv");

#[test]
fn rust_matches_the_typescript_kernel_byte_for_byte() {
    let checked = replay_g1(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 250, "only {checked} vectors");
}
