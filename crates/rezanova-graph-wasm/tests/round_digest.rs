// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The replays give their pinned digests natively (K1 specification G3, G4 and G5; X1 specification X1a), for both digit sizes of the big
//! integers. `tools/graph-kernel-parity.mjs` asks the same of both WebAssembly builds, so the kernel's bounds and
//! decorations are the same bits on every target.

use rezanova_graph_wasm::replay::{interval_digest, round_digest, tape_digest, x1a_digest};

/// A pinned line: the number of rounds and the digest in hexadecimal.
fn pinned(line: &str) -> (u32, &str) {
    let mut fields = line.split_whitespace();
    let count: u32 = fields
        .next()
        .and_then(|field| field.parse().ok())
        .expect("the number of rounds");
    let digest = fields.next().expect("the digest");
    assert!(fields.next().is_none() && count > 0);
    (count, digest)
}

#[test]
fn the_rounding_replay_gives_the_pinned_digest() {
    let (count, digest) = pinned(include_str!("round-digest.txt"));
    assert_eq!(format!("{:016x}", round_digest(count)), digest);
}

#[test]
fn the_interval_replay_gives_the_pinned_digest() {
    let (count, digest) = pinned(include_str!("interval-digest.txt"));
    assert_eq!(format!("{:016x}", interval_digest(count)), digest);
}

#[test]
fn the_tape_replay_gives_the_pinned_digest() {
    let (count, digest) = pinned(include_str!("tape-digest.txt"));
    assert_eq!(format!("{:016x}", tape_digest(count)), digest);
}

#[test]
fn the_x1a_replay_gives_the_pinned_digest() {
    let (count, digest) = pinned(include_str!("x1a-digest.txt"));
    assert_eq!(format!("{:016x}", x1a_digest(count)), digest);
}

#[test]
fn the_digests_depend_on_every_round() {
    for digest in [round_digest, interval_digest, tape_digest, x1a_digest] {
        let digests = [1, 2, 3, 1000, 1001].map(digest);
        for (i, a) in digests.iter().enumerate() {
            assert!(digests[i + 1..].iter().all(|b| a != b));
        }
    }
}
