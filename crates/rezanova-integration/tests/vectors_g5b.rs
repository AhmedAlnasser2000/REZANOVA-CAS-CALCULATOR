//! PORT3 G5b evidence vectors, written by `tools/integration-port/vectors-g5b.ts` from the frozen TypeScript kernel
//! (`vectors/g5b.tsv`): on every transcendental decision of g4b.tsv, Rust's evidence equals TypeScript's byte for byte,
//! and the decision and its compact proof pass Rust's verifiers with every producer forbidden. On every logarithmic
//! decision of g2b.tsv and hyperexponential decision of g4a.tsv, Rust's certificates pass its verifiers the same way.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use rezanova_integration::harness::g5b::{replay_g5b, verdicts_g5b};

const VECTORS: &str = include_str!("vectors/g5b.tsv");
const G2B: &str = include_str!("vectors/g2b.tsv");
const G4A: &str = include_str!("vectors/g4a.tsv");

#[test]
fn rust_decision_evidence_matches_typescript_and_verifies_without_producers() {
    let checked = replay_g5b(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    assert!(checked >= 89, "only {checked} vectors");
}

#[test]
fn logarithmic_and_hyperexponential_certificates_verify_without_producers() {
    let checked = verdicts_g5b(G2B, G4A).unwrap_or_else(|e| panic!("{e}"));
    println!("{checked} logarithmic and hyperexponential decisions checked");
    assert!(checked >= 290, "only {checked} decisions");
}
