// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Measurement hooks for `primes-bench` (the `bench` feature; PRIMES1 Task 11): each splitting step of the cascade
//! alone, unmetered, with the bounds the cascade gives it. Nothing here changes a result; no product build enables
//! the feature.

use alloc::vec::Vec;

use super::factor;
use crate::meter::Unmetered;
use crate::outcome::Attempt;

/// A splitting step of the cascade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Probe {
    /// Hart's one-line method, for n below 2^62.
    Hart,
    /// SQUFOF, for n below 2^62.
    Squfof,
    /// Micro-ECM with the band of n's bit length, for n below 2^64.
    MicroEcm,
    /// Tiny ECM.
    TinyEcm,
    /// Pollard–Brent rho with c = 1.
    Rho,
}

/// Runs `probe` alone on the odd composite `n`, unmetered: a proper factor if it found one, and the attempts it
/// recorded. A step that does not take n's size finds nothing and records nothing.
pub fn split(probe: Probe, n: u128) -> (Option<u128>, Vec<Attempt>) {
    let mut ledger = Vec::new();
    let found = factor::probe(probe, n, &mut Unmetered, &mut ledger);
    (found.filter(|&d| d > 1 && d < n && n.is_multiple_of(d)), ledger)
}
