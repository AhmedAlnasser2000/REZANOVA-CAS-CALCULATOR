// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: canonical rationals (port of `core/rational.ts`): positive denominator, gcd 1, zero is 0/1.
//!
//! Canonical form makes equality structural. `new` reduces; `coprime` and `inverse` build what is reduced already.

use rezanova_bigint::{BigInt, cost};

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

    /// `n / d` for `d > 0` that shares no factor with `n` (so 1 when `n` is 0). The work counter is charged what
    /// [`Self::new`] charges, but the gcd, which would be 1, is not computed.
    fn coprime(ctx: &mut Ctx, n: BigInt, d: BigInt) -> Res<Rational> {
        ctx.allocate(2)?;
        ctx.charge(cost::gcd(&n, &d))?;
        debug_assert!(d.is_positive() && n.gcd(&d).is_one(), "a fraction is not reduced");
        Ok(Rational { num: n, den: d })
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

    /// The numerators of two whole numbers of one word each. Most of the engine's fractions are such numbers, so `add`,
    /// `sub` and `mul` compute them directly (BIGINT9 part A) and charge the sum of what their steps charge: each charge costs its
    /// work and one unit more. The tests compare the sums with the steps.
    #[inline]
    fn whole_words(&self, b: &Rational) -> Option<(i64, i64)> {
        if self.den.is_one() && b.den.is_one() {
            Some((self.num.to_i64()?, b.num.to_i64()?))
        } else {
            None
        }
    }

    /// `a + b`, cancelling through the denominators' gcd first (as the TypeScript kernel does).
    ///
    /// The result is reduced (Knuth, TAOCP vol. 2, §4.5.1). Let g = gcd(d₁, d₂) and n = n₁·d₂/g + n₂·d₁/g. A prime that
    /// divides both n and d₁/g does not divide d₂/g, so it divides n₁; but n₁/d₁ is reduced. The same holds for d₂/g. So
    /// all that n shares with the denominator is h = gcd(n, g), which is divided out. When n = 0 the denominators are equal,
    /// and the result is 0/1.
    pub fn add(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        if let Some((x, y)) = self.whole_words(b)
            && let Some(n) = x.checked_add(y)
        {
            // A product with 0 costs one unit in place of two, and no allocation.
            let zeros = u64::from(x == 0) + u64::from(y == 0);
            if ctx.charge_sum(23 - zeros, 25 - 2 * zeros) {
                return Ok(Rational::integer(BigInt::from(n)));
            }
        }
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
        Rational::coprime(ctx, nh, d)
    }

    /// `a − b`.
    pub fn sub(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        if let Some((x, y)) = self.whole_words(b)
            && let Some(n) = x.checked_sub(y)
        {
            let zeros = u64::from(x == 0) + u64::from(y == 0);
            if ctx.charge_sum(25 - zeros, 27 - 2 * zeros) {
                return Ok(Rational::integer(BigInt::from(n)));
            }
        }
        let nb = b.neg(ctx)?;
        self.add(ctx, &nb)
    }

    /// `a · b`, cancelling crosswise first. That leaves nothing in common: each numerator is reduced against its own
    /// denominator already, and against the other one here.
    pub fn mul(&self, ctx: &mut Ctx, b: &Rational) -> Res<Rational> {
        if self.is_zero() || b.is_zero() {
            ctx.tick(1)?;
            return Ok(Rational::zero());
        }
        if let Some((x, y)) = self.whole_words(b)
            && let Some(n) = x.checked_mul(y)
            && ctx.charge_sum(19, 21)
        {
            return Ok(Rational::integer(BigInt::from(n)));
        }
        let g = igcd(ctx, &self.num, &b.den)?;
        let h = igcd(ctx, &b.num, &self.den)?;
        let (an, bn) = (iexact(ctx, &self.num, &g)?, iexact(ctx, &b.num, &h)?);
        let (ad, bd) = (iexact(ctx, &self.den, &h)?, iexact(ctx, &b.den, &g)?);
        let n = imul(ctx, &an, &bn)?;
        let d = imul(ctx, &ad, &bd)?;
        Rational::coprime(ctx, n, d)
    }

    /// `1 / a`; fails for zero. A reduced fraction stays reduced when it is turned over; only the sign moves. The work
    /// counter is charged what [`Self::new`] charges.
    pub fn inverse(&self, ctx: &mut Ctx) -> Res<Rational> {
        demand(!self.is_zero(), Code::DivisionByZero, "rational denominator")?;
        // 1 and −1 are their own inverses, and by far the most frequent ones. For −1 the steps change two signs.
        if self.den.is_one()
            && let Some(x @ (1 | -1)) = self.num.to_i64()
            && (if x == 1 {
                ctx.charge_sum(3, 3)
            } else {
                ctx.charge_sum(7, 7)
            })
        {
            return Ok(self.clone());
        }
        ctx.allocate(2)?;
        let (num, den) = if self.num.is_negative() {
            (ineg(ctx, &self.den)?, ineg(ctx, &self.num)?)
        } else {
            (self.den.clone(), self.num.clone())
        };
        ctx.charge(cost::gcd(&num, &den))?;
        Ok(Rational { num, den })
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

    /// The referee: `add`, `mul`, `inverse` and `sub` with the result reduced once more by `new`, as they were until 2026-12-24.
    fn reducing(op: u8, c: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        match op {
            0 => {
                let g = igcd(c, &a.den, &b.den)?;
                let (ad, bd) = (iexact(c, &a.den, &g)?, iexact(c, &b.den, &g)?);
                let (left, right) = (imul(c, &a.num, &bd)?, imul(c, &b.num, &ad)?);
                let n = iadd(c, &left, &right)?;
                let h = igcd(c, &n, &g)?;
                let h = if h.is_zero() { BigInt::ONE } else { h };
                let bh = iexact(c, &b.den, &h)?;
                let d = imul(c, &ad, &bh)?;
                let nh = iexact(c, &n, &h)?;
                Rational::new(c, &nh, &d)
            }
            1 => {
                if a.is_zero() || b.is_zero() {
                    c.tick(1)?;
                    return Ok(Rational::zero());
                }
                let (g, h) = (igcd(c, &a.num, &b.den)?, igcd(c, &b.num, &a.den)?);
                let (an, bn) = (iexact(c, &a.num, &g)?, iexact(c, &b.num, &h)?);
                let (ad, bd) = (iexact(c, &a.den, &h)?, iexact(c, &b.den, &g)?);
                let (n, d) = (imul(c, &an, &bn)?, imul(c, &ad, &bd)?);
                Rational::new(c, &n, &d)
            }
            2 => Rational::new(c, &a.den, &a.num),
            _ => {
                let nb = Rational {
                    num: ineg(c, &b.num)?,
                    den: b.den.clone(),
                };
                reducing(0, c, a, &nb)
            }
        }
    }

    fn direct(op: u8, c: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        match op {
            0 => a.add(c, b),
            1 => a.mul(c, b),
            2 => a.inverse(c),
            _ => a.sub(c, b),
        }
    }

    /// Whole numbers around the length where one word no longer holds them, their sums or their products.
    fn whole_numbers() -> alloc::vec::Vec<Rational> {
        let mut all = alloc::vec::Vec::new();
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
        all.push(Rational::integer(BigInt::from(i64::MIN)));
        all.push(Rational::integer(BigInt::from(u64::MAX)));
        all.push(Rational::integer(BigInt::ONE.shl(130)));
        all
    }

    /// Fractions with many common factors between them, from one digit to about 500 bits, with both signs and zero.
    fn fractions() -> alloc::vec::Vec<Rational> {
        let mut state = 7_u64;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            state >> 33
        };
        let c = &mut ctx();
        let mut all = alloc::vec![
            Rational::zero(),
            Rational::one(),
            q(c, -1, 1),
            q(c, -3, 2),
            q(c, 5, 6),
            q(c, -5, 6),
            q(c, 1, 6)
        ];
        all.extend(whole_numbers());
        for size in [1, 1, 2, 3, 6, 12] {
            for _ in 0..5 {
                let mut part = || {
                    let mut n = BigInt::from(1 + next() % 50);
                    for _ in 0..size {
                        // Small primes make shared factors likely; the word makes the numbers long.
                        n = &(&n * &BigInt::from([2, 3, 5, 7, 12, 210][(next() % 6) as usize]))
                            * &BigInt::from(1 + next() % 1_000_003);
                    }
                    n
                };
                let (n, d) = (part(), part());
                let n = if next() % 2 == 0 { -&n } else { n };
                all.push(Rational::new(c, &n, &d).unwrap());
            }
        }
        all
    }

    #[test]
    fn skipping_the_last_gcd_changes_no_value_and_no_count() {
        let all = fractions();
        for a in &all {
            for b in &all {
                for op in 0..4 {
                    let (old, new) = (&mut ctx(), &mut ctx());
                    let (x, y) = (reducing(op, old, a, b), direct(op, new, a, b));
                    assert_eq!(
                        x.as_ref().map_err(|e| e.code),
                        y.as_ref().map_err(|e| e.code),
                        "{op}: {a:?} {b:?}"
                    );
                    assert_eq!(old.usage(), new.usage(), "{op}: {a:?} {b:?}");
                    if let Ok(y) = y {
                        assert!(
                            y.den.is_positive() && y.num.gcd(&y.den).is_one(),
                            "{op}: {y:?} is reduced"
                        );
                    }
                }
            }
        }
    }

    /// A context that has stopped stays stopped, even when its budgets would cover the sum of a short path.
    #[test]
    fn the_short_paths_do_not_run_after_a_stop() {
        let c = &mut Ctx::new(Limits {
            work: 100,
            allocation: 100,
        });
        let stop = c.tick(101).unwrap_err().code;
        let (one, two) = (Rational::one(), Rational::integer(BigInt::from(2)));
        for op in 0..4 {
            assert_eq!(direct(op, c, &one, &two).unwrap_err().code, stop, "{op}");
            assert_eq!(c.usage(), Default::default(), "{op}");
        }
    }

    /// With every possible limit on the work, both stop at the same point with the same count.
    #[test]
    fn a_tight_limit_stops_at_the_same_point() {
        let (all, whole) = (fractions(), whole_numbers());
        let zero = Rational::zero();
        // Negative, with a long numerator over a short denominator: `inverse` negates both, and their order counts.
        let long = Rational {
            num: -&BigInt::ONE.shl(200),
            den: BigInt::from(3),
        };
        for (a, b) in [
            (&all[3], &all[5]),
            (&all[4], &all[5]),
            (&all[12], &all[20]),
            (&all[27], &all[31]),
            (&long, &all[5]),
            // The short path: two numbers, with zeros, a sum and a product that no longer fit one word.
            (&whole[2], &whole[5]),
            (&zero, &whole[2]),
            (&whole[2], &zero),
            (&zero, &zero),
            (&whole[2], &whole[3]),
            (&whole[16], &whole[16]),
            // 1 and −1 turned over; the smallest word taken away, whose negative needs 64 bits.
            (&whole[0], &whole[18]),
            (&whole[1], &whole[18]),
        ] {
            for op in 0..4 {
                if op == 2 && a.is_zero() {
                    continue;
                }
                let free = &mut ctx();
                direct(op, free, a, b).unwrap();
                let total = free.usage();
                // Every limit on the work, then every limit on the allocation.
                for n in 0..=total.work + total.allocation {
                    let work = n.min(total.work);
                    let allocation = if n <= total.work {
                        total.allocation - u64::from(n % 3 == 0 && total.allocation > 0)
                    } else {
                        n - total.work - 1
                    };
                    let limits = Limits { work, allocation };
                    let (old, new) = (&mut Ctx::new(limits), &mut Ctx::new(limits));
                    let (x, y) = (reducing(op, old, a, b), direct(op, new, a, b));
                    assert_eq!(
                        x.map_err(|e| e.code),
                        y.map_err(|e| e.code),
                        "{op}, {limits:?} of {total:?}"
                    );
                    assert_eq!(old.usage(), new.usage(), "{op}, {limits:?} of {total:?}");
                }
            }
        }
    }
}
