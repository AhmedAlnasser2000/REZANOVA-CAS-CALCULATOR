// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Directed rounding (W0A-9 BIGINT4): the [`Round`] directions and a right shift rounded in one of them.
//!
//! A rounded result is decided by three facts about the discarded part: its first bit (`half`), whether anything
//! below that bit is set (`rest`), and the parity of the kept value. They come from the digits directly, so the
//! result never depends on the digit size.

use crate::nat;
use crate::repr::BigInt;

/// A rounding direction for a result that is not exact.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Round {
    /// Toward −∞ (floor).
    Down,
    /// Toward +∞ (ceiling).
    Up,
    /// Toward zero (truncation).
    TowardZero,
    /// To nearest, ties to even.
    Nearest,
}

/// Whether a truncated magnitude must grow by one unit: `neg` is the value's sign, `half` the first discarded bit,
/// `rest` whether anything below it is set (a caller's sticky bit included), `odd` the kept magnitude's parity.
pub(crate) fn magnitude_rounds_up(dir: Round, neg: bool, half: bool, rest: bool, odd: bool) -> bool {
    let inexact = half || rest;
    match dir {
        Round::TowardZero => false,
        Round::Down => neg && inexact,
        Round::Up => !neg && inexact,
        Round::Nearest => half && (rest || odd),
    }
}

impl BigInt {
    /// `self / 2^bits` rounded in `dir` on the signed value (`Down` is the floor, `Up` the ceiling, `TowardZero`
    /// truncates, `Nearest` ties to even), and whether any discarded bit was set.
    ///
    /// `shr_round(k, Round::Down).0` equals `shr_floor(k)`. Charge `cost::shift`.
    pub fn shr_round(&self, bits: u64, dir: Round) -> (BigInt, bool) {
        if bits == 0 || self.is_zero() {
            return (self.clone(), false);
        }
        let (neg, mag) = self.parts();
        let mag = mag.slice();
        let kept = nat::shift::shr(mag, bits);
        let half = nat::bit(mag, bits - 1);
        let rest = bits >= 2 && nat::shift::low_bits_nonzero(mag, bits - 1);
        let odd = nat::bit(&kept, 0);
        let mut q = BigInt::from_parts(false, kept);
        if magnitude_rounds_up(dir, neg, half, rest, odd) {
            q = &q + &BigInt::ONE;
        }
        (if neg { -q } else { q }, half || rest)
    }
}
