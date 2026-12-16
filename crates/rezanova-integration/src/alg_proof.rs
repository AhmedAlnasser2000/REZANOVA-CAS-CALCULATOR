// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L36 (PORT4 G15a): the answer part of an algebraic proof, checked by multiplication and differentiation only (owner
//! decision 2 of 2026-12-13: the answer plus the inverses replay needs).
//!
//! - **C inside K:** C = Q\[γ\]/(μ), admitted with its tower's evidence, and c ∈ K with μ(c) = 0 and c′ = 0. A value
//!   Σ qⱼγʲ of C maps to Σ qⱼcʲ, a constant of K.
//! - **A log term** Tr(w·log F)/deg r: r ∈ C\[β\] monic and separable (its Bézout identity with r′), w and a unit s of
//!   C\[β\]/(r) (s with its inverse), the factors fᵢ ∈ K\[β\]/(r) with exponents eᵢ and inverses, and F = s⁻¹·Π fᵢ^eᵢ
//!   as shown. K\[β\]/(r) = K ⊗_C C′ is a product of fields (r separable), so Tr(w·log F)/deg r is the mean of
//!   w(β)·log F(β) over the roots β of r: an elementary function whether or not r is irreducible. β is constant, so
//!   the term's derivative is Tr(w·Σ eᵢ·fᵢ′·fᵢ⁻¹)/deg r, fᵢ′ taken coefficient by coefficient. A native term over C has
//!   r = β.
//! - **The log part** g + Σ terms: its derivative g′ + Σ terms′. An elementary proof shows it equals h; a holomorphic
//!   negative shows φ = h − (g′ + Σ terms′) is nonzero with φ·dx holomorphic, which no elementary integral allows,
//!   whatever the wᵢ and Fᵢ (if h·dx = dG + Σ γⱼ·duⱼ/uⱼ, then φ·dx − d(G − g) is logarithmic with no pole of order two,
//!   so G − g is constant and φ·dx a holomorphic logarithmic differential, zero by its residues).

extern crate alloc;

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{CurveConstant, CurveSetting};
use crate::alg_derivative::differentiate;
use crate::alg_primitive::{NativePrimitive, NativeTerm, Primitive, TraceLogTerm};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::nf_prime;
use crate::nf_relative::relative_coordinates;
use crate::poly::{Bezout, Poly, PolyRing, extended_gcd};
use crate::quotient::{Quotient, verify_bezout};
use crate::tower::Element;

const FAIL: Code = Code::VerificationFailed;

/// K, a tower over Q(x).
pub type Owner<'a> = AlgebraicField<'a, RationalFunctions>;
/// K\[β\]/(r).
pub type TermAlgebra<'a> = Quotient<Owner<'a>>;

/// C inside K.
#[derive(Clone, Debug)]
pub struct ProofConstants {
    /// C = Q\[γ\]/(μ), of height one.
    pub field: AlgebraicTower<RationalField>,
    /// c ∈ K, γ's image.
    pub image: Alg<Element>,
}

/// One factor of a log term.
#[derive(Clone, Debug, PartialEq)]
pub struct ProofFactor {
    /// fᵢ ∈ K\[β\]/(r).
    pub value: Poly<Alg<Element>>,
    /// eᵢ.
    pub exponent: i64,
    /// fᵢ⁻¹.
    pub inverse: Poly<Alg<Element>>,
}

/// Tr(w·log F)/deg r (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct ProofTerm {
    /// r ∈ C\[β\], monic.
    pub relation: Poly<CurveConstant>,
    /// s·r + t·r′ = 1.
    pub separable: Bezout<CurveConstant>,
    /// w ∈ C\[β\]/(r).
    pub weight: Poly<CurveConstant>,
    /// s ∈ C\[β\]/(r).
    pub unit: Poly<CurveConstant>,
    /// s⁻¹.
    pub unit_inverse: Poly<CurveConstant>,
    /// F = s⁻¹·Π fᵢ^eᵢ ∈ K\[β\]/(r).
    pub argument: Poly<Alg<Element>>,
    /// The factors.
    pub factors: Vec<ProofFactor>,
}

/// g + Σ terms.
#[derive(Clone, Debug, PartialEq)]
pub struct LogPart {
    /// g ∈ K.
    pub field_part: Alg<Element>,
    /// The terms.
    pub terms: Vec<ProofTerm>,
}

/// C's field and the powers 1, c, …, c^(d−1) in K, once C is checked against K.
pub struct Embedded<'a> {
    /// K.
    pub owner: Owner<'a>,
    /// C.
    pub c: AlgebraicField<'a, RationalField>,
    /// cʲ.
    pub powers: Vec<Alg<Element>>,
}

/// Checks C against K (μ(c) = 0, c′ = 0; C's own admission was checked when its tower was built) and returns the
/// powers of c.
pub fn embed<'a>(ctx: &mut Ctx, owner: Owner<'a>, constants: &'a ProofConstants) -> Res<Embedded<'a>> {
    demand(constants.field.height() == 1, FAIL, "proof constants of height one")?;
    let c = constants.field.top();
    owner.check(&constants.image)?;
    let mu = &constants.field.level(1)?.modulus;
    let d = mu.degree() as usize;
    let mut powers = Vec::with_capacity(d + 1);
    let mut power = owner.one();
    for _ in 0..=d {
        powers.push(power.clone());
        power = owner.mul(ctx, &power, &constants.image)?;
    }
    let mut value = owner.zero();
    for (q, p) in mu.coefficients().iter().zip(&powers) {
        let Alg::Base(q) = q else {
            return fail(FAIL, "proof constants' relation over Q");
        };
        let t = scale_rational(ctx, owner, p, q)?;
        value = owner.add(ctx, &value, &t)?;
    }
    demand(owner.is_zero(&value), FAIL, "proof constants: μ(c) = 0")?;
    let dc = differentiate(ctx, owner.tower, owner.h, &constants.image)?.value;
    demand(owner.is_zero(&dc), FAIL, "proof constants: c constant")?;
    powers.truncate(d);
    Ok(Embedded { owner, c, powers })
}

fn scale_rational(
    ctx: &mut Ctx,
    owner: Owner<'_>,
    v: &Alg<Element>,
    q: &crate::rational::Rational,
) -> Res<Alg<Element>> {
    if q.is_zero() {
        return Ok(owner.zero());
    }
    let n = owner.of_integer(ctx, q.numerator())?;
    let d = owner.of_integer(ctx, q.denominator())?;
    let t = owner.mul(ctx, v, &n)?;
    owner.exact_divide(ctx, &t, &d)
}

impl<'a> Embedded<'a> {
    /// A constant of C in K.
    pub fn constant(&self, ctx: &mut Ctx, value: &CurveConstant) -> Res<Alg<Element>> {
        let qs = nf_prime::coordinates(&self.c, value)?;
        let mut out = self.owner.zero();
        for (q, p) in qs.iter().zip(&self.powers) {
            let t = scale_rational(ctx, self.owner, p, q)?;
            out = self.owner.add(ctx, &out, &t)?;
        }
        Ok(out)
    }

    /// A polynomial over C as one over K.
    pub fn polynomial(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Owner<'_>>,
        p: &Poly<CurveConstant>,
    ) -> Res<Poly<Alg<Element>>> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.constant(ctx, c)?);
        }
        ring.make(ctx, out)
    }

    /// K\[β\]/(r) for a term, r checked monic and separable over C.
    pub fn algebra(&self, ctx: &mut Ctx, term: &ProofTerm) -> Res<TermAlgebra<'a>> {
        let cr = PolyRing::new(self.c, "beta")?;
        let r = &term.relation;
        demand(
            r.degree() >= 1 && cr.leading(r)? == self.c.one(),
            FAIL,
            "log term relation monic",
        )?;
        let dr = cr.derivative(ctx, r)?;
        verify_bezout(ctx, &cr, r, &dr, &term.separable)?;
        demand(term.separable.gcd == cr.one(), FAIL, "log term relation separable")?;
        let ring = PolyRing::new(self.owner, "beta")?;
        let modulus = self.polynomial(ctx, &ring, r)?;
        Ok(Quotient { ring, modulus })
    }
}

fn reduced<E>(p: &Poly<E>, n: usize, what: &str) -> Res<()> {
    demand(p.coefficients().len() <= n, FAIL, what)
}

fn power(ctx: &mut Ctx, q: &TermAlgebra<'_>, base: &Poly<Alg<Element>>, mut e: u64) -> Res<Poly<Alg<Element>>> {
    let mut out = q.ring.one();
    let mut b = base.clone();
    while e > 0 {
        if e & 1 == 1 {
            out = q.mul(ctx, &out, &b)?;
        }
        e >>= 1;
        if e > 0 {
            b = q.mul(ctx, &b, &b)?;
        }
    }
    Ok(out)
}

/// Checks a term (module docs): r, w, s and s⁻¹ over C; every factor's inverse; F = s⁻¹·Π fᵢ^eᵢ by multiplying back
/// (s·F·Π_{e<0} fᵢ^(−eᵢ) = Π_{e>0} fᵢ^eᵢ). Returns the term's algebra.
pub fn check_term<'b>(ctx: &mut Ctx, k: &Embedded<'b>, term: &ProofTerm) -> Res<TermAlgebra<'b>> {
    let q = k.algebra(ctx, term)?;
    let n = q.dimension();
    for (p, what) in [
        (&term.weight, "log term weight reduced"),
        (&term.unit, "log term unit reduced"),
        (&term.unit_inverse, "log term unit inverse reduced"),
    ] {
        reduced(p, n, what)?;
    }
    let cr = PolyRing::new(k.c, "beta")?;
    let product = cr.mul(ctx, &term.unit, &term.unit_inverse)?;
    let product = crate::poly::divide(ctx, &cr, &product, &term.relation)?.remainder;
    demand(product == cr.one(), FAIL, "log term unit inverse")?;
    demand(!term.factors.is_empty(), FAIL, "log term factors")?;
    reduced(&term.argument, n, "log term argument reduced")?;
    let (mut left, mut right) = (k.polynomial(ctx, &q.ring, &term.unit)?, q.ring.one());
    left = q.mul(ctx, &left, &term.argument)?;
    for f in &term.factors {
        reduced(&f.value, n, "log term factor reduced")?;
        reduced(&f.inverse, n, "log term factor inverse reduced")?;
        let one = q.mul(ctx, &f.value, &f.inverse)?;
        demand(one == q.ring.one(), FAIL, "log term factor inverse")?;
        demand(f.exponent != 0, FAIL, "log term factor exponent")?;
        let p = power(ctx, &q, &f.value, f.exponent.unsigned_abs())?;
        if f.exponent > 0 {
            right = q.mul(ctx, &right, &p)?;
        } else {
            left = q.mul(ctx, &left, &p)?;
        }
    }
    demand(left == right, FAIL, "log term argument multiplied back")?;
    Ok(q)
}

/// Tr(w·Σ eᵢ·fᵢ′·fᵢ⁻¹)/deg r for a checked term.
pub fn term_derivative(ctx: &mut Ctx, k: &Embedded<'_>, q: &TermAlgebra<'_>, term: &ProofTerm) -> Res<Alg<Element>> {
    let o = k.owner;
    let mut sum = q.ring.zero();
    for f in &term.factors {
        let mut d = Vec::with_capacity(f.value.coefficients().len());
        for c in f.value.coefficients() {
            d.push(differentiate(ctx, o.tower, o.h, c)?.value);
        }
        let d = q.ring.make(ctx, d)?;
        let part = q.mul(ctx, &d, &f.inverse)?;
        let e = o.of_integer(ctx, &BigInt::from(f.exponent))?;
        let part = q.ring.scale(ctx, &part, &e)?;
        sum = q.ring.add(ctx, &sum, &part)?;
    }
    let w = k.polynomial(ctx, &q.ring, &term.weight)?;
    let value = q.mul(ctx, &sum, &w)?;
    let trace = q.trace_by_newton_sums(ctx, &value)?;
    let degree = o.of_integer(ctx, &BigInt::from(q.dimension() as u64))?;
    o.exact_divide(ctx, &trace, &degree)
}

/// g′ + Σ terms′, every term checked.
pub fn log_part_derivative(ctx: &mut Ctx, k: &Embedded<'_>, part: &LogPart) -> Res<Alg<Element>> {
    let o = k.owner;
    o.check(&part.field_part)?;
    let mut out = differentiate(ctx, o.tower, o.h, &part.field_part)?.value;
    for term in &part.terms {
        let q = check_term(ctx, k, term)?;
        let t = term_derivative(ctx, k, &q, term)?;
        out = o.add(ctx, &out, &t)?;
    }
    Ok(out)
}

/// φ = h − (g′ + Σ terms′): zero for an elementary answer.
pub fn remainder(ctx: &mut Ctx, k: &Embedded<'_>, input: &Alg<Element>, part: &LogPart) -> Res<Alg<Element>> {
    let d = log_part_derivative(ctx, k, part)?;
    k.owner.sub(ctx, input, &d)
}

// ---- The answer part of G13's decisions (producers). ----

/// C inside K for a native curve (G8's C and its primitive element c).
pub fn proof_constants(s: &CurveSetting<'_>) -> Res<ProofConstants> {
    let k = s.native_constants()?;
    Ok(ProofConstants {
        field: s.constants_tower().clone(),
        image: k.primitive.clone(),
    })
}

fn separable(
    ctx: &mut Ctx,
    c: AlgebraicField<'_, RationalField>,
    r: &Poly<CurveConstant>,
) -> Res<Bezout<CurveConstant>> {
    let cr = PolyRing::new(c, "beta")?;
    let dr = cr.derivative(ctx, r)?;
    extended_gcd(ctx, &cr, r, &dr)
}

/// F = s⁻¹·Π fᵢ^eᵢ.
fn argument(ctx: &mut Ctx, k: &Embedded<'_>, q: &TermAlgebra<'_>, term: &ProofTerm) -> Res<Poly<Alg<Element>>> {
    let mut out = k.polynomial(ctx, &q.ring, &term.unit_inverse)?;
    for f in &term.factors {
        let base = if f.exponent > 0 { &f.value } else { &f.inverse };
        let p = power(ctx, q, base, f.exponent.unsigned_abs())?;
        out = q.mul(ctx, &out, &p)?;
    }
    Ok(out)
}

fn finish(ctx: &mut Ctx, k: &Embedded<'_>, mut term: ProofTerm) -> Res<ProofTerm> {
    let q = k.algebra(ctx, &term)?;
    term.argument = argument(ctx, k, &q, &term)?;
    Ok(term)
}

fn trace_term(ctx: &mut Ctx, s: &CurveSetting<'_>, k: &Embedded<'_>, term: &TraceLogTerm) -> Res<ProofTerm> {
    let ext = &term.extension;
    let rel = &ext.relative;
    let target = ext.change.constants.top();
    let cr = PolyRing::new(k.c, "beta")?;
    let coordinates = |ctx: &mut Ctx, v: &CurveConstant| -> Res<Poly<CurveConstant>> {
        let cs = relative_coordinates(ctx, rel, &s.c, &target, v)?;
        cr.make(ctx, cs)
    };
    let weight = coordinates(ctx, &term.weight)?;
    let unit = coordinates(ctx, &term.unit)?;
    let inverse = target.inverse(ctx, &term.unit)?;
    let unit_inverse = coordinates(ctx, &inverse)?;
    let relation = cr.make(ctx, rel.relation.coefficients().to_vec())?;
    let factors = term
        .factors
        .iter()
        .map(|f| ProofFactor {
            value: f.polynomial.clone(),
            exponent: f.exponent,
            inverse: f.inverse.clone(),
        })
        .collect();
    let separable = separable(ctx, k.c, &relation)?;
    let t = ProofTerm {
        relation,
        separable,
        weight,
        unit,
        unit_inverse,
        argument: PolyRing::new(k.owner, "beta")?.zero(),
        factors,
    };
    finish(ctx, k, t)
}

fn native_term(ctx: &mut Ctx, k: &Embedded<'_>, term: &NativeTerm) -> Res<ProofTerm> {
    let cr = PolyRing::new(k.c, "beta")?;
    let kr = PolyRing::new(k.owner, "beta")?;
    let relation = cr.x(ctx)?;
    let mut factors = Vec::with_capacity(term.factors.len());
    for f in &term.factors {
        factors.push(ProofFactor {
            value: kr.constant(ctx, f.value.clone())?,
            exponent: f.exponent,
            inverse: kr.constant(ctx, f.inverse.clone())?,
        });
    }
    let t = ProofTerm {
        separable: Bezout {
            gcd: cr.one(),
            s: cr.zero(),
            t: cr.one(),
        },
        relation,
        weight: cr.constant(ctx, term.weight.clone())?,
        unit: cr.one(),
        unit_inverse: cr.one(),
        argument: PolyRing::new(k.owner, "beta")?.zero(),
        factors,
    };
    finish(ctx, k, t)
}

/// The log part of a primitive (trace-log terms).
pub fn trace_log_part(ctx: &mut Ctx, s: &CurveSetting<'_>, k: &Embedded<'_>, p: &Primitive) -> Res<LogPart> {
    let mut terms = Vec::with_capacity(p.terms.len());
    for t in &p.terms {
        terms.push(trace_term(ctx, s, k, t)?);
    }
    Ok(LogPart {
        field_part: p.field_part.clone(),
        terms,
    })
}

/// The log part of a native primitive (its base's trace-log terms, then the native terms with r = β).
pub fn native_log_part(ctx: &mut Ctx, s: &CurveSetting<'_>, k: &Embedded<'_>, p: &NativePrimitive) -> Res<LogPart> {
    let mut part = trace_log_part(ctx, s, k, &p.base)?;
    for t in &p.terms {
        part.terms.push(native_term(ctx, k, t)?);
    }
    Ok(part)
}

#[cfg(test)]
mod tests;
