// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! An exact sum of products, rounded once (K1 specification G10): `r₁·a₁ + … + rₙ·aₙ` for short fractions `rᵢ` and
//! values `aᵢ` of the format, with both bounds exact, in whole numbers of a fixed size.
//!
//! The line `p·a + q` at an end `a` of a cell is such a sum (`p·a + q·1`), and so is a form in several variables
//! (K3). The sum is first written exactly as one whole number times a power of two over one whole number,
//! `±n·2^e / d` ([`Scaled`]); a short fraction may then be divided by it, still exactly; and it is rounded once, by
//! one division of whole numbers and the remainder's being zero or not.
//!
//! **Nothing here decides a result that the fractions do not decide.** Every function answers exactly or not at all:
//! where a number does not fit the fixed size (a part of a fraction above 64 bits, a product of 126 bits or more
//! once it is aligned with the others, more than four products), it returns `None`, and the caller computes the same
//! value with fractions of any length. The fixed size is where time is saved, not where anything is approximated.
//!
//! **The division** is of a 128-bit number by a 64-bit one, by the schoolbook method on 32-bit digits (Knuth, *The
//! Art of Computer Programming*, vol. 2, §4.3.1, Algorithm D, for a divisor of two digits), which needs only the
//! 64-bit division that WebAssembly has.

use super::format::{Bounds, Format, zero};
use super::power::{enclose, signed};

/// A short fraction: `(-1)^neg · num / den`, with `den` not zero. It need not be in lowest terms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Short {
    /// The sign: `true` for a negative fraction.
    pub neg: bool,
    /// The numerator's magnitude.
    pub num: u64,
    /// The denominator.
    pub den: u64,
}

/// An exact number: `(-1)^neg · n · 2^e / d`, with `d` not zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scaled {
    neg: bool,
    n: u128,
    e: i32,
    d: u64,
}

/// `a · b`, exactly, with four 64-bit multiplications (WebAssembly has no instruction for a 128-bit product).
pub(super) fn wide(a: u64, b: u64) -> u128 {
    const LOW: u64 = (1 << 32) - 1;
    let (ah, al, bh, bl) = (a >> 32, a & LOW, b >> 32, b & LOW);
    (u128::from(ah * bh) << 64) + (u128::from(ah * bl) << 32) + (u128::from(al * bh) << 32) + u128::from(al * bl)
}

/// `a · b` where it is below `2^128`.
fn times(a: u128, b: u64) -> Option<u128> {
    let (high, low) = ((a >> 64) as u64, a as u64);
    if high == 0 {
        return Some(wide(low, b));
    }
    let upper = wide(high, b);
    if upper >> 64 != 0 {
        return None;
    }
    (upper << 64).checked_add(wide(low, b))
}

/// `a · 2^by` where it is below `2^126`, so that a few such numbers can be added.
fn shifted(a: u128, by: u32) -> Option<u128> {
    (a == 0 || a.leading_zeros() >= by.checked_add(2)?).then(|| a << by.min(127))
}

/// `(u1·2^64 + u0) / d` and the remainder, for `d ≥ 2^63` and `u1 < d` (Knuth's Algorithm D with two digits of 32
/// bits in the divisor; the form is Warren's, *Hacker's Delight*, 2nd edition, §9-4).
pub(super) fn divide_two_by_one(u1: u64, u0: u64, d: u64) -> (u64, u64) {
    const B: u64 = 1 << 32;
    let (d1, d0) = (d >> 32, d & (B - 1));
    // One digit of the quotient: the estimate from the leading digits, lowered until it is the digit.
    let digit = |high: u64, next: u64| {
        let mut q = high / d1;
        let mut rest = high - q * d1;
        while q >= B || q * d0 > (rest << 32) + next {
            q -= 1;
            rest += d1;
            if rest >= B {
                break;
            }
        }
        q
    };
    let (n1, n0) = (u0 >> 32, u0 & (B - 1));
    let q1 = digit(u1, n1);
    let middle = (u1 << 32).wrapping_add(n1).wrapping_sub(q1.wrapping_mul(d));
    let q0 = digit(middle, n0);
    let remainder = (middle << 32).wrapping_add(n0).wrapping_sub(q0.wrapping_mul(d));
    ((q1 << 32) + q0, remainder)
}

/// A quotient `Q`, a power `s`, and whether something is left: `n / d` is `Q · 2^s`, or above it by less than one
/// unit of `Q`. `Q` has at least 64 bits unless the division is exact. `n` and `d` are not zero.
fn quotient(n: u128, d: u64) -> (u128, i32, bool) {
    if d.is_power_of_two() {
        return (n, -(d.trailing_zeros() as i32), false);
    }
    // Both with their leading bit at the top of their size, so that the quotient has 64 or 65 bits.
    let (up, down) = (n.leading_zeros(), d.leading_zeros());
    let (n, d) = (n << up, d << down);
    let (high, low) = ((n >> 64) as u64, n as u64);
    let (top, high) = if high >= d { (1, high - d) } else { (0, high) };
    let (q, remainder) = divide_two_by_one(high, low, d);
    ((top << 64) | u128::from(q), down as i32 - up as i32, remainder != 0)
}

/// One product of a sum: `(-1)^neg · magnitude · 2^e`, over the sum's denominator.
type Product = (bool, u128, i32);

/// A value of the format as a product with the whole number `numerator`: `±numerator · a`, with the twos of `a` in
/// the power. `None` where `a` is not finite or the product does not fit.
fn product<F: Format>(neg: bool, numerator: u128, a: F) -> Option<Product> {
    let a = a.parts()?;
    if numerator == 0 || a.m == 0 {
        return Some((false, 0, 0));
    }
    let twos = a.m.trailing_zeros();
    Some((neg != a.neg, times(numerator, a.m >> twos)?, a.q + twos as i32))
}

/// The sum of products over the denominator `d`, at the least power of two among them.
fn total(products: &[Product], d: u64) -> Option<Scaled> {
    let powers = products
        .iter()
        .filter(|product| product.1 != 0)
        .map(|product| product.2);
    let Some(least) = powers.min() else {
        return Some(Scaled {
            neg: false,
            n: 0,
            e: 0,
            d,
        });
    };
    let mut sum: i128 = 0;
    for &(neg, magnitude, e) in products {
        if magnitude != 0 {
            let aligned = shifted(magnitude, (e - least) as u32)? as i128;
            sum = sum.checked_add(if neg { -aligned } else { aligned })?;
        }
    }
    Some(Scaled {
        neg: sum < 0,
        n: sum.unsigned_abs(),
        e: if sum == 0 { 0 } else { least },
        d,
    })
}

/// The numerator of the fraction `r` over the denominator `d`, a multiple of its own.
fn over_denominator(r: Short, d: u64) -> u128 {
    match r.den {
        den if den == d => u128::from(r.num),
        1 => wide(r.num, d),
        den => wide(r.num, d / den),
    }
}

/// The line `p·a + q`, ready for several values `a`: one denominator, and the two numerators over it.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    d: u64,
    p: (bool, u128),
    q: Product,
}

impl Line {
    /// The line with the factor `p` and the addend `q`; `None` where their denominators have no common multiple of
    /// 64 bits.
    pub fn new(p: Short, q: Short) -> Option<Line> {
        let d = if q.den == 1 || p.den == q.den {
            p.den
        } else if p.den == 1 {
            q.den
        } else if p.den.is_multiple_of(q.den) {
            p.den
        } else {
            p.den.checked_mul(q.den)?
        };
        let addend = over_denominator(q, d);
        Some(Line {
            d,
            p: (p.neg, over_denominator(p, d)),
            q: (q.neg && addend != 0, addend, 0),
        })
    }

    /// `p·a + q`, exactly. `None` where `a` is not finite or the sum does not fit.
    pub fn at<F: Format>(&self, a: F) -> Option<Scaled> {
        total(&[product(self.p.0, self.p.1, a)?, self.q], self.d)
    }
}

impl From<Short> for Scaled {
    fn from(value: Short) -> Scaled {
        Scaled {
            neg: value.neg && value.num != 0,
            n: u128::from(value.num),
            e: 0,
            d: value.den,
        }
    }
}

impl Scaled {
    /// The sum of the products `r · a`, exactly: at most four of them. `None` where a value is not finite or the
    /// sum does not fit.
    pub fn sum<F: Format>(terms: &[(Short, F)]) -> Option<Scaled> {
        // One denominator for all: the first, times each later one that does not divide what there is.
        let mut d = terms.first()?.0.den;
        for (r, _) in terms {
            if r.den != d && d % r.den != 0 {
                d = d.checked_mul(r.den)?;
            }
        }
        let mut products = [(false, 0, 0); 4];
        let products = products.get_mut(..terms.len())?;
        for ((r, a), slot) in terms.iter().zip(products.iter_mut()) {
            *slot = product(r.neg, over_denominator(*r, d), *a)?;
        }
        total(products, d)
    }

    /// `c / self`, exactly. `None` where `self` is zero or the quotient does not fit.
    pub fn under(self, c: Short) -> Option<Scaled> {
        if self.n == 0 {
            return None;
        }
        // The twos of the numerator go to the power; what is left must be a denominator.
        let twos = self.n.trailing_zeros();
        let odd = u64::try_from(self.n >> twos).ok()?;
        Some(Scaled {
            neg: self.neg != c.neg,
            n: wide(c.num, self.d),
            e: -(self.e + twos as i32),
            d: odd.checked_mul(c.den)?,
        })
    }

    /// Both bounds of the number: the largest value of the format not above it and the smallest not below it.
    pub fn bounds<F: Format>(self) -> Bounds<F> {
        if self.n == 0 {
            return Bounds::exact(zero());
        }
        let (q, power, more) = quotient(self.n, self.d);
        signed(self.neg, enclose(q, i128::from(self.e) + i128::from(power), more))
    }
}
