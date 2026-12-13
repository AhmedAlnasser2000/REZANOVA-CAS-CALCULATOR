// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b2b differential vectors, written by `tools/integration-port/vectors-g3b2.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte (`vectors/g3b2b.tsv`): the recursive RDE's degree bound and polynomial
//! solutions, the homogeneous and parametric families, limited integration and their compact variants, on every call
//! PORT3's kernel tests make (captured by temporary hooks), in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g3b2b::replay_g3b2b;

const VECTORS: &str = include_str!("vectors/g3b2b.tsv");

#[test]
fn rust_matches_the_typescript_recursive_rde_byte_for_byte() {
    let checked = replay_g3b2b(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 500, "only {checked} vectors");
}
