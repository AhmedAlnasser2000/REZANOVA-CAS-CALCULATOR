// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: the integers modulo m and rational reconstruction (PORT3 G1a; port of `FactorModularRing` in
//! `core/factorization-modular.ts` and of `core/modular-rational-reconstruction.ts`).
//!
//! Z/m for any modulus m > 1, with big-integer residues in `0..m`: the ring that p-adic lifting works in (m = p^k).
//! It is a ring, not a field, so polynomial division needs a divisor whose leading coefficient is a unit. Prime fields
//! with machine-word residues, where Frobenius powers and Berlekamp's algorithm run, are [`crate::finite`]'s.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::{BigInt, cost};

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::integer::{iadd, igcd, imul, ineg, iquot, irem, isub};
use crate::poly::{Division, Poly, PolyRing};
use crate::rational::Rational;

/// Z/m; elements are residues in `0..m`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModularRing {
    modulus: BigInt,
}

impl ModularRing {
    /// Z/m; fails unless m > 1.
    pub fn new(modulus: BigInt) -> Res<ModularRing> {
        demand(modulus > BigInt::ONE, Code::InvalidInput, "modular ring modulus")?;
        Ok(ModularRing { modulus })
    }

    /// The modulus m.
    pub fn modulus(&self) -> &BigInt {
        &self.modulus
    }

    /// The residue of an integer, in `0..m`.
    pub fn residue(&self, ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
        let r = irem(ctx, a, &self.modulus)?;
        if r.is_negative() {
            iadd(ctx, &r, &self.modulus)
        } else {
            Ok(r)
        }
    }

    /// The inverse of a unit, by the extended Euclidean algorithm; a nonexact-division failure for a non-unit.
    pub fn inverse(&self, ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
        let (mut r, mut next) = (self.modulus.clone(), self.residue(ctx, a)?);
        let (mut s, mut ns) = (BigInt::ZERO, BigInt::ONE);
        while !next.is_zero() {
            let q = iquot(ctx, &r, &next)?;
            let qn = imul(ctx, &q, &next)?;
            let nr = isub(ctx, &r, &qn)?;
            let qs = imul(ctx, &q, &ns)?;
            let t = isub(ctx, &s, &qs)?;
            r = core::mem::replace(&mut next, nr);
            s = core::mem::replace(&mut ns, t);
        }
        demand(r.is_one(), Code::NonexactDivision, "nonunit in modular ring")?;
        self.residue(ctx, &s)
    }
}

impl Ring for ModularRing {
    type E = BigInt;
    fn zero(&self) -> BigInt {
        BigInt::ZERO
    }
    fn one(&self) -> BigInt {
        BigInt::ONE
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<BigInt> {
        self.residue(ctx, n)
    }
    fn add(&self, ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        let s = iadd(ctx, a, b)?;
        self.residue(ctx, &s)
    }
    fn sub(&self, ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        let d = isub(ctx, a, b)?;
        self.residue(ctx, &d)
    }
    fn neg(&self, ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
        let n = ineg(ctx, a)?;
        self.residue(ctx, &n)
    }
    fn mul(&self, ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
        let p = imul(ctx, a, b)?;
        self.residue(ctx, &p)
    }
    fn is_zero(&self, a: &BigInt) -> bool {
        a.is_zero()
    }
}

/// The polynomial over Z/m with these integer coefficients (degree 0 upward), each reduced to its residue.
pub fn reduce(ctx: &mut Ctx, r: &PolyRing<ModularRing>, cs: &[BigInt]) -> Res<Poly<BigInt>> {
    ctx.allocate(cs.len() as u64 + 2)?;
    let residues = cs.iter().map(|c| r.base.residue(ctx, c)).collect::<Res<Vec<_>>>()?;
    r.make(ctx, residues)
}

/// Division with remainder by a divisor whose leading coefficient is a unit (the TypeScript `divide`); the quotient
/// and remainder are unique. A nonexact-division failure when the leading coefficient is not a unit.
pub fn modular_divide(
    ctx: &mut Ctx,
    r: &PolyRing<ModularRing>,
    a: &Poly<BigInt>,
    b: &Poly<BigInt>,
) -> Res<Division<BigInt>> {
    demand(!b.is_zero(), Code::DivisionByZero, "modular polynomial")?;
    let divisor = b.coefficients();
    let m = divisor.len();
    let mut rest = a.coefficients().to_vec();
    let size = (rest.len() + 1).saturating_sub(m);
    ctx.allocate((size + rest.len()) as u64)?;
    let mut quotient = vec![BigInt::ZERO; size];
    let inverse = r.base.inverse(ctx, &divisor[m - 1])?;
    while rest.len() >= m {
        let offset = rest.len() - m;
        let c = r.base.mul(ctx, &rest[rest.len() - 1], &inverse)?;
        for (j, d) in divisor.iter().enumerate() {
            let t = r.base.mul(ctx, &c, d)?;
            rest[offset + j] = r.base.sub(ctx, &rest[offset + j], &t)?;
        }
        quotient[offset] = c;
        while rest.last().is_some_and(BigInt::is_zero) {
            ctx.tick(1)?;
            rest.pop();
        }
    }
    Ok(Division {
        quotient: r.make(ctx, quotient)?,
        remainder: r.make(ctx, rest)?,
    })
}

/// `a` divided by its leading coefficient; fails for zero and for a non-unit leading coefficient.
pub fn modular_monic(ctx: &mut Ctx, r: &PolyRing<ModularRing>, a: &Poly<BigInt>) -> Res<Poly<BigInt>> {
    demand(!a.is_zero(), Code::InvalidInput, "modular monic zero")?;
    let inverse = r.base.inverse(ctx, &r.leading(a)?)?;
    r.scale(ctx, a, &inverse)
}

/// `a · b mod f` (the TypeScript `multiplyMod`): Horner's scheme in `b`, reducing at each step, so that no product
/// of degree 2·deg f is formed. `f`'s leading coefficient must be a unit.
pub fn multiply_mod(
    ctx: &mut Ctx,
    r: &PolyRing<ModularRing>,
    a: &Poly<BigInt>,
    b: &Poly<BigInt>,
    f: &Poly<BigInt>,
) -> Res<Poly<BigInt>> {
    let reduced = modular_divide(ctx, r, a, f)?.remainder;
    let mut out = r.zero();
    for c in b.coefficients().iter().rev() {
        ctx.tick(1)?;
        ctx.allocate(out.coefficients().len() as u64 + 1)?;
        let mut shifted = Vec::with_capacity(out.coefficients().len() + 1);
        shifted.push(BigInt::ZERO);
        shifted.extend_from_slice(out.coefficients());
        let shifted = r.make(ctx, shifted)?;
        out = modular_divide(ctx, r, &shifted, f)?.remainder;
        let term = r.scale(ctx, &reduced, c)?;
        out = r.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// Wang's rational reconstruction with exact symmetric bounds (the TypeScript `modularRationalReconstruction`):
/// with B = ⌊√((m − 1)/2)⌋, so that 2B² < m, the fraction n/d ≡ `residue` (mod m) with |n| ≤ B and 0 < d ≤ B in
/// lowest terms and d prime to m, found by the half-extended Euclidean algorithm; `None` when it gives none. No
/// floating estimate decides acceptance. The residue must be canonical (`0 ≤ residue < m`).
pub fn rational_reconstruction(ctx: &mut Ctx, residue: &BigInt, modulus: &BigInt) -> Res<Option<Rational>> {
    demand(
        *modulus > BigInt::ONE && !residue.is_negative() && residue < modulus,
        Code::InvalidInput,
        "canonical CRT residue",
    )?;
    if residue.is_zero() {
        return Ok(Some(Rational::zero()));
    }
    let below = isub(ctx, modulus, &BigInt::ONE)?;
    let square = iquot(ctx, &below, &BigInt::from(2u64))?;
    if square.is_zero() {
        return Ok(None);
    }
    ctx.charge(cost::nth_root(&square, 2))?;
    let bound = square.isqrt().unwrap_or(BigInt::ZERO);
    let (mut previous, mut current) = (modulus.clone(), residue.clone());
    let (mut denominator, mut next) = (BigInt::ZERO, BigInt::ONE);
    while current > bound {
        ctx.tick(1)?;
        let q = iquot(ctx, &previous, &current)?;
        let qc = imul(ctx, &q, &current)?;
        let remainder = isub(ctx, &previous, &qc)?;
        let qd = imul(ctx, &q, &next)?;
        let d = isub(ctx, &denominator, &qd)?;
        previous = core::mem::replace(&mut current, remainder);
        denominator = core::mem::replace(&mut next, d);
    }
    if current.is_zero() || next.is_zero() || next.abs() > bound {
        return Ok(None);
    }
    if !igcd(ctx, &current, &next)?.is_one() || !igcd(ctx, &next, modulus)?.is_one() {
        return Ok(None);
    }
    Ok(Some(Rational::new(ctx, &current, &next)?))
}

/// Monagan's maximal quotient rational reconstruction (PORT4 G2a; M. Monagan, "Maximal quotient rational
/// reconstruction: an almost optimal algorithm for rational reconstruction", ISSAC 2004): the fraction n/d ≡ `residue`
/// (mod m) at the largest quotient of the Euclidean algorithm on (m, residue), accepted only when that quotient exceeds
/// T = 2^c · bits(m). It needs about as many bits as the smaller of |n| and d, where Wang's balanced bounds need twice the
/// larger; `None` when no quotient is large enough or the fraction is not a valid preimage (d prime to m, n/d in lowest
/// terms). A wrong fraction is possible with probability about 2^−c, so callers check the result exactly.
pub fn maximal_quotient_reconstruction(
    ctx: &mut Ctx,
    residue: &BigInt,
    modulus: &BigInt,
    c: u32,
) -> Res<Option<Rational>> {
    demand(
        *modulus > BigInt::ONE && !residue.is_negative() && residue < modulus,
        Code::InvalidInput,
        "canonical CRT residue",
    )?;
    let mut threshold = imul(ctx, &BigInt::from(1u64 << c), &BigInt::from(modulus.bit_len()))?;
    if residue.is_zero() {
        return Ok((*modulus > threshold).then(Rational::zero));
    }
    let (mut r0, mut r1) = (modulus.clone(), residue.clone());
    let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
    let mut best: Option<(BigInt, BigInt)> = None;
    while !r1.is_zero() && r0 > threshold {
        ctx.tick(1)?;
        let q = iquot(ctx, &r0, &r1)?;
        if q > threshold {
            best = Some((r1.clone(), t1.clone()));
            threshold = q.clone();
        }
        let qr = imul(ctx, &q, &r1)?;
        let r2 = isub(ctx, &r0, &qr)?;
        let qt = imul(ctx, &q, &t1)?;
        let t2 = isub(ctx, &t0, &qt)?;
        r0 = core::mem::replace(&mut r1, r2);
        t0 = core::mem::replace(&mut t1, t2);
    }
    let Some((n, d)) = best else {
        return Ok(None);
    };
    if d.is_zero() || !igcd(ctx, &n, &d)?.is_one() || !igcd(ctx, &d, modulus)?.is_one() {
        return Ok(None);
    }
    Ok(Some(Rational::new(ctx, &n, &d)?))
}

#[cfg(test)]
mod tests;
