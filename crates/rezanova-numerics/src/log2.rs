// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Bounds of the binary logarithm of a ball's size, by repeated squaring (`docs/architecture/numerics/n2-spec.md` §4).

use rezanova_bigint::BigInt;

use crate::ball::Ball;
use crate::cost::{self, Cost};
use crate::dyadic::{Dyadic, shortest};
use crate::meter::{Meter, Refusal};
use crate::round::{self, Exact, Way};

/// The most places after the binary point.
const MAX_PLACES: u64 = 1024;

/// log₂ of the size of a number that is not 0, not above it (`Down`) or not below it (`Up`), and at most 2^−places away:
/// a multiple of 2^−(places + 1).
fn log2(x: &Exact, places: u64, way: Way) -> Dyadic {
    let precision = places + 6;
    let mut z = round::round(&x.mant, x.exp, precision, way).0;
    // The number is z · 2^−shift, from 1 to below 2. Squaring it doubles its logarithm: a square of at least 2 is the next
    // binary digit 1.
    let mut shift = z.top() - 1;
    let mut digits = BigInt::from(shift);
    let mut i = 0;
    while i <= places {
        let square = z.mantissa() * z.mantissa();
        z = round::round(&square, 2 * (z.exponent() - shift), precision, way).0;
        shift = if z.top() >= 2 { 1 } else { 0 };
        digits = &digits.shl(1) + &BigInt::from(shift);
        i += 1;
    }
    let digits = match way {
        Way::Up => &digits + &BigInt::ONE,
        _ => digits,
    };
    shortest(digits, -(places as i64) - 1)
}

impl Ball {
    /// The cost of [`log2_low`](Self::log2_low) and [`log2_high`](Self::log2_high).
    ///
    /// # Errors
    /// `Range`: `places` outside 1 to 1,024, or an exponent.
    pub fn log2_cost(&self, places: u64) -> Result<Cost, Refusal> {
        if places == 0 || places > MAX_PLACES {
            return Err(Refusal::Range);
        }
        let first = round::sum_cost(self.mid(), &self.rad().to_dyadic(), places + 6)?;
        let square = cost::product(places + 6, places + 6);
        let (short, result) = (cost::words_of_bits(places + 6), cost::words_of_bits(places + 65));
        let steps = places + 1;
        Ok(cost::plus(
            cost::plus(first, cost::fixed()),
            Cost {
                work: steps * (square.work + 3 * short + result),
                words: steps * (4 * short + 2 * result),
            },
        ))
    }

    /// A number that is not above log₂|u| for any u in the ball, and at most 2^−`places` below the least of them; `None`
    /// when the ball contains 0.
    ///
    /// # Errors
    /// See [`log2_cost`](Self::log2_cost), and the meter's refusals.
    pub fn log2_low<M: Meter + ?Sized>(&self, places: u64, budget: &mut M) -> Result<Option<Dyadic>, Refusal> {
        budget.charge(self.log2_cost(places)?)?;
        if self.sign().is_none() || self.mid().is_zero() {
            return Ok(None);
        }
        let least = round::sum(self.mid(), &self.rad().to_dyadic(), self.mid().signum() > 0, places + 6);
        Ok(Some(log2(&least, places, Way::Down)))
    }

    /// A number that is not below log₂|u| for any u in the ball, and at most 2^−`places` above the greatest of them; `None`
    /// only for the exact 0.
    ///
    /// # Errors
    /// See [`log2_cost`](Self::log2_cost), and the meter's refusals.
    pub fn log2_high<M: Meter + ?Sized>(&self, places: u64, budget: &mut M) -> Result<Option<Dyadic>, Refusal> {
        budget.charge(self.log2_cost(places)?)?;
        if self.mid().is_zero() && self.is_exact() {
            return Ok(None);
        }
        let most = round::sum(self.mid(), &self.rad().to_dyadic(), self.mid().signum() < 0, places + 6);
        Ok(Some(log2(&most, places, Way::Up)))
    }
}
