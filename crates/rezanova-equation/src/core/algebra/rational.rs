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

/// The numerators of two whole numbers of one word each. Most of the engine's fractions are such numbers, so `r_add` and
/// `r_multiply` compute them directly (BIGINT9 part A) and charge the sum of what their steps charge:
/// each charge costs its work and one unit more. The tests compare the sums with the steps.
#[inline]
fn whole_words(a: &Rational, b: &Rational) -> Option<(i64, i64)> {
    if a.den.is_one() && b.den.is_one() {
        Some((a.num.to_i64()?, b.num.to_i64()?))
    } else {
        None
    }
}

/// `a + b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn r_add(ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
    if let Some((x, y)) = whole_words(a, b)
        && let Some(n) = x.checked_add(y)
        && ctx.charge_sum(9, 5)
    {
        return Ok(Rational::integer(BigInt::from(n)));
    }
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
    // A zero has fewer steps and is left to them.
    if let Some((x, y)) = whole_words(a, b)
        && x != 0
        && y != 0
        && let Some(n) = x.checked_mul(y)
        && ctx.charge_sum(19, 20)
    {
        return Ok(Rational::integer(BigInt::from(n)));
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// `a + b` and `a · b` step by step, as they were until 2026-12-24: the referee of the short paths.
    fn in_steps(op: u8, c: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        c.tick(2)?;
        match op {
            0 => {
                if a.den == b.den {
                    let n = iadd(c, &a.num, &b.num)?;
                    return rational(c, n, a.den.clone());
                }
                let (x, y) = (imul(c, &a.num, &b.den)?, imul(c, &b.num, &a.den)?);
                let n = iadd(c, &x, &y)?;
                let d = imul(c, &a.den, &b.den)?;
                rational(c, n, d)
            }
            _ => {
                if a.num.is_zero() || b.num.is_zero() {
                    return rational(c, BigInt::ZERO, BigInt::ONE);
                }
                let (g1, g2) = (igcd(c, &a.num, &b.den)?, igcd(c, &b.num, &a.den)?);
                let (n1, n2) = (iexact(c, &a.num, &g1)?, iexact(c, &b.num, &g2)?);
                let n = imul(c, &n1, &n2)?;
                let (d1, d2) = (iexact(c, &a.den, &g2)?, iexact(c, &b.den, &g1)?);
                let d = imul(c, &d1, &d2)?;
                c.allocate(2)?;
                Ok(Rational { num: n, den: d })
            }
        }
    }

    fn now(op: u8, c: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        if op == 0 { r_add(c, a, b) } else { r_multiply(c, a, b) }
    }

    /// Whole numbers around the length of one word, and fractions with and without common factors.
    fn numbers() -> Vec<Rational> {
        let mut all = vec![
            Rational::integer(BigInt::ZERO),
            Rational::integer(BigInt::from(i64::MIN)),
        ];
        for n in [
            1,
            2,
            7,
            1 << 31,
            3_037_000_499,
            3_037_000_500,
            1 << 32,
            1 << 62,
            i64::MAX,
        ] {
            all.push(Rational::integer(BigInt::from(n)));
            all.push(Rational::integer(BigInt::from(-n)));
        }
        all.push(Rational::integer(BigInt::from(u64::MAX)));
        all.push(Rational::integer(BigInt::ONE.shl(130)));
        let c = &mut Ctx::new(u64::MAX, u64::MAX);
        for (n, d) in [
            (1, 2),
            (-3, 2),
            (5, 6),
            (-5, 6),
            (1, 6),
            (35, 4),
            (4, 35),
            (i64::MAX, 2),
        ] {
            all.push(rational(c, BigInt::from(n), BigInt::from(d)).unwrap());
        }
        all
    }

    /// A context that has stopped stays stopped, even when its budgets would cover the sum of a short path.
    #[test]
    fn the_short_paths_do_not_run_after_a_stop() {
        let c = &mut Ctx::new(100, 100);
        let stop = c.tick(101).unwrap_err().code;
        let (one, two) = (Rational::integer(BigInt::ONE), Rational::integer(BigInt::from(2)));
        for op in 0..2 {
            assert_eq!(now(op, c, &one, &two).unwrap_err().code, stop, "{op}");
            assert_eq!(c.usage(), (0, 0), "{op}");
        }
    }

    /// The same value, work, allocation and stopping point, with every possible limit on either.
    #[test]
    fn the_short_paths_change_no_value_and_no_count() {
        let all = numbers();
        for a in &all {
            for b in &all {
                for op in 0..2 {
                    let free = &mut Ctx::new(u64::MAX, u64::MAX);
                    let value = in_steps(op, free, a, b).unwrap();
                    let (work, allocation) = free.usage();
                    // Without limits first: at a limit, a sum that is too high would only never be charged.
                    let unlimited = &mut Ctx::new(u64::MAX, u64::MAX);
                    assert_eq!(now(op, unlimited, a, b).unwrap(), value, "{op}: {a:?} {b:?}");
                    assert_eq!(unlimited.usage(), free.usage(), "{op}: {a:?} {b:?}");
                    for n in 0..=work + allocation + 1 {
                        let (w, l) = if n <= work {
                            (n, allocation)
                        } else {
                            (work, n - work - 1)
                        };
                        let (old, new) = (&mut Ctx::new(w, l), &mut Ctx::new(w, l));
                        let (x, y) = (in_steps(op, old, a, b), now(op, new, a, b));
                        let at = format!("{op}: {a:?} {b:?}, limits {w} and {l} of {work} and {allocation}");
                        assert_eq!(x.is_ok(), w == work && l == allocation, "{at}");
                        assert_eq!(x.map_err(|e| e.code), y.map_err(|e| e.code), "{at}");
                        let used = |c: &Ctx| (c.usage(), c.stopped());
                        assert_eq!(used(old), used(new), "{at}");
                    }
                }
            }
        }
    }
}
