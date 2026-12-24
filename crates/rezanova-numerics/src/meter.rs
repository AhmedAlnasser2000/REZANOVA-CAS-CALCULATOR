// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter. An operation charges its whole cost before it starts, so a refused operation never runs.
//!
//! The trait has the same shape as `rezanova-primes`' meter. A shared one is proposed for `rezanova-bigint`
//! (BIGINT8); this crate then uses that one.

use crate::cost::{Cost, plus};

/// Why a meter refused a charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The work left does not cover the step.
    Work,
    /// The memory left does not cover the step.
    Memory,
}

/// Why an operation on numbers did not run. A meter only sees costs, so it can never answer `Range`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The meter: the work left does not cover the step.
    Work,
    /// The meter: the memory left does not cover the step.
    Memory,
    /// The result might leave the supported range. Nothing was charged.
    Range,
}

impl From<Stop> for Refusal {
    fn from(stop: Stop) -> Refusal {
        match stop {
            Stop::Work => Refusal::Work,
            Stop::Memory => Refusal::Memory,
        }
    }
}

/// Takes each charge before the step it pays for.
pub trait Meter {
    /// Accepts the amount, or refuses it: then the caller must not run the step, and nothing was taken.
    fn charge(&mut self, amount: Cost) -> Result<(), Stop>;
}

/// Accepts every charge and records nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unmetered;

impl Meter for Unmetered {
    fn charge(&mut self, _amount: Cost) -> Result<(), Stop> {
        Ok(())
    }
}

/// Accepts every charge and adds it up. A total stops at `u64::MAX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counting {
    /// Work charged so far.
    pub work: u64,
    /// Words charged so far.
    pub words: u64,
}

impl Meter for Counting {
    fn charge(&mut self, amount: Cost) -> Result<(), Stop> {
        let total = plus(
            Cost {
                work: self.work,
                words: self.words,
            },
            amount,
        );
        self.work = total.work;
        self.words = total.words;
        Ok(())
    }
}

/// Accepts charges while both amounts cover them. If both are short, the refusal names the work.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// Work still available.
    pub work_left: u64,
    /// Words still available.
    pub words_left: u64,
}

impl Meter for Budget {
    fn charge(&mut self, amount: Cost) -> Result<(), Stop> {
        if amount.work > self.work_left {
            return Err(Stop::Work);
        }
        if amount.words > self.words_left {
            return Err(Stop::Memory);
        }
        self.work_left -= amount.work;
        self.words_left -= amount.words;
        Ok(())
    }
}
