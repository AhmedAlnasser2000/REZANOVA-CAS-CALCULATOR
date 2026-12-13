// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: square-free quotient algebras K[z]/(m) and their traces (port of `core/quotient-algebra.ts` and
//! `core/quotient-trace.ts`).
//!
//! The modulus is monic, nonconstant and square-free but need not be irreducible, so the algebra is a product of
//! fields and only a ring: an element is a unit, zero, or a zero divisor that splits the modulus. The values
//! (reduced representatives, monic GCDs, minimal Bézout cofactors, traces) are unique, so they match the
//! TypeScript kernel's exactly.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Bezout, Poly, PolyRing, divide, exact_divide, extended_gcd, gcd};

/// A proper coprime factorization `modulus = factor · complement`, both monic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Split<E> {
    /// The factor shared with the zero divisor.
    pub factor: Poly<E>,
    /// The cofactor.
    pub complement: Poly<E>,
    /// Their Bézout identity, with GCD one.
    pub coprime: Bezout<E>,
}

/// What an element of the quotient is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UnitAnalysis<E> {
    /// The zero element.
    Zero,
    /// A unit, with its inverse and the Bézout identity that proves it.
    Unit {
        /// The inverse.
        inverse: Poly<E>,
        /// `s·a + t·m = 1`.
        bezout: Bezout<E>,
    },
    /// A nonzero zero divisor, with the split of the modulus it exposes.
    Nonunit {
        /// `s·a + t·m = g` with `g` a proper factor of the modulus.
        bezout: Bezout<E>,
        /// The modulus split by `g`.
        split: Split<E>,
    },
}

/// K[z]/(m) for a monic, nonconstant, square-free `m`. Elements are reduced representatives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quotient<F: Field> {
    /// K[z].
    pub ring: PolyRing<F>,
    /// The modulus.
    pub modulus: Poly<F::E>,
}

impl<F: Field> Quotient<F> {
    /// K[z]/(m); fails unless `m` is monic, nonconstant and square-free.
    pub fn new(ctx: &mut Ctx, ring: PolyRing<F>, modulus: Poly<F::E>) -> Res<Quotient<F>> {
        let monic = modulus.degree() > 0 && ring.leading(&modulus)? == ring.base.one();
        demand(monic, Code::InvalidInput, "quotient requires nonconstant monic modulus")?;
        let dm = ring.derivative(ctx, &modulus)?;
        let g = gcd(ctx, &ring, &modulus, &dm)?;
        demand(
            g == ring.one(),
            Code::InvalidInput,
            "quotient requires square-free modulus",
        )?;
        ctx.allocate(4)?;
        Ok(Quotient { ring, modulus })
    }

    /// The degree of the modulus.
    pub fn dimension(&self) -> usize {
        self.modulus.degree() as usize
    }

    /// The class of `a`: its remainder modulo the modulus.
    pub fn make(&self, ctx: &mut Ctx, a: &Poly<F::E>) -> Res<Poly<F::E>> {
        ctx.allocate(2)?;
        Ok(divide(ctx, &self.ring, a, &self.modulus)?.remainder)
    }

    /// Classifies `a` as zero, a unit (with its inverse) or a zero divisor (with the split it exposes).
    pub fn analyze_unit(&self, ctx: &mut Ctx, a: &Poly<F::E>) -> Res<UnitAnalysis<F::E>> {
        let r = &self.ring;
        let a = self.make(ctx, a)?;
        ctx.allocate(7)?;
        if a.is_zero() {
            return Ok(UnitAnalysis::Zero);
        }
        let bezout = extended_gcd(ctx, r, &a, &self.modulus)?;
        if bezout.gcd == r.one() {
            let inverse = self.make(ctx, &bezout.s)?;
            return Ok(UnitAnalysis::Unit { inverse, bezout });
        }
        let factor = bezout.gcd.clone();
        let complement = exact_divide(ctx, r, &self.modulus, &factor)?;
        let coprime = extended_gcd(ctx, r, &factor, &complement)?;
        Ok(UnitAnalysis::Nonunit {
            bezout,
            split: Split {
                factor,
                complement,
                coprime,
            },
        })
    }

    /// Checks a split: proper, monic, reconstructing the modulus, with a valid coprime Bézout identity.
    pub fn verify_split(&self, ctx: &mut Ctx, split: &Split<F::E>) -> Res<()> {
        let r = &self.ring;
        let proper = split.factor.degree() > 0 && split.complement.degree() > 0;
        demand(proper, Code::VerificationFailed, "split must be proper")?;
        for p in [&split.factor, &split.complement] {
            demand(
                r.leading(p)? == r.base.one(),
                Code::VerificationFailed,
                "nonmonic split",
            )?;
        }
        let product = r.mul(ctx, &split.factor, &split.complement)?;
        demand(
            product == self.modulus,
            Code::VerificationFailed,
            "split reconstruction",
        )?;
        verify_bezout(ctx, r, &split.factor, &split.complement, &split.coprime)?;
        demand(
            split.coprime.gcd == r.one(),
            Code::VerificationFailed,
            "split not coprime",
        )
    }

    /// Checks a unit analysis of `a` independently of how it was produced.
    pub fn verify_unit(&self, ctx: &mut Ctx, a: &Poly<F::E>, proof: &UnitAnalysis<F::E>) -> Res<()> {
        let r = &self.ring;
        let a = self.make(ctx, a)?;
        match proof {
            UnitAnalysis::Zero => demand(a.is_zero(), Code::VerificationFailed, "false zero unit analysis"),
            UnitAnalysis::Unit { inverse, bezout } => {
                verify_bezout(ctx, r, &a, &self.modulus, bezout)?;
                demand(bezout.gcd == r.one(), Code::VerificationFailed, "inverse gcd")?;
                let reduced = self.make(ctx, &bezout.s)?;
                let product = self.mul(ctx, &a, inverse)?;
                let identity = *inverse == reduced && product == r.one();
                demand(identity, Code::VerificationFailed, "inverse identity")
            }
            UnitAnalysis::Nonunit { bezout, split } => {
                demand(!a.is_zero(), Code::VerificationFailed, "zero is separate from nonunit")?;
                verify_bezout(ctx, r, &a, &self.modulus, bezout)?;
                self.verify_split(ctx, split)?;
                demand(
                    bezout.gcd == split.factor,
                    Code::VerificationFailed,
                    "split does not witness nonunit",
                )
            }
        }
    }

    /// The trace of multiplication by `value`, the sum of the diagonal of its matrix in the basis `1, z, …`.
    pub fn trace(&self, ctx: &mut Ctx, value: &Poly<F::E>) -> Res<F::E> {
        let (r, n) = (&self.ring, self.dimension());
        ctx.allocate((n * n + n + 2) as u64)?;
        let z = r.x(ctx)?;
        let mut column = self.make(ctx, value)?;
        let mut trace = r.base.zero();
        for i in 0..n {
            ctx.tick(1)?;
            if let Some(c) = column.coefficient(i) {
                trace = r.base.add(ctx, &trace, c)?;
            }
            if i + 1 < n {
                column = self.mul(ctx, &column, &z)?;
            }
        }
        Ok(trace)
    }

    /// The trace again, independently, by Newton's power sums of the modulus's roots.
    pub fn trace_by_newton_sums(&self, ctx: &mut Ctx, value: &Poly<F::E>) -> Res<F::E> {
        let (r, n) = (&self.ring, self.dimension());
        let (d, q) = (&r.base, self.modulus.coefficients());
        let value = self.make(ctx, value)?;
        ctx.allocate(n as u64)?;
        let mut sums = Vec::with_capacity(n);
        sums.push(d.of_integer(ctx, &BigInt::from(n as u64))?);
        for k in 1..n {
            let kk = d.of_integer(ctx, &BigInt::from(k as u64))?;
            let mut sum = d.mul(ctx, &kk, &q[n - k])?;
            for j in 1..k {
                ctx.tick(1)?;
                let t = d.mul(ctx, &q[n - j], &sums[k - j])?;
                sum = d.add(ctx, &sum, &t)?;
            }
            sums.push(d.neg(ctx, &sum)?);
        }
        let mut out = d.zero();
        for (c, s) in value.coefficients().iter().zip(&sums) {
            let t = d.mul(ctx, c, s)?;
            out = d.add(ctx, &out, &t)?;
        }
        Ok(out)
    }
}

/// Checks `s·a + t·b = gcd`, that the GCD is monic (or zero) and divides both inputs.
pub fn verify_bezout<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    proof: &Bezout<F::E>,
) -> Res<()> {
    let sa = r.mul(ctx, &proof.s, a)?;
    let tb = r.mul(ctx, &proof.t, b)?;
    let combination = r.add(ctx, &sa, &tb)?;
    demand(combination == proof.gcd, Code::VerificationFailed, "Bezout identity")?;
    if proof.gcd.is_zero() {
        return demand(a.is_zero() && b.is_zero(), Code::VerificationFailed, "zero Bezout GCD");
    }
    demand(
        r.leading(&proof.gcd)? == r.base.one(),
        Code::VerificationFailed,
        "nonmonic Bezout GCD",
    )?;
    for p in [a, b] {
        demand(
            divide(ctx, r, p, &proof.gcd)?.remainder.is_zero(),
            Code::VerificationFailed,
            "GCD divides inputs",
        )?;
    }
    Ok(())
}

impl<F: Field> Ring for Quotient<F> {
    type E = Poly<F::E>;
    fn zero(&self) -> Poly<F::E> {
        self.ring.zero()
    }
    fn one(&self) -> Poly<F::E> {
        self.ring.one()
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Poly<F::E>> {
        self.ring.of_integer(ctx, n)
    }
    fn add(&self, ctx: &mut Ctx, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
        let s = self.ring.add(ctx, a, b)?;
        self.make(ctx, &s)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
        let s = self.ring.sub(ctx, a, b)?;
        self.make(ctx, &s)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Poly<F::E>) -> Res<Poly<F::E>> {
        let s = self.ring.neg(ctx, a)?;
        self.make(ctx, &s)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
        let s = self.ring.mul(ctx, a, b)?;
        self.make(ctx, &s)
    }
    fn is_zero(&self, a: &Poly<F::E>) -> bool {
        a.is_zero()
    }
}

#[cfg(test)]
mod tests;
