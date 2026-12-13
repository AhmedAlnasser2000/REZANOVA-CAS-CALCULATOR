// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L18 (PORT4 G9): a base change seen from the source curve, through a relative number field (port of
//! `core/algebraic-constant-quotient.ts`).
//!
//! C′ = C\[β\]/(r) over C (G4's [`RelativeField`]); C(x)\[β\]/(r) and K\[β\]/(r) are square-free quotient algebras (PORT1's
//! [`Quotient`]). A value of K′ = K ⊗_C C′ is a polynomial in β over K: its C′(x) coordinates are converted one by one,
//! each numerator and denominator written over C(x) in β's powers and divided in C(x)\[β\]/(r) (the denominator's
//! inverse by its Bézout identity, TypeScript's unit analysis), then the coefficients of each power of β gathered back
//! into K. The conversions are checked both ways.

use alloc::vec::Vec;

use crate::alg_base_change::BaseChange;
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveField, CurveScalar, CurveSetting};
use crate::alg_embed::Embedding;
use crate::algebraic::{Alg, AlgebraicField, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::nf_relative::{RelativeField, relative_coordinates, relative_field};
use crate::poly::{Poly, PolyRing};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;
use crate::tower::Element;

/// C(x)\[β\]/(r) and K\[β\]/(r) (TypeScript's `AlgebraicConstantQuotient`).
#[derive(Clone, Debug)]
pub struct ConstantQuotient<'a> {
    /// C′ over C.
    pub relative: RelativeField,
    /// C(x)\[β\]/(r).
    pub scalar_algebra: Quotient<CurveField<'a>>,
    /// K\[β\]/(r).
    pub algebra: Quotient<AlgebraicField<'a, RationalFunctions>>,
}

/// The parts a quotient works with.
pub struct QuotientParts<'s, 'a> {
    /// The source curve's setting.
    pub source: &'s CurveSetting<'a>,
    /// The source curve.
    pub curve: &'s AlgebraicCurve,
    /// The base change K → K′.
    pub change: &'s BaseChange,
    /// The base-changed curve's setting.
    pub target: &'s CurveSetting<'s>,
    /// C → C′ (the relative field's embedding).
    pub embedding: &'s Embedding<Rational>,
}

/// TypeScript's `reconstructAlgebraicConstantQuotientWithin`: the relative field must be C′ over C along the base
/// change's own embedding of C's generator.
pub fn constant_quotient<'a>(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, 'a>,
    relative: &RelativeField,
) -> Res<ConstantQuotient<'a>> {
    let s = p.source;
    let generator = s.c.generator(ctx)?;
    let target_c = p.change.constants.top();
    let mine = p.embedding.map(ctx, &s.c, &target_c, &generator)?;
    let theirs = p.change.embedding.map(ctx, &s.c, &target_c, &generator)?;
    demand(
        mine == theirs,
        Code::DomainMismatch,
        "constant quotient original constant embedding",
    )?;
    let mut coefficients = Vec::with_capacity(relative.relation.coefficients().len());
    for c in relative.relation.coefficients() {
        coefficients.push(s.scalar.from_coefficient(ctx, c.clone())?);
    }
    let sr = PolyRing::new(s.scalar.clone(), "constant")?;
    let modulus = sr.make(ctx, coefficients.clone())?;
    let scalar_algebra = Quotient::new(ctx, sr, modulus)?;
    let r = PolyRing::new(s.owner, "constant")?;
    let mut natives = Vec::with_capacity(coefficients.len());
    for c in &coefficients {
        natives.push(s.scalar_native(ctx, c)?);
    }
    let modulus = r.make(ctx, natives)?;
    let algebra = Quotient::new(ctx, r, modulus)?;
    ctx.allocate(6)?;
    Ok(ConstantQuotient {
        relative: relative.clone(),
        scalar_algebra,
        algebra,
    })
}

/// TypeScript's `verifyAlgebraicConstantQuotientWithin`: the relative field recomputed, the embedding, both moduli.
pub fn verify_constant_quotient(ctx: &mut Ctx, p: &QuotientParts<'_, '_>, q: &ConstantQuotient<'_>) -> Res<()> {
    let target_c = p.change.constants.top();
    let relative = relative_field(ctx, &p.source.c, &target_c, p.embedding)?;
    demand(
        relative == q.relative,
        Code::DomainMismatch,
        "constant quotient original complete constructions",
    )?;
    let rebuilt = constant_quotient(ctx, p, &relative)?;
    demand(
        rebuilt.scalar_algebra.modulus == q.scalar_algebra.modulus && rebuilt.algebra.modulus == q.algebra.modulus,
        Code::VerificationFailed,
        "constant quotient full relative modulus binding",
    )
}

/// A weight of C′ as a polynomial in β over K (TypeScript's `constantQuotientWeight`).
pub fn weight(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    value: &CurveConstant,
) -> Res<Poly<Alg<Element>>> {
    let s = p.source;
    let target_c = p.change.constants.top();
    let cs = relative_coordinates(ctx, &q.relative, &s.c, &target_c, value)?;
    let mut out = Vec::with_capacity(cs.len());
    for c in cs {
        let k = s.scalar.from_coefficient(ctx, c)?;
        out.push(s.scalar_native(ctx, &k)?);
    }
    q.algebra.ring.make(ctx, out)
}

fn scalar_image(ctx: &mut Ctx, p: &QuotientParts<'_, '_>, input: &CurveScalar) -> Res<CurveScalar> {
    let target = &p.target.scalar;
    let convert = |ctx: &mut Ctx, poly: &Poly<CurveConstant>| -> Res<Poly<CurveConstant>> {
        let mut out = Vec::with_capacity(poly.coefficients().len());
        for c in poly.coefficients() {
            out.push(p.change.embedding.map(ctx, &p.source.c, &target.ring.base, c)?);
        }
        target.ring.make(ctx, out)
    };
    let n = convert(ctx, input.numerator())?;
    let d = convert(ctx, input.denominator())?;
    target.make(ctx, &n, &d)
}

/// A value of K moved into K′ (TypeScript's `mapAlgebraicConstantBaseChangeValue`).
pub fn map_value(ctx: &mut Ctx, p: &QuotientParts<'_, '_>, input: &Alg<Element>) -> Res<Alg<Element>> {
    demand(
        p.change.basis_images == p.change.coordinates.basis,
        Code::VerificationFailed,
        "constant base change exact source basis images",
    )?;
    let values = p.source.coordinates(ctx, &p.curve.coordinates, input)?;
    let mut moved = Vec::with_capacity(values.len());
    for v in &values {
        moved.push(scalar_image(ctx, p, v)?);
    }
    p.target.native(ctx, &p.change.coordinates, &moved)
}

/// A polynomial over C′ written over C(x) in β's powers (TypeScript's `scalarPolynomial`).
fn scalar_polynomial(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    input: &Poly<CurveConstant>,
) -> Res<Poly<CurveScalar>> {
    let s = p.source;
    let target_c = p.change.constants.top();
    let d = q.relative.degree;
    let Some(size) = d.checked_mul(input.coefficients().len()) else {
        return fail(Code::InvalidInput, "relative scalar coefficient dimensions");
    };
    ctx.allocate(size as u64)?;
    let mut vectors = Vec::with_capacity(input.coefficients().len());
    for c in input.coefficients() {
        vectors.push(relative_coordinates(ctx, &q.relative, &s.c, &target_c, c)?);
    }
    let mut out = Vec::with_capacity(d);
    for i in 0..d {
        let poly = s
            .scalar
            .ring
            .make(ctx, vectors.iter().map(|v| v[i].clone()).collect())?;
        out.push(s.scalar.from_poly(poly));
    }
    q.scalar_algebra.ring.make(ctx, out)
}

/// A C′(x) value's coefficients over C(x) in β's powers (TypeScript's `RelativeScalarConversion`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalarConversion {
    /// The value.
    pub input: CurveScalar,
    /// Its numerator over C(x)\[β\].
    pub numerator: Poly<CurveScalar>,
    /// Its denominator over C(x)\[β\].
    pub denominator: Poly<CurveScalar>,
    /// The denominator's inverse modulo r.
    pub inverse: UnitAnalysis<CurveScalar>,
    /// The quotient's coefficients, one per power of β.
    pub coefficients: Vec<CurveScalar>,
}

/// TypeScript's `convertRelativeScalar`.
pub fn convert_scalar(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    input: &CurveScalar,
) -> Res<ScalarConversion> {
    let numerator = scalar_polynomial(ctx, p, q, input.numerator())?;
    let denominator = scalar_polynomial(ctx, p, q, input.denominator())?;
    let a = &q.scalar_algebra;
    let inverse = a.analyze_unit(ctx, &denominator)?;
    let UnitAnalysis::Unit { inverse: inv, .. } = &inverse else {
        return fail(Code::VerificationFailed, "nonzero relative scalar denominator");
    };
    let reduced = a.make(ctx, &numerator)?;
    let product = a.mul(ctx, &reduced, inv)?;
    ctx.allocate(q.relative.degree as u64 + 5)?;
    let zero = p.source.scalar.zero();
    let coefficients = (0..q.relative.degree)
        .map(|i| product.coefficient(i).cloned().unwrap_or_else(|| zero.clone()))
        .collect();
    Ok(ScalarConversion {
        input: input.clone(),
        numerator,
        denominator,
        inverse,
        coefficients,
    })
}

/// Σ polynomialᵢ·βⁱ in K′ (TypeScript's `constantQuotientValue`).
pub fn quotient_value(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    polynomial: &Poly<Alg<Element>>,
) -> Res<Alg<Element>> {
    let t = p.target;
    let beta_c = t.c.generator(ctx)?;
    let k = t.scalar.from_coefficient(ctx, beta_c)?;
    let beta = t.scalar_native(ctx, &k)?;
    let _ = q;
    let mut out = t.owner.zero();
    for c in polynomial.coefficients().iter().rev() {
        let scaled = t.owner.mul(ctx, &out, &beta)?;
        let mapped = map_value(ctx, p, c)?;
        out = t.owner.add(ctx, &scaled, &mapped)?;
    }
    Ok(out)
}

/// A value of K′ as a polynomial in β over K (TypeScript's `AlgebraicConstantValueConversion`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValueConversion {
    /// The value.
    pub input: Alg<Element>,
    /// Each C′(x) coordinate's conversion.
    pub scalars: Vec<ScalarConversion>,
    /// The polynomial in β over K.
    pub polynomial: Poly<Alg<Element>>,
}

/// TypeScript's `convertAlgebraicConstantValue`.
pub fn convert_value(
    ctx: &mut Ctx,
    p: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    input: &Alg<Element>,
) -> Res<ValueConversion> {
    let values = p.target.coordinates(ctx, &p.change.coordinates, input)?;
    ctx.allocate((values.len() + q.relative.degree) as u64)?;
    let mut scalars = Vec::with_capacity(values.len());
    for v in &values {
        scalars.push(convert_scalar(ctx, p, q, v)?);
    }
    let mut coefficients = Vec::with_capacity(q.relative.degree);
    for i in 0..q.relative.degree {
        let column: Vec<CurveScalar> = scalars.iter().map(|v| v.coefficients[i].clone()).collect();
        coefficients.push(p.source.native(ctx, &p.curve.coordinates, &column)?);
    }
    let polynomial = q.algebra.ring.make(ctx, coefficients)?;
    let proof = ValueConversion {
        input: input.clone(),
        scalars,
        polynomial,
    };
    let back = quotient_value(ctx, p, q, &proof.polynomial)?;
    demand(
        back == *input,
        Code::VerificationFailed,
        "relative native conversion both directions",
    )?;
    Ok(proof)
}

#[cfg(test)]
mod tests;
