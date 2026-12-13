// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5b evidence vectors, written by `tools/integration-port/vectors-g5b.ts` from the frozen TypeScript kernel
//! (`vectors/g5b.tsv`): on every transcendental decision of g4b.tsv, Rust's evidence equals TypeScript's byte for byte,
//! and the decision and its compact proof pass Rust's verifiers with every producer forbidden. On every logarithmic
//! decision of g2b.tsv and hyperexponential decision of g4a.tsv, Rust's certificates pass its verifiers the same way.
//!
//! Since G5c every piece of evidence is also written as a proof tree and read back (it must come back equal, and the
//! copy read is what the verifiers check), and every answer is exported as a proof (kinds 5 to 10) and replayed
//! against its problem, stated apart, in a fresh context that refuses every producer.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use std::sync::OnceLock;
use std::time::Instant;

use rezanova_integration::harness::g5b::{Meter, ProofStat, replay_g5b_measured, verdicts_g5b_measured};

const VECTORS: &str = include_str!("vectors/g5b.tsv");
const G2B: &str = include_str!("vectors/g2b.tsv");
const G4A: &str = include_str!("vectors/g4a.tsv");

/// Nanoseconds since the first call.
fn clock() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// Prints the proofs' sizes and replay times by kind.
fn report(stats: &[ProofStat]) {
    let mut kinds: Vec<u64> = stats.iter().map(|s| s.kind).collect();
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds {
        let mine: Vec<&ProofStat> = stats.iter().filter(|s| s.kind == kind).collect();
        let mut bytes: Vec<usize> = mine.iter().map(|s| s.bytes).collect();
        bytes.sort_unstable();
        let mut times: Vec<u64> = mine.iter().map(|s| s.time).collect();
        times.sort_unstable();
        println!(
            "kind {kind}: {} proofs; bytes median {}, largest {}, total {}; replay median {:.3} ms, largest {:.3} ms, total {:.1} ms",
            bytes.len(),
            bytes[bytes.len() / 2],
            bytes[bytes.len() - 1],
            bytes.iter().sum::<usize>(),
            times[times.len() / 2] as f64 / 1e6,
            times[times.len() - 1] as f64 / 1e6,
            times.iter().sum::<u64>() as f64 / 1e6,
        );
    }
}

#[test]
fn rust_decision_evidence_matches_typescript_and_verifies_without_producers() {
    let mut stats = Vec::new();
    let checked = replay_g5b_measured(
        VECTORS,
        &mut Meter {
            stats: &mut stats,
            clock: &clock,
        },
    )
    .unwrap_or_else(|e| panic!("{e}"));
    report(&stats);
    assert!(checked >= 89, "only {checked} vectors");
}

#[test]
fn logarithmic_and_hyperexponential_certificates_verify_without_producers() {
    let mut stats = Vec::new();
    let checked = verdicts_g5b_measured(
        G2B,
        G4A,
        &mut Meter {
            stats: &mut stats,
            clock: &clock,
        },
    )
    .unwrap_or_else(|e| panic!("{e}"));
    report(&stats);
    println!("{checked} logarithmic and hyperexponential decisions checked");
    assert!(checked >= 290, "only {checked} decisions");
}
