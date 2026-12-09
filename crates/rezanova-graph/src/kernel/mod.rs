// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The numeric kernel in binary64 (K1 specification §5). It imports [`crate::base`] and nothing of [`crate::exact`].
//!
//! Built by K1's later gates: exact directed rounding (G3), intervals and decorations (G4), per-cell shortening of a
//! tape (G5).
