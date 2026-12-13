// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact directed rounding (K1 specification G3): for each basic operation, the largest value not above the exact
//! result and the smallest value not below it, computed in round-to-nearest arithmetic only.
//!
//! **The rule.** Each operation takes the platform's result, which is a value nearest to the exact result, and learns
//! the exact sign of (exact result − that value). No value lies strictly between an exact result and a value nearest
//! to it, so the two bounds are that value itself, or it and its neighbour on the side the sign names. This holds at
//! overflow, at underflow and on subnormals.
//! The rule is Kashiwagi's ("Emulation of directed rounding using round-to-nearest only", 2014). Here the sign for a
//! product, a quotient and a root comes from an exact whole-number comparison instead of his scaled Dekker products.
//!
//! **Operands are finite,** and NaN never enters. A zero bound is always `+0`, and `-0` as an operand is read as zero.
//!
//! The code is written once for any binary format ([`Format`]). The kernel uses it with `f64`; the tests also use it
//! with small formats, on which every input is tried.

mod arith;
mod format;
mod power;
mod sum;
mod whole;

pub use arith::{add, div, mul, sqrt, sub};
pub use format::{Bounds, Format, Parts, negate, one, plus_zero, pred, succ, zero};
pub use power::{pown, pown_from, pown_rational, sqrt_rational};
pub use sum::{Line, Scaled, Short};
pub use whole::{ceil, floor, modulo, rem, round, trunc};
