// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: exact rings and fields (port of `core/field.ts`). Every higher algorithm is generic over these traits, which
//! is how the Rust kernel breaks the TypeScript kernel's foundation import cycle (PORT-DESIGN1 §3).
//!
//! Values are canonical, so equality is structural (`PartialEq`).

use core::fmt::Debug;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::rational::Rational;

/// A commutative ring with canonical elements.
pub trait Ring {
    /// The element type.
    type E: Clone + PartialEq + Debug;
    /// Zero.
    fn zero(&self) -> Self::E;
    /// One.
    fn one(&self) -> Self::E;
    /// The image of an integer.
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Self::E>;
    /// `a + b`.
    fn add(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a − b`.
    fn sub(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `−a`.
    fn neg(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// `a · b`.
    fn mul(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// Whether `a` is zero.
    fn is_zero(&self, a: &Self::E) -> bool;
}

/// An integral domain: exact division when the divisor divides.
pub trait IntegralDomain: Ring {
    /// `a / b` when `b` divides `a`; a nonexact-division failure otherwise.
    fn exact_divide(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
}

/// A field.
pub trait Field: IntegralDomain {
    /// `1 / a`; fails for zero.
    fn inverse(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
}

/// `a^exponent` by square-and-multiply (the TypeScript `ringPower`, same multiplication order).
pub fn ring_power<R: Ring + ?Sized>(ctx: &mut Ctx, ring: &R, a: &R::E, exponent: u64) -> Res<R::E> {
    let mut out = ring.one();
    let mut base = a.clone();
    let mut n = exponent;
    while n != 0 {
        ctx.tick(1)?;
        if n % 2 == 1 {
            out = ring.mul(ctx, &out, &base)?;
        }
        n /= 2;
        if n != 0 {
            base = ring.mul(ctx, &base, &base)?;
        }
    }
    Ok(out)
}

/// The rationals Q.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RationalField;

impl Ring for RationalField {
    type E = Rational;
    fn zero(&self) -> Rational {
        Rational::zero()
    }
    fn one(&self) -> Rational {
        Rational::one()
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Rational> {
        ctx.tick(1)?;
        Ok(Rational::integer(n.clone()))
    }
    fn add(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        a.add(ctx, b)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        a.sub(ctx, b)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        a.neg(ctx)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        a.mul(ctx, b)
    }
    fn is_zero(&self, a: &Rational) -> bool {
        a.is_zero()
    }
}

impl IntegralDomain for RationalField {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        let q = a.div(ctx, b)?;
        demand(
            q.mul(ctx, b)? == *a,
            Code::VerificationFailed,
            "rational exact division",
        )?;
        Ok(q)
    }
}

impl Field for RationalField {
    fn inverse(&self, ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        a.inverse(ctx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;

    #[test]
    fn powers_and_rational_field() {
        let c = &mut Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let f = RationalField;
        let half = Rational::new(c, &BigInt::from(-1), &BigInt::from(2)).unwrap();
        let p = ring_power(c, &f, &half, 5).unwrap();
        assert_eq!(p, Rational::new(c, &BigInt::from(-1), &BigInt::from(32)).unwrap());
        assert_eq!(ring_power(c, &f, &half, 0).unwrap(), Rational::one());
        assert_eq!(
            f.exact_divide(c, &p, &half).unwrap(),
            Rational::new(c, &BigInt::ONE, &BigInt::from(16)).unwrap()
        );
        assert_eq!(f.inverse(c, &Rational::zero()).unwrap_err().code, Code::DivisionByZero);
    }
}
