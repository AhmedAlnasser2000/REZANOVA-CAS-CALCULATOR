// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-numerics`: certified arbitrary-precision numerics, shared by REZANOVA's workspaces
//! (`docs/architecture/numerics/numerics-roadmap.md`).
//!
//! Every answer comes with a proved error bound, and every result and every work count is the same natively and in
//! WebAssembly, with 32- or 64-bit digits, in any call order.
//!
//! **Today (gate N1) the crate holds exact numbers** m·2^e ([`Dyadic`]), never rounded. Every operation tells a
//! [`Meter`] its cost before it runs, and the meter may refuse it ([`cost`]). Rounded numbers with error bounds come with
//! gate N2.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cost;
mod dyadic;
mod meter;

pub use dyadic::{Dyadic, EXP_LIMIT, MAX_BITS};
pub use meter::{Budget, Counting, Meter, Refusal, Stop, Unmetered};
