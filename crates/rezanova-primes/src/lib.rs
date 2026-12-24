// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Number theory shared by REZANOVA's workspaces (PRIMES1, `docs/architecture/primes/primes1-spec.md`).
//!
//! The owner's rules, which every module keeps:
//! - no result relies on GRH;
//! - every proved answer carries a certificate: the search code is untrusted, and a small checker decides;
//! - probable answers are always labelled;
//! - the only dependency is `rezanova-bigint`;
//! - no floating point, timer, thread count, cache size or CPU-specific code: thresholds and tables are stated in
//!   bits, and results and work counts are identical on every platform;
//! - every loop is bounded: an exhausted bound or budget is an answer that says so, never a panic.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod cert;
mod factored;
mod meter;
mod outcome;
pub mod rng;

pub use factored::{Factor, FactorStatus, Factorization};
pub use meter::{Budget, COST_MODEL_VERSION, Counting, Meter, Stop, Unmetered, mulmod64_cost, mulmod128_cost};
pub use outcome::{Attempt, Effort, Method, Primality, ProbableTest, Witness};
pub use rng::Stream;
