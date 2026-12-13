// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G5c tampered-copy comparison, written by `tools/integration-port/tamper-g5c.ts` from the frozen TypeScript
//! kernel (`vectors/g5c.tsv`): on a seeded sample of at most 16 values per evidence case of g5a.tsv and g5b.tsv (owner
//! decision, 2026-12-08), each value changed alone in TypeScript's evidence and in Rust's proof tree, Rust's verifiers
//! (every producer forbidden) accept or refuse exactly as TypeScript's do.
//!
//! The comparison lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use std::sync::OnceLock;
use std::time::Instant;

use rezanova_integration::harness::g5c::{compare_g5c, verify_times};

const TAMPERS: &str = include_str!("vectors/g5c.tsv");
const G5A: &str = include_str!("vectors/g5a.tsv");
const G5B: &str = include_str!("vectors/g5b.tsv");

/// Nanoseconds since the first call.
fn clock() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

/// Rust's time to read and verify each case's evidence, by operation (for G5c's report; set beside TypeScript's
/// verification times, which `tamper-g5c.ts` measures).
#[test]
fn rust_verification_times() {
    let times = verify_times(G5A, G5B, &clock).unwrap_or_else(|e| panic!("{e}"));
    let total: u64 = times.iter().map(|(_, _, t)| t).sum();
    for (op, n, t) in &times {
        println!(
            "{op}: {n} cases, {:.3} ms total, {:.4} ms each",
            *t as f64 / 1e6,
            *t as f64 / 1e6 / *n as f64
        );
    }
    println!("all: {:.1} ms", total as f64 / 1e6);
}

#[test]
fn rust_verdicts_on_tampered_evidence_match_typescript() {
    let tally = compare_g5c(TAMPERS).unwrap_or_else(|e| panic!("{e}"));
    println!(
        "{} tampers compared: {} refused by both, {} accepted by both, {} differ",
        tally.compared,
        tally.refused,
        tally.accepted,
        tally.mismatches.len()
    );
    for (reason, n) in &tally.reasons {
        println!("  Rust {reason}: {n}");
    }
    for m in tally.mismatches.iter().take(40) {
        println!("  {m}");
    }
    assert!(
        tally.mismatches.is_empty(),
        "{} verdicts differ",
        tally.mismatches.len()
    );
    assert!(tally.compared >= 10_000, "only {} tampers", tally.compared);
}
