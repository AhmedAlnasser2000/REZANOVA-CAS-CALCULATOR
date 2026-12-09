// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The numeric kernel in binary64 (K1 specification §5). It imports [`crate::base`] and nothing of [`crate::exact`].
//!
//! [`round`] is exact directed rounding (G3). K1's later gates add intervals and decorations (G4) and the per-cell
//! shortening of a tape (G5).

pub mod round;
