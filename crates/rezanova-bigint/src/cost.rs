// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The size-based cost model for deterministic work budgets.
//!
//! Each figure depends only on the operands' bit lengths, measured in 64-bit words (`w(x) = max(1, ⌈bits/64⌉)`),
//! so 32-bit WebAssembly and 64-bit native builds charge exactly the same amounts and stop at the same point. The
//! figures estimate effort; they are never a count of the crate's internal digit steps, and changing an internal
//! algorithm or threshold does not change them. Callers charge a figure *before* running the operation, so an
//! operation that would exceed the budget is never started. All arithmetic saturates at `u64::MAX`.

use crate::repr::BigInt;

/// The model's version; any change to a formula raises it.
pub const MODEL_VERSION: u32 = 1;

/// Work units and the result's size in 64-bit words (the memory to charge).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cost {
    /// Effort, in word-operation units.
    pub work: u64,
    /// Size of the result(s), in 64-bit words.
    pub words: u64,
}

/// The size of a value in 64-bit words, at least 1.
pub fn words(x: &BigInt) -> u64 {
    words_of_bits(x.bit_len())
}

fn words_of_bits(bits: u64) -> u64 {
    bits.div_ceil(64).max(1)
}

fn log2_ceil(x: u64) -> u64 {
    u64::from(64 - x.saturating_sub(1).leading_zeros()).max(1)
}

/// `a + b` or `a − b`.
pub fn add(a: &BigInt, b: &BigInt) -> Cost {
    let n = words(a).max(words(b));
    Cost {
        work: n,
        words: n.saturating_add(1),
    }
}

/// `a · b` (also squaring).
pub fn mul(a: &BigInt, b: &BigInt) -> Cost {
    let (wa, wb) = (words(a), words(b));
    Cost {
        work: wa.saturating_mul(wb),
        words: wa.saturating_add(wb),
    }
}

/// Any division mode, exact division, or a remainder.
pub fn div_rem(a: &BigInt, b: &BigInt) -> Cost {
    let (wa, wb) = (words(a), words(b));
    let q = wa.saturating_sub(wb).saturating_add(1);
    Cost {
        work: q.saturating_mul(wb),
        words: wa.saturating_add(2),
    }
}

/// A remainder by a single word.
pub fn rem_word(a: &BigInt) -> Cost {
    Cost {
        work: words(a),
        words: 1,
    }
}

/// `gcd(a, b)`.
pub fn gcd(a: &BigInt, b: &BigInt) -> Cost {
    let n = words(a).max(words(b));
    Cost {
        work: n.saturating_mul(n),
        words: words(a).min(words(b)),
    }
}

/// `ext_gcd(a, b)` or a modular inverse modulo `b`.
pub fn ext_gcd(a: &BigInt, b: &BigInt) -> Cost {
    let n = words(a).max(words(b));
    Cost {
        work: n.saturating_mul(n).saturating_mul(3),
        words: words(a).saturating_add(words(b)).saturating_mul(2),
    }
}

/// `base^e`: the result has at most `e·bits(base)` bits.
pub fn pow(base: &BigInt, e: u64) -> Cost {
    let r = words_of_bits(base.bit_len().saturating_mul(e));
    Cost {
        work: r.saturating_mul(r),
        words: r,
    }
}

/// `a · 2^k` or `⌊a / 2^k⌋`. For `a.low_bits(k)` with a negative `a`, take `shift(&BigInt::ONE, k)`: its result has `k` bits.
pub fn shift(a: &BigInt, k: u64) -> Cost {
    let n = words(a).saturating_add(k / 64);
    Cost {
        work: n,
        words: n.saturating_add(1),
    }
}

/// `⌊n^(1/k)⌋` (including `k = 2`): Newton steps, each a power and a division.
pub fn nth_root(n: &BigInt, k: u64) -> Cost {
    let w = words(n);
    let steps = log2_ceil(n.bit_len().max(2)).saturating_add(1);
    let per_step = w.saturating_mul(w).saturating_mul(2);
    Cost {
        work: per_step.saturating_mul(steps),
        words: words_of_bits(n.bit_len() / k.max(1)).saturating_add(w),
    }
}

/// `perfect_power(n)`: roots for the prime exponents up to the bit length.
pub fn perfect_power(n: &BigInt) -> Cost {
    let root = nth_root(n, 2);
    let rounds = log2_ceil(n.bit_len().max(2));
    Cost {
        work: root.work.saturating_mul(rounds).saturating_mul(rounds),
        words: root.words,
    }
}

/// `base^e mod m`.
pub fn mod_pow(e: &BigInt, m: &BigInt) -> Cost {
    let w = words(m);
    let steps = e.bit_len().saturating_mul(2).saturating_add(1);
    Cost {
        work: steps.saturating_mul(w.saturating_mul(w)),
        words: w.saturating_mul(4),
    }
}

/// Printing in decimal.
pub fn to_decimal(a: &BigInt) -> Cost {
    let w = words(a);
    Cost {
        work: w.saturating_mul(w),
        words: w.saturating_mul(3),
    }
}

/// Parsing `digits` decimal digits.
pub fn from_decimal(digits: u64) -> Cost {
    // log2(10) < 3.33 bits per digit.
    let w = words_of_bits(digits.saturating_mul(333) / 100 + 1);
    Cost {
        work: w.saturating_mul(w),
        words: w,
    }
}

/// `lcm(a, b)`: a gcd, a division and a product.
pub fn lcm(a: &BigInt, b: &BigInt) -> Cost {
    let (wa, wb) = (words(a), words(b));
    Cost {
        work: gcd(a, b)
            .work
            .saturating_add(wa.saturating_mul(wa))
            .saturating_add(wa.saturating_mul(wb)),
        words: wa.saturating_add(wb),
    }
}

/// `a & b`, `a | b`, `a ^ b`, and `!a` with `b = a`.
pub fn bitwise(a: &BigInt, b: &BigInt) -> Cost {
    add(a, b)
}

/// `a ± b · 2^k` in the memory of `a`; also setting bit `k`, with `b = 1`. The number may keep twice as much memory after it
/// has grown, until `shrink_to_fit`.
pub fn add_shl(a: &BigInt, b: &BigInt, k: u64) -> Cost {
    let n = words(a).max(words(b).saturating_add(k / 64).saturating_add(1));
    Cost {
        work: n,
        words: n.saturating_add(1),
    }
}

/// Printing in a base from 2 to 36; for base 10 `to_decimal` has a figure of its own.
pub fn to_radix(a: &BigInt, radix: u32) -> Cost {
    let w = words(a);
    // At most this many digits, a byte each.
    let digits = a.bit_len() / u64::from(radix.clamp(2, 36).ilog2()) + 1;
    let text = digits.div_ceil(8);
    Cost {
        work: if radix.is_power_of_two() {
            text
        } else {
            w.saturating_mul(w)
        },
        words: text.saturating_add(w),
    }
}

/// Parsing `digits` digits in a base from 2 to 36; for base 10 `from_decimal` has a figure of its own.
pub fn from_radix(digits: u64, radix: u32) -> Cost {
    // The bits of a digit, rounded up.
    let bits = u64::from(radix.clamp(2, 36).next_power_of_two().ilog2());
    let w = words_of_bits(digits.saturating_mul(bits));
    Cost {
        work: if radix.is_power_of_two() {
            w
        } else {
            w.saturating_mul(w)
        },
        words: w,
    }
}

/// One draw of a random number of `bits` bits. `random_below` draws less than twice on average.
pub fn random(bits: u64) -> Cost {
    let w = words_of_bits(bits);
    Cost { work: w, words: w }
}

/// Bringing `a` into Montgomery form modulo `m` (`MontgomeryCtx::enter`): a product, and a division first when `a` is
/// not below `m` in size.
pub fn residue_enter(a: &BigInt, m: &BigInt) -> Cost {
    let product = residue_mul(m);
    if a.bit_len() < m.bit_len() {
        return product;
    }
    Cost {
        work: product.work.saturating_add(div_rem(a, m).work),
        words: product.words,
    }
}

/// Bringing a residue modulo `m` out of the form (`MontgomeryCtx::leave`), and the constants 0, 1 and −1.
pub fn residue_leave(m: &BigInt) -> Cost {
    residue_mul(m)
}

/// A product or a square of two residues modulo `m`: the product and its reduction, `2·w(m)²`.
pub fn residue_mul(m: &BigInt) -> Cost {
    let w = words(m);
    Cost {
        work: w.saturating_mul(w).saturating_mul(2),
        words: w,
    }
}

/// Adding, subtracting, negating, doubling or halving residues modulo `m`, and comparing them.
pub fn residue_add(m: &BigInt) -> Cost {
    let w = words(m);
    Cost { work: w, words: w }
}

/// A residue modulo `m` times a word `k`: one pass for `|k| < 2^32`, four for a larger one.
pub fn residue_mul_small(m: &BigInt, k: i64) -> Cost {
    let w = words(m);
    let passes = if k.unsigned_abs() >> 32 == 0 { 1 } else { 4 };
    Cost {
        work: w.saturating_mul(passes),
        words: w,
    }
}

/// `2^e` modulo `m` (`MontgomeryCtx::pow2`): a square and a doubling for each bit of `e`. A power of another base is
/// charged by [`mod_pow`].
pub fn residue_pow2(e: &BigInt, m: &BigInt) -> Cost {
    let step = residue_mul(m).work.saturating_add(words(m));
    Cost {
        work: e.bit_len().saturating_mul(step),
        words: words(m),
    }
}

/// The inverse of a residue modulo `m` (`MontgomeryCtx::invert`): an extended GCD, and the way out of and back into the
/// form.
pub fn residue_invert(m: &BigInt) -> Cost {
    let gcd = ext_gcd(m, m);
    Cost {
        work: gcd.work.saturating_add(residue_mul(m).work.saturating_mul(2)),
        words: gcd.words,
    }
}

/// Conversion to or from `f64`.
pub fn float(a: &BigInt) -> Cost {
    Cost {
        work: words(a),
        words: 1,
    }
}

/// A comparison.
pub fn cmp(a: &BigInt, b: &BigInt) -> Cost {
    Cost {
        work: words(a).min(words(b)),
        words: 0,
    }
}

/// Why a [`Meter`] refused a charge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stop {
    /// The work left does not cover the step.
    Work,
    /// The memory left does not cover the step.
    Memory,
}

/// Takes each charge before the step it pays for, so a refused step never starts.
pub trait Meter {
    /// Accepts the cost, or refuses it: then the caller must not run the step, and nothing was taken. After a refusal a
    /// meter may refuse every later charge too, whatever it costs.
    ///
    /// # Errors
    /// The amount that is short.
    fn charge(&mut self, cost: Cost) -> Result<(), Stop>;
}

impl<M: Meter + ?Sized> Meter for &mut M {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        (**self).charge(cost)
    }
}

/// A meter that accepts every charge and records nothing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unmetered;

impl Meter for Unmetered {
    fn charge(&mut self, _cost: Cost) -> Result<(), Stop> {
        Ok(())
    }
}

/// A meter that accepts every charge and adds it up. A total stops at `u64::MAX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Counting {
    /// The work charged so far.
    pub work: u64,
    /// The words charged so far.
    pub words: u64,
}

impl Meter for Counting {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        self.work = self.work.saturating_add(cost.work);
        self.words = self.words.saturating_add(cost.words);
        Ok(())
    }
}

/// A meter that accepts charges while both amounts cover them. When both are short, the refusal names the work.
#[derive(Clone, Copy, Debug)]
pub struct Budget {
    /// The work still available.
    pub work_left: u64,
    /// The words still available.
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

#[cfg(test)]
mod tests {
    use super::*;

    const fn cost(work: u64, words: u64) -> Cost {
        Cost { work, words }
    }

    #[test]
    fn a_budget_takes_a_charge_whole_or_not_at_all() {
        let mut budget = Budget {
            work_left: 5,
            words_left: 10,
        };
        assert_eq!(budget.charge(cost(6, 1)), Err(Stop::Work));
        assert_eq!(budget.charge(cost(1, 11)), Err(Stop::Memory));
        assert_eq!(
            budget.charge(cost(6, 11)),
            Err(Stop::Work),
            "short of both: the work is named"
        );
        assert_eq!((budget.work_left, budget.words_left), (5, 10));
        assert_eq!(budget.charge(cost(5, 1)), Ok(()));
        assert_eq!((budget.work_left, budget.words_left), (0, 9));
        assert_eq!(budget.charge(cost(0, 9)), Ok(()));
        assert_eq!(budget.charge(cost(0, 0)), Ok(()));
    }

    #[test]
    fn counting_adds_up_and_stops_at_the_top() {
        let mut meter = Counting::default();
        assert_eq!(meter.charge(cost(3, 1)), Ok(()));
        assert_eq!(meter.charge(cost(8, 2)), Ok(()));
        assert_eq!((meter.work, meter.words), (11, 3));
        assert_eq!(meter.charge(cost(u64::MAX, u64::MAX)), Ok(()));
        assert_eq!((meter.work, meter.words), (u64::MAX, u64::MAX));
        assert_eq!(Unmetered.charge(cost(u64::MAX, u64::MAX)), Ok(()));
    }

    /// A function can pass its caller's meter on, by reference or as a trait object.
    #[test]
    fn a_borrowed_meter_is_a_meter() {
        fn twice(mut meter: impl Meter) -> Result<(), Stop> {
            meter.charge(cost(2, 1))?;
            meter.charge(cost(2, 1))
        }
        let mut counting = Counting::default();
        twice(&mut counting).unwrap();
        let object: &mut dyn Meter = &mut counting;
        twice(object).unwrap();
        assert_eq!((counting.work, counting.words), (8, 4));
        let mut short = Budget {
            work_left: 3,
            words_left: 9,
        };
        assert_eq!(twice(&mut short), Err(Stop::Work));
        assert_eq!(
            (short.work_left, short.words_left),
            (1, 8),
            "the first step was paid for"
        );
    }
}
