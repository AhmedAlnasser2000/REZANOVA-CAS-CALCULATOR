// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What both tiers stand on (K1 specification §5). It imports nothing of [`crate::kernel`] or [`crate::exact`].
//!
//! - [`rational`]: Graphing's own exact rationals on `rezanova-bigint` (G2). They are the exact referee of the
//!   kernel's rounding, intervals and evaluator, and the base of the exact tier later.
//!
//! Built by K1's later gates: the interval interface, the tape and its reader, and the evaluator written once for any
//! interval type (G5).

pub mod rational;

pub use rational::{DecimalError, Rational};
/// A rounding direction for a result that is not exact (the big integers' own type).
pub use rezanova_bigint::Round;
