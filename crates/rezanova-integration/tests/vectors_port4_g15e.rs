// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15e: every non-torsion answer of G13's vectors proved by route D (a certified nonzero Coleman integral at
//! a degree-one Katz prime), exported, replayed with every producer refused and re-encoded to the same bytes; forged
//! copies refused (owner decisions 35–41 of 2026-12-15).

use rezanova_integration::harness::port4_g15e::replay_port4_g15e;

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn round_trips(vectors: &str, key: &str) {
    let started = std::time::Instant::now();
    let tally = replay_port4_g15e(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?} in {:.1} s", started.elapsed().as_secs_f64());
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "problems, route D, default route C");
}

#[test]
fn non_torsion_proofs_round_trip_g15e() {
    round_trips(include_str!("vectors/port4-g13.jsonl"), "port4-g15e ");
}

#[test]
fn recorded_non_torsion_proofs_round_trip_g15er() {
    round_trips(include_str!("vectors/port4-g13r.jsonl"), "port4-g15er ");
}
