// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15b: the residue divisors of every G13 problem that reaches its residues (`vectors/port4-g13.jsonl` and
//! `port4-g13r.jsonl`), certified, checked with every producer refused, encoded, decoded, checked again and
//! re-encoded to the same bytes; forged copies refused (owner decisions of 2026-12-13/14).

use rezanova_integration::harness::port4_g15b::replay_port4_g15b;

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn round_trips(vectors: &str, key: &str) {
    let started = std::time::Instant::now();
    let tally = replay_port4_g15b(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?} in {:.1} s", started.elapsed().as_secs_f64());
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "problems, components, divisors");
}

#[test]
fn residue_divisors_round_trip_g15b() {
    round_trips(include_str!("vectors/port4-g13.jsonl"), "port4-g15b ");
}

#[test]
fn recorded_residue_divisors_round_trip_g15br() {
    round_trips(include_str!("vectors/port4-g13r.jsonl"), "port4-g15br ");
}
