// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exact tier (K1 specification §5; X1 specification `docs/architecture/graphing/x1-exact-spec.md`). It imports
//! [`crate::base`] and nothing of [`crate::kernel`].
//!
//! X1a, prime fields: word-size primes ([`primes`]), the fields ([`field`], [`field62`]), transforms and the coset
//! grid ([`ntt`], [`tft`]), polynomials over a field ([`poly`]) and the per-point subresultant sequence ([`chain`],
//! [`tile`]). In the SIMD build of WebAssembly the 31-bit field's transform and tile run in four lanes with the same
//! bits.
//!
//! X1b, one variable over Z: polynomials over Z ([`zpoly`]), the product and remainder trees of the Chinese remainder
//! theorem ([`crt`]), integer-only bounds ([`bounds`]), the resultant and subresultant chain ([`zchain`]), the certified
//! gcd ([`zgcd`]) and square-free split ([`zsqfree`]), with internal faults ([`fault`]). Per prime, fast products and
//! quotients ([`fastpoly`]), the half-gcd ([`halfgcd`]) and the interpolant bases ([`intbasis`]) take over from the
//! classical code above the measured crossovers ([`route`]).
//!
//! X1c, two variables over Z: polynomials in two variables ([`zbipoly`]), their values on a coset by the truncated
//! transform ([`bigrid`]), proven ranges in `x` of every wanted value ([`degrees`]), and the resultant, the chain and
//! the chains of the truncations in `y` ([`zbichain`]), the certified gcd ([`zbigcd`]) and square-free split ([`zbisqfree`]).

pub mod bigrid;
pub mod bounds;
pub mod chain;
pub mod crt;
pub mod degrees;
pub mod fastpoly;
pub mod fault;
pub mod field;
pub mod field62;
pub mod halfgcd;
pub mod intbasis;
mod modular;
pub mod ntt;
pub mod poly;
pub mod primes;
pub mod route;
#[cfg(all(target_arch = "wasm32", target_feature = "simd128"))]
pub mod simd;
pub mod tft;
pub mod tile;
pub mod zbichain;
pub mod zbigcd;
pub mod zbipoly;
pub mod zbisqfree;
pub mod zchain;
pub mod zgcd;
pub mod zpoly;
pub mod zsqfree;
