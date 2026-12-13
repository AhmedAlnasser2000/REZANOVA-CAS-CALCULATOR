// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G3b1 differential vectors, written by `tools/integration-port/vectors-g3b1.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte (`vectors/g3b1.tsv`): the compact rational solver, normal pole
//! resonances, constant extraction, conditions, recursive logarithmic relations, membership and the hyperexponential
//! resonance, on every call PORT3's kernel tests make (captured by temporary hooks) and on generated systems and poles,
//! in the flat canonical form.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g3b1::replay_g3b1;

const VECTORS: &str = include_str!("vectors/g3b1.tsv");

#[test]
fn rust_matches_the_typescript_recursive_building_blocks_byte_for_byte() {
    let checked = replay_g3b1(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 700, "only {checked} vectors");
}
