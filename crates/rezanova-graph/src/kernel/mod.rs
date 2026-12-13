// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The numeric kernel in binary64 (K1 specification §5). It imports [`crate::base`] and nothing of [`crate::exact`].
//!
//! [`round`] is exact directed rounding (G3); [`interval`] is intervals with decorations on it (G4). K1's next gate
//! adds the per-cell shortening of a tape (G5).

pub mod interval;
pub mod round;
