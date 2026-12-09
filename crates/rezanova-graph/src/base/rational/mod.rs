// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact rationals (K1 specification G2): a reduced fraction of two big integers with a positive denominator.
//!
//! Every operation is exact and total: nothing here rounds, and nothing panics (division by zero is `None`). The
//! sum and the product reduce by the greatest common divisors of their operands' parts (Knuth, *The Art of Computer
//! Programming*, vol. 2, §4.5.1), so no intermediate value is larger than it must be.
//!
//! - [`Rational::from_decimal`] and [`Rational::to_decimal`] read and write decimal text exactly ([`text`]);
//! - [`Rational::from_f64`] reads a double exactly, and [`Rational::to_f64`] rounds once in a stated direction
//!   ([`float`]).

mod float;
mod text;

use core::cmp::Ordering;
use core::ops::{Add, Mul, Neg, Sub};

use rezanova_bigint::BigInt;

pub use text::{DecimalError, MAX_DECIMAL_EXPONENT};

/// An exact rational number: `num / den` with `den > 0` and no common factor. Zero is `0 / 1`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}

/// `a / b` for a `b` known to divide `a`.
fn exact_quotient(a: &BigInt, b: &BigInt) -> BigInt {
    if b.is_one() {
        return a.clone();
    }
    // `b` divides `a` by construction (it is a gcd of `a` and something); the truncated quotient is then exact.
    a.checked_div_rem_trunc(b).map(|(q, _)| q).unwrap_or(BigInt::ZERO)
}

impl Rational {
    /// The fraction `num / den` in lowest terms, or `None` when `den` is zero.
    pub fn new(num: BigInt, den: BigInt) -> Option<Rational> {
        if den.is_zero() {
            return None;
        }
        let g = num.gcd(&den);
        let (num, den) = (exact_quotient(&num, &g), exact_quotient(&den, &g));
        Some(if den.is_negative() {
            Rational { num: -num, den: -den }
        } else {
            Rational { num, den }
        })
    }

    /// The whole number `n`.
    pub fn from_integer(n: BigInt) -> Rational {
        Rational {
            num: n,
            den: BigInt::ONE,
        }
    }

    /// Zero.
    pub fn zero() -> Rational {
        Rational::from_integer(BigInt::ZERO)
    }

    /// One.
    pub fn one() -> Rational {
        Rational::from_integer(BigInt::ONE)
    }

    /// The numerator, in lowest terms; it carries the sign.
    pub fn numerator(&self) -> &BigInt {
        &self.num
    }

    /// The denominator, in lowest terms; always positive.
    pub fn denominator(&self) -> &BigInt {
        &self.den
    }

    /// Whether the value is zero.
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// Whether the value is below zero.
    pub fn is_negative(&self) -> bool {
        self.num.is_negative()
    }

    /// Whether the value is above zero.
    pub fn is_positive(&self) -> bool {
        self.num.is_positive()
    }

    /// −1, 0 or 1: the sign of the value.
    pub fn signum(&self) -> i32 {
        self.num.signum()
    }

    /// Whether the value is a whole number.
    pub fn is_integer(&self) -> bool {
        self.den.is_one()
    }

    /// The absolute value.
    pub fn abs(&self) -> Rational {
        Rational {
            num: self.num.abs(),
            den: self.den.clone(),
        }
    }

    /// `1 / self`, or `None` for zero.
    pub fn recip(&self) -> Option<Rational> {
        match self.num.signum() {
            0 => None,
            1 => Some(Rational {
                num: self.den.clone(),
                den: self.num.clone(),
            }),
            _ => Some(Rational {
                num: -&self.den,
                den: -&self.num,
            }),
        }
    }

    /// `self / other`, or `None` when `other` is zero.
    pub fn checked_div(&self, other: &Rational) -> Option<Rational> {
        Some(self * &other.recip()?)
    }

    /// `self` to the whole power `n`, or `None` for zero to a negative power. `0⁰` is 1.
    pub fn pow(&self, n: i64) -> Option<Rational> {
        let e = n.unsigned_abs();
        // Powers of coprime numbers are coprime, so the result is already in lowest terms.
        let p = Rational {
            num: self.num.pow(e),
            den: self.den.pow(e),
        };
        if n < 0 { p.recip() } else { Some(p) }
    }

    /// The largest whole number not above the value.
    pub fn floor(&self) -> BigInt {
        if self.is_integer() {
            return self.num.clone();
        }
        self.num
            .checked_div_rem_floor(&self.den)
            .map(|(q, _)| q)
            .unwrap_or(BigInt::ZERO)
    }

    /// The smallest whole number not below the value.
    pub fn ceil(&self) -> BigInt {
        if self.is_integer() {
            self.num.clone()
        } else {
            self.floor() + BigInt::ONE
        }
    }

    /// The whole number next to the value toward zero.
    pub fn trunc(&self) -> BigInt {
        if self.is_negative() { self.ceil() } else { self.floor() }
    }

    /// The nearest whole number; a value halfway between two goes to the even one.
    pub fn round_ties_even(&self) -> BigInt {
        let below = self.floor();
        if self.is_integer() {
            return below;
        }
        // 2·(self − below) against 1, on whole numbers: 2·(num − below·den) against den.
        let twice = (&self.num - &(&below * &self.den)).shl(1);
        match twice.cmp(&self.den) {
            Ordering::Less => below,
            Ordering::Greater => below + BigInt::ONE,
            Ordering::Equal if below.is_even() => below,
            Ordering::Equal => below + BigInt::ONE,
        }
    }
}

impl From<i64> for Rational {
    fn from(n: i64) -> Rational {
        Rational::from_integer(BigInt::from(n))
    }
}

impl From<BigInt> for Rational {
    fn from(n: BigInt) -> Rational {
        Rational::from_integer(n)
    }
}

impl Default for Rational {
    fn default() -> Rational {
        Rational::zero()
    }
}

impl Ord for Rational {
    fn cmp(&self, other: &Rational) -> Ordering {
        let (a, b) = (self.signum(), other.signum());
        if a != b || a == 0 {
            return a.cmp(&b);
        }
        if self.den == other.den {
            return self.num.cmp(&other.num);
        }
        // Denominators are positive, so cross-multiplying keeps the order.
        (&self.num * &other.den).cmp(&(&other.num * &self.den))
    }
}

impl PartialOrd for Rational {
    fn partial_cmp(&self, other: &Rational) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Neg for &Rational {
    type Output = Rational;
    fn neg(self) -> Rational {
        Rational {
            num: -&self.num,
            den: self.den.clone(),
        }
    }
}

impl Neg for Rational {
    type Output = Rational;
    fn neg(self) -> Rational {
        Rational {
            num: -self.num,
            den: self.den,
        }
    }
}

impl Add<&Rational> for &Rational {
    type Output = Rational;
    /// a/b + c/d with g = gcd(b, d): the numerator is t = a·(d/g) + c·(b/g), and only gcd(t, g) can still be
    /// cancelled (Knuth 4.5.1).
    fn add(self, other: &Rational) -> Rational {
        if self.is_zero() {
            return other.clone();
        }
        if other.is_zero() {
            return self.clone();
        }
        let g = self.den.gcd(&other.den);
        if g.is_one() {
            return Rational {
                num: &(&self.num * &other.den) + &(&other.num * &self.den),
                den: &self.den * &other.den,
            };
        }
        let (b, d) = (exact_quotient(&self.den, &g), exact_quotient(&other.den, &g));
        let t = &(&self.num * &d) + &(&other.num * &b);
        // When the sum is zero, b and d are both 1 here (each divides the other's cofactor and they are coprime), so
        // the result below is 0/1 without a special case.
        let g2 = t.gcd(&g);
        Rational {
            num: exact_quotient(&t, &g2),
            den: &b * &exact_quotient(&other.den, &g2),
        }
    }
}

impl Sub<&Rational> for &Rational {
    type Output = Rational;
    fn sub(self, other: &Rational) -> Rational {
        self + &(-other)
    }
}

impl Mul<&Rational> for &Rational {
    type Output = Rational;
    /// (a/b)·(c/d) after cancelling gcd(a, d) and gcd(c, b); the result is then in lowest terms (Knuth 4.5.1).
    fn mul(self, other: &Rational) -> Rational {
        // A zero factor needs no special case: gcd(0, d) = d, so its denominator cancels to 1.
        let (g1, g2) = (self.num.gcd(&other.den), other.num.gcd(&self.den));
        Rational {
            num: &exact_quotient(&self.num, &g1) * &exact_quotient(&other.num, &g2),
            den: &exact_quotient(&self.den, &g2) * &exact_quotient(&other.den, &g1),
        }
    }
}

macro_rules! owned_ops {
    ($($trait:ident, $method:ident);*) => {$(
        impl $trait<Rational> for Rational {
            type Output = Rational;
            fn $method(self, other: Rational) -> Rational {
                (&self).$method(&other)
            }
        }
        impl $trait<&Rational> for Rational {
            type Output = Rational;
            fn $method(self, other: &Rational) -> Rational {
                (&self).$method(other)
            }
        }
        impl $trait<Rational> for &Rational {
            type Output = Rational;
            fn $method(self, other: Rational) -> Rational {
                self.$method(&other)
            }
        }
    )*};
}

owned_ops!(Add, add; Sub, sub; Mul, mul);
