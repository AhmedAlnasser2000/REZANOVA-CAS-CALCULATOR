// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter callers pass in, in `rezanova-bigint`'s cost units.
//!
//! One 64-bit modular multiplication is 1 work unit and one 128-bit modular multiplication is 4. Work is charged
//! before the step it pays for runs, so a refused step never starts.

use rezanova_bigint::cost::Cost;

/// The version of this crate's table of word-operation costs; any change to it raises the version.
pub const COST_MODEL_VERSION: u32 = 1;

/// Why a meter refused a charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stop {
    /// The work budget does not cover the step.
    Work,
    /// The memory budget does not cover the step.
    Memory,
}

/// Receives each charge before the step it pays for.
pub trait Meter {
    /// Accepts the cost, or refuses it so that the step is not run.
    fn charge(&mut self, cost: Cost) -> Result<(), Stop>;
}

/// Accepts every charge and records nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unmetered;

impl Meter for Unmetered {
    fn charge(&mut self, _cost: Cost) -> Result<(), Stop> {
        Ok(())
    }
}

/// Accepts every charge and adds it up, saturating.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counting {
    /// Work units charged.
    pub work: u64,
    /// Words charged.
    pub words: u64,
}

impl Meter for Counting {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        self.work = self.work.saturating_add(cost.work);
        self.words = self.words.saturating_add(cost.words);
        Ok(())
    }
}

/// Accepts charges while both amounts cover them. A refused charge takes nothing from either.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// Work units still available.
    pub work_left: u64,
    /// Words still available.
    pub words_left: u64,
}

impl Meter for Budget {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        let work_left = self.work_left.checked_sub(cost.work).ok_or(Stop::Work)?;
        let words_left = self.words_left.checked_sub(cost.words).ok_or(Stop::Memory)?;
        self.work_left = work_left;
        self.words_left = words_left;
        Ok(())
    }
}

/// Passes every charge on to another meter, adding up the work it accepts and keeping the strongest refusal: the
/// record of one step's effort.
pub(crate) struct Counted<'a> {
    inner: &'a mut dyn Meter,
    /// Work units accepted, saturating.
    pub(crate) work: u64,
    /// The strongest refusal so far.
    pub(crate) stop: Option<Stop>,
}

impl<'a> Counted<'a> {
    /// A record of nothing yet, in front of `inner`.
    pub(crate) fn new(inner: &'a mut dyn Meter) -> Counted<'a> {
        Counted {
            inner,
            work: 0,
            stop: None,
        }
    }
}

impl Meter for Counted<'_> {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        let result = self.inner.charge(cost);
        match result {
            Ok(()) => self.work = self.work.saturating_add(cost.work),
            Err(stop) => self.stop = self.stop.max(Some(stop)),
        }
        result
    }
}

/// The cost of `count` 64-bit modular multiplications.
pub fn mulmod64_cost(count: u64) -> Cost {
    Cost { work: count, words: 1 }
}

/// The cost of `count` 128-bit modular multiplications, saturating.
pub fn mulmod128_cost(count: u64) -> Cost {
    Cost {
        work: count.saturating_mul(4),
        words: 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn budget_stops_without_charging() {
        let mut budget = Budget {
            work_left: 5,
            words_left: 10,
        };
        assert_eq!(budget.charge(Cost { work: 6, words: 1 }), Err(Stop::Work));
        assert_eq!((budget.work_left, budget.words_left), (5, 10));
        assert_eq!(budget.charge(Cost { work: 5, words: 1 }), Ok(()));
        assert_eq!((budget.work_left, budget.words_left), (0, 9));
    }

    #[test]
    fn budget_stops_on_memory_without_charging() {
        let mut budget = Budget {
            work_left: 5,
            words_left: 1,
        };
        assert_eq!(budget.charge(Cost { work: 1, words: 2 }), Err(Stop::Memory));
        assert_eq!((budget.work_left, budget.words_left), (5, 1));
    }

    #[test]
    fn counting_sums() {
        let mut meter = Counting::default();
        assert_eq!(meter.charge(mulmod64_cost(3)), Ok(()));
        assert_eq!(meter.charge(mulmod128_cost(2)), Ok(()));
        assert_eq!((meter.work, meter.words), (11, 3));
        assert_eq!(
            meter.charge(Cost {
                work: u64::MAX,
                words: u64::MAX
            }),
            Ok(())
        );
        assert_eq!((meter.work, meter.words), (u64::MAX, u64::MAX));
        assert_eq!(Unmetered.charge(mulmod64_cost(u64::MAX)), Ok(()));
    }

    #[test]
    fn costs_saturate() {
        assert_eq!(mulmod64_cost(7), Cost { work: 7, words: 1 });
        assert_eq!(mulmod128_cost(7), Cost { work: 28, words: 2 });
        assert_eq!(mulmod128_cost(u64::MAX).work, u64::MAX);
    }
}
