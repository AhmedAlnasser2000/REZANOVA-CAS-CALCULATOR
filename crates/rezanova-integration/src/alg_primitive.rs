// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L29 (PORT4 G11): antiderivatives on a curve over its exact constants (ports of `core/algebraic-primitive.ts`,
//! `core/algebraic-native-primitive.ts`, `core/algebraic-elementary-evidence.ts` and
//! `core/algebraic-native-elementary.ts`).
//!
//! - A constant extension C′/C: C′ with C → C′, the relative field and the curve moved to C′ (G9).
//! - A trace-log term over C′: a weight w and a unit in C′, factors fᵢ of K′ with exponents eᵢ; each factor moved into
//!   K\[β\]/(r) (G9's constant quotient) with its inverse there (a unit on every component) and its relative norm
//!   (the resultant of r and the factor's polynomial, nonzero). The term's derivative is Tr(w·Σ eᵢfᵢ′/fᵢ)/\[C′:C\],
//!   the trace taken in the quotient (both outside reviews: never through d log Norm when the weight varies).
//!   TypeScript also takes each norm as a determinant and compares; Rust takes it once (the norm is a result).
//! - A primitive: a field part g plus trace-log terms; its derivative g′ + Σ terms′; its conditions.
//! - A native primitive: terms over C itself (degree one), weight c and factors with their inverses.
//! - Elementary evidence: a candidate becomes elementary only by differentiating it back to the integrand.

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_base_change::{BaseChange, base_change};
use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources};
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_derivative::differentiate;
use crate::alg_differential::integration_conditions;
use crate::alg_embed::Embedding;
use crate::alg_factor::extend;
use crate::alg_hermite::derivative;
use crate::alg_quotient::{ConstantQuotient, QuotientParts, constant_quotient, convert_value, weight};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::nf_present::{present, presented_value};
use crate::nf_relative::{RelativeField, relative_field};
use crate::poly::Poly;
use crate::quotient::UnitAnalysis;
use crate::rational::Rational;
use crate::subresultant::resultant;
use crate::tower::Element;
use rezanova_bigint::BigInt;

/// C′ over Q.
pub type NumberTower = AlgebraicTower<RationalField>;

// ---- Constant extensions. ----

/// C′/C with the curve moved to C′ (the owned parts of TypeScript's `AlgebraicConstantQuotient`).
#[derive(Clone, Debug)]
pub struct Extension {
    /// C → C′.
    pub embedding: Embedding<Rational>,
    /// C′ over C.
    pub relative: RelativeField,
    /// K′ = K ⊗_C C′.
    pub change: BaseChange,
}

/// The extension of C along `embedding` into `constants` (TypeScript's relative field, base change and quotient).
pub fn extension(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    constants: &NumberTower,
    embedding: Embedding<Rational>,
) -> Res<Extension> {
    let target = constants.top();
    let relative = relative_field(ctx, &s.c, &target, &embedding)?;
    let generator = s.c.generator(ctx)?;
    let image = embedding.map(ctx, &s.c, &target, &generator)?;
    let change = base_change(ctx, s, curve, constants, &image)?;
    Ok(Extension {
        embedding,
        relative,
        change,
    })
}

/// C(α) for a monic irreducible factor over C (degree one: C itself), presented over Q: the extension and α there
/// (TypeScript's `rootConstruction`).
pub fn root_extension(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    factor: &Poly<CurveConstant>,
    variable: &str,
) -> Res<(Extension, Alg<Rational>)> {
    let c = &s.c;
    demand(factor.degree() >= 1, Code::InvalidInput, "nonconstant root factor")?;
    if factor.degree() == 1 {
        let lc = factor.coefficient(1).cloned().unwrap_or_else(|| c.one());
        let c0 = factor.coefficient(0).cloned().unwrap_or_else(|| c.zero());
        let root = c.exact_divide(ctx, &c0, &lc)?;
        let root = c.neg(ctx, &root)?;
        let constants = s.constants_tower().clone();
        let ext = extension(ctx, s, curve, &constants, Embedding::identity(1))?;
        return Ok((ext, root));
    }
    let mut tower = s.constants_tower().clone();
    extend(ctx, &mut tower, variable, factor.clone())?;
    let presentation = present(ctx, &tower, 2)?;
    let e = tower.top();
    let generator = c.generator(ctx)?;
    let lifted = e.embed(ctx, generator)?;
    let image = presented_value(ctx, &e, &presentation, &lifted)?;
    let alpha = e.generator(ctx)?;
    let root = presented_value(ctx, &e, &presentation, &alpha)?;
    let parent = Embedding::rationals(ctx, 1)?;
    let embedding = Embedding::extension(ctx, c, &presentation.field.top(), parent, image)?;
    let ext = extension(ctx, s, curve, &presentation.field, embedding)?;
    Ok((ext, root))
}

impl Extension {
    /// \[C′ : C\].
    pub fn degree(&self) -> usize {
        self.relative.degree
    }

    /// Calls `f` with the quotient parts and K\[β\]/(r), rebuilt over `s`.
    pub fn with<T>(
        &self,
        ctx: &mut Ctx,
        s: &CurveSetting<'_>,
        curve: &AlgebraicCurve,
        f: &mut dyn FnMut(&mut Ctx, &QuotientParts<'_, '_>, &ConstantQuotient<'_>) -> Res<T>,
    ) -> Res<T> {
        let t = self.change.setting(s.rules.scope)?;
        let parts = QuotientParts {
            source: s,
            curve,
            change: &self.change,
            target: &t,
            embedding: &self.embedding,
        };
        let q = constant_quotient(ctx, &parts, &self.relative)?;
        f(ctx, &parts, &q)
    }

    /// A constant of C′ as an element of K′.
    pub fn constant(&self, ctx: &mut Ctx, s: &CurveSetting<'_>, value: &Alg<Rational>) -> Res<Alg<Element>> {
        let t = self.change.setting(s.rules.scope)?;
        let v = t.scalar.from_coefficient(ctx, value.clone())?;
        t.scalar_native(ctx, &v)
    }
}

// ---- Trace-log terms (TypeScript's `AlgebraicTraceLogTerm`). ----

/// One factor of a trace-log term.
#[derive(Clone, Debug)]
pub struct LogFactor {
    /// f in K′.
    pub value: Alg<Element>,
    /// e.
    pub exponent: i64,
    /// f as a polynomial in β over K.
    pub polynomial: Poly<Alg<Element>>,
    /// Its inverse in K\[β\]/(r).
    pub inverse: Poly<Alg<Element>>,
    /// N(f) = res(r, f): nonzero.
    pub norm: Alg<Element>,
}

/// A trace-log term Tr(w·log(unit·Π fᵢ^eᵢ))/\[C′:C\].
#[derive(Clone, Debug)]
pub struct TraceLogTerm {
    /// C′/C.
    pub extension: Rc<Extension>,
    /// w ∈ C′.
    pub weight: Alg<Rational>,
    /// A nonzero constant of C′.
    pub unit: Alg<Rational>,
    /// The factors.
    pub factors: Vec<LogFactor>,
    /// The factors' conditions on K′.
    pub conditions: Vec<Condition<Element>>,
}

/// A requested term (TypeScript's `AlgebraicTraceLogInput`).
#[derive(Clone, Debug)]
pub struct TraceLogInput {
    /// C′/C.
    pub extension: Rc<Extension>,
    /// w ∈ C′.
    pub weight: Alg<Rational>,
    /// The constant unit of C′.
    pub unit: Alg<Rational>,
    /// (fᵢ ∈ K′, eᵢ).
    pub factors: Vec<(Alg<Element>, i64)>,
}

fn argument_conditions(
    ctx: &mut Ctx,
    ext: &Extension,
    factors: &[Alg<Element>],
    index: usize,
) -> Res<Vec<Condition<Element>>> {
    let tower = &ext.change.field;
    let h = tower.height();
    let sources: Vec<ConditionSource<Element>> = factors
        .iter()
        .enumerate()
        .map(|(j, value)| ConditionSource {
            level: h,
            value: value.clone(),
            path: format!("primitive.log.{index}.factor.{j}"),
            nonzero: false,
        })
        .collect();
    conditions(ctx, tower, h, &sources)
}

fn one_factor(
    ctx: &mut Ctx,
    parts: &QuotientParts<'_, '_>,
    q: &ConstantQuotient<'_>,
    value: &Alg<Element>,
    exponent: i64,
) -> Res<LogFactor> {
    let conversion = convert_value(ctx, parts, q, value)?;
    let UnitAnalysis::Unit { inverse, .. } = q.algebra.analyze_unit(ctx, &conversion.polynomial)? else {
        return fail(Code::InvalidInput, "logarithm argument vanishes on a component");
    };
    let norm = resultant(ctx, &q.algebra.ring, &q.algebra.modulus, &conversion.polynomial)?;
    demand(
        !parts.source.owner.is_zero(&norm),
        Code::VerificationFailed,
        "primitive independent relative norm identities",
    )?;
    Ok(LogFactor {
        value: value.clone(),
        exponent,
        polynomial: conversion.polynomial,
        inverse,
        norm,
    })
}

/// TypeScript's `constructAlgebraicTraceLogTermWithin`.
pub fn trace_log_term(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &TraceLogInput,
    index: usize,
) -> Res<TraceLogTerm> {
    let ext = &input.extension;
    let target = ext.change.constants.top();
    target.check(&input.weight)?;
    target.check(&input.unit)?;
    demand(
        !target.is_zero(&input.unit),
        Code::InvalidInput,
        "zero constant logarithm argument unit",
    )?;
    let factors = ext.with(ctx, s, curve, &mut |ctx, parts, q| {
        let mut out = Vec::with_capacity(input.factors.len());
        for (value, exponent) in &input.factors {
            out.push(one_factor(ctx, parts, q, value, *exponent)?);
        }
        Ok(out)
    })?;
    let values: Vec<Alg<Element>> = input.factors.iter().map(|(v, _)| v.clone()).collect();
    let conditions = argument_conditions(ctx, ext, &values, index)?;
    Ok(TraceLogTerm {
        extension: ext.clone(),
        weight: input.weight.clone(),
        unit: input.unit.clone(),
        factors,
        conditions,
    })
}

/// Checks a term: the unit nonzero, every factor's conversion, inverse (product one in the quotient) and nonzero norm,
/// the conditions.
pub fn verify_trace_log_term(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    term: &TraceLogTerm,
    index: usize,
) -> Res<()> {
    let ext = &term.extension;
    let target = ext.change.constants.top();
    demand(
        !target.is_zero(&term.unit),
        Code::InvalidInput,
        "zero constant logarithm argument unit",
    )?;
    ext.with(ctx, s, curve, &mut |ctx, parts, q| {
        for p in &term.factors {
            let expected = one_factor(ctx, parts, q, &p.value, p.exponent)?;
            demand(
                expected.polynomial == p.polynomial && expected.inverse == p.inverse && expected.norm == p.norm,
                Code::VerificationFailed,
                "primitive trace-log factor evidence",
            )?;
            let product = q.algebra.ring.mul(ctx, &p.polynomial, &p.inverse)?;
            let product = q.algebra.make(ctx, &product)?;
            demand(
                product == q.algebra.ring.one(),
                Code::VerificationFailed,
                "logarithm factor unit inverse",
            )?;
        }
        Ok(())
    })?;
    let values: Vec<Alg<Element>> = term.factors.iter().map(|p| p.value.clone()).collect();
    let expected = argument_conditions(ctx, ext, &values, index)?;
    demand(
        expected == term.conditions,
        Code::VerificationFailed,
        "primitive trace-log conditions",
    )
}

/// Tr(w·Σ eᵢfᵢ′/fᵢ)/\[C′:C\] in K.
pub fn term_derivative(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    term: &TraceLogTerm,
) -> Res<Alg<Element>> {
    let ext = &term.extension;
    let tower = &ext.change.field;
    let h = tower.height();
    let d = ext.degree();
    let trace = ext.with(ctx, s, curve, &mut |ctx, parts, q| {
        let ring = &q.algebra.ring;
        let mut sum = ring.zero();
        for p in &term.factors {
            let dv = differentiate(ctx, tower, h, &p.value)?.value;
            let conversion = convert_value(ctx, parts, q, &dv)?;
            let part = ring.mul(ctx, &conversion.polynomial, &p.inverse)?;
            let part = q.algebra.make(ctx, &part)?;
            let e = s.owner.of_integer(ctx, &BigInt::from(p.exponent))?;
            let scaled = ring.scale(ctx, &part, &e)?;
            sum = ring.add(ctx, &sum, &scaled)?;
        }
        let w = weight(ctx, parts, q, &term.weight)?;
        let value = ring.mul(ctx, &sum, &w)?;
        let value = q.algebra.make(ctx, &value)?;
        q.algebra.trace(ctx, &value)
    })?;
    let dd = s.owner.of_integer(ctx, &BigInt::from(d as u64))?;
    s.owner.exact_divide(ctx, &trace, &dd)
}

// ---- Primitives (TypeScript's `AlgebraicPrimitive`). ----

/// g + Σ trace-log terms.
#[derive(Clone, Debug)]
pub struct Primitive {
    /// g.
    pub field_part: Alg<Element>,
    /// The terms.
    pub terms: Vec<TraceLogTerm>,
    /// The construction, g, and every factor's norm (nonzero).
    pub conditions: Vec<Condition<Element>>,
}

fn primitive_conditions(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    field_part: &Alg<Element>,
    terms: &[TraceLogTerm],
) -> Res<Vec<Condition<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    sources.push(ConditionSource {
        level: h,
        value: field_part.clone(),
        path: String::from("primitive.field"),
        nonzero: false,
    });
    for (i, term) in terms.iter().enumerate() {
        for (j, p) in term.factors.iter().enumerate() {
            sources.push(ConditionSource {
                level: h,
                value: p.norm.clone(),
                path: format!("primitive.log.{i}.norm.{j}"),
                nonzero: true,
            });
        }
    }
    conditions(ctx, tower, h, &sources)
}

/// TypeScript's `constructAlgebraicPrimitiveWithin`.
pub fn primitive(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    field_part: &Alg<Element>,
    inputs: &[TraceLogInput],
) -> Res<Primitive> {
    let mut terms = Vec::with_capacity(inputs.len());
    for (i, input) in inputs.iter().enumerate() {
        terms.push(trace_log_term(ctx, s, curve, input, i)?);
    }
    assemble_primitive(ctx, s, field_part, terms)
}

/// TypeScript's `assembleAlgebraicPrimitiveWithin`: checked terms composed with a field part.
pub fn assemble_primitive(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    field_part: &Alg<Element>,
    terms: Vec<TraceLogTerm>,
) -> Res<Primitive> {
    s.owner.check(field_part)?;
    let conditions = primitive_conditions(ctx, s, field_part, &terms)?;
    Ok(Primitive {
        field_part: field_part.clone(),
        terms,
        conditions,
    })
}

/// Checks a primitive's terms and conditions.
pub fn verify_primitive(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, p: &Primitive) -> Res<()> {
    for (i, term) in p.terms.iter().enumerate() {
        verify_trace_log_term(ctx, s, curve, term, i)?;
    }
    let expected = primitive_conditions(ctx, s, &p.field_part, &p.terms)?;
    demand(
        expected == p.conditions,
        Code::VerificationFailed,
        "primitive retained condition coverage",
    )
}

/// g′ + Σ terms′ (TypeScript's `differentiateAlgebraicPrimitiveWithin`).
pub fn primitive_derivative(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    p: &Primitive,
) -> Res<Alg<Element>> {
    let mut out = derivative(ctx, s, &p.field_part)?;
    for term in &p.terms {
        let t = term_derivative(ctx, s, curve, term)?;
        out = s.owner.add(ctx, &out, &t)?;
    }
    Ok(out)
}

// ---- Native primitives (TypeScript's `algebraic-native-primitive`). ----

/// One native factor: f, e, f⁻¹ and the degree-one norm f.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeFactor {
    /// f.
    pub value: Alg<Element>,
    /// e.
    pub exponent: i64,
    /// f⁻¹.
    pub inverse: Alg<Element>,
}

/// c·log Π fᵢ^eᵢ with c ∈ C.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeTerm {
    /// c.
    pub weight: CurveConstant,
    /// c in K.
    pub embedded: Alg<Element>,
    /// The factors.
    pub factors: Vec<NativeFactor>,
}

/// A requested native term: c and its factors (f, e).
pub type NativeInput = (CurveConstant, Vec<(Alg<Element>, i64)>);

/// A primitive with native terms beside its trace-log ones.
#[derive(Clone, Debug)]
pub struct NativePrimitive {
    /// The field part and trace-log terms.
    pub base: Primitive,
    /// The native terms.
    pub terms: Vec<NativeTerm>,
    /// The conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn native_conditions(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    base: &Primitive,
    terms: &[NativeTerm],
) -> Res<Vec<Condition<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    sources.push(ConditionSource {
        level: h,
        value: base.field_part.clone(),
        path: String::from("primitive.field"),
        nonzero: false,
    });
    for (i, t) in terms.iter().enumerate() {
        sources.push(ConditionSource {
            level: h,
            value: t.embedded.clone(),
            path: format!("primitive.native-log.{i}.weight"),
            nonzero: false,
        });
        for (j, p) in t.factors.iter().enumerate() {
            sources.push(ConditionSource {
                level: h,
                value: p.value.clone(),
                path: format!("primitive.native-log.{i}.factor.{j}"),
                nonzero: true,
            });
            sources.push(ConditionSource {
                level: h,
                value: p.value.clone(),
                path: format!("primitive.native-log.{i}.norm.{j}"),
                nonzero: true,
            });
        }
    }
    conditions(ctx, tower, h, &sources)
}

/// TypeScript's `constructNativeAlgebraicPrimitiveWithin`: (c, [(f, e)]) terms over C.
pub fn native_primitive(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    base: Primitive,
    inputs: &[NativeInput],
) -> Res<NativePrimitive> {
    let mut terms = Vec::with_capacity(inputs.len());
    for (weight, factors) in inputs {
        let v = s.scalar.from_coefficient(ctx, weight.clone())?;
        let embedded = s.scalar_native(ctx, &v)?;
        let mut out = Vec::with_capacity(factors.len());
        for (value, exponent) in factors {
            demand(!s.owner.is_zero(value), Code::DivisionByZero, "native logarithm factor")?;
            let inverse = s.owner.inverse(ctx, value)?;
            out.push(NativeFactor {
                value: value.clone(),
                exponent: *exponent,
                inverse,
            });
        }
        terms.push(NativeTerm {
            weight: weight.clone(),
            embedded,
            factors: out,
        });
    }
    let conditions = native_conditions(ctx, s, &base, &terms)?;
    Ok(NativePrimitive {
        base,
        terms,
        conditions,
    })
}

/// The native primitive's derivative: the base's plus c·Σ eᵢfᵢ′fᵢ⁻¹ per term (every factor's inverse checked).
pub fn native_derivative(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    p: &NativePrimitive,
) -> Res<Alg<Element>> {
    let mut out = primitive_derivative(ctx, s, curve, &p.base)?;
    let one = s.owner.one();
    for t in &p.terms {
        let mut sum = s.owner.zero();
        for f in &t.factors {
            let check = s.owner.mul(ctx, &f.value, &f.inverse)?;
            demand(
                check == one,
                Code::VerificationFailed,
                "native logarithm checked factor unit",
            )?;
            let df = derivative(ctx, s, &f.value)?;
            let q = s.owner.mul(ctx, &df, &f.inverse)?;
            let e = s.owner.of_integer(ctx, &BigInt::from(f.exponent))?;
            let q = s.owner.mul(ctx, &q, &e)?;
            sum = s.owner.add(ctx, &sum, &q)?;
        }
        let v = s.owner.mul(ctx, &t.embedded, &sum)?;
        out = s.owner.add(ctx, &out, &v)?;
    }
    Ok(out)
}

/// Checks a native primitive's base, terms and conditions.
pub fn verify_native_primitive(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    p: &NativePrimitive,
) -> Res<()> {
    verify_primitive(ctx, s, curve, &p.base)?;
    for t in &p.terms {
        let v = s.scalar.from_coefficient(ctx, t.weight.clone())?;
        demand(
            s.scalar_native(ctx, &v)? == t.embedded,
            Code::VerificationFailed,
            "native logarithm actual constant embedding",
        )?;
    }
    let expected = native_conditions(ctx, s, &p.base, &p.terms)?;
    demand(
        expected == p.conditions,
        Code::VerificationFailed,
        "native primitive conditions",
    )
}

// ---- Elementary evidence (TypeScript's `algebraic-elementary-evidence`, `algebraic-native-elementary`). ----

/// TypeScript's rule names.
pub const ELEMENTARY_RULE: &str = "algebraic-elementary-derivative-v2";
/// The native rule.
pub const NATIVE_ELEMENTARY_RULE: &str = "algebraic-native-elementary-derivative-v3";

/// A primitive proved to differentiate to the integrand.
#[derive(Clone, Debug)]
pub struct Elementary<P> {
    /// The integrand.
    pub input: Alg<Element>,
    /// The primitive.
    pub primitive: P,
    /// Its derivative (= input).
    pub derivative: Alg<Element>,
    /// The step's conditions (input, g).
    pub conditions: Vec<Condition<Element>>,
}

/// TypeScript's `constructCompactAlgebraicCandidateWithin` + `checkCompactAlgebraicCandidateWithin`.
pub fn check_elementary(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    primitive: Primitive,
) -> Res<Elementary<Primitive>> {
    verify_primitive(ctx, s, curve, &primitive)?;
    let d = primitive_derivative(ctx, s, curve, &primitive)?;
    demand(
        d == *input,
        Code::VerificationFailed,
        "primitive independent explicit native target",
    )?;
    let conditions = integration_conditions(ctx, s, input, core::slice::from_ref(&primitive.field_part))?;
    Ok(Elementary {
        input: input.clone(),
        primitive,
        derivative: d,
        conditions,
    })
}

/// TypeScript's native candidate and check.
pub fn check_native_elementary(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    primitive: NativePrimitive,
) -> Res<Elementary<NativePrimitive>> {
    verify_native_primitive(ctx, s, curve, &primitive)?;
    let d = native_derivative(ctx, s, curve, &primitive)?;
    demand(
        d == *input,
        Code::VerificationFailed,
        "native primitive independent explicit target",
    )?;
    let conditions = integration_conditions(ctx, s, input, core::slice::from_ref(&primitive.base.field_part))?;
    Ok(Elementary {
        input: input.clone(),
        primitive,
        derivative: d,
        conditions,
    })
}

#[cfg(test)]
mod tests;
