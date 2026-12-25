// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

// Inside REZANOVA, this is the only math shared between workspaces (user decision, 2026-12-01). The crate's public
// documentation is its README, which crates.io and docs.rs both show; its example runs as a doctest.

#![doc = include_str!("../README.md")]
#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod arith;
mod bits;
mod convert;
pub mod cost;
mod division;
pub mod fixed;
mod float;
mod gcd;
mod in_place;
mod limb;
mod montgomery;
mod nat;
mod ops;
mod radix;
mod radix_any;
mod radix_dc;
mod random;
mod repr;
mod residue;
mod root;
mod round;
#[doc(hidden)]
pub mod tiers;
#[cfg(test)]
mod trivial_tests;

pub use convert::TryFromBigIntError;
pub use gcd::EuclidStop;
pub use montgomery::MontgomeryCtx;
pub use radix::ParseBigIntError;
pub use repr::BigInt;
pub use residue::{MontScratch, Residue};
pub use round::Round;

/// Bits per internal digit in this build (32 in WebAssembly or with the `limb32` feature, otherwise 64).
/// Exposed for diagnostics and tests only; no result depends on it.
pub const DIGIT_BITS: u32 = limb::LIMB_BITS;
