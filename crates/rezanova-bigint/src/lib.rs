// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `rezanova-bigint`: REZANOVA's own arbitrary-precision integers (Wave 0, W0A-1 BIGINT1).
//!
//! The only math shared between workspaces (user decision, 2026-12-01). No outside crates, no `unsafe`, no
//! platform floating point in any arithmetic decision. Results are identical on every build; 32-bit digits are
//! used in WebAssembly and 64-bit digits natively, which changes only speed.
//!
//! Step 1 (this crate's first gate): inline small values; schoolbook multiplication; Knuth division with
//! Möller–Granlund reciprocals; Euclid and Lehmer GCD; extended GCD and modular inverse; Newton roots and perfect
//! powers; Montgomery modular exponentiation; simple decimal conversion; exactly rounded float conversion; and the
//! size-based cost model used for deterministic work budgets.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub mod cost;
mod division;
mod float;
mod gcd;
mod limb;
mod montgomery;
mod nat;
mod ops;
mod radix;
mod radix_dc;
mod repr;
mod root;
mod round;
#[doc(hidden)]
pub mod tiers;

pub use gcd::EuclidStop;
pub use montgomery::MontgomeryCtx;
pub use radix::ParseBigIntError;
pub use repr::BigInt;
pub use round::Round;

/// Bits per internal digit in this build (32 in WebAssembly or with the `limb32` feature, otherwise 64).
/// Exposed for diagnostics and tests only; no result depends on it.
pub const DIGIT_BITS: u32 = limb::LIMB_BITS;
