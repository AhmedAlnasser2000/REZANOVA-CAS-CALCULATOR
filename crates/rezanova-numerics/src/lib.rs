// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-numerics`: certified arbitrary-precision numerics, shared by REZANOVA's workspaces
//! (`docs/architecture/numerics/numerics-roadmap.md`).
//!
//! Every answer comes with a proved error bound, and every result and every work count is the same natively and in
//! WebAssembly, with 32- or 64-bit digits, in any call order.
//!
//! **Today (gate N0) the crate holds only its work meter:** [`cost`] says what an operation costs, and a [`Meter`]
//! accepts or refuses that cost before the operation runs. Numbers come with gate N1.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cost;
mod meter;

pub use meter::{Budget, Counting, Meter, Stop, Unmetered};
