// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b, decision 18): the integral presentation Z[θ] of a simple number field Q(γ) for Integration's own
//! relative van Hoeij factoring, and the integer arithmetic its producer and checker share.
//!
//! θ = λ·γ with λ = s/c. The scale s clears the relation's denominators ([`crate::nf_reduce::integral_presentation`]),
//! and c is the content scaling of the outside review of G2b's plan: the largest c built from small primes with
//! c^k | H_{d−k} for every k, so that H(Y) = λ^d·h(Y/λ) stays monic over Z with a smaller index [O_K : Z[θ]]
//! (Y² − 5·10⁶ becomes Y² − 5). Any λ is sound: the checker recomputes H from λ and the field and checks it monic and
//! integral.
//!
//! An element of Z[θ] is the vector of its d coordinates in the power basis 1, θ, …, θ^{d−1}; a polynomial over Z[θ]
//! is the vector of its coefficients in X, lowest first.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::factor::residue;
use crate::field::RationalField;
use crate::integer::{iadd, iexact, igcd, imul, ipow, iquot, irem, isub};
use crate::nf_prime::{coordinates, from_coordinates};
use crate::nf_reduce::integral_presentation;
use crate::poly::Poly;
use crate::rational::Rational;

/// An element of Z[θ]: its d coordinates, lowest power first.
pub type Element = Vec<BigInt>;

/// A polynomial over Z[θ]: its coefficients in X, lowest first.
pub type IntegralPolynomial = Vec<Element>;

/// The primes tried for the content scaling (a speed measure only; any λ is sound).
const CONTENT_PRIME_LIMIT: u64 = 1 << 12;

/// θ = λ·γ and its monic integral relation H, lowest coefficient first (H[d] = 1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// λ.
    pub lambda: Rational,
    /// H(Y) = λ^d·h(Y/λ).
    pub relation: Vec<BigInt>,
}

impl Presentation {
    /// d = [Q(γ) : Q].
    pub fn degree(&self) -> usize {
        self.relation.len() - 1
    }
}

/// The q-adic valuation of a nonzero integer (q ≥ 2).
fn valuation(ctx: &mut Ctx, n: &BigInt, q: &BigInt) -> Res<u64> {
    let (mut v, mut m) = (0u64, n.abs());
    while !m.is_zero() && irem(ctx, &m, q)?.is_zero() {
        m = iexact(ctx, &m, q)?;
        v += 1;
    }
    Ok(v)
}

/// The integral presentation chosen by the producer: the field's scale s, then the content scaling c.
pub fn present(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>) -> Res<Presentation> {
    let integral = integral_presentation(ctx, k)?;
    let g = &integral.integral;
    let d = g.len() - 1;
    let mut common = BigInt::ZERO;
    for c in &g[..d] {
        common = igcd(ctx, &common, c)?;
    }
    let mut content = BigInt::ONE;
    let mut rest = common.abs();
    let mut q = 2u64;
    while q < CONTENT_PRIME_LIMIT && rest > BigInt::ONE {
        ctx.tick(1)?;
        let prime = BigInt::from(q);
        if irem(ctx, &rest, &prime)?.is_zero() {
            while irem(ctx, &rest, &prime)?.is_zero() {
                rest = iexact(ctx, &rest, &prime)?;
            }
            let mut e = u64::MAX;
            for (i, c) in g[..d].iter().enumerate() {
                if !c.is_zero() {
                    e = e.min(valuation(ctx, c, &prime)? / (d - i) as u64);
                }
            }
            let power = ipow(ctx, &prime, e)?;
            content = imul(ctx, &content, &power)?;
        }
        q += 1;
    }
    let lambda = Rational::new(ctx, &integral.scale, &content)?;
    let relation = relation_for(ctx, k, &lambda)?;
    Ok(Presentation { lambda, relation })
}

/// H = λ^d·h(Y/λ) for the field's monic relation h, checked monic and integral (the checker's half of [`present`]).
pub fn relation_for(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>, lambda: &Rational) -> Res<Vec<BigInt>> {
    demand(k.h == 1, Code::DomainMismatch, "simple number field")?;
    demand(!lambda.is_zero(), Code::VerificationFailed, "presentation scale")?;
    let m = k.modulus()?;
    let d = m.degree() as usize;
    let mut out = Vec::with_capacity(d + 1);
    for i in 0..=d {
        let c = match m.coefficient(i) {
            Some(Alg::Base(q)) => q.clone(),
            Some(Alg::Ext(_)) => return fail(Code::DomainMismatch, "algebraic element owner"),
            None => Rational::zero(),
        };
        let factor = power(ctx, lambda, (d - i) as i64)?;
        let scaled = c.mul(ctx, &factor)?;
        demand(
            scaled.is_integer(),
            Code::VerificationFailed,
            "integral presentation relation",
        )?;
        out.push(scaled.numerator().clone());
    }
    demand(
        out[d] == BigInt::ONE,
        Code::VerificationFailed,
        "monic presentation relation",
    )?;
    Ok(out)
}

/// λ^e for a nonzero λ and any integer e.
fn power(ctx: &mut Ctx, lambda: &Rational, e: i64) -> Res<Rational> {
    let n = ipow(ctx, lambda.numerator(), e.unsigned_abs())?;
    let d = ipow(ctx, lambda.denominator(), e.unsigned_abs())?;
    if e >= 0 {
        Rational::new(ctx, &n, &d)
    } else {
        Rational::new(ctx, &d, &n)
    }
}

/// An element's coordinates in θ's power basis: γ^i = λ^{−i}·θ^i.
pub fn theta_coordinates(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    a: &Alg<Rational>,
) -> Res<Vec<Rational>> {
    let cs = coordinates(k, a)?;
    let mut out = Vec::with_capacity(cs.len());
    for (i, c) in cs.iter().enumerate() {
        let factor = power(ctx, lambda, -(i as i64))?;
        out.push(c.mul(ctx, &factor)?);
    }
    Ok(out)
}

/// The field element with the given θ-coordinates.
pub fn from_theta(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    cs: &[Rational],
) -> Res<Alg<Rational>> {
    let mut gamma = Vec::with_capacity(cs.len());
    for (i, c) in cs.iter().enumerate() {
        let factor = power(ctx, lambda, i as i64)?;
        gamma.push(c.mul(ctx, &factor)?);
    }
    from_coordinates(ctx, k, &gamma)
}

/// D·f over Z[θ], D the least common denominator of f's θ-coordinates: the integral input F (any positive multiple
/// of f has the same factors).
pub fn integral_polynomial(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    lambda: &Rational,
    f: &Poly<Alg<Rational>>,
) -> Res<IntegralPolynomial> {
    let mut rows = Vec::with_capacity(f.coefficients().len());
    let mut denominator = BigInt::ONE;
    for c in f.coefficients() {
        let cs = theta_coordinates(ctx, k, lambda, c)?;
        for q in &cs {
            let g = igcd(ctx, &denominator, q.denominator())?;
            let t = iquot(ctx, q.denominator(), &g)?;
            denominator = imul(ctx, &denominator, &t)?;
        }
        rows.push(cs);
    }
    let mut out = Vec::with_capacity(rows.len());
    for cs in rows {
        let mut e = Vec::with_capacity(cs.len());
        for q in cs {
            let t = imul(ctx, q.numerator(), &denominator)?;
            e.push(iexact(ctx, &t, q.denominator())?);
        }
        out.push(e);
    }
    Ok(out)
}

/// a·b in Z[θ] = Z[Y]/(H).
pub fn multiply(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], h: &[BigInt]) -> Res<Element> {
    let d = h.len() - 1;
    let mut full = vec![BigInt::ZERO; 2 * d.max(1)];
    for (i, x) in a.iter().enumerate() {
        if x.is_zero() {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            let t = imul(ctx, x, y)?;
            full[i + j] = iadd(ctx, &full[i + j], &t)?;
        }
    }
    for top in (d..full.len()).rev() {
        let c = core::mem::replace(&mut full[top], BigInt::ZERO);
        if c.is_zero() {
            continue;
        }
        for (i, hi) in h[..d].iter().enumerate() {
            let t = imul(ctx, &c, hi)?;
            full[top - d + i] = isub(ctx, &full[top - d + i], &t)?;
        }
    }
    full.truncate(d);
    Ok(full)
}

/// H′(θ) in Z[θ].
pub fn derivative_element(ctx: &mut Ctx, h: &[BigInt]) -> Res<Element> {
    let d = h.len() - 1;
    let mut out = Vec::with_capacity(d);
    for (i, c) in h.iter().enumerate().skip(1) {
        out.push(imul(ctx, c, &BigInt::from(i as u64))?);
    }
    Ok(out)
}

/// The value of a polynomial with integer coefficients (lowest first) at r modulo m (canonical residue).
pub fn evaluate(ctx: &mut Ctx, a: &[BigInt], r: &BigInt, m: &BigInt) -> Res<BigInt> {
    let mut acc = BigInt::ZERO;
    for c in a.iter().rev() {
        let t = imul(ctx, &acc, r)?;
        let t = iadd(ctx, &t, c)?;
        acc = residue(ctx, &t, m)?;
    }
    Ok(acc)
}

/// The image of a polynomial over Z[θ] under θ ↦ r modulo m: an integer polynomial in canonical residues.
pub fn image(ctx: &mut Ctx, f: &[Element], r: &BigInt, m: &BigInt) -> Res<Vec<BigInt>> {
    f.iter().map(|c| evaluate(ctx, c, r, m)).collect()
}
