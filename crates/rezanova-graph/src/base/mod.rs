// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What both tiers stand on (K1 specification §5). It imports nothing of [`crate::kernel`] or [`crate::exact`].
//!
//! - [`rational`]: Graphing's own exact rationals on `rezanova-bigint` (G2). They are the exact referee of the
//!   kernel's rounding, intervals and evaluator, and the base of the exact tier later.
//!
//! - [`interval`]: the interval interface, what the evaluator asks of an interval type (G5).
//! - [`json`] and [`tape`]: Graphing's own JSON reader, and the tape in register form with its loader (G5).
//! - [`evaluate`] and [`shorten`]: the evaluator and the per-cell shortening, each written once for any interval
//!   type (G5).
//! - [`exact`]: exact numbers inside operations, and the loader's pass that makes one operation of `p·x + q` (G8).
//! - [`cell`]: what a value is on a cell, an exact number or a line of an earlier value, and the operations that
//!   read it (G9).

pub mod cell;
pub mod evaluate;
pub mod exact;
pub mod interval;
pub mod json;
pub mod rational;
pub mod shorten;
pub mod tape;

pub use interval::{Constant, Decoration, Enclosure};
pub use rational::{DecimalError, Rational};
/// A rounding direction for a result that is not exact (the big integers' own type).
pub use rezanova_bigint::Round;
