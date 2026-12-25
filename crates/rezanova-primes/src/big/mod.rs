// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The big-number layer (PRIMES2): integers of any size, on `rezanova-bigint`'s public operations.

mod lucas;
mod partial;
mod prime;
mod prove;
mod symbols;

pub use prime::is_prime;
pub use prove::prove;
pub use symbols::{jacobi, kronecker};
