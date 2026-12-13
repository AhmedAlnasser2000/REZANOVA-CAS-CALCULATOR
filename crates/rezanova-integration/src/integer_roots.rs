// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: the positive integer roots of a polynomial over Q (PORT3 G2a), as TypeScript's `positiveIntegerRoots` returns
//! them (ascending), found by deterministic p-adic lifting instead of its Sturm bisection (owner's choice, 2026-12-05):
//! Loos's method (SIAM J. Comput. 12, 1983) as proved by Harvey and Hittmeir (Res. Number Theory 8, 2022, App. A),
//! with acceptance by exact evaluation.
//!
//! On the primitive integer square-free part f (factors of x removed, since only positive roots count):
//! - every positive integer root r divides a₀ and lies below Cauchy's bound, so r ≤ B = min(|a₀|, 1 + ⌊max|aᵢ|/|a_d|⌋);
//! - p is the smallest prime that keeps f's degree and its square-freeness modulo p, so every root modulo p is simple
//!   and has exactly one lift modulo p^k (Hensel);
//! - with p^k > B, every positive root is its own lift, so testing each lift exactly finds them all.
//!
//! The certificate (the square-free decomposition, p, the roots modulo p, p^k and the lifts) is checked without
//! searching: the decomposition by multiplication, p's conditions, the roots modulo p (distinct, roots, and as many as
//! deg gcd(f_p, x^p − x)), each lift's congruences, and each candidate by exact evaluation.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::finite::{PrimeField, berlekamp, is_small_prime, power_mod};
use crate::integer::{iadd, imul, iquot};
use crate::modular::ModularRing;
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rational::Rational;
use crate::square_free::{SquareFree, square_free};

/// The p-adic evidence for the roots of the integral square-free part.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootLifting {
    /// The prime p.
    pub prime: u64,
    /// The roots of f modulo p, ascending.
    pub residues: Vec<u64>,
    /// p^k, past the root bound.
    pub modulus: BigInt,
    /// Each residue's lift modulo p^k, in `0..p^k`.
    pub lifts: Vec<BigInt>,
}

/// The positive integer roots of a nonzero polynomial over Q, ascending, with their evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerRoots {
    /// The square-free decomposition of the input.
    pub decomposition: SquareFree<Rational>,
    /// The roots, ascending.
    pub roots: Vec<BigInt>,
    /// The lifting evidence; `None` when the integral square-free part has no positive root to look for (degree 0
    /// after factors of x are removed).
    pub lifting: Option<RootLifting>,
}

/// The primitive integer coefficients (positive leading coefficient) of the square-free part, without factors of x.
fn integral_part(ctx: &mut Ctx, r: &PolyRing<RationalField>, d: &SquareFree<Rational>) -> Res<Vec<BigInt>> {
    let mut product = r.one();
    for f in &d.factors {
        product = r.mul(ctx, &product, &f.factor)?;
    }
    let mut cs = crate::factor::integral(ctx, &product)?;
    let zeros = cs.iter().take_while(|c| c.is_zero()).count();
    cs.drain(..zeros);
    Ok(cs)
}

/// B = min(|a₀|, 1 + ⌊max_{i<d} |aᵢ| / |a_d|⌋) for a₀ ≠ 0.
fn root_bound(ctx: &mut Ctx, f: &[BigInt]) -> Res<BigInt> {
    let lead = f[f.len() - 1].abs();
    let mut largest = BigInt::ZERO;
    for c in &f[..f.len() - 1] {
        if c.abs() > largest {
            largest = c.abs();
        }
    }
    let q = iquot(ctx, &largest, &lead)?;
    let cauchy = iadd(ctx, &q, &BigInt::ONE)?;
    let a0 = f[0].abs();
    Ok(if a0 < cauchy { a0 } else { cauchy })
}

/// f(v) exactly.
fn evaluate(ctx: &mut Ctx, f: &[BigInt], v: &BigInt) -> Res<BigInt> {
    let mut out = BigInt::ZERO;
    for c in f.iter().rev() {
        ctx.tick(1)?;
        let t = imul(ctx, &out, v)?;
        out = iadd(ctx, &t, c)?;
    }
    Ok(out)
}

/// f(v) and f′(v) modulo m.
fn evaluate_mod(ctx: &mut Ctx, m: &ModularRing, f: &[BigInt], v: &BigInt) -> Res<(BigInt, BigInt)> {
    let (mut value, mut slope) = (BigInt::ZERO, BigInt::ZERO);
    for c in f.iter().rev() {
        ctx.tick(1)?;
        let s = m.mul(ctx, &slope, v)?;
        slope = m.add(ctx, &s, &value)?;
        let t = m.mul(ctx, &value, v)?;
        value = m.add(ctx, &t, c)?;
    }
    Ok((value, slope))
}

/// f modulo p as a polynomial over F_p.
fn image(ctx: &mut Ctx, r: &PolyRing<PrimeField>, f: &[BigInt]) -> Res<Poly<u64>> {
    let residues = f.iter().map(|c| r.base.reduce(ctx, c)).collect::<Res<Vec<u64>>>()?;
    r.make(ctx, residues)
}

/// Whether p keeps f's degree and its square-freeness.
fn good_prime(ctx: &mut Ctx, r: &PolyRing<PrimeField>, f: &[BigInt]) -> Res<bool> {
    let v = image(ctx, r, f)?;
    if v.coefficients().len() != f.len() {
        return Ok(false);
    }
    let dv = r.derivative(ctx, &v)?;
    Ok(gcd(ctx, r, &v, &dv)?.degree() == 0)
}

/// gcd(f_p, x^p − x): the product of f_p's distinct linear factors.
fn linear_part(ctx: &mut Ctx, r: &PolyRing<PrimeField>, f: &[BigInt]) -> Res<Poly<u64>> {
    let v = image(ctx, r, f)?;
    let v = monic(ctx, r, &v)?;
    let x = r.x(ctx)?;
    let xp = power_mod(ctx, r, &x, r.base.prime(), &v)?;
    let difference = r.sub(ctx, &xp, &x)?;
    gcd(ctx, r, &v, &difference)
}

/// Lifts a simple root modulo p to its unique root modulo `modulus` (a power of p), doubling the precision.
fn lift(ctx: &mut Ctx, f: &[BigInt], p: u64, root: u64, modulus: &BigInt) -> Res<BigInt> {
    let (mut v, mut m) = (BigInt::from(root), BigInt::from(p));
    while m < *modulus {
        ctx.tick(1)?;
        let square = imul(ctx, &m, &m)?;
        m = if square < *modulus { square } else { modulus.clone() };
        let ring = ModularRing::new(m.clone())?;
        let (value, slope) = evaluate_mod(ctx, &ring, f, &v)?;
        let inverse = ring.inverse(ctx, &slope)?;
        let step = ring.mul(ctx, &value, &inverse)?;
        v = ring.sub(ctx, &v, &step)?;
    }
    Ok(v)
}

/// The positive integer roots of a nonzero polynomial over Q (TypeScript's `positiveIntegerRoots`), ascending.
pub fn positive_integer_roots(ctx: &mut Ctx, r: &PolyRing<RationalField>, input: &Poly<Rational>) -> Res<IntegerRoots> {
    ctx.producer("positive_integer_roots")?;
    demand(!input.is_zero(), Code::InvalidInput, "zero integer-root polynomial")?;
    let decomposition = square_free(ctx, r, input)?;
    let f = integral_part(ctx, r, &decomposition)?;
    if f.len() < 2 {
        return Ok(IntegerRoots {
            decomposition,
            roots: Vec::new(),
            lifting: None,
        });
    }
    let bound = root_bound(ctx, &f)?;
    let mut p = 2u64;
    let field = loop {
        ctx.tick(1)?;
        if is_small_prime(ctx, p)? {
            let candidate = PolyRing::new(PrimeField::new(ctx, p)?, "m")?;
            if good_prime(ctx, &candidate, &f)? {
                break candidate;
            }
        }
        p = p.checked_add(1).ok_or(crate::execution::Error {
            code: Code::InvalidInput,
            reason: "no prime".into(),
        })?;
    };
    let h = linear_part(ctx, &field, &f)?;
    let mut residues = Vec::new();
    if h.degree() > 0 {
        for g in berlekamp(ctx, &field, &h)? {
            demand(
                g.degree() == 1,
                Code::VerificationFailed,
                "linear factors of gcd(f, x^p - x)",
            )?;
            residues.push(field.base.neg(ctx, &g.coefficients()[0])?);
        }
    }
    residues.sort_unstable();
    let pp = BigInt::from(p);
    let mut modulus = pp.clone();
    while modulus <= bound {
        modulus = imul(ctx, &modulus, &pp)?;
    }
    let mut lifts = Vec::with_capacity(residues.len());
    let mut roots = Vec::new();
    for &root in &residues {
        let v = lift(ctx, &f, p, root, &modulus)?;
        if !v.is_zero() && v <= bound && evaluate(ctx, &f, &v)?.is_zero() {
            roots.push(v.clone());
        }
        lifts.push(v);
    }
    roots.sort();
    let lifting = RootLifting {
        prime: p,
        residues,
        modulus,
        lifts,
    };
    Ok(IntegerRoots {
        decomposition,
        roots,
        lifting: Some(lifting),
    })
}

/// Checks the roots and their evidence without searching.
pub fn verify_integer_roots(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    input: &Poly<Rational>,
    claim: &IntegerRoots,
) -> Res<()> {
    let bad = |reason: &str| fail::<()>(Code::VerificationFailed, reason);
    demand(
        !input.is_zero(),
        Code::VerificationFailed,
        "zero integer-root polynomial",
    )?;
    // The decomposition: input = scalar · Π factor^multiplicity, so its product of factors has every root.
    let d = &claim.decomposition;
    let mut product = r.constant(ctx, d.scalar.clone())?;
    for f in &d.factors {
        demand(
            f.factor.degree() > 0,
            Code::VerificationFailed,
            "square-free factor degree",
        )?;
        let power = r.power(ctx, &f.factor, f.multiplicity)?;
        product = r.mul(ctx, &product, &power)?;
    }
    demand(
        product == *input,
        Code::VerificationFailed,
        "square-free reconstruction",
    )?;
    let f = integral_part(ctx, r, d)?;
    let Some(l) = &claim.lifting else {
        demand(
            f.len() < 2 && claim.roots.is_empty(),
            Code::VerificationFailed,
            "integer roots without evidence",
        )?;
        return Ok(());
    };
    demand(f.len() >= 2, Code::VerificationFailed, "evidence for a constant")?;
    let bound = root_bound(ctx, &f)?;
    // The prime: degree and square-freeness kept, so every root modulo p is simple.
    demand(is_small_prime(ctx, l.prime)?, Code::VerificationFailed, "root prime")?;
    let field = PolyRing::new(PrimeField::new(ctx, l.prime)?, "m")?;
    demand(
        good_prime(ctx, &field, &f)?,
        Code::VerificationFailed,
        "square-free modulo p",
    )?;
    // The roots modulo p: distinct, ascending, roots, and all of them.
    let v = image(ctx, &field, &f)?;
    for (i, &root) in l.residues.iter().enumerate() {
        demand(root < l.prime, Code::VerificationFailed, "residue range")?;
        if i > 0 && l.residues[i - 1] >= root {
            return bad("residues ascending and distinct");
        }
        demand(
            field.evaluate(ctx, &v, &root)? == 0,
            Code::VerificationFailed,
            "residue is a root",
        )?;
    }
    let h = linear_part(ctx, &field, &f)?;
    demand(
        h.degree().max(0) as usize == l.residues.len(),
        Code::VerificationFailed,
        "all roots modulo p",
    )?;
    // The lifts: congruent, roots modulo p^k, with p^k a power of p past the bound.
    let pp = BigInt::from(l.prime);
    let mut power = pp.clone();
    while power < l.modulus {
        power = imul(ctx, &power, &pp)?;
    }
    demand(
        power == l.modulus && l.modulus > bound,
        Code::VerificationFailed,
        "lifting modulus",
    )?;
    demand(
        l.lifts.len() == l.residues.len(),
        Code::VerificationFailed,
        "lift coverage",
    )?;
    let ring = ModularRing::new(l.modulus.clone())?;
    let mut roots = Vec::new();
    for (lift, &root) in l.lifts.iter().zip(&l.residues) {
        demand(
            !lift.is_negative() && *lift < l.modulus,
            Code::VerificationFailed,
            "lift range",
        )?;
        demand(
            field.base.reduce(ctx, lift)? == root,
            Code::VerificationFailed,
            "lift congruence",
        )?;
        demand(
            evaluate_mod(ctx, &ring, &f, lift)?.0.is_zero(),
            Code::VerificationFailed,
            "lift is a root modulo p^k",
        )?;
        if !lift.is_zero() && *lift <= bound && evaluate(ctx, &f, lift)?.is_zero() {
            roots.push(lift.clone());
        }
    }
    roots.sort();
    demand(roots == claim.roots, Code::VerificationFailed, "accepted roots")?;
    Ok(())
}

#[cfg(test)]
mod tests;
