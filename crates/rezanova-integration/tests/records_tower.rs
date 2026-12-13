// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT3 G6 canonical answer records of tower integrals, written by `tools/integration-port/records-tower.ts` from the
//! frozen TypeScript kernel (`vectors/records-tower.tsv`, the corpus `tools/integration-port/corpus-tower.json`): Rust's
//! record equals TypeScript's byte for byte, or TypeScript stopped (its app limits, its 3-minute ceiling or a crash)
//! and Rust answers, or both stop; Rust never stops where TypeScript answered. Every answer is exported as a proof and
//! replayed. Each case's measurements are printed (`#case`) for the parity report.
//!
//! The replay lives in the crate's `harness` module, so the WebAssembly harness build runs the same code.

use std::sync::OnceLock;
use std::time::Instant;

use rezanova_integration::harness::g6::{Class, records_tower};

const RECORDS: &str = include_str!("vectors/records-tower.tsv");

/// Nanoseconds since the first call.
fn clock() -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as u64
}

#[test]
fn rust_tower_records_match_typescript() {
    let stats = records_tower(RECORDS, &clock).unwrap_or_else(|e| panic!("{e}"));
    for s in &stats {
        println!(
            "#case\t{}\t{:?}\t{:.3}\t{}\t{}\t{}\t{:.3}",
            s.name,
            s.class,
            s.time as f64 / 1e6,
            s.work,
            s.allocation,
            s.proof,
            s.replay as f64 / 1e6
        );
    }
    let count = |c: Class| stats.iter().filter(|s| s.class == c).count();
    println!(
        "{} records: {} identical, {} better (TypeScript stopped, Rust answered), {} both stopped",
        stats.len(),
        count(Class::Same),
        count(Class::Better),
        count(Class::BothStopped)
    );
    assert!(stats.len() >= 200, "only {} records", stats.len());
}
