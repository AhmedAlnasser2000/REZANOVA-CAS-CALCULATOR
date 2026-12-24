// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker's exponent guard (`check.rs`): a factor's exponent must be below bits(p), and the guard refuses a larger
//! one before the power is formed. Without it, q^(2^32 − 1) is a number of hundreds of megabytes, so each case runs
//! under a time bound that only an immediate refusal meets; the test fails at the bound, long before memory runs out.

use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Certificate, Node};
use rezanova_primes::check;

/// Far above what a refusal takes on any machine, and far below what forming the power takes.
const BOUND: Duration = Duration::from_secs(2);

fn refused_within_bound(certificate: Certificate) {
    let (send, receive) = mpsc::channel();
    // On its own thread, so that the bound holds even while the power is being formed.
    thread::spawn(move || send.send(check(&certificate)));
    assert_eq!(receive.recv_timeout(BOUND), Ok(false));
}

/// The certificate of 65537 with its single factor replaced by (q, e).
fn of_65537(q: u64, e: u32) -> Certificate {
    Certificate {
        nodes: vec![Node::Pratt {
            p: BigInt::from(65_537u64),
            a: BigInt::from(3u64),
            factors: vec![(BigInt::from(q), e)],
        }],
    }
}

#[test]
fn a_huge_exponent_is_refused_before_its_power_is_formed() {
    assert!(check(&of_65537(2, 16)));
    refused_within_bound(of_65537(3, u32::MAX));
}

#[test]
fn a_huge_exponent_in_the_text_is_read_and_then_refused() {
    let text = "rezanova-primes certificate v1\npratt 65537 3 2^4294967295";
    // The text is canonical, as 2^32 − 1 is the largest exponent the form allows: `from_text` reads it, `check` refuses.
    let certificate = Certificate::from_text(text).expect("canonical text");
    assert_eq!(certificate, of_65537(2, u32::MAX));
    refused_within_bound(certificate);
}
