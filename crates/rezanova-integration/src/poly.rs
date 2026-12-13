// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: dense univariate polynomials (port of `core/polynomial.ts`, `polynomial-domain.ts`, `pseudo-division.ts`,
//! `monic-division.ts`, `polynomial-division.ts`).
//!
//! Coefficients run from degree 0 upward with trailing zeros trimmed, so the zero polynomial has no coefficients and
//! degree −1; values are canonical and equality is structural. A [`PolyRing`] over any [`Ring`] is itself a ring, so
//! polynomials over polynomials (for example Q[x][t]) need no special type.
//!
//! The monic GCD, the minimal Bézout cofactors, quotients, remainders and pseudo-division are unique once normalized,
//! so they are computed directly; the TypeScript kernel's interchangeable fast paths and per-step re-verification
//! are not repeated (final answers are verified independently, PORT1 G3).

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, Ring, ring_power};

/// A polynomial: coefficients from degree 0 upward, trailing zeros trimmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Poly<E> {
    c: Vec<E>,
}

impl<E> Poly<E> {
    /// The coefficients, from degree 0 upward (empty for zero).
    pub fn coefficients(&self) -> &[E] {
        &self.c
    }

    /// The degree, −1 for zero.
    pub fn degree(&self) -> isize {
        self.c.len() as isize - 1
    }

    /// Whether this is the zero polynomial.
    pub fn is_zero(&self) -> bool {
        self.c.is_empty()
    }

    /// The leading coefficient, if any.
    pub fn leading(&self) -> Option<&E> {
        self.c.last()
    }

    /// The coefficient of `x^k` (`None` above the degree).
    pub fn coefficient(&self, k: usize) -> Option<&E> {
        self.c.get(k)
    }
}

/// Polynomials in one named variable over `base`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolyRing<R> {
    /// The coefficient ring.
    pub base: R,
    /// The variable's name (`[A-Za-z][A-Za-z0-9_]{0,63}`).
    pub variable: String,
}

/// Whether `name` is a valid indeterminate name.
pub fn valid_variable(name: &str) -> bool {
    let b = name.as_bytes();
    !b.is_empty()
        && b.len() <= 64
        && b[0].is_ascii_alphabetic()
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
}

impl<R: Ring> PolyRing<R> {
    /// The ring of polynomials in `variable` over `base`.
    pub fn new(base: R, variable: &str) -> Res<PolyRing<R>> {
        demand(
            valid_variable(variable),
            Code::InvalidInput,
            "invalid indeterminate name",
        )?;
        Ok(PolyRing {
            base,
            variable: String::from(variable),
        })
    }

    /// A polynomial from coefficients (degree 0 upward), trimming trailing zeros.
    pub fn make(&self, ctx: &mut Ctx, mut c: Vec<R::E>) -> Res<Poly<R::E>> {
        ctx.allocate(c.len() as u64 + 1)?;
        while c.last().is_some_and(|v| self.base.is_zero(v)) {
            c.pop();
        }
        Ok(Poly { c })
    }

    /// The constant `v`.
    pub fn constant(&self, ctx: &mut Ctx, v: R::E) -> Res<Poly<R::E>> {
        self.make(ctx, vec![v])
    }

    /// `v · x^k`.
    pub fn monomial(&self, ctx: &mut Ctx, v: R::E, k: usize) -> Res<Poly<R::E>> {
        ctx.allocate(k as u64 + 1)?;
        let mut c = vec![self.base.zero(); k];
        c.push(v);
        self.make(ctx, c)
    }

    /// The variable `x`.
    pub fn x(&self, ctx: &mut Ctx) -> Res<Poly<R::E>> {
        self.monomial(ctx, self.base.one(), 1)
    }

    /// `a · v` for a scalar `v`.
    pub fn scale(&self, ctx: &mut Ctx, a: &Poly<R::E>, v: &R::E) -> Res<Poly<R::E>> {
        ctx.allocate(a.c.len() as u64)?;
        let mut out = Vec::with_capacity(a.c.len());
        for c in &a.c {
            out.push(self.base.mul(ctx, c, v)?);
        }
        self.make(ctx, out)
    }

    /// The formal derivative.
    pub fn derivative(&self, ctx: &mut Ctx, a: &Poly<R::E>) -> Res<Poly<R::E>> {
        ctx.allocate(a.c.len() as u64)?;
        let mut out = Vec::with_capacity(a.c.len().saturating_sub(1));
        for (i, c) in a.c.iter().enumerate().skip(1) {
            let k = self.base.of_integer(ctx, &BigInt::from(i as u64))?;
            out.push(self.base.mul(ctx, c, &k)?);
        }
        self.make(ctx, out)
    }

    /// `a^exponent` by square-and-multiply.
    pub fn power(&self, ctx: &mut Ctx, a: &Poly<R::E>, exponent: u64) -> Res<Poly<R::E>> {
        ring_power(ctx, self, a, exponent)
    }

    /// `a(v)` by Horner's rule.
    pub fn evaluate(&self, ctx: &mut Ctx, a: &Poly<R::E>, v: &R::E) -> Res<R::E> {
        let mut out = self.base.zero();
        for c in a.c.iter().rev() {
            let t = self.base.mul(ctx, &out, v)?;
            out = self.base.add(ctx, &t, c)?;
        }
        Ok(out)
    }

    /// The leading coefficient; fails for zero.
    pub fn leading(&self, a: &Poly<R::E>) -> Res<R::E> {
        match a.c.last() {
            Some(v) => Ok(v.clone()),
            None => crate::execution::fail(Code::InvalidInput, "zero polynomial has no leading coefficient"),
        }
    }
}

impl<R: Ring> Ring for PolyRing<R> {
    type E = Poly<R::E>;
    fn zero(&self) -> Poly<R::E> {
        Poly { c: Vec::new() }
    }
    fn one(&self) -> Poly<R::E> {
        Poly {
            c: vec![self.base.one()],
        }
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Poly<R::E>> {
        let v = self.base.of_integer(ctx, n)?;
        self.constant(ctx, v)
    }
    fn add(&self, ctx: &mut Ctx, a: &Poly<R::E>, b: &Poly<R::E>) -> Res<Poly<R::E>> {
        let n = a.c.len().max(b.c.len());
        ctx.allocate(n as u64)?;
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(match (a.c.get(i), b.c.get(i)) {
                (Some(x), Some(y)) => self.base.add(ctx, x, y)?,
                (Some(x), None) => x.clone(),
                (None, Some(y)) => y.clone(),
                (None, None) => self.base.zero(),
            });
        }
        self.make(ctx, out)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Poly<R::E>, b: &Poly<R::E>) -> Res<Poly<R::E>> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Poly<R::E>) -> Res<Poly<R::E>> {
        ctx.allocate(a.c.len() as u64)?;
        let mut out = Vec::with_capacity(a.c.len());
        for c in &a.c {
            out.push(self.base.neg(ctx, c)?);
        }
        self.make(ctx, out)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Poly<R::E>, b: &Poly<R::E>) -> Res<Poly<R::E>> {
        if a.c.is_empty() || b.c.is_empty() {
            return Ok(self.zero());
        }
        let n = a.c.len() + b.c.len() - 1;
        ctx.allocate(n as u64)?;
        let mut out = vec![self.base.zero(); n];
        for (i, x) in a.c.iter().enumerate() {
            for (j, y) in b.c.iter().enumerate() {
                ctx.tick(1)?;
                let t = self.base.mul(ctx, x, y)?;
                out[i + j] = self.base.add(ctx, &out[i + j], &t)?;
            }
        }
        self.make(ctx, out)
    }
    fn is_zero(&self, a: &Poly<R::E>) -> bool {
        a.c.is_empty()
    }
}

impl<R: IntegralDomain> IntegralDomain for PolyRing<R> {
    /// Exact division over an integral domain (the TypeScript `PolynomialDomain.exactDivide`).
    fn exact_divide(&self, ctx: &mut Ctx, a: &Poly<R::E>, b: &Poly<R::E>) -> Res<Poly<R::E>> {
        demand(!b.is_zero(), Code::DivisionByZero, "polynomial domain divisor")?;
        let lb = self.leading(b)?;
        let mut remainder = a.clone();
        let mut quotient = self.zero();
        while !remainder.is_zero() && remainder.degree() >= b.degree() {
            ctx.tick(1)?;
            let offset = (remainder.degree() - b.degree()) as usize;
            let lr = self.leading(&remainder)?;
            let v = self.base.exact_divide(ctx, &lr, &lb)?;
            let term = self.monomial(ctx, v, offset)?;
            quotient = self.add(ctx, &quotient, &term)?;
            let tb = self.mul(ctx, &term, b)?;
            remainder = self.sub(ctx, &remainder, &tb)?;
        }
        demand(
            remainder.is_zero(),
            Code::NonexactDivision,
            "polynomial domain remainder",
        )?;
        Ok(quotient)
    }
}

/// A quotient and remainder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Division<E> {
    /// The quotient.
    pub quotient: Poly<E>,
    /// The remainder, of lower degree than the divisor.
    pub remainder: Poly<E>,
}

/// Division with remainder over a field.
pub fn divide<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Division<F::E>> {
    demand(!b.is_zero(), Code::DivisionByZero, "polynomial divisor")?;
    let db = b.c.len() - 1;
    let n = (a.c.len() + 1).saturating_sub(b.c.len());
    ctx.allocate((n + a.c.len()) as u64)?;
    let mut q = vec![r.base.zero(); n];
    let mut rem = a.c.clone();
    let inv = r.base.inverse(ctx, &b.c[db])?;
    while rem.len() >= b.c.len() {
        ctx.tick(1)?;
        let offset = rem.len() - b.c.len();
        let top = rem[rem.len() - 1].clone();
        let c = r.base.mul(ctx, &top, &inv)?;
        for j in 0..=db {
            let t = r.base.mul(ctx, &c, &b.c[j])?;
            rem[offset + j] = r.base.sub(ctx, &rem[offset + j], &t)?;
        }
        q[offset] = c;
        while rem.last().is_some_and(|v| r.base.is_zero(v)) {
            rem.pop();
        }
    }
    Ok(Division {
        quotient: r.make(ctx, q)?,
        remainder: r.make(ctx, rem)?,
    })
}

/// Checks a division without dividing (`verifyDivision`): the remainder's degree is below the divisor's, and
/// a = q·b + r.
pub fn verify_division<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    d: &Division<F::E>,
) -> Res<()> {
    demand(!b.is_zero(), Code::DivisionByZero, "polynomial divisor")?;
    demand(
        d.remainder.degree() < b.degree(),
        Code::VerificationFailed,
        "remainder degree",
    )?;
    let product = r.mul(ctx, &d.quotient, b)?;
    let sum = r.add(ctx, &product, &d.remainder)?;
    demand(sum == *a, Code::VerificationFailed, "division reconstruction")
}

/// `a / b` when `b` divides `a` (over a field); a nonexact-division failure otherwise.
pub fn exact_divide<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
    let d = divide(ctx, r, a, b)?;
    demand(
        d.remainder.is_zero(),
        Code::NonexactDivision,
        "nonzero polynomial remainder",
    )?;
    Ok(d.quotient)
}

/// `a` divided by its leading coefficient (zero stays zero).
pub fn monic<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>) -> Res<Poly<F::E>> {
    if a.is_zero() {
        return Ok(a.clone());
    }
    let inv = r.base.inverse(ctx, &r.leading(a)?)?;
    r.scale(ctx, a, &inv)
}

/// A monic GCD with its minimal Bézout cofactors: `s·a + t·b = gcd`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bezout<E> {
    /// The monic GCD (zero only when both inputs are zero).
    pub gcd: Poly<E>,
    /// The cofactor of `a`.
    pub s: Poly<E>,
    /// The cofactor of `b`.
    pub t: Poly<E>,
}

/// The extended Euclidean algorithm with monic remainders (the TypeScript `extendedGcd`): the monic GCD and the
/// cofactors of least degree, with both cofactors zero when the GCD is zero.
pub fn extended_gcd<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Bezout<F::E>> {
    let (mut old_r, mut rr) = (a.clone(), b.clone());
    let (mut old_s, mut s) = (r.one(), r.zero());
    let (mut old_t, mut t) = (r.zero(), r.one());
    if !old_r.is_zero() {
        let u = r.base.inverse(ctx, &r.leading(&old_r)?)?;
        old_r = r.scale(ctx, &old_r, &u)?;
        old_s = r.scale(ctx, &old_s, &u)?;
        old_t = r.scale(ctx, &old_t, &u)?;
    }
    if !rr.is_zero() {
        let u = r.base.inverse(ctx, &r.leading(&rr)?)?;
        rr = r.scale(ctx, &rr, &u)?;
        s = r.scale(ctx, &s, &u)?;
        t = r.scale(ctx, &t, &u)?;
    }
    while !rr.is_zero() {
        ctx.tick(1)?;
        let d = divide(ctx, r, &old_r, &rr)?;
        let qs = r.mul(ctx, &d.quotient, &s)?;
        let qt = r.mul(ctx, &d.quotient, &t)?;
        let next_s = r.sub(ctx, &old_s, &qs)?;
        let next_t = r.sub(ctx, &old_t, &qt)?;
        old_r = core::mem::replace(&mut rr, d.remainder);
        old_s = core::mem::replace(&mut s, next_s);
        old_t = core::mem::replace(&mut t, next_t);
        if !rr.is_zero() {
            let u = r.base.inverse(ctx, &r.leading(&rr)?)?;
            rr = r.scale(ctx, &rr, &u)?;
            s = r.scale(ctx, &s, &u)?;
            t = r.scale(ctx, &t, &u)?;
        }
    }
    if old_r.is_zero() {
        return Ok(Bezout {
            gcd: old_r,
            s: r.zero(),
            t: r.zero(),
        });
    }
    Ok(Bezout {
        gcd: old_r,
        s: old_s,
        t: old_t,
    })
}

/// The monic GCD over a field (unique, so the TypeScript kernel's interchangeable fast paths give the same value).
pub fn gcd<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
    let (mut x, mut y) = (a.clone(), b.clone());
    while !y.is_zero() {
        ctx.tick(1)?;
        let d = divide(ctx, r, &x, &y)?;
        x = core::mem::replace(&mut y, d.remainder);
    }
    monic(ctx, r, &x)
}

/// A pseudo-division `lc(b)^e · a = q·b + r` with `e = max(deg a − deg b + 1, 0)`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PseudoDivision<E> {
    /// The exponent `e`.
    pub exponent: u64,
    /// `lc(b)^e`.
    pub multiplier: E,
    /// The quotient.
    pub quotient: Poly<E>,
    /// The remainder, of lower degree than `b`.
    pub remainder: Poly<E>,
}

/// Pseudo-division over any ring (the TypeScript `pseudoDivide`, with its exact scaling convention).
pub fn pseudo_divide<R: Ring>(
    ctx: &mut Ctx,
    r: &PolyRing<R>,
    a: &Poly<R::E>,
    b: &Poly<R::E>,
) -> Res<PseudoDivision<R::E>> {
    demand(!b.is_zero(), Code::DivisionByZero, "pseudo divisor")?;
    let exponent = (a.degree() - b.degree() + 1).max(0) as u64;
    let lc = r.leading(b)?;
    let mut left = exponent;
    let mut remainder = a.clone();
    let mut quotient = r.zero();
    while !remainder.is_zero() && remainder.degree() >= b.degree() {
        ctx.tick(1)?;
        let offset = (remainder.degree() - b.degree()) as usize;
        let term = r.monomial(ctx, r.leading(&remainder)?, offset)?;
        let sq = r.scale(ctx, &quotient, &lc)?;
        quotient = r.add(ctx, &sq, &term)?;
        let sr = r.scale(ctx, &remainder, &lc)?;
        let tb = r.mul(ctx, &term, b)?;
        remainder = r.sub(ctx, &sr, &tb)?;
        left -= 1;
    }
    let remaining = ring_power(ctx, &r.base, &lc, left)?;
    let multiplier = ring_power(ctx, &r.base, &lc, exponent)?;
    Ok(PseudoDivision {
        exponent,
        multiplier,
        quotient: r.scale(ctx, &quotient, &remaining)?,
        remainder: r.scale(ctx, &remainder, &remaining)?,
    })
}

/// Division by a monic divisor over any ring (the TypeScript `monicDivide`).
pub fn monic_divide<R: Ring>(ctx: &mut Ctx, r: &PolyRing<R>, a: &Poly<R::E>, b: &Poly<R::E>) -> Res<Division<R::E>> {
    demand(!b.is_zero(), Code::DivisionByZero, "monic divisor")?;
    demand(
        r.leading(b)? == r.base.one(),
        Code::InvalidInput,
        "monic divisor required",
    )?;
    let mut quotient = r.zero();
    let mut remainder = a.clone();
    while !remainder.is_zero() && remainder.degree() >= b.degree() {
        ctx.tick(1)?;
        let offset = (remainder.degree() - b.degree()) as usize;
        let term = r.monomial(ctx, r.leading(&remainder)?, offset)?;
        quotient = r.add(ctx, &quotient, &term)?;
        let tb = r.mul(ctx, &term, b)?;
        remainder = r.sub(ctx, &remainder, &tb)?;
    }
    Ok(Division { quotient, remainder })
}

#[cfg(test)]
mod tests;
