// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15c: every non-torsion answer of G13's vectors (`vectors/port4-g13.jsonl` and `port4-g13r.jsonl`) proved by
//! each route that applies, exported, replayed with every producer refused and re-encoded to the same bytes; forged
//! chains refused (owner decisions of 2026-12-14).

use rezanova_integration::harness::port4_g15c::replay_port4_g15c;

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn round_trips(vectors: &str, key: &str) {
    let started = std::time::Instant::now();
    let tally = replay_port4_g15c(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?} in {:.1} s", started.elapsed().as_secs_f64());
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(
        tally.summary(),
        pinned.trim(),
        "problems, two-prime proofs, bound proofs"
    );
}

#[test]
fn non_torsion_proofs_round_trip_g15c() {
    round_trips(include_str!("vectors/port4-g13.jsonl"), "port4-g15c ");
}

#[test]
fn recorded_non_torsion_proofs_round_trip_g15cr() {
    round_trips(include_str!("vectors/port4-g13r.jsonl"), "port4-g15cr ");
}
