// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: complete factorization of univariate polynomials over Q (the univariate path of `core/factorization-*.ts`).
//!
//! Square-free decomposition first; each square-free part is cleared to a primitive integer polynomial, factored
//! over the smallest prime that keeps its degree and square-freeness (Berlekamp), lifted p-adically past twice the
//! square of the factor coefficient bound (linear Hensel lifting, as the TypeScript kernel does), and recombined
//! by Zassenhaus's search in increasing subset size, each true factor removed as soon as it is found. The
//! TypeScript kernel instead tries every subset in mask order and factors both parts again from scratch.
//!
//! Monic irreducible factors over Q are unique, so the result equals the TypeScript factorizer's as a set.
//! Factors appear by increasing multiplicity, then increasing degree, ties in the order found.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::finite::{PrimeField, berlekamp, is_small_prime};
use crate::integer::{iadd, iexact, igcd, imul, ipow, irem, isub};
use crate::poly::{Poly, PolyRing, divide, extended_gcd, gcd, monic};
use crate::rational::Rational;
use crate::square_free::square_free;

/// `input = unit · Π factor^multiplicity`, factors monic and irreducible over Q.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factorization {
    /// The leading coefficient of the input.
    pub unit: Rational,
    /// The distinct monic irreducible factors with their multiplicities.
    pub factors: Vec<(Poly<Rational>, u64)>,
}

/// The complete factorization of a nonzero polynomial over Q; `None` for zero.
pub fn factor_rational(
    ctx: &mut Ctx,
    ring: &PolyRing<RationalField>,
    input: &Poly<Rational>,
) -> Res<Option<Factorization>> {
    if input.is_zero() {
        return Ok(None);
    }
    let decomposition = square_free(ctx, ring, input)?;
    let mut factors = Vec::new();
    for part in &decomposition.factors {
        let mut found = Vec::new();
        let cleared = integral(ctx, &part.factor)?;
        for leaf in factor_primitive(ctx, &cleared)? {
            found.push((to_monic(ctx, ring, &leaf)?, part.multiplicity));
        }
        found.sort_by_key(|(p, _)| p.degree());
        factors.extend(found);
    }
    Ok(Some(Factorization {
        unit: decomposition.scalar,
        factors,
    }))
}

/// The primitive integer polynomial (positive leading coefficient) with the same roots as `p`.
pub(crate) fn integral(ctx: &mut Ctx, p: &Poly<Rational>) -> Res<Vec<BigInt>> {
    let mut denominator = BigInt::ONE;
    for c in p.coefficients() {
        let g = igcd(ctx, &denominator, c.denominator())?;
        let d = iexact(ctx, &denominator, &g)?;
        denominator = imul(ctx, &d, c.denominator())?;
    }
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let scale = iexact(ctx, &denominator, c.denominator())?;
        out.push(imul(ctx, c.numerator(), &scale)?);
    }
    primitive(ctx, out)
}

/// Divides out the integer content and makes the leading coefficient positive.
pub(crate) fn primitive(ctx: &mut Ctx, cs: Vec<BigInt>) -> Res<Vec<BigInt>> {
    let mut content = BigInt::ZERO;
    for c in &cs {
        content = igcd(ctx, &content, c)?;
    }
    if content.is_zero() {
        return Ok(cs);
    }
    if cs.last().is_some_and(BigInt::is_negative) {
        content = -content;
    }
    cs.iter().map(|c| iexact(ctx, c, &content)).collect()
}

fn to_monic(ctx: &mut Ctx, ring: &PolyRing<RationalField>, cs: &[BigInt]) -> Res<Poly<Rational>> {
    let p = ring.make(ctx, cs.iter().cloned().map(Rational::integer).collect())?;
    monic(ctx, ring, &p)
}

/// `a mod m` in `0..m`.
pub(crate) fn residue(ctx: &mut Ctx, a: &BigInt, m: &BigInt) -> Res<BigInt> {
    let r = irem(ctx, a, m)?;
    if r.is_negative() { iadd(ctx, &r, m) } else { Ok(r) }
}

/// `a · b mod m`, coefficients in `0..m`, trimmed.
pub(crate) fn mul_mod(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Vec<BigInt>> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    ctx.allocate((a.len() + b.len()) as u64)?;
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let t = imul(ctx, x, y)?;
            out[i + j] = iadd(ctx, &out[i + j], &t)?;
        }
    }
    let mut out: Vec<BigInt> = out.iter().map(|c| residue(ctx, c, m)).collect::<Res<_>>()?;
    while out.last().is_some_and(BigInt::is_zero) {
        out.pop();
    }
    Ok(out)
}

pub(crate) fn product_mod(ctx: &mut Ctx, factors: &[&Vec<BigInt>], m: &BigInt) -> Res<Vec<BigInt>> {
    let mut out = vec![BigInt::ONE];
    for f in factors {
        out = mul_mod(ctx, &out, f, m)?;
    }
    Ok(out)
}

pub(crate) fn to_finite(ctx: &mut Ctx, r: &PolyRing<PrimeField>, cs: &[BigInt]) -> Res<Poly<u64>> {
    let v = cs.iter().map(|c| r.base.reduce(ctx, c)).collect::<Res<Vec<u64>>>()?;
    r.make(ctx, v)
}

/// The smallest prime that does not divide the leading coefficient and keeps `f` square-free.
pub(crate) fn select_prime(ctx: &mut Ctx, f: &[BigInt]) -> Res<PolyRing<PrimeField>> {
    let mut p = 2u64;
    loop {
        ctx.tick(1)?;
        if is_small_prime(ctx, p)? {
            let r = PolyRing::new(PrimeField::new(ctx, p)?, "x")?;
            let v = to_finite(ctx, &r, f)?;
            if v.coefficients().len() == f.len() {
                let dv = r.derivative(ctx, &v)?;
                if gcd(ctx, &r, &v, &dv)?.degree() == 0 {
                    return Ok(r);
                }
            }
        }
        p = p.checked_add(1).ok_or(crate::execution::Error {
            code: Code::InvalidInput,
            reason: "no prime".into(),
        })?;
    }
}

/// Lifts the monic factorization of `f / lc(f)` modulo p to modulo p^k > `threshold`.
pub(crate) fn hensel(
    ctx: &mut Ctx,
    r: &PolyRing<PrimeField>,
    f: &[BigInt],
    seeds: &[Poly<u64>],
    threshold: &BigInt,
) -> Res<(BigInt, Vec<Vec<BigInt>>)> {
    let p = BigInt::from(r.base.prime());
    let lift = |cs: &Poly<u64>| {
        cs.coefficients()
            .iter()
            .map(|&c| BigInt::from(c))
            .collect::<Vec<BigInt>>()
    };
    // s_i inverts the product of the other seeds modulo seed i.
    let mut inverses = Vec::with_capacity(seeds.len());
    for i in 0..seeds.len() {
        let mut others = r.one();
        for (j, g) in seeds.iter().enumerate() {
            if j != i {
                others = r.mul(ctx, &others, g)?;
            }
        }
        let bezout = extended_gcd(ctx, r, &others, &seeds[i])?;
        demand(bezout.gcd == r.one(), Code::VerificationFailed, "Hensel seeds coprime")?;
        inverses.push(bezout.s);
    }
    let mut factors: Vec<Vec<BigInt>> = seeds.iter().map(lift).collect();
    let mut modulus = p.clone();
    while modulus <= *threshold {
        ctx.tick(1)?;
        let next = imul(ctx, &modulus, &p)?;
        let lc = f.last().cloned().unwrap_or(BigInt::ONE);
        let Some(inv) = residue(ctx, &lc, &next)?.mod_inverse(&next) else {
            return crate::execution::fail(Code::VerificationFailed, "leading coefficient unit");
        };
        let target: Vec<BigInt> = f.iter().map(|c| imul(ctx, c, &inv)).collect::<Res<_>>()?;
        let refs: Vec<&Vec<BigInt>> = factors.iter().collect();
        let current = product_mod(ctx, &refs, &next)?;
        let mut error = Vec::with_capacity(target.len());
        let zero = BigInt::ZERO;
        for (k, value) in target.iter().enumerate() {
            let d = isub(ctx, value, current.get(k).unwrap_or(&zero))?;
            let d = residue(ctx, &d, &next)?;
            error.push(iexact(ctx, &d, &modulus)?);
        }
        let e = to_finite(ctx, r, &error)?;
        for (i, factor) in factors.iter_mut().enumerate() {
            let t = r.mul(ctx, &e, &inverses[i])?;
            let correction = divide(ctx, r, &t, &seeds[i])?.remainder;
            for (j, c) in correction.coefficients().iter().enumerate() {
                let step = imul(ctx, &modulus, &BigInt::from(*c))?;
                factor[j] = iadd(ctx, &factor[j], &step)?;
            }
        }
        modulus = next;
    }
    Ok((modulus, factors))
}

/// `f / g` over Z when `g` divides `f` exactly, by integral leading-coefficient division.
pub(crate) fn divide_integral(ctx: &mut Ctx, f: &[BigInt], g: &[BigInt]) -> Res<Option<Vec<BigInt>>> {
    let (n, m) = (f.len(), g.len());
    if m > n {
        return Ok(None);
    }
    let lg = &g[m - 1];
    let mut rem = f.to_vec();
    let mut q = vec![BigInt::ZERO; n - m + 1];
    for k in (0..=n - m).rev() {
        ctx.tick(1)?;
        let top = &rem[k + m - 1];
        if !irem(ctx, top, lg)?.is_zero() {
            return Ok(None);
        }
        let c = iexact(ctx, top, lg)?;
        for (j, gj) in g.iter().enumerate() {
            let t = imul(ctx, &c, gj)?;
            rem[k + j] = isub(ctx, &rem[k + j], &t)?;
        }
        q[k] = c;
    }
    Ok(if rem.iter().all(BigInt::is_zero) { Some(q) } else { None })
}

/// The irreducible factors of a primitive, square-free integer polynomial of degree at least one.
fn factor_primitive(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<Vec<BigInt>>> {
    demand(f.len() >= 2, Code::InvalidInput, "factorization of a constant")?;
    if f.len() == 2 {
        return Ok(vec![f.to_vec()]);
    }
    let r = select_prime(ctx, f)?;
    let fp = to_finite(ctx, &r, f)?;
    let fp = monic(ctx, &r, &fp)?;
    let seeds = berlekamp(ctx, &r, &fp)?;
    if seeds.len() == 1 {
        return Ok(vec![f.to_vec()]);
    }
    // Every factor's coefficients are at most 2^n·‖f‖₁; lc(f)·(monic lift) recovers them past twice its square.
    let mut norm = BigInt::ZERO;
    for c in f {
        norm = iadd(ctx, &norm, &c.abs())?;
    }
    let scale = ipow(ctx, &BigInt::from(2), (f.len() - 1) as u64)?;
    let bound = imul(ctx, &scale, &norm)?;
    let square = imul(ctx, &bound, &bound)?;
    let threshold = imul(ctx, &BigInt::from(2), &square)?;
    let (modulus, mut lifted) = hensel(ctx, &r, f, &seeds, &threshold)?;
    let half = modulus.shr_floor(1);
    let (mut rest, mut out, mut size) = (f.to_vec(), Vec::new(), 1usize);
    while 2 * size <= lifted.len() {
        let mut found = None;
        let mut subset: Vec<usize> = (0..size).collect();
        loop {
            ctx.tick(1)?;
            let chosen: Vec<&Vec<BigInt>> = subset.iter().map(|&i| &lifted[i]).collect();
            let lc = rest.last().cloned().unwrap_or(BigInt::ONE);
            let product = product_mod(ctx, &chosen, &modulus)?;
            let mut candidate = Vec::with_capacity(product.len());
            for c in &product {
                let t = imul(ctx, c, &lc)?;
                let t = residue(ctx, &t, &modulus)?;
                candidate.push(if t > half { isub(ctx, &t, &modulus)? } else { t });
            }
            let candidate = primitive(ctx, candidate)?;
            if let Some(quotient) = divide_integral(ctx, &rest, &candidate)? {
                found = Some((subset.clone(), candidate, quotient));
                break;
            }
            if !next_subset(&mut subset, lifted.len()) {
                break;
            }
        }
        match found {
            Some((subset, candidate, quotient)) => {
                out.push(candidate);
                rest = quotient;
                for &i in subset.iter().rev() {
                    lifted.remove(i);
                }
            }
            None => size += 1,
        }
    }
    out.push(primitive(ctx, rest)?);
    Ok(out)
}

/// Advances `subset` (strictly increasing indices below `n`) to the next in lexicographic order.
pub(crate) fn next_subset(subset: &mut [usize], n: usize) -> bool {
    let k = subset.len();
    for i in (0..k).rev() {
        if subset[i] < n - k + i {
            subset[i] += 1;
            for j in i + 1..k {
                subset[j] = subset[j - 1] + 1;
            }
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests;
