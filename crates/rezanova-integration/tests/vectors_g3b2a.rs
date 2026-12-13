// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b2a differential vectors, written by `tools/integration-port/vectors-g3b2.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte (`vectors/g3b2a.tsv`): the recursive RDE's weak normalization,
//! universal denominator and polynomial equation, on every call PORT3's kernel tests make (captured by temporary hooks),
//! in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g3b2a::replay_g3b2a;

const VECTORS: &str = include_str!("vectors/g3b2a.tsv");

#[test]
fn rust_matches_the_typescript_rde_reductions_byte_for_byte() {
    let checked = replay_g3b2a(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 300, "only {checked} vectors");
}
