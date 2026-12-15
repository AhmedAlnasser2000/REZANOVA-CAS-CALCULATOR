// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G15a: proofs of Rust's answers to G13's vectors (`vectors/port4-g13.jsonl` and `port4-g13r.jsonl`), each
//! exported, encoded, replayed with every producer refused and re-encoded to the same bytes, refused for another
//! problem and as a forged copy (owner decisions of 2026-12-13).

use rezanova_integration::harness::port4_g15a::{proofs_port4_g15a, replay_port4_g15a};

const PINNED: &str = include_str!("vectors/records-digest.txt");

fn round_trips(vectors: &str, key: &str) {
    let started = std::time::Instant::now();
    let tally = replay_port4_g15a(vectors).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?} in {:.1} s", started.elapsed().as_secs_f64());
    let pinned = PINNED.lines().find_map(|l| l.strip_prefix(key)).expect("pinned counts");
    assert_eq!(
        tally.summary(),
        pinned.trim(),
        "elementary, holomorphic, infinity, non-torsion"
    );
    assert!(tally.refused > 0);
}

#[test]
fn rust_answers_round_trip_g15a() {
    round_trips(include_str!("vectors/port4-g13.jsonl"), "port4-g15a ");
}

#[test]
fn rust_recorded_answers_round_trip_g15ar() {
    round_trips(include_str!("vectors/port4-g13r.jsonl"), "port4-g15ar ");
}

#[test]
#[ignore = "measurement: each proof's replay time and size (G15A_FILE, a G13 vector file)"]
fn timing_g15a() {
    use rezanova_integration::execution::{Ctx, Limits};
    let file = std::env::var("G15A_FILE").expect("G15A_FILE");
    let proofs = proofs_port4_g15a(&std::fs::read_to_string(file).unwrap()).unwrap();
    let mut total = 0.0;
    for (case, problem, bytes) in &proofs {
        let ctx = &mut Ctx::new(Limits {
            work: 20_000_000_000,
            allocation: 1_000_000_000_000,
        });
        let started = std::time::Instant::now();
        rezanova_integration::proof::algebraic::replay_algebraic(
            ctx,
            problem,
            bytes,
            rezanova_integration::proof::DEFAULT_BOUNDS,
        )
        .unwrap();
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        total += ms;
        println!("{ms:9.1} ms {:6} bytes kind {}  {case}", bytes.len(), bytes[5]);
    }
    println!("total {total:.1} ms for {} proofs", proofs.len());
}
