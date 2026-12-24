// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter. An operation charges its whole cost before it starts, so a refused operation never runs.
//!
//! The trait and its three meters are `rezanova-bigint`'s, shared by every crate that counts work (BIGINT8). A cost has
//! two amounts, both the same on every platform: work, and memory in 64-bit words. The words are a running total of
//! what was asked for, not the memory in use at one time.

pub use rezanova_bigint::cost::{Budget, Counting, Meter, Stop, Unmetered};
