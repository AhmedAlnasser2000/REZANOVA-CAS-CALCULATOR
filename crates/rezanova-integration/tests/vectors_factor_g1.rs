// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G1 differential vectors, written by `tools/integration-port/vectors-factor-g1.ts` from the frozen
//! TypeScript kernel and recomputed by Rust byte for byte (`vectors/factor-g1.tsv`): specialization points, shifts and
//! specializations, division by leading terms, the square-free decomposition in the outer variable, contents and
//! integral normalization, the modular ring, rational reconstruction, TypeScript's choice of a point, a prime and
//! the modular factors at every node of its factor trees, and (G1b) the factors in TypeScript's order for every
//! polynomial PORT3's kernel tests factor and for seeded and stress products, or, where TypeScript stops, a factorization
//! whose certificate verifies.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::factor::replay_factor_g1;

const VECTORS: &str = include_str!("vectors/factor-g1.tsv");

#[test]
fn rust_matches_the_typescript_factorization_helpers_byte_for_byte() {
    let checked = replay_factor_g1(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 453, "only {checked} vectors");
}
