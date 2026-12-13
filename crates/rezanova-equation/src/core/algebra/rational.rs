// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Canonical reduced rationals (port of `algebra/rational.ts`): positive denominator, gcd 1, zero is 0/1.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, iexact, igcd, imul, isub};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A reduced fraction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rational {
    /// Numerator.
    pub num: BigInt,
    /// Denominator, positive.
    pub den: BigInt,
}

impl Rational {
    /// `n/d` text, as TypeScript prints it.
    pub fn text(&self) -> String {
        format!("{}/{}", self.num, self.den)
    }

    /// Whether the value is zero.
    pub fn is_zero(&self) -> bool {
        self.num.is_zero()
    }

    /// An integer as a rational (already reduced).
    pub fn integer(n: BigInt) -> Rational {
        Rational {
            num: n,
            den: BigInt::ONE,
        }
    }
}

/// `n/d` in lowest terms.
#[cfg_attr(feature = "profile", track_caller)]
pub fn rational(ctx: &mut Ctx, n: BigInt, d: BigInt) -> Res<Rational> {
    ctx.tick(2)?;
    demand(!d.is_zero(), Code::DivisionByZero, "rational denominator")?;
    let (mut n, mut d) = if d.is_negative() { (-n, -d) } else { (n, d) };
    let g = igcd(ctx, &n, &d)?;
    if g > BigInt::ONE {
        n = iexact(ctx, &n, &g)?;
        d = iexact(ctx, &d, &g)?;
    }
    ctx.allocate(2)?;
    Ok(Rational { num: n, den: d })
}

/// An integer as a rational.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_from_integer(ctx: &mut Ctx, n: &BigInt) -> Res<Rational> {
    ctx.allocate(2)?;
    Ok(Rational::integer(n.clone()))
}

/// Whether `a` is zero.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_is_zero(ctx: &mut Ctx, a: &Rational) -> Res<bool> {
    ctx.tick(1)?;
    Ok(a.num.is_zero())
}

/// Equality.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_equal(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<bool> {
    ctx.tick(2)?;
    Ok(a == b)
}

/// `−a`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_negate(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
    ctx.tick(1)?;
    ctx.allocate(2)?;
    Ok(Rational {
        num: -&a.num,
        den: a.den.clone(),
    })
}

/// `a + b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_add(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
    ctx.tick(2)?;
    if a.den == b.den {
        let n = iadd(ctx, &a.num, &b.num)?;
        return rational(ctx, n, a.den.clone());
    }
    let x = imul(ctx, &a.num, &b.den)?;
    let y = imul(ctx, &b.num, &a.den)?;
    let n = iadd(ctx, &x, &y)?;
    let d = imul(ctx, &a.den, &b.den)?;
    rational(ctx, n, d)
}

/// `a − b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_subtract(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
    let nb = r_negate(ctx, b)?;
    r_add(ctx, a, &nb)
}

/// `a · b`, cross-cancelling before multiplying.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_multiply(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
    ctx.tick(2)?;
    if a.num.is_zero() || b.num.is_zero() {
        return rational(ctx, BigInt::ZERO, BigInt::ONE);
    }
    let g1 = igcd(ctx, &a.num, &b.den)?;
    let g2 = igcd(ctx, &b.num, &a.den)?;
    let n1 = iexact(ctx, &a.num, &g1)?;
    let n2 = iexact(ctx, &b.num, &g2)?;
    let n = imul(ctx, &n1, &n2)?;
    let d1 = iexact(ctx, &a.den, &g2)?;
    let d2 = iexact(ctx, &b.den, &g1)?;
    let d = imul(ctx, &d1, &d2)?;
    ctx.allocate(2)?;
    Ok(Rational { num: n, den: d })
}

/// `1/a`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_inverse(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
    ctx.tick(1)?;
    demand(!a.num.is_zero(), Code::DivisionByZero, "rational inverse")?;
    ctx.allocate(2)?;
    Ok(if a.num.is_negative() {
        Rational {
            num: -&a.den,
            den: -&a.num,
        }
    } else {
        Rational {
            num: a.den.clone(),
            den: a.num.clone(),
        }
    })
}

/// `a / b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_divide(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
    let inv = r_inverse(ctx, b)?;
    r_multiply(ctx, a, &inv)
}

/// Comparison.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_compare(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Ordering> {
    ctx.tick(2)?;
    let x = imul(ctx, &a.num, &b.den)?;
    let y = imul(ctx, &b.num, &a.den)?;
    let d = isub(ctx, &x, &y)?;
    Ok(d.signum().cmp(&0))
}

/// `numerator / 2^k` in lowest terms (`k ≥ 0`).
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_dyadic(ctx: &mut Ctx, numerator: &BigInt, k: u64) -> Res<Rational> {
    ctx.tick(1)?;
    if numerator.is_zero() {
        return Ok(Rational::integer(BigInt::ZERO));
    }
    let t = numerator.trailing_zeros().unwrap_or(0).min(k);
    ctx.allocate(2)?;
    Ok(Rational {
        num: numerator.shr_floor(t),
        den: BigInt::ONE.shl(k - t),
    })
}

/// Whether `a` is an integer.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_is_integer(ctx: &mut Ctx, a: &Rational) -> Res<bool> {
    ctx.tick(1)?;
    Ok(a.den.is_one())
}

/// The sign of `a`: −1, 0 or 1.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_sign(ctx: &mut Ctx, a: &Rational) -> Res<i32> {
    ctx.tick(1)?;
    Ok(a.num.signum())
}

/// `|a|`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_abs(ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
    ctx.tick(1)?;
    if a.num.is_negative() {
        r_negate(ctx, a)
    } else {
        Ok(a.clone())
    }
}

/// The height `max(|numerator|, denominator)`.
pub fn r_height(a: &Rational) -> BigInt {
    let n = a.num.abs();
    if n > a.den { n } else { a.den.clone() }
}
