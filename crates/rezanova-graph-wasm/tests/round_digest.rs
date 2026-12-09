// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The rounding replay gives the pinned digest natively (K1 specification G3), for both digit sizes of the big
//! integers. `tools/graph-kernel-parity.mjs` asks the same of both WebAssembly builds, so the kernel's bounds are the
//! same bits on every target.

/// The pinned line: the number of rounds and the digest in hexadecimal.
const PINNED: &str = include_str!("round-digest.txt");

#[test]
fn the_rounding_replay_gives_the_pinned_digest() {
    let mut fields = PINNED.split_whitespace();
    let count: u32 = fields
        .next()
        .and_then(|field| field.parse().ok())
        .expect("the number of rounds");
    let pinned = fields.next().expect("the digest");
    assert!(fields.next().is_none() && count > 0);
    assert_eq!(
        format!("{:016x}", rezanova_graph_wasm::replay::round_digest(count)),
        pinned
    );
}

#[test]
fn the_digest_depends_on_every_round() {
    let digests = [1, 2, 3, 1000, 1001].map(rezanova_graph_wasm::replay::round_digest);
    for (i, a) in digests.iter().enumerate() {
        assert!(digests[i + 1..].iter().all(|b| a != b));
    }
}
