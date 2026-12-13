// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G2a/G2b): the shared machinery of the modular number-field routines (moved out of `nf_gcd` in G2b, for
//! the resultants): polynomials over one prime's image R = F_p[z]/(M) with the monic Euclidean algorithm, Chinese
//! remaindering in tensor coordinates with MQRR reconstruction, and the conversions between them.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{iadd, imul};
use crate::modular::maximal_quotient_reconstruction;
use crate::nf_prime::{PrimeImage, Zp, coordinates, from_coordinates};
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

/// MQRR's threshold exponent: a wrong fraction has probability about 2^−16, and the next prime's image catches it.
pub(crate) const MQRR_BITS: u32 = 16;

/// A polynomial over R = F_p[z]/(M): coefficients from degree 0, each of length D, the leading one nonzero.
pub type ImagePoly = Vec<Vec<u64>>;

/// Polynomials over a number field.
pub type NumberFieldRing<'a> = PolyRing<AlgebraicField<'a, RationalField>>;

/// R[x] for one prime's image.
pub(crate) struct ImageRing<'a> {
    /// The prime's image of the field.
    pub image: &'a PrimeImage,
}

impl ImageRing<'_> {
    pub(crate) fn trim(&self, mut p: ImagePoly) -> ImagePoly {
        while p.last().is_some_and(|c| self.image.is_zero(c)) {
            p.pop();
        }
        p
    }

    pub(crate) fn charge(&self, ctx: &mut Ctx, products: usize) -> Res<()> {
        let d = self.image.degree;
        ctx.tick((products * d * d) as u64)
    }

    pub(crate) fn scale(&self, ctx: &mut Ctx, p: &ImagePoly, c: &[u64]) -> Res<ImagePoly> {
        self.charge(ctx, p.len())?;
        Ok(self.trim(p.iter().map(|x| self.image.mul(x, c)).collect()))
    }

    pub(crate) fn add(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        let n = a.len().max(b.len());
        ctx.tick(n as u64)?;
        let zero = self.image.zero();
        let out = (0..n)
            .map(|i| self.image.add(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero)))
            .collect();
        Ok(self.trim(out))
    }

    pub(crate) fn sub(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        let n = a.len().max(b.len());
        ctx.tick(n as u64)?;
        let zero = self.image.zero();
        let out = (0..n)
            .map(|i| self.image.sub(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero)))
            .collect();
        Ok(self.trim(out))
    }

    pub(crate) fn mul(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<ImagePoly> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        self.charge(ctx, a.len() * b.len())?;
        ctx.allocate((a.len() + b.len()) as u64)?;
        let mut out = vec![self.image.zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = self.image.add(&out[i + j], &self.image.mul(x, y));
            }
        }
        Ok(self.trim(out))
    }

    /// Division with remainder by a monic divisor.
    pub(crate) fn divide_monic(&self, ctx: &mut Ctx, a: &ImagePoly, b: &ImagePoly) -> Res<(ImagePoly, ImagePoly)> {
        let db = b.len() - 1;
        let mut r = a.clone();
        let mut q = vec![self.image.zero(); r.len().saturating_sub(db)];
        while r.len() > db {
            let top = r.pop().unwrap_or_default();
            if self.image.is_zero(&top) {
                continue;
            }
            self.charge(ctx, db)?;
            let offset = r.len() - db;
            for (i, y) in b[..db].iter().enumerate() {
                r[offset + i] = self.image.sub(&r[offset + i], &self.image.mul(&top, y));
            }
            q[offset] = top;
        }
        Ok((self.trim(q), self.trim(r)))
    }

    /// The monic polynomial with the same roots; `None` when the leading coefficient is a zero divisor.
    pub(crate) fn monic(&self, ctx: &mut Ctx, p: &ImagePoly) -> Res<Option<(ImagePoly, Vec<u64>)>> {
        let Some(lead) = p.last() else {
            return fail(Code::VerificationFailed, "nonzero modular polynomial");
        };
        self.charge(ctx, 1)?;
        let Some(u) = self.image.inv(lead) else {
            return Ok(None);
        };
        Ok(Some((self.scale(ctx, p, &u)?, u)))
    }

    /// The monic Euclidean GCD of two nonzero polynomials with its Bézout identity; `None` when a leading coefficient
    /// is a zero divisor.
    pub(crate) fn bezout(
        &self,
        ctx: &mut Ctx,
        a: &ImagePoly,
        b: &ImagePoly,
    ) -> Res<Option<(ImagePoly, ImagePoly, ImagePoly)>> {
        let Some((mut r0, u)) = self.monic(ctx, a)? else {
            return Ok(None);
        };
        let Some((mut r1, v)) = self.monic(ctx, b)? else {
            return Ok(None);
        };
        let (mut s0, mut t0): (ImagePoly, ImagePoly) = (vec![u], Vec::new());
        let (mut s1, mut t1): (ImagePoly, ImagePoly) = (Vec::new(), vec![v]);
        while !r1.is_empty() {
            let (q, mut r) = self.divide_monic(ctx, &r0, &r1)?;
            let qs = self.mul(ctx, &q, &s1)?;
            let mut s2 = self.sub(ctx, &s0, &qs)?;
            let qt = self.mul(ctx, &q, &t1)?;
            let mut t2 = self.sub(ctx, &t0, &qt)?;
            if !r.is_empty() {
                let Some((monic, w)) = self.monic(ctx, &r)? else {
                    return Ok(None);
                };
                r = monic;
                s2 = self.scale(ctx, &s2, &w)?;
                t2 = self.scale(ctx, &t2, &w)?;
            }
            r0 = core::mem::replace(&mut r1, r);
            s0 = core::mem::replace(&mut s1, s2);
            t0 = core::mem::replace(&mut t1, t2);
        }
        Ok(Some((r0, s0, t0)))
    }
}

/// The tensor coordinates of every coefficient.
pub(crate) fn polynomial_coordinates(
    k: &AlgebraicField<'_, RationalField>,
    p: &Poly<Alg<Rational>>,
) -> Res<Vec<Vec<Rational>>> {
    p.coefficients().iter().map(|c| coordinates(k, c)).collect()
}

/// A polynomial's image; `None` when a denominator vanishes or the degree drops.
pub(crate) fn image_of(ctx: &mut Ctx, image: &PrimeImage, cs: &[Vec<Rational>]) -> Res<Option<ImagePoly>> {
    ctx.allocate(cs.len() as u64)?;
    let mut out = Vec::with_capacity(cs.len());
    for c in cs {
        match image.element(ctx, c)? {
            Some(v) => out.push(v),
            None => return Ok(None),
        }
    }
    if out.last().is_some_and(|c| image.is_zero(c)) {
        return Ok(None);
    }
    Ok(Some(out))
}

/// Fails unless every coefficient belongs to the ring's number field.
pub(crate) fn check_inputs(r: &NumberFieldRing<'_>, ps: &[&Poly<Alg<Rational>>]) -> Res<()> {
    for p in ps {
        for c in p.coefficients() {
            r.base.check(c)?;
        }
        demand(
            p.leading().is_none_or(|c| !r.base.is_zero(c)),
            Code::DomainMismatch,
            "polynomial ring",
        )?;
    }
    Ok(())
}

/// The Chinese remainder accumulator of a polynomial's tensor coordinates.
pub(crate) struct Accumulator {
    modulus: BigInt,
    residues: Vec<Vec<BigInt>>,
}

impl Accumulator {
    pub(crate) fn new() -> Accumulator {
        Accumulator {
            modulus: BigInt::ONE,
            residues: Vec::new(),
        }
    }

    /// Adds one prime's coordinates: x ← x + m·((v − x)·m⁻¹ mod p).
    pub(crate) fn combine(&mut self, ctx: &mut Ctx, f: Zp, values: &[Vec<u64>]) -> Res<()> {
        let p = BigInt::from(f.prime());
        let Some(inverse) = f.inv(f.integer(ctx, &self.modulus)?) else {
            return fail(Code::VerificationFailed, "distinct CRT primes");
        };
        if self.residues.is_empty() {
            self.residues = values.iter().map(|c| vec![BigInt::ZERO; c.len()]).collect();
        }
        for (old, new) in self.residues.iter_mut().zip(values) {
            for (x, &v) in old.iter_mut().zip(new) {
                ctx.tick(1)?;
                let xp = f.integer(ctx, x)?;
                let correction = f.mul(f.sub(v, xp), inverse);
                let step = imul(ctx, &self.modulus, &BigInt::from(correction))?;
                *x = iadd(ctx, x, &step)?;
            }
        }
        self.modulus = imul(ctx, &self.modulus, &p)?;
        Ok(())
    }

    /// Every coordinate by MQRR; `None` when one fails.
    pub(crate) fn reconstruct(&self, ctx: &mut Ctx) -> Res<Option<Vec<Vec<Rational>>>> {
        let mut out = Vec::with_capacity(self.residues.len());
        for c in &self.residues {
            let mut qs = Vec::with_capacity(c.len());
            for x in c {
                match maximal_quotient_reconstruction(ctx, x, &self.modulus, MQRR_BITS)? {
                    Some(q) => qs.push(q),
                    None => return Ok(None),
                }
            }
            out.push(qs);
        }
        Ok(Some(out))
    }
}

/// The polynomial with these tensor coordinates.
pub(crate) fn native(ctx: &mut Ctx, r: &NumberFieldRing<'_>, cs: &[Vec<Rational>]) -> Res<Poly<Alg<Rational>>> {
    let mut coefficients = Vec::with_capacity(cs.len());
    for c in cs {
        coefficients.push(from_coordinates(ctx, &r.base, c)?);
    }
    r.make(ctx, coefficients)
}

/// The polynomial an accumulator reconstructs, if MQRR succeeds on every coordinate.
pub(crate) fn rebuild(ctx: &mut Ctx, r: &NumberFieldRing<'_>, crt: &Accumulator) -> Res<Option<Poly<Alg<Rational>>>> {
    match crt.reconstruct(ctx)? {
        Some(cs) => Ok(Some(native(ctx, r, &cs)?)),
        None => Ok(None),
    }
}
