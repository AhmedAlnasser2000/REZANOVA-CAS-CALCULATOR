// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1 (G4): real quadratic fields Q(√d), and the `RealField` operations the readability algebra needs from Q and
//! from Q(√d): exact signs, square roots within the field, and the rational components of an element.
//!
//! An element of Q(√d) is a + b·√d with rational a and b. Here d > 1 is an integer that is not a perfect square, so
//! the field is real and a + b·√d = 0 only when a = b = 0. Square factors are removed from d by trial division and
//! a final perfect-square check, so √8 is written 2√2. A large unfactored cofactor may keep a square factor, which
//! is still correct, just less simplified.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::integer::{iexact, imul};
use crate::rational::Rational;

/// a + b·√d.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quad {
    /// The rational part.
    pub a: Rational,
    /// The coefficient of √d.
    pub b: Rational,
}

/// The outcome of a square root taken within a field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sqrt<E> {
    /// The nonnegative square root, in the field.
    Root(E),
    /// The square root exists only in Q(√core), a different field (from Q only).
    Needs(BigInt),
    /// No real square root in reach (a negative value, or one that needs a second square root).
    Unavailable,
}

/// The operations on a real field (Q or Q(√d)) that the readability algebra uses.
pub trait RealField: Field + Clone {
    /// The sign of an element: −1, 0 or 1.
    fn sign(&self, ctx: &mut Ctx, a: &Self::E) -> Res<i8>;
    /// The square root of an element, within this field when possible.
    fn sqrt(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Sqrt<Self::E>>;
    /// A rational number as an element.
    fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<Self::E>;
    /// The rational components (one for Q; a and b for Q(√d)).
    fn components(&self, a: &Self::E) -> Vec<Rational>;
    /// The element as a + b·√d (b = 0 in Q), for records.
    fn quad(&self, a: &Self::E) -> Quad;
    /// The field's d (1 for Q).
    fn radicand(&self) -> BigInt;
    /// The conjugate (the element itself in Q).
    fn conjugate_of(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
    /// An element read back from a + b·√d; fails when it is not in this field.
    fn read_quad(&self, q: &Quad) -> Res<Self::E>;
}

/// `n = s²·core` with the square factors found by trial division up to 1,000 and a final perfect-square check.
pub fn square_core(ctx: &mut Ctx, n: &BigInt) -> Res<(BigInt, BigInt)> {
    demand(n.is_positive(), Code::InvalidInput, "square core of a positive integer")?;
    let (mut s, mut core) = (BigInt::ONE, n.clone());
    let mut p = 2u64;
    while p <= 1000 {
        ctx.tick(1)?;
        let pp = BigInt::from(p * p);
        while core.div_rem_trunc(&pp).1.is_zero() {
            core = iexact(ctx, &core, &pp)?;
            s = imul(ctx, &s, &BigInt::from(p))?;
        }
        p += 1;
    }
    if let Some(r) = core.isqrt()
        && &r * &r == core
    {
        s = imul(ctx, &s, &r)?;
        core = BigInt::ONE;
    }
    Ok((s, core))
}

/// The square root of a nonnegative rational within Q, or the core c of the field Q(√c) that holds it.
fn rational_sqrt(ctx: &mut Ctx, q: &Rational) -> Res<Sqrt<Rational>> {
    if q.is_zero() {
        return Ok(Sqrt::Root(Rational::zero()));
    }
    if q.numerator().is_negative() {
        return Ok(Sqrt::Unavailable);
    }
    // q = n/m = n·m / m², so √q = s·√core / m.
    let nm = imul(ctx, q.numerator(), q.denominator())?;
    let (s, core) = square_core(ctx, &nm)?;
    if core.is_one() {
        return Ok(Sqrt::Root(Rational::new(ctx, &s, q.denominator())?));
    }
    Ok(Sqrt::Needs(core))
}

impl RealField for RationalField {
    fn sign(&self, _ctx: &mut Ctx, a: &Rational) -> Res<i8> {
        Ok(a.numerator().signum() as i8)
    }
    fn sqrt(&self, ctx: &mut Ctx, a: &Rational) -> Res<Sqrt<Rational>> {
        rational_sqrt(ctx, a)
    }
    fn rational(&self, _ctx: &mut Ctx, q: &Rational) -> Res<Rational> {
        Ok(q.clone())
    }
    fn components(&self, a: &Rational) -> Vec<Rational> {
        alloc::vec![a.clone()]
    }
    fn quad(&self, a: &Rational) -> Quad {
        Quad {
            a: a.clone(),
            b: Rational::zero(),
        }
    }
    fn radicand(&self) -> BigInt {
        BigInt::ONE
    }
    fn conjugate_of(&self, _ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        Ok(a.clone())
    }
    fn read_quad(&self, q: &Quad) -> Res<Rational> {
        demand(
            q.b.is_zero(),
            Code::InvalidInput,
            "an irrational number where Q was expected",
        )?;
        Ok(q.a.clone())
    }
}

/// Q(√d) for an integer d > 1 that is not a perfect square.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticField {
    d: BigInt,
}

impl QuadraticField {
    /// Q(√d); fails unless d > 1 and d is not a perfect square.
    pub fn new(d: &BigInt) -> Res<QuadraticField> {
        let ok = *d > BigInt::ONE && d.isqrt().is_some_and(|r| &r * &r != *d);
        demand(
            ok,
            Code::InvalidInput,
            "a real quadratic field needs a non-square d > 1",
        )?;
        Ok(QuadraticField { d: d.clone() })
    }
    /// √d.
    pub fn root(&self) -> Quad {
        Quad {
            a: Rational::zero(),
            b: Rational::one(),
        }
    }
    /// The conjugate a − b·√d.
    pub fn conjugate(&self, ctx: &mut Ctx, x: &Quad) -> Res<Quad> {
        Ok(Quad {
            a: x.a.clone(),
            b: x.b.neg(ctx)?,
        })
    }
    /// a² − d·b², the norm to Q.
    pub fn norm(&self, ctx: &mut Ctx, x: &Quad) -> Res<Rational> {
        let aa = x.a.mul(ctx, &x.a)?;
        let bb = x.b.mul(ctx, &x.b)?;
        let dbb = bb.mul(ctx, &Rational::integer(self.d.clone()))?;
        aa.sub(ctx, &dbb)
    }
}

impl Ring for QuadraticField {
    type E = Quad;
    fn zero(&self) -> Quad {
        Quad {
            a: Rational::zero(),
            b: Rational::zero(),
        }
    }
    fn one(&self) -> Quad {
        Quad {
            a: Rational::one(),
            b: Rational::zero(),
        }
    }
    fn of_integer(&self, _ctx: &mut Ctx, n: &BigInt) -> Res<Quad> {
        Ok(Quad {
            a: Rational::integer(n.clone()),
            b: Rational::zero(),
        })
    }
    fn add(&self, ctx: &mut Ctx, x: &Quad, y: &Quad) -> Res<Quad> {
        Ok(Quad {
            a: x.a.add(ctx, &y.a)?,
            b: x.b.add(ctx, &y.b)?,
        })
    }
    fn sub(&self, ctx: &mut Ctx, x: &Quad, y: &Quad) -> Res<Quad> {
        Ok(Quad {
            a: x.a.sub(ctx, &y.a)?,
            b: x.b.sub(ctx, &y.b)?,
        })
    }
    fn neg(&self, ctx: &mut Ctx, x: &Quad) -> Res<Quad> {
        Ok(Quad {
            a: x.a.neg(ctx)?,
            b: x.b.neg(ctx)?,
        })
    }
    fn mul(&self, ctx: &mut Ctx, x: &Quad, y: &Quad) -> Res<Quad> {
        let (aa, bb) = (x.a.mul(ctx, &y.a)?, x.b.mul(ctx, &y.b)?);
        let dbb = bb.mul(ctx, &Rational::integer(self.d.clone()))?;
        let (ab, ba) = (x.a.mul(ctx, &y.b)?, x.b.mul(ctx, &y.a)?);
        Ok(Quad {
            a: aa.add(ctx, &dbb)?,
            b: ab.add(ctx, &ba)?,
        })
    }
    fn is_zero(&self, x: &Quad) -> bool {
        x.a.is_zero() && x.b.is_zero()
    }
}

impl IntegralDomain for QuadraticField {
    fn exact_divide(&self, ctx: &mut Ctx, x: &Quad, y: &Quad) -> Res<Quad> {
        let inv = self.inverse(ctx, y)?;
        self.mul(ctx, x, &inv)
    }
}

impl Field for QuadraticField {
    fn inverse(&self, ctx: &mut Ctx, x: &Quad) -> Res<Quad> {
        demand(!self.is_zero(x), Code::DivisionByZero, "quadratic field inverse")?;
        let n = self.norm(ctx, x)?;
        Ok(Quad {
            a: x.a.div(ctx, &n)?,
            b: x.b.neg(ctx)?.div(ctx, &n)?,
        })
    }
}

impl RealField for QuadraticField {
    fn sign(&self, ctx: &mut Ctx, x: &Quad) -> Res<i8> {
        let (sa, sb) = (x.a.numerator().signum() as i8, x.b.numerator().signum() as i8);
        if sb == 0 || sa == sb {
            return Ok(if sa == 0 { sb } else { sa });
        }
        if sa == 0 {
            return Ok(sb);
        }
        // Opposite signs: the larger of a² and d·b² decides (they differ, d not being a square).
        let n = self.norm(ctx, x)?;
        Ok(if n.numerator().is_positive() { sa } else { sb })
    }
    fn sqrt(&self, ctx: &mut Ctx, x: &Quad) -> Res<Sqrt<Quad>> {
        if self.sign(ctx, x)? < 0 {
            return Ok(Sqrt::Unavailable);
        }
        if x.b.is_zero() {
            // √a lies in Q(√d) when a or a/d is a rational square.
            if let Sqrt::Root(r) = rational_sqrt(ctx, &x.a)? {
                return Ok(Sqrt::Root(Quad {
                    a: r,
                    b: Rational::zero(),
                }));
            }
            let over = x.a.div(ctx, &Rational::integer(self.d.clone()))?;
            if let Sqrt::Root(t) = rational_sqrt(ctx, &over)? {
                return Ok(Sqrt::Root(Quad {
                    a: Rational::zero(),
                    b: t,
                }));
            }
            return Ok(Sqrt::Unavailable);
        }
        // (p + q√d)² = a + b√d needs p² + d·q² = a and 2pq = b, so p² = (a ± n)/2 with n² = a² − d·b².
        let norm = self.norm(ctx, x)?;
        let Sqrt::Root(n) = rational_sqrt(ctx, &norm)? else {
            return Ok(Sqrt::Unavailable);
        };
        let two = Rational::integer(BigInt::from(2));
        for candidate in [x.a.add(ctx, &n)?, x.a.sub(ctx, &n)?] {
            let pp = candidate.div(ctx, &two)?;
            if let Sqrt::Root(p) = rational_sqrt(ctx, &pp)?
                && !p.is_zero()
            {
                let twice = p.mul(ctx, &two)?;
                let q = x.b.div(ctx, &twice)?;
                let root = Quad { a: p, b: q };
                let check = self.mul(ctx, &root, &root)?;
                if check == *x {
                    let positive = self.sign(ctx, &root)? >= 0;
                    return Ok(Sqrt::Root(if positive { root } else { self.neg(ctx, &root)? }));
                }
            }
        }
        Ok(Sqrt::Unavailable)
    }
    fn rational(&self, _ctx: &mut Ctx, q: &Rational) -> Res<Quad> {
        Ok(Quad {
            a: q.clone(),
            b: Rational::zero(),
        })
    }
    fn components(&self, x: &Quad) -> Vec<Rational> {
        alloc::vec![x.a.clone(), x.b.clone()]
    }
    fn quad(&self, x: &Quad) -> Quad {
        x.clone()
    }
    fn radicand(&self) -> BigInt {
        self.d.clone()
    }
    fn conjugate_of(&self, ctx: &mut Ctx, a: &Quad) -> Res<Quad> {
        self.conjugate(ctx, a)
    }
    fn read_quad(&self, q: &Quad) -> Res<Quad> {
        Ok(q.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;

    fn q(c: &mut Ctx, n: i64, d: i64) -> Rational {
        Rational::new(c, &BigInt::from(n), &BigInt::from(d)).unwrap()
    }

    #[test]
    fn cores_signs_and_square_roots() {
        let mut c = Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let c = &mut c;
        assert_eq!(
            square_core(c, &BigInt::from(72)).unwrap(),
            (BigInt::from(6), BigInt::from(2))
        );
        assert_eq!(
            square_core(c, &BigInt::from(49)).unwrap(),
            (BigInt::from(7), BigInt::ONE)
        );
        let k = QuadraticField::new(&BigInt::from(2)).unwrap();
        assert!(QuadraticField::new(&BigInt::from(4)).is_err());
        // 3 − 2√2 > 0, 1 − √2 < 0, √2 − 1 > 0.
        let (three, minus_two, one, minus_one) = (q(c, 3, 1), q(c, -2, 1), q(c, 1, 1), q(c, -1, 1));
        let x = Quad { a: three, b: minus_two };
        assert_eq!(k.sign(c, &x).unwrap(), 1);
        assert_eq!(
            k.sign(
                c,
                &Quad {
                    a: one.clone(),
                    b: minus_one.clone()
                }
            )
            .unwrap(),
            -1
        );
        // √(3 − 2√2) = √2 − 1.
        assert_eq!(k.sqrt(c, &x).unwrap(), Sqrt::Root(Quad { a: minus_one, b: one }));
        // √(1/8) = √2/4; √3 is not in Q(√2); √(9/4) = 3/2 from Q.
        let (eighth, quarter, zero, three_r) = (q(c, 1, 8), q(c, 1, 4), q(c, 0, 1), q(c, 3, 1));
        let e = k.rational(c, &eighth).unwrap();
        assert_eq!(k.sqrt(c, &e).unwrap(), Sqrt::Root(Quad { a: zero, b: quarter }));
        let t = k.rational(c, &three_r).unwrap();
        assert_eq!(k.sqrt(c, &t).unwrap(), Sqrt::Unavailable);
        let (nine_quarters, three_halves, three_quarters) = (q(c, 9, 4), q(c, 3, 2), q(c, 3, 4));
        assert_eq!(RationalField.sqrt(c, &nine_quarters).unwrap(), Sqrt::Root(three_halves));
        assert_eq!(
            RationalField.sqrt(c, &three_quarters).unwrap(),
            Sqrt::Needs(BigInt::from(3))
        );
        // Field laws on a sample.
        let (third, five_sevenths) = (q(c, 1, 3), q(c, 5, 7));
        let y = Quad {
            a: third,
            b: five_sevenths,
        };
        let inv = k.inverse(c, &y).unwrap();
        assert_eq!(k.mul(c, &y, &inv).unwrap(), k.one());
        let xy = k.mul(c, &x, &y).unwrap();
        assert_eq!(k.exact_divide(c, &xy, &y).unwrap(), x);
    }
}
