// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3a differential vectors, written by `tools/integration-port/vectors-g3a.ts` from the frozen TypeScript kernel
//! and recomputed by Rust byte for byte (`vectors/g3a.tsv`): sums, products, polynomial GCDs over tower fields and
//! derivatives, on every tower operation PORT3's kernel tests perform (captured by temporary hooks) and on structured
//! towers up to height 20, in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g3a::replay_g3a;

const VECTORS: &str = include_str!("vectors/g3a.tsv");

#[test]
fn rust_matches_the_typescript_tower_arithmetic_byte_for_byte() {
    let checked = replay_g3a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 8000, "only {checked} vectors");
}
