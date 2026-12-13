// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: canonical rationals (port of `core/rational.ts`): positive denominator, gcd 1, zero is 0/1.
//!
//! Canonical form makes equality structural; every constructor reduces.

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::integer::{iadd, iexact, igcd, imul, ineg};

/// A reduced fraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rational {
    num: BigInt,
    den: BigInt,
}

impl Rational {
    /// Zero.
    pub fn zero() -> Rational {
        Rational {
            num: BigInt::ZERO,
            den: BigInt::ONE,
        }
    }

    /// One.
    pub fn one() -> Rational {
        Rational {
            num: BigInt::ONE,
            den: BigInt::ONE,
        }
    }

    /// The integer `n` (already reduced).
    pub fn integer(n: BigInt) -> Rational {
        Rational {
            num: n,
            den: BigInt::ONE,
        }
    }

    /// `n / d`, reduced; fails when `d` is zero.
    pub fn new(ctx: &mut Ctx, n: &BigInt, d: &BigInt) -> Res<Rational> {
        demand(!d.is_zero(), Code::DivisionByZero, "rational denominator")?;
        ctx.allocate(2)?;
        let (n, d) = if d.is_negative() {
            (ineg(ctx, n)?, ineg(ctx, d)?)
        } else {
            (n.clone(), d.clone())
        };
        let g = igcd(ctx, &n, &d)?;
        if g.is_one() {
            return Ok(Rational { num: n, den: d });
        }
        Ok(Rational {
            num: iexact(ctx, &n, &g)?,
            den: iexact(ctx, &d, &g)?,
        })
    }

    /// The numerator (sign carrier).
    pub fn numerator(&self) -> &BigInt {
        &self.num
    }

    /// The denominator (positive).
    pub fn denominator(&self) -> &BigInt {
        &self.den
    }

    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// Whether this is an integer.
    pub fn is_integer(&self) -> bool {
        self.den.is_one()
    }

    /// `−a`.
    pub fn neg(&self, ctx: &mut Ctx) -> Res<Rational> {
        Ok(Rational {
            num: ineg(ctx, &self.num)?,
            den: self.den.clone(),
        })
    }

    /// `a + b`, cancelling through the denominators' gcd first (as the TypeScript kernel does).
    pub fn add(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        let g = igcd(ctx, &self.den, &b.den)?;
        let ad = iexact(ctx, &self.den, &g)?;
        let bd = iexact(ctx, &b.den, &g)?;
        let left = imul(ctx, &self.num, &bd)?;
        let right = imul(ctx, &b.num, &ad)?;
        let n = iadd(ctx, &left, &right)?;
        let h = igcd(ctx, &n, &g)?;
        let h = if h.is_zero() { BigInt::ONE } else { h };
        let bh = iexact(ctx, &b.den, &h)?;
        let d = imul(ctx, &ad, &bh)?;
        let nh = iexact(ctx, &n, &h)?;
        Rational::new(ctx, &nh, &d)
    }

    /// `a − b`.
    pub fn sub(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        let nb = b.neg(ctx)?;
        self.add(ctx, &nb)
    }

    /// `a · b`, cancelling crosswise first.
    pub fn mul(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        if self.is_zero() || b.is_zero() {
            ctx.tick(1)?;
            return Ok(Rational::zero());
        }
        let g = igcd(ctx, &self.num, &b.den)?;
        let h = igcd(ctx, &b.num, &self.den)?;
        let (an, bn) = (iexact(ctx, &self.num, &g)?, iexact(ctx, &b.num, &h)?);
        let (ad, bd) = (iexact(ctx, &self.den, &h)?, iexact(ctx, &b.den, &g)?);
        let n = imul(ctx, &an, &bn)?;
        let d = imul(ctx, &ad, &bd)?;
        Rational::new(ctx, &n, &d)
    }

    /// `1 / a`; fails for zero.
    pub fn inverse(&self, ctx: &mut Ctx) -> Res<Rational> {
        Rational::new(ctx, &self.den, &self.num)
    }

    /// `a / b`; fails when `b` is zero.
    pub fn div(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        let inv = b.inverse(ctx)?;
        self.mul(ctx, &inv)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;

    fn ctx() -> Ctx {
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        })
    }

    fn q(c: &mut Ctx, n: i64, d: i64) -> Rational {
        Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
    }

    #[test]
    fn construction_is_canonical() {
        let c = &mut ctx();
        let (x, y) = (q(c, 6, -4), q(c, -3, 2));
        assert_eq!(x, y);
        assert_eq!(q(c, 0, -7), Rational::zero());
        assert_eq!(q(c, -3, 2).denominator(), &BigInt::from(2));
        assert_eq!(
            Rational::new(c, &BigInt::ONE, &BigInt::ZERO).unwrap_err().code,
            Code::DivisionByZero
        );
    }

    #[test]
    fn arithmetic() {
        let c = &mut ctx();
        let (a, b) = (q(c, 1, 6), q(c, 1, 3));
        let half = q(c, 1, 2);
        assert_eq!(a.add(c, &b).unwrap(), half);
        assert_eq!(a.sub(c, &a).unwrap(), Rational::zero());
        let (x, y, z) = (q(c, 2, 3), q(c, 9, 4), q(c, 3, 2));
        assert_eq!(x.mul(c, &y).unwrap(), z);
        let (w, mz) = (q(c, -4, 9), q(c, -3, 2));
        assert_eq!(x.div(c, &w).unwrap(), mz);
        assert_eq!(Rational::zero().inverse(c).unwrap_err().code, Code::DivisionByZero);
    }

    #[test]
    fn field_laws_on_a_sample() {
        let c = &mut ctx();
        let values: alloc::vec::Vec<Rational> = [(1, 2), (-3, 7), (0, 1), (5, 1), (-11, 6), (4, 9)]
            .iter()
            .map(|&(n, d)| q(c, n, d))
            .collect();
        for a in &values {
            for b in &values {
                assert_eq!(a.add(c, b).unwrap(), b.add(c, a).unwrap());
                assert_eq!(a.mul(c, b).unwrap(), b.mul(c, a).unwrap());
                for d in &values {
                    let bd = b.add(c, d).unwrap();
                    let left = a.mul(c, &bd).unwrap();
                    let (ab, ad) = (a.mul(c, b).unwrap(), a.mul(c, d).unwrap());
                    let right = ab.add(c, &ad).unwrap();
                    assert_eq!(left, right);
                }
                if !b.is_zero() {
                    let ab = a.div(c, b).unwrap();
                    assert_eq!(ab.mul(c, b).unwrap(), *a);
                }
            }
        }
    }
}
