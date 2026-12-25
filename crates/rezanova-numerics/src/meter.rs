// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter. An operation charges its whole cost before it starts, so a refused operation never runs.
//!
//! The trait and its three meters are `rezanova-bigint`'s, shared by every crate that counts work (BIGINT8). A cost has
//! two amounts, both the same on every platform: work, and memory in 64-bit words. The words are a running total of
//! what was asked for, not the memory in use at one time.

pub use rezanova_bigint::cost::{Budget, Counting, Meter, Stop, Unmetered};

/// Why an operation on numbers did not run. A meter only sees costs, so it can never answer `Range` or `ZeroDivisor`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The meter: the work left does not cover the step.
    Work,
    /// The meter: the memory left does not cover the step.
    Memory,
    /// The result might leave the supported range. Nothing was charged.
    Range,
    /// The divisor is 0, or a ball that contains 0. Nothing was charged.
    ZeroDivisor,
}

impl From<Stop> for Refusal {
    fn from(stop: Stop) -> Refusal {
        match stop {
            Stop::Work => Refusal::Work,
            Stop::Memory => Refusal::Memory,
        }
    }
}
