// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The internal faults of the exact tier (X1 specification, X1b). A fault is never an answer: it says that a proven
//! property of the computation failed to hold, which only a bug can cause, and the caller reports it as such.

/// An internal fault of a modular computation over Z.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// The extra check prime disagreed with the value recombined from the bound's primes.
    CheckPrime,
    /// More primes were spent than the proven worst case allows (unlucky ones included).
    PrimesExhausted,
}
