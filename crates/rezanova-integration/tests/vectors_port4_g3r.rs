// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! PORT4 G3 recorded vectors, written by `tools/integration-port/vectors-port4-g3r.mjs` from TypeScript solving G0's
//! 47 saved problems once each with G3's entry points recorded (`vectors/port4-g3r.jsonl`): orders, maximality,
//! models, Hess's spaces, ideals, places, divisors, valuations, Riemann–Roch spaces, classes and divisor orders,
//! rebuilt from plain inputs and compared with TypeScript's answers.

use rezanova_integration::harness::port4_g3r::replay_port4_g3r;

const PINNED: &str = include_str!("vectors/records-digest.txt");
const VECTORS: &str = include_str!("vectors/port4-g3r.jsonl");

#[test]
fn rust_matches_typescripts_reduced_curve_answers() {
    let tally = replay_port4_g3r(VECTORS).unwrap_or_else(|e| panic!("{e}"));
    println!("{tally:?}");
    let pinned = PINNED
        .lines()
        .find_map(|l| l.strip_prefix("port4-g3r "))
        .expect("pinned counts");
    assert_eq!(tally.summary(), pinned.trim(), "identical, better, both stop, deferred");
    assert_eq!(
        tally.identical + tally.better + tally.both_stop + tally.deferred,
        VECTORS.lines().count()
    );
}
