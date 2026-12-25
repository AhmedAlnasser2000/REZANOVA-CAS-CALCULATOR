// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The machine-word layer (PRIMES1 §3): numbers below 2^64 and 2^128, in `u64` and `u128` arithmetic.

pub(crate) mod arith;
pub(crate) mod bases;
#[cfg(feature = "bench")]
pub mod bench;
pub(crate) mod ecm;
pub(crate) mod factor;
pub(crate) mod pratt;
pub(crate) mod prime;
pub(crate) mod small_primes;
mod split;
