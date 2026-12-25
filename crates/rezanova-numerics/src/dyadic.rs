// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact numbers m·2^e, never rounded (gate N1; `docs/architecture/numerics/n1-spec.md`).
//!
//! **Each number has one form:** the mantissa m is odd, or the number is zero and stored as 0·2^0. So two numbers are
//! equal exactly when their fields are.
//!
//! **Every charged operation goes the same way:** its twin (`add_cost` for `add`) checks the range from the sizes alone
//! and gives the cost; the meter takes the cost or refuses; only then the work is done, and it cannot be refused any
//! more. Zero comes first everywhere, because its exponent means nothing.
//!
//! The code is written so that the proof tool can read it. That is why a parameter is never called like a module of this
//! crate (`budget`, not `meter`).

use core::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::cost::{self, Cost};
use crate::meter::{Meter, Refusal};

/// The most bits a mantissa may have: 32 MiB. The reason is memory in the browser.
pub const MAX_BITS: u64 = 1 << 28;

/// Exponents stay strictly between −`EXP_LIMIT` and `EXP_LIMIT`.
pub const EXP_LIMIT: i64 = 1 << 62;

/// An exact number m·2^e in its one shortest form.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dyadic {
    // First, so that `==` compares it before the digits.
    exp: i64,
    mant: BigInt,
}

/// m·2^e in the shortest form. The caller has checked the range.
pub(crate) fn shortest(mant: BigInt, exp: i64) -> Dyadic {
    match mant.trailing_zeros() {
        None => Dyadic::ZERO,
        Some(0) => Dyadic { exp, mant },
        Some(zeros) => Dyadic {
            exp: exp + zeros as i64,
            mant: mant.shr_floor(zeros),
        },
    }
}

/// `a − b` or `a + b`.
pub(crate) fn signed_sum(a: &BigInt, b: &BigInt, minus: bool) -> BigInt {
    if minus { a - b } else { a + b }
}

impl Dyadic {
    /// Zero.
    pub const ZERO: Dyadic = Dyadic {
        exp: 0,
        mant: BigInt::ZERO,
    };
    /// One.
    pub const ONE: Dyadic = Dyadic {
        exp: 0,
        mant: BigInt::ONE,
    };

    /// The cost of [`new`](Self::new).
    ///
    /// # Errors
    /// `Range` when the mantissa is too long, or the exponent is or might get out of range: an even mantissa can move it
    /// up by its length less one.
    pub fn new_cost(mant: &BigInt, exp: i64) -> Result<Cost, Refusal> {
        let bits = mant.bit_len();
        if bits == 0 {
            return Ok(cost::one_pass(0));
        }
        if bits > MAX_BITS || exp <= -EXP_LIMIT {
            return Err(Refusal::Range);
        }
        let room = if mant.is_odd() { 0 } else { bits as i64 - 1 };
        if exp >= EXP_LIMIT - room {
            return Err(Refusal::Range);
        }
        Ok(cost::one_pass(bits))
    }

    /// `mant · 2^exp`.
    ///
    /// # Errors
    /// See [`new_cost`](Self::new_cost), and the meter's refusals.
    pub fn new<M: Meter + ?Sized>(mant: BigInt, exp: i64, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(Dyadic::new_cost(&mant, exp)?)?;
        Ok(shortest(mant, exp))
    }

    /// The mantissa: odd, or 0 for zero.
    pub fn mantissa(&self) -> &BigInt {
        &self.mant
    }

    /// The exponent; 0 for zero.
    pub fn exponent(&self) -> i64 {
        self.exp
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        self.mant.signum()
    }

    /// Whether the number is zero.
    pub fn is_zero(&self) -> bool {
        self.mant.is_zero()
    }

    /// ⌊log₂ of the absolute value⌋; `None` for zero.
    pub fn floor_log2_abs(&self) -> Option<i64> {
        if self.is_zero() { None } else { Some(self.top() - 1) }
    }

    /// The position just above the highest bit: the absolute value is below 2^top and at least half of it.
    pub(crate) fn top(&self) -> i64 {
        self.exp + self.mant.bit_len() as i64
    }

    /// The cost of [`add`](Self::add) and [`sub`](Self::sub).
    ///
    /// # Errors
    /// `Range` when the aligned sum might be too long, or, for equal exponents, when its trailing zeros might move the
    /// exponent out of range.
    pub fn add_cost(&self, other: &Dyadic) -> Result<Cost, Refusal> {
        let (a, b) = (self.mant.bit_len(), other.mant.bit_len());
        if a == 0 {
            return Ok(cost::one_pass(b));
        }
        if b == 0 {
            return Ok(cost::one_pass(a));
        }
        if self.exp == other.exp {
            let longer = if a >= b { a } else { b };
            if self.exp >= EXP_LIMIT - longer as i64 {
                return Err(Refusal::Range);
            }
            return Ok(cost::sum(longer + 1));
        }
        // `high` is the length of the number with the larger exponent.
        let (gap, high, low) = if self.exp > other.exp {
            (self.exp - other.exp, a, b)
        } else {
            (other.exp - self.exp, b, a)
        };
        let gap = gap as u64;
        if gap > MAX_BITS {
            return Err(Refusal::Range);
        }
        let span = if high + gap >= low { high + gap } else { low } + 1;
        if span > MAX_BITS {
            return Err(Refusal::Range);
        }
        Ok(cost::sum(span))
    }

    /// `self + other`.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn add<M: Meter + ?Sized>(&self, other: &Dyadic, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.add_cost(other)?)?;
        Ok(self.combine(other, false))
    }

    /// `self − other`.
    ///
    /// # Errors
    /// See [`add_cost`](Self::add_cost), and the meter's refusals.
    pub fn sub<M: Meter + ?Sized>(&self, other: &Dyadic, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.add_cost(other)?)?;
        Ok(self.combine(other, true))
    }

    /// The cost of [`midpoint`](Self::midpoint): that of the sum.
    ///
    /// # Errors
    /// `Range` as for [`add_cost`](Self::add_cost), and when an exponent is the lowest one, which cannot be lowered.
    pub fn midpoint_cost(&self, other: &Dyadic) -> Result<Cost, Refusal> {
        // Zero has the exponent 0, so it never ends here.
        if self.exp == 1 - EXP_LIMIT || other.exp == 1 - EXP_LIMIT {
            return Err(Refusal::Range);
        }
        self.add_cost(other)
    }

    /// `(self + other) / 2`.
    ///
    /// # Errors
    /// See [`midpoint_cost`](Self::midpoint_cost), and the meter's refusals.
    pub fn midpoint<M: Meter + ?Sized>(&self, other: &Dyadic, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.midpoint_cost(other)?)?;
        let sum = self.combine(other, false);
        if sum.is_zero() {
            return Ok(Dyadic::ZERO);
        }
        Ok(Dyadic {
            exp: sum.exp - 1,
            mant: sum.mant,
        })
    }

    /// `self − other` or `self + other`, already in range and paid for.
    fn combine(&self, other: &Dyadic, minus: bool) -> Dyadic {
        if other.is_zero() {
            return self.clone();
        }
        if self.is_zero() {
            return Dyadic {
                exp: other.exp,
                mant: if minus { -&other.mant } else { other.mant.clone() },
            };
        }
        if self.exp == other.exp {
            return shortest(signed_sum(&self.mant, &other.mant, minus), self.exp);
        }
        // The operand with the smaller exponent stays odd and the other one becomes even, so the sum is odd.
        if self.exp > other.exp {
            let aligned = self.mant.shl((self.exp - other.exp) as u64);
            Dyadic {
                exp: other.exp,
                mant: signed_sum(&aligned, &other.mant, minus),
            }
        } else {
            let aligned = other.mant.shl((other.exp - self.exp) as u64);
            Dyadic {
                exp: self.exp,
                mant: signed_sum(&self.mant, &aligned, minus),
            }
        }
    }

    /// The cost of [`mul`](Self::mul).
    ///
    /// # Errors
    /// `Range` when the product might be too long or its exponent is out of range.
    pub fn mul_cost(&self, other: &Dyadic) -> Result<Cost, Refusal> {
        let (a, b) = (self.mant.bit_len(), other.mant.bit_len());
        if a != 0 && b != 0 {
            let exp = self.exp + other.exp;
            if a + b > MAX_BITS || exp <= -EXP_LIMIT || exp >= EXP_LIMIT {
                return Err(Refusal::Range);
            }
        }
        Ok(cost::product(a, b))
    }

    /// `self · other`.
    ///
    /// # Errors
    /// See [`mul_cost`](Self::mul_cost), and the meter's refusals.
    pub fn mul<M: Meter + ?Sized>(&self, other: &Dyadic, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.mul_cost(other)?)?;
        if self.is_zero() || other.is_zero() {
            return Ok(Dyadic::ZERO);
        }
        // Odd times odd is odd.
        Ok(Dyadic {
            exp: self.exp + other.exp,
            mant: &self.mant * &other.mant,
        })
    }

    /// The cost of [`mul_int`](Self::mul_int).
    ///
    /// # Errors
    /// `Range` when a factor of 64 bits might make the number too long or move its exponent out of range. The digits of
    /// `factor` do not count.
    pub fn mul_int_cost(&self, factor: i64) -> Result<Cost, Refusal> {
        let bits = self.mant.bit_len();
        if bits != 0 && factor != 0 && (bits + 64 > MAX_BITS || self.exp >= EXP_LIMIT - 63) {
            return Err(Refusal::Range);
        }
        Ok(cost::product(bits, 64))
    }

    /// `self · factor`.
    ///
    /// # Errors
    /// See [`mul_int_cost`](Self::mul_int_cost), and the meter's refusals.
    pub fn mul_int<M: Meter + ?Sized>(&self, factor: i64, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.mul_int_cost(factor)?)?;
        if self.is_zero() {
            return Ok(Dyadic::ZERO);
        }
        let factor = shortest(BigInt::from(factor), 0);
        if factor.is_zero() {
            return Ok(Dyadic::ZERO);
        }
        Ok(Dyadic {
            exp: self.exp + factor.exp,
            mant: &self.mant * &factor.mant,
        })
    }

    /// The cost of [`mul_pow2`](Self::mul_pow2).
    ///
    /// # Errors
    /// `Range` when the exponent gets out of range.
    pub fn mul_pow2_cost(&self, k: i64) -> Result<Cost, Refusal> {
        let bits = self.mant.bit_len();
        if bits != 0 {
            match self.exp.checked_add(k) {
                Some(exp) if exp > -EXP_LIMIT && exp < EXP_LIMIT => {}
                _ => return Err(Refusal::Range),
            }
        }
        Ok(cost::one_pass(bits))
    }

    /// `self · 2^k`.
    ///
    /// # Errors
    /// See [`mul_pow2_cost`](Self::mul_pow2_cost), and the meter's refusals.
    pub fn mul_pow2<M: Meter + ?Sized>(&self, k: i64, budget: &mut M) -> Result<Dyadic, Refusal> {
        budget.charge(self.mul_pow2_cost(k)?)?;
        if self.is_zero() {
            return Ok(Dyadic::ZERO);
        }
        Ok(Dyadic {
            exp: self.exp + k,
            mant: self.mant.clone(),
        })
    }

    /// The cost of [`compare`](Self::compare), which is never out of range.
    pub fn compare_cost(&self, other: &Dyadic) -> Cost {
        let sign = self.signum();
        if sign != other.signum() || sign == 0 || self.top() != other.top() {
            return cost::fixed();
        }
        let (a, b) = (self.mant.bit_len(), other.mant.bit_len());
        cost::comparison(if a >= b { a } else { b }, self.exp != other.exp)
    }

    /// Which of the two numbers is larger.
    ///
    /// # Errors
    /// The meter's refusals only.
    pub fn compare<M: Meter + ?Sized>(&self, other: &Dyadic, budget: &mut M) -> Result<Ordering, Refusal> {
        budget.charge(self.compare_cost(other))?;
        let (a, b) = (self.signum(), other.signum());
        if a != b {
            return Ok(a.cmp(&b));
        }
        if a == 0 {
            return Ok(Ordering::Equal);
        }
        let (top, other_top) = (self.top(), other.top());
        if top != other_top {
            // The higher top bit is the larger number, or the smaller one below zero.
            return Ok(if a > 0 {
                top.cmp(&other_top)
            } else {
                other_top.cmp(&top)
            });
        }
        // Equal top bits, so the shift is only as long as the difference of the two lengths.
        Ok(if self.exp == other.exp {
            self.mant.cmp(&other.mant)
        } else if self.exp > other.exp {
            self.mant.shl((self.exp - other.exp) as u64).cmp(&other.mant)
        } else {
            self.mant.cmp(&other.mant.shl((other.exp - self.exp) as u64))
        })
    }

    /// The cost of [`from_ratio`](Self::from_ratio).
    ///
    /// # Errors
    /// `Range` when either number is too long.
    pub fn from_ratio_cost(num: &BigInt, den: &BigInt) -> Result<Cost, Refusal> {
        let (n, d) = (num.bit_len(), den.bit_len());
        if n > MAX_BITS || d > MAX_BITS {
            return Err(Refusal::Range);
        }
        Ok(cost::exact_division(n, d))
    }

    /// `num / den`, or `None` when `den` is 0 or the fraction is no m·2^e. It need not be in lowest terms: 6/3 is 2.
    ///
    /// # Errors
    /// See [`from_ratio_cost`](Self::from_ratio_cost), and the meter's refusals.
    pub fn from_ratio<M: Meter + ?Sized>(
        num: &BigInt,
        den: &BigInt,
        budget: &mut M,
    ) -> Result<Option<Dyadic>, Refusal> {
        budget.charge(Dyadic::from_ratio_cost(num, den)?)?;
        if den.is_zero() {
            return Ok(None);
        }
        if num.is_zero() {
            return Ok(Some(Dyadic::ZERO));
        }
        // With both numbers odd, the fraction is m·2^e exactly when the division has no remainder, and m is odd again.
        let (n, d) = (shortest(num.clone(), 0), shortest(den.clone(), 0));
        if d.mant.bit_len() > n.mant.bit_len() {
            return Ok(None);
        }
        match n.mant.checked_div_rem_trunc(&d.mant) {
            Some((mant, rest)) if rest.is_zero() => Ok(Some(Dyadic {
                exp: n.exp - d.exp,
                mant,
            })),
            _ => Ok(None),
        }
    }

    /// The cost of [`to_ratio`](Self::to_ratio).
    ///
    /// # Errors
    /// `Range` when the numerator or the denominator would be too long.
    pub fn to_ratio_cost(&self) -> Result<Cost, Refusal> {
        let bits = self.mant.bit_len();
        if self.exp >= 0 {
            let exp = self.exp as u64;
            if exp > MAX_BITS || bits + exp > MAX_BITS {
                return Err(Refusal::Range);
            }
            return Ok(cost::two_results(bits + exp, 1));
        }
        let below = -self.exp as u64;
        if below >= MAX_BITS {
            return Err(Refusal::Range);
        }
        Ok(cost::two_results(bits, below + 1))
    }

    /// The numerator and the positive denominator, in lowest terms; 0/1 for zero.
    ///
    /// # Errors
    /// See [`to_ratio_cost`](Self::to_ratio_cost), and the meter's refusals.
    pub fn to_ratio<M: Meter + ?Sized>(&self, budget: &mut M) -> Result<(BigInt, BigInt), Refusal> {
        budget.charge(self.to_ratio_cost()?)?;
        Ok(if self.exp >= 0 {
            (self.mant.shl(self.exp as u64), BigInt::ONE)
        } else {
            (self.mant.clone(), BigInt::ONE.shl(-self.exp as u64))
        })
    }
}
