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

mod big;
pub mod cert;
mod check;
mod factored;
pub mod interop;
mod meter;
mod outcome;
pub mod rng;
mod sieve;
mod word;

pub use big::{is_prime, jacobi, kronecker, prove};
pub use cert::{Bound1, Bound2, Certificate, MAX_PROOF_BITS, NMinus1, NPlus1, Node};
pub use check::check;
pub use factored::{Factor, FactorStatus, Factorization};
pub use meter::{
    Budget, COST_MODEL_VERSION, Counting, Meter, Stop, Unmetered, gcd_cost, isqrt_cost, jacobi_cost, modmul_chain_cost,
    modmul_cost, modpow_cost, mulmod64_cost, mulmod128_cost,
};
pub use outcome::{Attempt, Effort, Method, Primality, ProbableTest, Witness};
pub use rng::Stream;
pub use sieve::{PrimesIn, next_prime_u64, prev_prime_u64, primes_in};
pub use word::bases::{prove_bases_u64, prove_bases_u128};
pub use word::factor::{factor_u64, factor_u128};
pub use word::pratt::{prove_u64, prove_u128};
pub use word::prime::{is_prime_u64, is_prime_u128};

/// Measurement hooks for `primes-bench`; only the `bench` feature builds them.
#[cfg(feature = "bench")]
#[doc(hidden)]
pub use word::bench;
