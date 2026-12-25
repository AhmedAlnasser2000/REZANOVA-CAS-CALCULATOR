// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter callers pass in, in `rezanova-bigint`'s cost units.
//!
//! One 64-bit modular multiplication is 1 work unit and one 128-bit modular multiplication is 4. Big-number steps are
//! built from `rezanova-bigint`'s own figures, which depend only on bit lengths, so they are the same at both digit
//! sizes. Work is charged before the step it pays for runs, so a refused step never starts.

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::{self, Cost};

/// The version of this crate's table of word-operation costs; any change to it raises the version.
pub const COST_MODEL_VERSION: u32 = 2;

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

/// The cost of one modular multiplication modulo `n`: two of bigint's `mul` figures, for the product and the
/// Montgomery reduction, saturating.
pub fn modmul_cost(n: &BigInt) -> Cost {
    let product = cost::mul(n, n);
    Cost {
        work: product.work.saturating_mul(2),
        words: product.words.saturating_mul(2),
    }
}

/// The cost of `count` modular multiplications modulo `n` run as one chain: [`modmul_cost`]'s work for each,
/// saturating, and its words once, since a chain holds one working set however long it is.
pub fn modmul_chain_cost(n: &BigInt, count: u64) -> Cost {
    let one = modmul_cost(n);
    Cost {
        work: count.saturating_mul(one.work),
        words: one.words,
    }
}

/// The cost of the Jacobi symbol (a/n): the figure of a gcd.
pub fn jacobi_cost(a: &BigInt, n: &BigInt) -> Cost {
    cost::gcd(a, n)
}

/// The cost of `⌊√n⌋`.
pub fn isqrt_cost(n: &BigInt) -> Cost {
    cost::nth_root(n, 2)
}

/// The cost of dividing `n` by `count` single-word primes, saturating.
pub(crate) fn trial_cost(n: &BigInt, count: u64) -> Cost {
    let one = cost::rem_word(n);
    Cost {
        work: count.saturating_mul(one.work),
        words: one.words,
    }
}

/// The cost of `base^e mod n`.
pub fn modpow_cost(e: &BigInt, n: &BigInt) -> Cost {
    cost::mod_pow(e, n)
}

/// The cost of `gcd(a, b)`.
pub fn gcd_cost(a: &BigInt, b: &BigInt) -> Cost {
    cost::gcd(a, b)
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

    #[test]
    fn big_costs_follow_bigint() {
        // N = 10^299 + 153 has 994 bits, so 16 words of 64 bits, whatever the digit size.
        let n = &BigInt::from(10u64).pow(299) + &BigInt::from(153u64);
        let e = &n - &BigInt::from(1u64);
        assert_eq!(n.bit_len(), 994);

        let product = cost::mul(&n, &n);
        let twice = Cost {
            work: 2 * product.work,
            words: 2 * product.words,
        };
        assert_eq!(modmul_cost(&n), twice);
        assert_eq!(modpow_cost(&e, &n), cost::mod_pow(&e, &n));
        assert_eq!(gcd_cost(&e, &n), cost::gcd(&e, &n));

        // The same literal figures on 32- and 64-bit digits.
        assert_eq!(modmul_cost(&n), Cost { work: 512, words: 64 });
        assert_eq!(
            modpow_cost(&e, &n),
            Cost {
                work: 509_184,
                words: 64
            }
        );
        assert_eq!(gcd_cost(&e, &n), Cost { work: 256, words: 16 });

        // Sizes, never values: another number of the same bit length costs the same.
        let other = &n + &BigInt::from(2u64);
        assert_eq!(modmul_cost(&other), modmul_cost(&n));
        assert_eq!(modpow_cost(&e, &other), modpow_cost(&e, &n));
        assert_eq!(gcd_cost(&e, &other), gcd_cost(&e, &n));
    }

    #[test]
    fn chain_jacobi_and_root_costs() {
        // 994 bits, 16 words: as in `big_costs_follow_bigint`.
        let n = &BigInt::from(10u64).pow(299) + &BigInt::from(153u64);
        assert_eq!(modmul_chain_cost(&n, 1), modmul_cost(&n));
        assert_eq!(
            modmul_chain_cost(&n, 3000),
            Cost {
                work: 1_536_000,
                words: 64
            }
        );
        assert_eq!(modmul_chain_cost(&n, 0), Cost { work: 0, words: 64 });
        assert_eq!(modmul_chain_cost(&n, u64::MAX).work, u64::MAX);
        assert_eq!(jacobi_cost(&BigInt::from(-7), &n), Cost { work: 256, words: 1 });
        assert_eq!(isqrt_cost(&n), cost::nth_root(&n, 2));
        assert_eq!(trial_cost(&n, 171), Cost { work: 2736, words: 1 });
    }

    #[test]
    fn cost_model_version_is_2() {
        assert_eq!(COST_MODEL_VERSION, 2);
    }
}
