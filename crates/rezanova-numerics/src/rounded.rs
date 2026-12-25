// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Rounded numbers without an error bound (gate N2; `docs/architecture/numerics/n2-spec.md` §6).
//!
//! **Each operation is the exact result rounded once,** to the nearest number of p bits. What adds up over many
//! operations is not known, so whoever uses a [`Rounded`] checks the final result in another way. For a proved bound
//! use [`Ball`](crate::Ball). The two never mix by themselves: [`Rounded::value`] gives the exact number behind it.

use core::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::cost::{self, Cost};
use crate::dyadic::{Dyadic, MAX_BITS, shortest};
use crate::meter::{Meter, Refusal};
use crate::round::{self, Exact, Way};

/// A rounded number. Its error is not known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rounded {
    value: Dyadic,
}

/// To the nearest number of `precision` bits.
pub(crate) fn nearest(x: &Exact, precision: u64) -> Rounded {
    Rounded {
        value: round::round(&x.mant, x.exp, precision, Way::Near).0,
    }
}

/// The cost of a fraction of two integers, rounded once. The integers lose their trailing zeros first, so the figure is
/// an upper one.
///
/// # Errors
/// `Range`: the precision or a length. `ZeroDivisor` for `den` = 0.
pub(crate) fn ratio_cost(num: &BigInt, den: &BigInt, precision: u64) -> Result<Cost, Refusal> {
    let (m, n) = (num.bit_len(), den.bit_len());
    if !round::is_precision(precision) || m > MAX_BITS || n > MAX_BITS {
        return Err(Refusal::Range);
    }
    if n == 0 {
        return Err(Refusal::ZeroDivisor);
    }
    let long = m + round::quotient_shift(m, n, precision);
    if long > MAX_BITS {
        return Err(Refusal::Range);
    }
    Ok(cost::plus(cost::exact_division(long, n), cost::rounding(precision + 3)))
}

/// A number that rounds like `num / den`; `den` is not 0.
pub(crate) fn ratio(num: &BigInt, den: &BigInt, precision: u64) -> Exact {
    round::quotient(&shortest(num.clone(), 0), &shortest(den.clone(), 0), precision)
}

impl Rounded {
    /// Zero.
    pub const ZERO: Rounded = Rounded { value: Dyadic::ZERO };
    /// One.
    pub const ONE: Rounded = Rounded { value: Dyadic::ONE };

    /// The exact number that this one is.
    pub fn value(&self) -> &Dyadic {
        &self.value
    }

    /// The cost of [`new`](Self::new).
    ///
    /// # Errors
    /// `Range`: the precision, or the exponent is too near the limit.
    pub fn new_cost(x: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
        round::round_cost(x, precision)
    }

    /// The nearest number of `precision` bits.
    ///
    /// # Errors
    /// See [`new_cost`](Self::new_cost), and the meter's refusals.
    pub fn new<M: Meter + ?Sized>(x: &Dyadic, precision: u64, budget: &mut M) -> Result<Rounded, Refusal> {
        budget.charge(Rounded::new_cost(x, precision)?)?;
        Ok(Rounded {
            value: round::round(x.mantissa(), x.exponent(), precision, Way::Near).0,
        })
    }

    /// The cost of [`from_ratio`](Self::from_ratio).
    ///
    /// # Errors
    /// `Range`: the precision or a length. `ZeroDivisor` for `den` = 0.
    pub fn from_ratio_cost(num: &BigInt, den: &BigInt, precision: u64) -> Result<Cost, Refusal> {
        ratio_cost(num, den, precision)
    }

    /// `num / den`, rounded once.
    ///
    /// # Errors
    /// See [`from_ratio_cost`](Self::from_ratio_cost), and the meter's refusals.
    pub fn from_ratio<M: Meter + ?Sized>(
        num: &BigInt,
        den: &BigInt,
        precision: u64,
        budget: &mut M,
    ) -> Result<Rounded, Refusal> {
        budget.charge(Rounded::from_ratio_cost(num, den, precision)?)?;
        Ok(nearest(&ratio(num, den, precision), precision))
    }

    /// The cost of [`add`](Self::add) and [`sub`](Self::sub).
    ///
    /// # Errors
    /// `Range`: the precision, the length of the sum or an exponent.
    pub fn add_cost(&self, other: &Rounded, precision: u64) -> Result<Cost, Refusal> {
        round::sum_cost(&self.value, &other.value, precision)
    }

    /// `self + other`, rounded once.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn add<M: Meter + ?Sized>(&self, other: &Rounded, precision: u64, budget: &mut M) -> Result<Rounded, Refusal> {
        budget.charge(self.add_cost(other, precision)?)?;
        Ok(nearest(
            &round::sum(&self.value, &other.value, false, precision),
            precision,
        ))
    }

    /// `self − other`, rounded once.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn sub<M: Meter + ?Sized>(&self, other: &Rounded, precision: u64, budget: &mut M) -> Result<Rounded, Refusal> {
        budget.charge(self.add_cost(other, precision)?)?;
        Ok(nearest(
            &round::sum(&self.value, &other.value, true, precision),
            precision,
        ))
    }

    /// The cost of [`mul`](Self::mul).
    ///
    /// # Errors
    /// `Range`: the precision, the length of the product or an exponent.
    pub fn mul_cost(&self, other: &Rounded, precision: u64) -> Result<Cost, Refusal> {
        round::product_cost(&self.value, &other.value, precision)
    }

    /// `self · other`, rounded once.
    ///
    /// # Errors
    /// See [`mul_cost`](Self::mul_cost), and the meter's refusals.
    pub fn mul<M: Meter + ?Sized>(&self, other: &Rounded, precision: u64, budget: &mut M) -> Result<Rounded, Refusal> {
        budget.charge(self.mul_cost(other, precision)?)?;
        Ok(nearest(&round::product(&self.value, &other.value), precision))
    }

    /// The cost of [`div`](Self::div).
    ///
    /// # Errors
    /// `Range`: the precision, a length or an exponent. `ZeroDivisor` for `other` = 0.
    pub fn div_cost(&self, other: &Rounded, precision: u64) -> Result<Cost, Refusal> {
        round::quotient_cost(&self.value, &other.value, precision)
    }

    /// `self / other`, rounded once.
    ///
    /// # Errors
    /// See [`div_cost`](Self::div_cost), and the meter's refusals.
    pub fn div<M: Meter + ?Sized>(&self, other: &Rounded, precision: u64, budget: &mut M) -> Result<Rounded, Refusal> {
        budget.charge(self.div_cost(other, precision)?)?;
        Ok(nearest(
            &round::quotient(&self.value, &other.value, precision),
            precision,
        ))
    }

    /// The cost of [`mul_pow2`](Self::mul_pow2).
    ///
    /// # Errors
    /// `Range` when the exponent gets out of range.
    pub fn mul_pow2_cost(&self, k: i64) -> Result<Cost, Refusal> {
        self.value.mul_pow2_cost(k)
    }

    /// `self · 2^k`, exactly.
    ///
    /// # Errors
    /// See [`mul_pow2_cost`](Self::mul_pow2_cost), and the meter's refusals.
    pub fn mul_pow2<M: Meter + ?Sized>(&self, k: i64, budget: &mut M) -> Result<Rounded, Refusal> {
        match self.value.mul_pow2(k, budget) {
            Ok(value) => Ok(Rounded { value }),
            Err(refusal) => Err(refusal),
        }
    }

    /// The cost of [`compare`](Self::compare), which is never out of range.
    pub fn compare_cost(&self, other: &Rounded) -> Cost {
        self.value.compare_cost(&other.value)
    }

    /// Which of the two numbers is larger. It compares the rounded numbers, not the ones they stand for.
    ///
    /// # Errors
    /// The meter's refusals only.
    pub fn compare<M: Meter + ?Sized>(&self, other: &Rounded, budget: &mut M) -> Result<Ordering, Refusal> {
        self.value.compare(&other.value, budget)
    }

    /// The cost of [`nearest_integer`](Self::nearest_integer).
    ///
    /// # Errors
    /// `Range` when the integer would be too long.
    pub fn nearest_integer_cost(&self) -> Result<Cost, Refusal> {
        let (bits, exp) = (self.value.mantissa().bit_len(), self.value.exponent());
        if exp <= 0 {
            return Ok(cost::sum(bits));
        }
        let exp = exp as u64;
        if exp > MAX_BITS || bits + exp > MAX_BITS {
            return Err(Refusal::Range);
        }
        Ok(cost::sum(bits + exp))
    }

    /// The nearest integer; of two equally near ones the even one.
    ///
    /// # Errors
    /// See [`nearest_integer_cost`](Self::nearest_integer_cost), and the meter's refusals.
    pub fn nearest_integer<M: Meter + ?Sized>(&self, budget: &mut M) -> Result<BigInt, Refusal> {
        budget.charge(self.nearest_integer_cost()?)?;
        let (mant, exp) = (self.value.mantissa(), self.value.exponent());
        if exp >= 0 {
            return Ok(mant.shl(exp as u64));
        }
        // Below a half, 0 is the nearest.
        if self.value.top() < 0 {
            return Ok(BigInt::ZERO);
        }
        Ok(round::to_integer(mant, -exp as u64))
    }

    /// ⌊log₂ of the absolute value⌋; `None` for zero.
    pub fn floor_log2_abs(&self) -> Option<i64> {
        self.value.floor_log2_abs()
    }
}
