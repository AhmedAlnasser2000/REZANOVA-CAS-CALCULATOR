// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT2 G1 differential vectors, written by `tools/integration-port/vectors-exp-g1.ts` from the frozen TypeScript
//! kernel and recomputed by Rust byte for byte:
//! - `vectors/exp-g1.tsv`: each exponential corpus integrand's normalization (basis, restrictions, root value,
//!   classification), the admission of all its exponential arguments, and for one exponential family the admission
//!   of Q(x)(t), the integrand in Q(x)(t) and its derivative;
//! - `vectors/exp-laws.tsv`: sums, products, quotients and derivatives of seeded elements of Q(x)(t) over several
//!   arguments, and admissions of argument batches.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::exp::{replay_exp_g1, replay_exp_laws};

const VECTORS: &str = include_str!("vectors/exp-g1.tsv");
const LAWS: &str = include_str!("vectors/exp-laws.tsv");

#[test]
fn rust_matches_the_typescript_exponential_normalization_byte_for_byte() {
    let checked = replay_exp_g1(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 108, "only {checked} vectors");
}

#[test]
fn rust_matches_the_typescript_exponential_field_byte_for_byte() {
    let checked = replay_exp_laws(LAWS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 30, "only {checked} vectors");
}
