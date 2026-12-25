// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Balls: a middle and a radius (gate N2; `docs/architecture/numerics/n2-spec.md` §4).
//!
//! **The exact value always lies inside.** For every number u in the ball x and every v in the ball y, u + v lies in
//! `x.add(y)`, and the same for the other operations. The middle is the exact result of the middles, rounded once; the
//! radius covers what the operands' radii allow and what the rounding lost.
//!
//! Sign and comparison answer only when the balls decide it; `None` means "not known at this precision".

use core::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::cost::{self, Cost};
use crate::dyadic::{Dyadic, EXP_LIMIT, shortest};
use crate::meter::{Meter, Refusal};
use crate::radius::{self, Radius};
use crate::round::{self, Exact, Way, in_range};
use crate::rounded::{ratio, ratio_cost};

/// The precision of a sum that only its first 30 bits matter of.
const SHORT: u64 = 30;

/// All numbers at most a radius away from a middle.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ball {
    mid: Dyadic,
    rad: Radius,
}

/// The ball around a number, rounded to `precision` bits, with the radius `inherited` from the operands.
pub(crate) fn around(x: &Exact, inherited: Radius, precision: u64) -> Ball {
    let (mid, exact) = round::round(&x.mant, x.exp, precision, Way::Near);
    Ball {
        mid,
        rad: inherited.add_up(radius::error(round::top(x), precision, exact)),
    }
}

/// Whether the size of a number is larger than a radius.
fn exceeds(mant: &BigInt, exp: i64, rad: Radius) -> bool {
    let (below, exact) = radius::size(mant, exp, false);
    match below.compare(&rad) {
        Ordering::Greater => true,
        Ordering::Equal => !exact,
        Ordering::Less => false,
    }
}

/// Whether a radius is 0 or far enough from the limit, when its exponent moves by `shift`.
fn radius_fits(rad: Radius, shift: i64) -> bool {
    if rad.is_zero() {
        true
    } else {
        in_range(rad.exponent() + shift)
    }
}

/// Whether the product of a number and a radius is 0 or far enough from the limit.
fn part_fits(x: &Dyadic, rad: Radius) -> bool {
    if x.is_zero() {
        true
    } else {
        radius_fits(rad, x.exponent())
    }
}

/// Whether the product of two radii is 0 or far enough from the limit.
fn radii_fit(a: Radius, b: Radius) -> bool {
    if a.is_zero() {
        true
    } else {
        radius_fits(b, a.exponent())
    }
}

/// The lower of two exponents.
fn lower(a: i64, b: i64) -> i64 {
    if a <= b { a } else { b }
}

impl Ball {
    /// The number 0, exactly.
    pub const ZERO: Ball = Ball {
        mid: Dyadic::ZERO,
        rad: Radius::ZERO,
    };

    /// All numbers at most `rad` away from `mid`.
    pub fn new(mid: Dyadic, rad: Radius) -> Ball {
        Ball { mid, rad }
    }

    /// One number, exactly.
    pub fn exact(mid: Dyadic) -> Ball {
        Ball { mid, rad: Radius::ZERO }
    }

    /// The middle.
    pub fn mid(&self) -> &Dyadic {
        &self.mid
    }

    /// The radius.
    pub fn rad(&self) -> Radius {
        self.rad
    }

    /// Whether the ball is one single number.
    pub fn is_exact(&self) -> bool {
        self.rad.is_zero()
    }

    /// The cost of [`from_ratio`](Self::from_ratio).
    ///
    /// # Errors
    /// `Range`: the precision or a length. `ZeroDivisor` for `den` = 0.
    pub fn from_ratio_cost(num: &BigInt, den: &BigInt, precision: u64) -> Result<Cost, Refusal> {
        Ok(cost::plus(ratio_cost(num, den, precision)?, cost::fixed()))
    }

    /// A ball that contains `num / den`.
    ///
    /// # Errors
    /// See [`from_ratio_cost`](Self::from_ratio_cost), and the meter's refusals.
    pub fn from_ratio<M: Meter + ?Sized>(
        num: &BigInt,
        den: &BigInt,
        precision: u64,
        budget: &mut M,
    ) -> Result<Ball, Refusal> {
        budget.charge(Ball::from_ratio_cost(num, den, precision)?)?;
        Ok(around(&ratio(num, den, precision), Radius::ZERO, precision))
    }

    /// The cost of [`from_ends`](Self::from_ends).
    ///
    /// # Errors
    /// `Range`: the precision, a length or an exponent.
    pub fn from_ends_cost(low: &Dyadic, high: &Dyadic, precision: u64) -> Result<Cost, Refusal> {
        let sums = cost::plus(
            round::sum_cost(low, high, precision)?,
            round::sum_cost(low, high, SHORT)?,
        );
        Ok(cost::plus(sums, cost::fixed()))
    }

    /// A ball that contains every number from `low` to `high`; `None` when `low` is above `high`.
    ///
    /// # Errors
    /// See [`from_ends_cost`](Self::from_ends_cost), and the meter's refusals.
    pub fn from_ends<M: Meter + ?Sized>(
        low: &Dyadic,
        high: &Dyadic,
        precision: u64,
        budget: &mut M,
    ) -> Result<Option<Ball>, Refusal> {
        budget.charge(Ball::from_ends_cost(low, high, precision)?)?;
        let width = round::sum(high, low, true, SHORT);
        if width.mant.signum() < 0 {
            return Ok(None);
        }
        let half = radius::size(&width.mant, width.exp - 1, true).0;
        let both = round::sum(low, high, false, precision);
        let middle = Exact {
            mant: both.mant,
            exp: both.exp - 1,
        };
        Ok(Some(around(&middle, half, precision)))
    }

    /// The cost of [`round`](Self::round).
    ///
    /// # Errors
    /// `Range`: the precision or an exponent.
    pub fn round_cost(&self, precision: u64) -> Result<Cost, Refusal> {
        if !radius_fits(self.rad, 0) {
            return Err(Refusal::Range);
        }
        Ok(cost::plus(round::round_cost(&self.mid, precision)?, cost::fixed()))
    }

    /// A ball around this one whose middle has at most `precision` bits.
    ///
    /// # Errors
    /// See [`round_cost`](Self::round_cost), and the meter's refusals.
    pub fn round<M: Meter + ?Sized>(&self, precision: u64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.round_cost(precision)?)?;
        Ok(self.rounded(precision))
    }

    /// The work of [`round`](Self::round), when its price has not been refused.
    pub(crate) fn rounded(&self, precision: u64) -> Ball {
        around(&round::exact(&self.mid, false), self.rad, precision)
    }

    /// The cost of [`neg`](Self::neg).
    pub fn neg_cost(&self) -> Cost {
        cost::one_pass(self.mid.mantissa().bit_len())
    }

    /// `−self`, exactly.
    ///
    /// # Errors
    /// The meter's refusals only.
    pub fn neg<M: Meter + ?Sized>(&self, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.neg_cost())?;
        let minus = round::exact(&self.mid, true);
        Ok(Ball {
            mid: shortest(minus.mant, minus.exp),
            rad: self.rad,
        })
    }

    /// The cost of [`mul_pow2`](Self::mul_pow2).
    ///
    /// # Errors
    /// `Range` when the exponent of the middle, or the exponent or the top of the radius, gets out of range.
    pub fn mul_pow2_cost(&self, k: i64) -> Result<Cost, Refusal> {
        if !self.rad.is_zero() {
            // As an exact number the radius drops its zeros, up to 29 of its 30 bits.
            match self.rad.exponent().checked_add(k) {
                Some(exp) if exp > -EXP_LIMIT && exp < EXP_LIMIT - SHORT as i64 => {}
                _ => return Err(Refusal::Range),
            }
        }
        self.mid.mul_pow2_cost(k)
    }

    /// `self · 2^k`, exactly.
    ///
    /// # Errors
    /// See [`mul_pow2_cost`](Self::mul_pow2_cost), and the meter's refusals.
    pub fn mul_pow2<M: Meter + ?Sized>(&self, k: i64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.mul_pow2_cost(k)?)?;
        let mid = if self.mid.is_zero() {
            Dyadic::ZERO
        } else {
            shortest(self.mid.mantissa().clone(), self.mid.exponent() + k)
        };
        Ok(Ball {
            mid,
            rad: self.rad.mul_pow2(k),
        })
    }

    /// The cost of [`add`](Self::add) and [`sub`](Self::sub).
    ///
    /// # Errors
    /// `Range`: the precision, the length of the sum or an exponent.
    pub fn add_cost(&self, other: &Ball, precision: u64) -> Result<Cost, Refusal> {
        if !radius_fits(self.rad, 0) {
            return Err(Refusal::Range);
        }
        if !radius_fits(other.rad, 0) {
            return Err(Refusal::Range);
        }
        Ok(cost::plus(
            round::sum_cost(&self.mid, &other.mid, precision)?,
            cost::fixed(),
        ))
    }

    /// A ball that contains every u + v, for u in `self` and v in `other`.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn add<M: Meter + ?Sized>(&self, other: &Ball, precision: u64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.add_cost(other, precision)?)?;
        let middle = round::sum(&self.mid, &other.mid, false, precision);
        Ok(around(&middle, self.rad.add_up(other.rad), precision))
    }

    /// A ball that contains every u − v, for u in `self` and v in `other`.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn sub<M: Meter + ?Sized>(&self, other: &Ball, precision: u64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.add_cost(other, precision)?)?;
        let middle = round::sum(&self.mid, &other.mid, true, precision);
        Ok(around(&middle, self.rad.add_up(other.rad), precision))
    }

    /// The cost of [`mul`](Self::mul).
    ///
    /// # Errors
    /// `Range`: the precision, the length of the product or an exponent.
    pub fn mul_cost(&self, other: &Ball, precision: u64) -> Result<Cost, Refusal> {
        if !part_fits(&self.mid, other.rad) {
            return Err(Refusal::Range);
        }
        if !part_fits(&other.mid, self.rad) {
            return Err(Refusal::Range);
        }
        if !radii_fit(self.rad, other.rad) {
            return Err(Refusal::Range);
        }
        Ok(cost::plus(
            round::product_cost(&self.mid, &other.mid, precision)?,
            cost::fixed(),
        ))
    }

    /// A ball that contains every u · v, for u in `self` and v in `other`.
    ///
    /// # Errors
    /// See [`mul_cost`](Self::mul_cost), and the meter's refusals.
    pub fn mul<M: Meter + ?Sized>(&self, other: &Ball, precision: u64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.mul_cost(other, precision)?)?;
        Ok(self.product(other, precision))
    }

    /// [`mul`](Self::mul) after its charge.
    pub(crate) fn product(&self, other: &Ball, precision: u64) -> Ball {
        let middle = round::product(&self.mid, &other.mid);
        // |u·v − a·b| ≤ |a|·s + (|b| + s)·r, for the middles a, b and the radii r, s.
        let first = if other.rad.is_zero() {
            Radius::ZERO
        } else {
            radius::above(&self.mid).mul_up(other.rad)
        };
        let second = if self.rad.is_zero() {
            Radius::ZERO
        } else {
            radius::above(&other.mid).add_up(other.rad).mul_up(self.rad)
        };
        around(&middle, first.add_up(second), precision)
    }

    /// The cost of [`div`](Self::div).
    ///
    /// # Errors
    /// `Range`: the precision, a length or an exponent. `ZeroDivisor` when `other` contains 0.
    pub fn div_cost(&self, other: &Ball, precision: u64) -> Result<Cost, Refusal> {
        if !round::is_precision(precision) {
            return Err(Refusal::Range);
        }
        if !exceeds(other.mid.mantissa(), other.mid.exponent(), other.rad) {
            return Err(Refusal::ZeroDivisor);
        }
        if !self.quotient_radius_fits(other) {
            return Err(Refusal::Range);
        }
        Ok(cost::plus(
            round::quotient_cost(&self.mid, &other.mid, precision)?,
            cost::fixed(),
        ))
    }

    /// A ball that contains every u / v, for u in `self` and v in `other`.
    ///
    /// # Errors
    /// See [`div_cost`](Self::div_cost), and the meter's refusals.
    pub fn div<M: Meter + ?Sized>(&self, other: &Ball, precision: u64, budget: &mut M) -> Result<Ball, Refusal> {
        budget.charge(self.div_cost(other, precision)?)?;
        let middle = round::quotient(&self.mid, &other.mid, precision);
        if self.rad.is_zero() && other.rad.is_zero() {
            return Ok(around(&middle, Radius::ZERO, precision));
        }
        // |u/v − a/b| ≤ (r + |a/b|·s) / (|b| − s), for the middles a, b and the radii r, s.
        let divisor = radius::size(other.mid.mantissa(), other.mid.exponent(), false).0;
        let ratio = radius::above(&self.mid).div_up(divisor);
        let spread = self.rad.add_up(ratio.mul_up(other.rad));
        Ok(around(&middle, spread.div_up(other.least_size()), precision))
    }

    /// Whether every step of the radius of `self / other` stays far enough from the limit; `other` does not contain 0.
    fn quotient_radius_fits(&self, other: &Ball) -> bool {
        // |v| is at least 2^least and less than 2^most for every v in the divisor.
        let least = if other.rad.is_zero() {
            other.mid.exponent()
        } else {
            lower(other.mid.exponent(), other.rad.exponent())
        };
        let most = other.mid.top() + 1;
        if !in_range(least) {
            return false;
        }
        if !in_range(most) {
            return false;
        }
        if !radius_fits(self.rad, -least) {
            return false;
        }
        if !radius_fits(self.rad, -most) {
            return false;
        }
        if self.mid.is_zero() {
            return true;
        }
        if other.rad.is_zero() {
            return true;
        }
        let quotient = self.mid.exponent() - other.mid.exponent();
        if !in_range(quotient) {
            return false;
        }
        let part = other.rad.exponent() + quotient;
        if !in_range(part) {
            return false;
        }
        if !in_range(part - least) {
            return false;
        }
        in_range(part - most)
    }

    /// |b| − s, rounded down to 30 bits, for the middle b and the radius s < |b|.
    fn least_size(&self) -> Radius {
        let least = round::sum(&self.mid, &self.rad.to_dyadic(), self.mid.signum() > 0, SHORT);
        radius::size(&least.mant, least.exp, false).0
    }

    /// The sign of every number in the ball: −1, 0 or 1. `None` when the ball does not decide it.
    pub fn sign(&self) -> Option<i32> {
        if exceeds(self.mid.mantissa(), self.mid.exponent(), self.rad) {
            Some(self.mid.signum())
        } else if self.rad.is_zero() {
            // The middle is 0 here.
            Some(0)
        } else {
            None
        }
    }

    /// The cost of [`contains`](Self::contains).
    ///
    /// # Errors
    /// `Range`: a length or an exponent.
    pub fn contains_cost(&self, x: &Dyadic) -> Result<Cost, Refusal> {
        round::sum_cost(x, &self.mid, SHORT)
    }

    /// Whether the number lies in the ball.
    ///
    /// # Errors
    /// See [`contains_cost`](Self::contains_cost), and the meter's refusals.
    pub fn contains<M: Meter + ?Sized>(&self, x: &Dyadic, budget: &mut M) -> Result<bool, Refusal> {
        budget.charge(self.contains_cost(x)?)?;
        let distance = round::sum(x, &self.mid, true, SHORT);
        Ok(!exceeds(&distance.mant, distance.exp, self.rad))
    }

    /// The cost of [`compare`](Self::compare).
    ///
    /// # Errors
    /// `Range`: a length or an exponent.
    pub fn compare_cost(&self, other: &Ball) -> Result<Cost, Refusal> {
        if !radius_fits(self.rad, 0) {
            return Err(Refusal::Range);
        }
        if !radius_fits(other.rad, 0) {
            return Err(Refusal::Range);
        }
        round::sum_cost(&self.mid, &other.mid, SHORT)
    }

    /// How every number in `self` compares with every number in `other`. `None` when the balls do not decide it.
    ///
    /// # Errors
    /// See [`compare_cost`](Self::compare_cost), and the meter's refusals.
    pub fn compare<M: Meter + ?Sized>(&self, other: &Ball, budget: &mut M) -> Result<Option<Ordering>, Refusal> {
        budget.charge(self.compare_cost(other)?)?;
        let difference = round::sum(&self.mid, &other.mid, true, SHORT);
        let reach = self.rad.add_up(other.rad);
        Ok(if exceeds(&difference.mant, difference.exp, reach) {
            Some(difference.mant.signum().cmp(&0))
        } else if reach.is_zero() {
            Some(Ordering::Equal)
        } else {
            None
        })
    }

    /// The cost of [`size_below`](Self::size_below) and [`size_above`](Self::size_above).
    ///
    /// # Errors
    /// `Range`: an exponent.
    pub fn size_cost(&self) -> Result<Cost, Refusal> {
        round::sum_cost(&self.mid, &self.rad.to_dyadic(), SHORT)
    }

    /// 30 bits that are not above |u| for any u in the ball; 0 when the ball contains 0.
    ///
    /// # Errors
    /// See [`size_cost`](Self::size_cost), and the meter's refusals.
    pub fn size_below<M: Meter + ?Sized>(&self, budget: &mut M) -> Result<Radius, Refusal> {
        budget.charge(self.size_cost()?)?;
        Ok(if exceeds(self.mid.mantissa(), self.mid.exponent(), self.rad) {
            self.least_size()
        } else {
            Radius::ZERO
        })
    }

    /// 30 bits that are not below |u| for any u in the ball.
    ///
    /// # Errors
    /// See [`size_cost`](Self::size_cost), and the meter's refusals.
    pub fn size_above<M: Meter + ?Sized>(&self, budget: &mut M) -> Result<Radius, Refusal> {
        budget.charge(self.size_cost()?)?;
        let most = round::sum(&self.mid, &self.rad.to_dyadic(), self.mid.signum() < 0, SHORT);
        Ok(radius::size(&most.mant, most.exp, true).0)
    }
}
