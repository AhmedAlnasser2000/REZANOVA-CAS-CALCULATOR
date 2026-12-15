// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exact tier (K1 specification §5; X1 specification `docs/architecture/graphing/x1-exact-spec.md`). It imports
//! [`crate::base`] and nothing of [`crate::kernel`].
//!
//! X1a, prime fields: word-size primes ([`primes`]), the fields ([`field`], [`field62`]), transforms and the coset
//! grid ([`ntt`], [`tft`]), polynomials over a field ([`poly`]) and the per-point subresultant sequence ([`chain`],
//! [`tile`]). In the SIMD build of WebAssembly the 31-bit field's transform and tile run in four lanes with the same
//! bits.

pub mod chain;
pub mod field;
pub mod field62;
pub mod ntt;
pub mod poly;
pub mod primes;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub mod simd;
pub mod tft;
pub mod tile;
