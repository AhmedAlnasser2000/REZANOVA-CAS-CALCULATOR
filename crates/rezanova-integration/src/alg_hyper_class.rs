// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L24 (PORT4 G10): divisor classes on hyperelliptic curves over their exact constants (ports of
//! `core/hyperelliptic-cantor-place.ts`, `core/hyperelliptic-cantor-divisor.ts`, `core/hyperelliptic-cantor-principality.ts`,
//! `core/hyperelliptic-balanced-place.ts`, `core/hyperelliptic-balanced-divisor.ts`, `core/hyperelliptic-pell-unit.ts` and
//! `core/hyperelliptic-infinity-principality.ts`).
//!
//! - Odd (ramified) model y² = h, deg h = 2g + 1 (G9's model, G5's Cantor domain): a place goes to a Mumford pair —
//!   infinity to (1, 0); an inert place (f = 2) to (1, 0) with the factor p (pO is that place); a split or ramified place
//!   (f = 1) to (p, v) with v ≡ y, Cantor-reduced to degree ≤ g. A degree-zero divisor's class: transports, multiples
//!   and additions, every function factor kept (div of their product = D − class). Principal iff the pair is (1, 0).
//! - Even (split) model, h monic of degree 2g + 2 (G9's model, G5's balanced domain): ∞± by the residue of y/x^(g+1)
//!   = ±1, weights ⌈g/2⌉ (∞⁺), ⌈g/2⌉ − 1 (∞⁻), ⌈g/2⌉ − deg u (finite); the same transport, multiples and additions;
//!   principal iff the result is the neutral balanced divisor.
//! - c·(∞⁺ − ∞⁻) on the split model: the bounded Pell solver with bound |c| (G5b); principal iff a unit exists and its
//!   least degree N divides c, the witness the unit to the power −c/N.

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources};
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_divisor::Divisor;
use crate::alg_models::{RamifiedModel, SplitModel, native_polynomial, try_split};
use crate::alg_place::{self, Place, evaluate_integral};
use crate::algebraic::Alg;
use crate::balanced::{self, BalancedDivisor};
use crate::cantor::{self, CantorPair, FactorKind, FunctionFactor, Reduction};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::hyper_domain::{BalancedDomain, solve_pell};
use crate::integer::{imul, iquot, irem};
use crate::pell::{Decision, Kind};
use crate::poly::Poly;
use crate::rational::Rational;
use crate::tower::Element;
use rezanova_bigint::BigInt;

/// A function factor fᵏ of a class's witness.
pub type WitnessFactor = (Alg<Element>, BigInt);

struct Reasons {
    degree_one: &'static str,
    coverage: &'static str,
    inverse: &'static str,
    conversion: &'static str,
    nonzero: &'static str,
}

const CANTOR: Reasons = Reasons {
    degree_one: "closed place relative residue degree one",
    coverage: "complete residue coordinate coverage",
    inverse: "residue inverse reconstruction",
    conversion: "closed-place polynomial conversion",
    nonzero: "nonzero Cantor function factor",
};

const BALANCED: Reasons = Reasons {
    degree_one: "balanced relative residue degree one",
    coverage: "balanced residue coordinate coverage",
    inverse: "balanced residue inverse reconstruction",
    conversion: "balanced residue polynomial conversion",
    nonzero: "nonzero balanced witness factor",
};

/// v ∈ C\[x\] with v ≡ value at a place of relative residue degree one (TypeScript's `residuePolynomial`).
fn residue_polynomial(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    place: &Place,
    value: &Alg<Rational>,
    why: &Reasons,
) -> Res<Poly<CurveConstant>> {
    let f = place.residue.field(3)?;
    let b = place.algebra.base.field(2)?;
    demand(f.modulus()?.degree() == 1, Code::VerificationFailed, why.degree_one)?;
    let representative = f.representative(value)?;
    demand(
        representative.coefficients().len() <= 1,
        Code::VerificationFailed,
        why.coverage,
    )?;
    let coefficient = representative
        .coefficients()
        .first()
        .cloned()
        .unwrap_or_else(|| b.zero());
    let embedded = f.embed(ctx, coefficient.clone())?;
    demand(
        *value == embedded || (representative.is_zero() && f.is_zero(&embedded)),
        Code::VerificationFailed,
        why.inverse,
    )?;
    let coefficients = match &coefficient {
        Alg::Ext(p) => p.coefficients().to_vec(),
        Alg::Base(_) => return fail(Code::DomainMismatch, "algebraic element owner"),
    };
    let v = s.scalar.ring.make(ctx, coefficients)?;
    let back = place
        .algebra
        .base
        .ring(1, "rho")?
        .make(ctx, v.coefficients().to_vec())?;
    demand(
        b.make(ctx, back)? == coefficient,
        Code::VerificationFailed,
        why.conversion,
    )?;
    Ok(v)
}

fn append(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    factors: &mut Vec<WitnessFactor>,
    value: Alg<Element>,
    exponent: BigInt,
    why: &Reasons,
) -> Res<()> {
    demand(!s.owner.is_zero(&value), Code::VerificationFailed, why.nonzero)?;
    if !exponent.is_zero() && value != s.owner.one() {
        ctx.allocate(3)?;
        factors.push((value, exponent));
    }
    Ok(())
}

fn y_minus(ctx: &mut Ctx, s: &CurveSetting<'_>, y: &Alg<Element>, p: &Poly<CurveConstant>) -> Res<Alg<Element>> {
    let native = native_polynomial(ctx, s, p)?;
    s.owner.sub(ctx, y, &native)
}

fn witness_sources(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    factors: &[WitnessFactor],
    prefix: &str,
) -> Res<Vec<ConditionSource<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut out = construction_sources(ctx, tower, h)?;
    ctx.allocate(factors.len() as u64)?;
    for (i, (value, exponent)) in factors.iter().enumerate() {
        out.push(ConditionSource {
            level: h,
            value: value.clone(),
            path: format!("{prefix}.witness.factor.{i}"),
            nonzero: exponent.is_negative(),
        });
    }
    Ok(out)
}

// ---- Cantor (odd model). ----

/// How a place transports to a Mumford pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CantorPlaceKind {
    /// The ramified place at infinity: (1, 0).
    Infinity,
    /// f = 2: (1, 0) with the principal factor p.
    Inert,
    /// f = 1: (p, v ≡ y), reduced.
    Split,
}

/// A place's Mumford pair (TypeScript's `CantorPlaceTransport`).
#[derive(Clone, Debug)]
pub struct CantorPlaceTransport {
    /// The place.
    pub place: Rc<Place>,
    /// Its kind.
    pub kind: CantorPlaceKind,
    /// y's residue at a split place.
    pub y_residue: Option<Alg<Rational>>,
    /// The pair before reduction.
    pub initial: CantorPair<CurveConstant>,
    /// Cantor's reductions to degree ≤ g.
    pub reductions: Vec<Reduction<CurveConstant>>,
    /// The reduced pair.
    pub pair: CantorPair<CurveConstant>,
    /// p, at an inert place.
    pub principal_factor: Option<Alg<Element>>,
}

/// TypeScript's `transportCantorPlaceWithin`.
pub fn transport_cantor_place(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    place: &Rc<Place>,
) -> Res<CantorPlaceTransport> {
    let domain = &model.domain;
    let unit = cantor::neutral(domain.ring(), domain.polynomial());
    let simple = |kind, principal_factor| CantorPlaceTransport {
        place: place.clone(),
        kind,
        y_residue: None,
        initial: unit.clone(),
        reductions: Vec::new(),
        pair: unit.clone(),
        principal_factor,
    };
    if place.infinity {
        demand(
            place.ramification == 2 && place.residue_degree == 1 && place.degree == 1,
            Code::VerificationFailed,
            "complete unique ramified infinity transport",
        )?;
        return Ok(simple(CantorPlaceKind::Infinity, None));
    }
    if place.residue_degree == 2 {
        demand(
            place.ramification == 1,
            Code::VerificationFailed,
            "complete inert closed-place principal transport",
        )?;
        let p = native_polynomial(ctx, s, &place.prime)?;
        return Ok(simple(CantorPlaceKind::Inert, Some(p)));
    }
    demand(
        place.residue_degree == 1 && (place.ramification == 1 || place.ramification == 2),
        Code::VerificationFailed,
        "complete finite Cantor residue branch",
    )?;
    let y_residue = evaluate_integral(ctx, s, curve, place, &model.model.basis.y)?;
    let v = residue_polynomial(ctx, s, place, &y_residue, &CANTOR)?;
    let initial = domain.pair(ctx, place.prime.clone(), v)?;
    let mut pair = initial.clone();
    let mut reductions = Vec::new();
    ctx.allocate(14)?;
    while pair.u.degree() > domain.genus() as isize {
        ctx.tick(1)?;
        let step = cantor::reduce(ctx, domain.ring(), domain.polynomial(), domain.genus(), &pair)?;
        pair = step.result.clone();
        reductions.push(step);
    }
    Ok(CantorPlaceTransport {
        place: place.clone(),
        kind: CantorPlaceKind::Split,
        y_residue: Some(y_residue),
        initial,
        reductions,
        pair,
        principal_factor: None,
    })
}

/// A degree-zero divisor's class with its witness (TypeScript's `CantorDivisorClass`).
#[derive(Clone, Debug)]
pub struct CantorDivisorClass {
    /// The divisor.
    pub divisor: Divisor,
    /// Per entry: the transport and the multiple.
    pub terms: Vec<(CantorPlaceTransport, cantor::Multiple<CurveConstant>)>,
    /// The running additions.
    pub additions: Vec<cantor::Addition<CurveConstant>>,
    /// The class's reduced pair.
    pub pair: CantorPair<CurveConstant>,
    /// div(Π fᵢ^kᵢ) = D − class(pair), unexpanded.
    pub factors: Vec<WitnessFactor>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn cantor_reduction_factors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    factors: &mut Vec<WitnessFactor>,
    step: &Reduction<CurveConstant>,
    coefficient: &BigInt,
) -> Res<()> {
    let value = y_minus(ctx, s, y, &step.input.v)?;
    append(ctx, s, factors, value, coefficient.clone(), &CANTOR)?;
    let u = native_polynomial(ctx, s, &step.result.u)?;
    let negative = crate::integer::ineg(ctx, coefficient)?;
    append(ctx, s, factors, u, negative, &CANTOR)
}

fn cantor_addition_factors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    factors: &mut Vec<WitnessFactor>,
    proof: &cantor::Addition<CurveConstant>,
) -> Res<()> {
    let gcd = native_polynomial(ctx, s, &proof.composition.opposite.gcd)?;
    append(ctx, s, factors, gcd, BigInt::from(1i64), &CANTOR)?;
    for step in &proof.reductions {
        cantor_reduction_factors(ctx, s, y, factors, step, &BigInt::from(1i64))?;
    }
    Ok(())
}

fn cantor_multiple_factors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    proof: &cantor::Multiple<CurveConstant>,
) -> Res<Vec<WitnessFactor>> {
    let mut factors: Vec<WitnessFactor> = Vec::new();
    let two = BigInt::from(2i64);
    for step in &proof.steps {
        ctx.allocate(3 * factors.len() as u64)?;
        for f in factors.iter_mut() {
            f.1 = imul(ctx, &f.1, &two)?;
        }
        cantor_addition_factors(ctx, s, y, &mut factors, &step.double)?;
        if let Some(add) = &step.add {
            cantor_addition_factors(ctx, s, y, &mut factors, add)?;
        }
    }
    if proof.coefficient.is_negative() {
        let u = native_polynomial(ctx, s, &proof.input.u)?;
        append(ctx, s, &mut factors, u, proof.coefficient.clone(), &CANTOR)?;
    }
    Ok(factors)
}

/// A transport's factors to the entry's coefficient: p at an inert place, each reduction's (TypeScript's
/// `transportFactors`).
fn cantor_transport_factors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    factors: &mut Vec<WitnessFactor>,
    transport: &CantorPlaceTransport,
    coefficient: &BigInt,
) -> Res<()> {
    if let Some(p) = &transport.principal_factor {
        append(ctx, s, factors, p.clone(), coefficient.clone(), &CANTOR)?;
    }
    for step in &transport.reductions {
        cantor_reduction_factors(ctx, s, y, factors, step, coefficient)?;
    }
    Ok(())
}

/// TypeScript's `reduceCantorDivisorWithin`.
pub fn reduce_cantor_divisor(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    divisor: &Divisor,
) -> Res<CantorDivisorClass> {
    demand(
        divisor.degree == 0,
        Code::InvalidInput,
        "degree-zero Cantor divisor request",
    )?;
    let domain = &model.domain;
    let y = &model.model.basis.y;
    let mut pair = cantor::neutral(domain.ring(), domain.polynomial());
    let (mut terms, mut additions, mut factors) = (Vec::new(), Vec::new(), Vec::new());
    for entry in &divisor.entries {
        let transport = transport_cantor_place(ctx, s, curve, model, &entry.place)?;
        let coefficient = BigInt::from(entry.coefficient);
        cantor_transport_factors(ctx, s, y, &mut factors, &transport, &coefficient)?;
        let multiple = domain.multiply(ctx, &transport.pair, &coefficient)?;
        factors.extend(cantor_multiple_factors(ctx, s, y, &multiple)?);
        let addition = domain.add(ctx, &pair, &multiple.result)?;
        cantor_addition_factors(ctx, s, y, &mut factors, &addition)?;
        pair = addition.result.clone();
        ctx.allocate(4)?;
        terms.push((transport, multiple));
        additions.push(addition);
    }
    let sources = witness_sources(ctx, s, &factors, "cantor")?;
    let conditions = conditions(ctx, s.owner.tower, s.owner.h, &sources)?;
    Ok(CantorDivisorClass {
        divisor: divisor.clone(),
        terms,
        additions,
        pair,
        factors,
        conditions,
    })
}

/// A principality decision by the reduced class (TypeScript's `CantorPrincipality` and `BalancedPrincipality`).
#[derive(Clone, Debug)]
pub struct ClassPrincipality<C> {
    /// Whether the divisor is principal.
    pub principal: bool,
    /// The class, for a divisor of degree zero.
    pub reduction: Option<C>,
}

/// TypeScript's `decideCantorPrincipalityWithin`.
pub fn decide_cantor_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    divisor: &Divisor,
) -> Res<ClassPrincipality<CantorDivisorClass>> {
    let reduction = if divisor.degree == 0 {
        Some(reduce_cantor_divisor(ctx, s, curve, model, divisor)?)
    } else {
        None
    };
    ctx.allocate(5)?;
    let principal = reduction.as_ref().is_some_and(|r| r.pair.u.degree() == 0);
    Ok(ClassPrincipality { principal, reduction })
}

/// The product of a class's witness factors, expanded (TypeScript's `expandCantorFunctionWithin`).
pub fn expand_witness(ctx: &mut Ctx, s: &CurveSetting<'_>, factors: &[WitnessFactor]) -> Res<Alg<Element>> {
    let owner = &s.owner;
    let mut value = owner.one();
    for (f, k) in factors {
        demand(!owner.is_zero(f), Code::DivisionByZero, "Cantor function factor")?;
        let base = if k.is_negative() {
            owner.inverse(ctx, f)?
        } else {
            f.clone()
        };
        let n = if k.is_negative() {
            crate::integer::ineg(ctx, k)?
        } else {
            k.clone()
        };
        let power = power_of(ctx, s, &base, &n)?;
        value = owner.mul(ctx, &value, &power)?;
    }
    Ok(value)
}

fn power_of(ctx: &mut Ctx, s: &CurveSetting<'_>, base: &Alg<Element>, n: &BigInt) -> Res<Alg<Element>> {
    let owner = &s.owner;
    let two = BigInt::from(2i64);
    let (mut result, mut b, mut e) = (owner.one(), base.clone(), n.clone());
    while !e.is_zero() {
        if !irem(ctx, &e, &two)?.is_zero() {
            result = owner.mul(ctx, &result, &b)?;
        }
        e = iquot(ctx, &e, &two)?;
        if !e.is_zero() {
            b = owner.mul(ctx, &b, &b)?;
        }
    }
    Ok(result)
}

// ---- Balanced (even model). ----

/// The split model with its balanced domain (TypeScript's `BalancedCurveModel`).
#[derive(Clone, Debug)]
pub struct BalancedCurveModel<'a> {
    /// G9's split model.
    pub model: SplitModel,
    /// G5's balanced domain of its polynomial (leading coefficient 1).
    pub domain: BalancedDomain<'a>,
}

/// TypeScript's `constructBalancedCurveModelWithin`.
pub fn balanced_curve_model<'a>(
    ctx: &mut Ctx,
    s: &CurveSetting<'a>,
    model: &SplitModel,
) -> Res<BalancedCurveModel<'a>> {
    let domain = BalancedDomain::construct(ctx, s.scalar.ring.clone(), model.model.polynomial.clone(), &s.c.one())?;
    ctx.allocate(2)?;
    Ok(BalancedCurveModel {
        model: model.clone(),
        domain,
    })
}

/// How a place transports to a balanced divisor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BalancedPlaceKind {
    /// ∞⁺: y/x^(g+1) → 1.
    InfinityPlus,
    /// ∞⁻: y/x^(g+1) → −1.
    InfinityMinus,
    /// f = 2.
    Inert,
    /// f = 1.
    Split,
}

/// A place's balanced divisor (TypeScript's `BalancedPlaceTransport`).
#[derive(Clone, Debug)]
pub struct BalancedPlaceTransport {
    /// The place.
    pub place: Rc<Place>,
    /// Its kind.
    pub kind: BalancedPlaceKind,
    /// The residue read: of y/x^(g+1) at infinity, of y at a split place.
    pub y_residue: Option<Alg<Rational>>,
    /// The balanced normalization of (u, v, n).
    pub normalization: balanced::Normalization<CurveConstant>,
    /// Its result.
    pub result: BalancedDivisor<CurveConstant>,
    /// p, at an inert place.
    pub principal_factor: Option<Alg<Element>>,
}

fn scaled_y(ctx: &mut Ctx, s: &CurveSetting<'_>, model: &SplitModel) -> Res<Alg<Element>> {
    let power = power_of(ctx, s, &model.model.basis.x, &BigInt::from(model.half_degree as i64))?;
    let inverse = s.owner.inverse(ctx, &power)?;
    s.owner.mul(ctx, &model.model.basis.y, &inverse)
}

/// TypeScript's `transportBalancedPlaceWithin`.
pub fn transport_balanced_place(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    place: &Rc<Place>,
) -> Res<BalancedPlaceTransport> {
    let domain = &source.domain;
    let r = domain.ring();
    let half = domain.model().genus.div_ceil(2) as i64;
    let (kind, y_residue, principal_factor, u, v, n);
    if place.infinity {
        let scaled = scaled_y(ctx, s, &source.model)?;
        let residue = evaluate_integral(ctx, s, curve, place, &scaled)?;
        let field = place.residue.field(3)?;
        let one = field.one();
        let minus = field.neg(ctx, &one)?;
        let positive = residue == one;
        demand(
            positive || residue == minus,
            Code::VerificationFailed,
            "balanced infinity split residue",
        )?;
        kind = if positive {
            BalancedPlaceKind::InfinityPlus
        } else {
            BalancedPlaceKind::InfinityMinus
        };
        y_residue = Some(residue);
        principal_factor = None;
        u = r.one();
        v = r.zero();
        n = if positive { half } else { half - 1 };
    } else if place.residue_degree == 2 {
        kind = BalancedPlaceKind::Inert;
        y_residue = None;
        principal_factor = Some(native_polynomial(ctx, s, &place.prime)?);
        u = r.one();
        v = r.zero();
        n = half - place.prime.degree() as i64;
    } else {
        kind = BalancedPlaceKind::Split;
        let residue = evaluate_integral(ctx, s, curve, place, &source.model.model.basis.y)?;
        v = residue_polynomial(ctx, s, place, &residue, &BALANCED)?;
        y_residue = Some(residue);
        principal_factor = None;
        u = place.prime.clone();
        n = half - u.degree() as i64;
    }
    let normalization = domain.divisor(ctx, u, v, &BigInt::from(n))?;
    ctx.allocate(6)?;
    Ok(BalancedPlaceTransport {
        place: place.clone(),
        kind,
        y_residue,
        result: normalization.result.clone(),
        normalization,
        principal_factor,
    })
}

/// A degree-zero divisor's balanced class with its witness (TypeScript's `BalancedDivisorClass`).
#[derive(Clone, Debug)]
pub struct BalancedDivisorClass {
    /// The divisor.
    pub divisor: Divisor,
    /// Per entry: the transport and the multiple.
    pub terms: Vec<(BalancedPlaceTransport, balanced::Multiple<CurveConstant>)>,
    /// The running additions.
    pub additions: Vec<balanced::Addition<CurveConstant>>,
    /// The class.
    pub result: BalancedDivisor<CurveConstant>,
    /// The witness's factors, unexpanded.
    pub factors: Vec<WitnessFactor>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn append_formal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    factors: &mut Vec<WitnessFactor>,
    formal: &[FunctionFactor<CurveConstant>],
    coefficient: &BigInt,
) -> Res<()> {
    for f in formal {
        let value = match f.kind {
            FactorKind::Polynomial => native_polynomial(ctx, s, &f.polynomial)?,
            FactorKind::YMinusPolynomial => y_minus(ctx, s, y, &f.polynomial)?,
        };
        let exponent = imul(ctx, &f.exponent, coefficient)?;
        append(ctx, s, factors, value, exponent, &BALANCED)?;
    }
    Ok(())
}

/// A transport's factors to the entry's coefficient: p at an inert place, the normalization's functions.
fn balanced_transport_factors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    y: &Alg<Element>,
    factors: &mut Vec<WitnessFactor>,
    transport: &BalancedPlaceTransport,
    coefficient: &BigInt,
) -> Res<()> {
    if let Some(p) = &transport.principal_factor {
        append(ctx, s, factors, p.clone(), coefficient.clone(), &BALANCED)?;
    }
    let formal = balanced::normalization_functions(ctx, &transport.normalization)?;
    append_formal(ctx, s, y, factors, &formal, coefficient)
}

/// TypeScript's `reduceBalancedDivisorWithin`.
pub fn reduce_balanced_divisor(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    divisor: &Divisor,
) -> Res<BalancedDivisorClass> {
    demand(
        divisor.degree == 0,
        Code::InvalidInput,
        "degree-zero balanced divisor request",
    )?;
    let domain = &source.domain;
    let y = &source.model.model.basis.y;
    let one = BigInt::from(1i64);
    let mut result = balanced::neutral(ctx, domain.ring(), domain.model())?;
    let (mut terms, mut additions, mut factors) = (Vec::new(), Vec::new(), Vec::new());
    for entry in &divisor.entries {
        let transport = transport_balanced_place(ctx, s, curve, source, &entry.place)?;
        let coefficient = BigInt::from(entry.coefficient);
        balanced_transport_factors(ctx, s, y, &mut factors, &transport, &coefficient)?;
        let multiple = domain.multiply(ctx, &transport.result, &coefficient)?;
        let formal = balanced::multiple_functions(ctx, &multiple)?;
        append_formal(ctx, s, y, &mut factors, &formal, &one)?;
        let addition = domain.add(ctx, &result, &multiple.result)?;
        let formal = balanced::addition_functions(ctx, &addition)?;
        append_formal(ctx, s, y, &mut factors, &formal, &one)?;
        result = addition.result.clone();
        ctx.allocate(4)?;
        terms.push((transport, multiple));
        additions.push(addition);
    }
    let sources = witness_sources(ctx, s, &factors, "balanced")?;
    let conditions = conditions(ctx, s.owner.tower, s.owner.h, &sources)?;
    Ok(BalancedDivisorClass {
        divisor: divisor.clone(),
        terms,
        additions,
        result,
        factors,
        conditions,
    })
}

/// TypeScript's `decideBalancedPrincipalityWithin`.
pub fn decide_balanced_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    divisor: &Divisor,
) -> Res<ClassPrincipality<BalancedDivisorClass>> {
    let reduction = if divisor.degree == 0 {
        Some(reduce_balanced_divisor(ctx, s, curve, source, divisor)?)
    } else {
        None
    };
    ctx.allocate(19)?;
    let neutral = balanced::neutral(ctx, source.domain.ring(), source.domain.model())?;
    let principal = reduction.as_ref().is_some_and(|r| r.result == neutral);
    Ok(ClassPrincipality { principal, reduction })
}

// ---- N times a class (PORT4 G12). ----

/// N·[D] from D's Cantor class: the reduced pair times N (G5's binary multiple); the factors are D's to the power N
/// and the multiple's, so div(Π) = N·D − class(N·D) and N·D is principal iff the pair is (1, 0).
pub fn multiply_cantor_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    model: &RamifiedModel<'_>,
    class: &CantorDivisorClass,
    n: &BigInt,
) -> Res<(CantorPair<CurveConstant>, Vec<WitnessFactor>)> {
    let multiple = model.domain.multiply(ctx, &class.pair, n)?;
    let mut factors = Vec::with_capacity(class.factors.len());
    for (value, exponent) in &class.factors {
        let e = imul(ctx, exponent, n)?;
        append(ctx, s, &mut factors, value.clone(), e, &CANTOR)?;
    }
    factors.extend(cantor_multiple_factors(ctx, s, &model.model.basis.y, &multiple)?);
    Ok((multiple.result, factors))
}

/// N·[D] from D's balanced class, as [`multiply_cantor_class`]; N·D is principal iff the result is neutral.
pub fn multiply_balanced_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    source: &BalancedCurveModel<'_>,
    class: &BalancedDivisorClass,
    n: &BigInt,
) -> Res<(BalancedDivisor<CurveConstant>, Vec<WitnessFactor>, bool)> {
    let multiple = source.domain.multiply(ctx, &class.result, n)?;
    let mut factors = Vec::with_capacity(class.factors.len());
    for (value, exponent) in &class.factors {
        let e = imul(ctx, exponent, n)?;
        append(ctx, s, &mut factors, value.clone(), e, &BALANCED)?;
    }
    let formal = balanced::multiple_functions(ctx, &multiple)?;
    append_formal(
        ctx,
        s,
        &source.model.model.basis.y,
        &mut factors,
        &formal,
        &BigInt::from(1i64),
    )?;
    let neutral = balanced::neutral(ctx, source.domain.ring(), source.domain.model())?;
    let principal = multiple.result == neutral;
    Ok((multiple.result, factors, principal))
}

// ---- Pell units and c·(∞⁺ − ∞⁻). ----

/// A Pell unit p + q·y as a function (TypeScript's `HyperellipticPellUnit`).
#[derive(Clone, Debug)]
pub struct PellUnit {
    /// The bounded Pell decision (kind unit).
    pub pell: Decision<CurveConstant>,
    /// p + q·y.
    pub argument: Alg<Element>,
    /// p − q·y.
    pub conjugate: Alg<Element>,
    /// conjugate / norm.
    pub inverse: Alg<Element>,
    /// The constant p² − h·q².
    pub norm: Alg<Element>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

/// TypeScript's `constructHyperellipticPellUnitWithin`.
pub fn pell_unit(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    model: &SplitModel,
    pell: &Decision<CurveConstant>,
) -> Res<PellUnit> {
    let (Kind::Unit, Some(p), Some(q), Some(norm)) = (&pell.kind, &pell.numerator, &pell.denominator, &pell.norm)
    else {
        return fail(Code::InvalidInput, "positive Pell proof required");
    };
    let owner = &s.owner;
    let pn = native_polynomial(ctx, s, p)?;
    let qn = native_polynomial(ctx, s, q)?;
    let qy = owner.mul(ctx, &qn, &model.model.basis.y)?;
    let argument = owner.add(ctx, &pn, &qy)?;
    let conjugate = owner.sub(ctx, &pn, &qy)?;
    let scalar = s.scalar.from_coefficient(ctx, norm.clone())?;
    let norm = s.scalar_native(ctx, &scalar)?;
    let inverse_norm = owner.inverse(ctx, &norm)?;
    let inverse = owner.mul(ctx, &conjugate, &inverse_norm)?;
    let (tower, h) = (owner.tower, owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    sources.push(ConditionSource {
        level: h,
        value: argument.clone(),
        path: "pell.argument".into(),
        nonzero: true,
    });
    sources.push(ConditionSource {
        level: h,
        value: inverse.clone(),
        path: "pell.inverse".into(),
        nonzero: false,
    });
    let conditions = conditions(ctx, tower, h, &sources)?;
    ctx.allocate(7)?;
    Ok(PellUnit {
        pell: pell.clone(),
        argument,
        conjugate,
        inverse,
        norm,
        conditions,
    })
}

/// The two rational places at infinity of the split model, oriented (TypeScript's `SplitHyperellipticInfinity`).
#[derive(Clone, Debug)]
pub struct SplitInfinity {
    /// ∞⁺.
    pub positive: Rc<Place>,
    /// ∞⁻.
    pub negative: Rc<Place>,
    /// y/x^(g+1).
    pub scaled_y: Alg<Element>,
    /// Its residue at ∞⁺ (1).
    pub positive_residue: Alg<Rational>,
    /// Its residue at ∞⁻ (−1).
    pub negative_residue: Alg<Rational>,
}

/// Why c·(∞⁺ − ∞⁻) is or is not principal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfinityReason {
    /// A unit whose least degree divides c.
    UnitMultiple,
    /// No unit of degree ≤ |c|.
    BoundedEmpty,
    /// A unit whose least degree does not divide c.
    NondividingUnit,
}

/// TypeScript's `HyperellipticInfinityPrincipality`.
#[derive(Clone, Debug)]
pub struct InfinityPrincipality {
    /// G9's split model.
    pub model: SplitModel,
    /// The divisor c·(∞⁺ − ∞⁻).
    pub divisor: Divisor,
    /// The oriented places.
    pub infinity: SplitInfinity,
    /// c.
    pub coefficient: i64,
    /// The bounded Pell decision, bound |c|.
    pub pell: Decision<CurveConstant>,
    /// The unit, when found.
    pub unit: Option<PellUnit>,
    /// Whether D is principal.
    pub principal: bool,
    /// Why.
    pub reason: InfinityReason,
    /// The witness (the unit to the power −c/N) when principal.
    pub factors: Vec<(Alg<Element>, i64)>,
}

/// TypeScript's `tryDecideHyperellipticInfinityPrincipalityWithin`: `None` when D is not c·(∞⁺ − ∞⁻) on a split model.
pub fn try_decide_infinity_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
) -> Res<Option<InfinityPrincipality>> {
    if divisor.degree != 0 || divisor.entries.len() != 2 || divisor.entries.iter().any(|e| !e.place.infinity) {
        return Ok(None);
    }
    let Some(model) = try_split(ctx, s, &curve.coordinates)? else {
        return Ok(None);
    };
    let scaled = scaled_y(ctx, s, &model)?;
    let (mut positive, mut negative) = (None, None);
    for e in &divisor.entries {
        let value = evaluate_integral(ctx, s, curve, &e.place, &scaled)?;
        let field = e.place.residue.field(3)?;
        let one = field.one();
        let minus = field.neg(ctx, &one)?;
        if value == one {
            positive = Some((e, value));
        } else if value == minus {
            negative = Some((e, value));
        }
    }
    let (Some((p, pr)), Some((n, nr))) = (positive, negative) else {
        return fail(Code::VerificationFailed, "split infinity residue/degree coverage");
    };
    demand(
        p.coefficient == -n.coefficient,
        Code::VerificationFailed,
        "split infinity residue/degree coverage",
    )?;
    demand(
        !alg_place::equal_places(ctx, s, &p.place, &n.place)?,
        Code::VerificationFailed,
        "two distinct complete infinity places",
    )?;
    let infinity = SplitInfinity {
        positive: p.place.clone(),
        negative: n.place.clone(),
        scaled_y: scaled,
        positive_residue: pr,
        negative_residue: nr,
    };
    let coefficient = p.coefficient;
    let bound = BigInt::from(coefficient.unsigned_abs() as i64);
    let pell = solve_pell(ctx, &s.scalar.ring, &model.model.polynomial, &bound)?;
    let unit = match pell.kind {
        Kind::Unit => Some(pell_unit(ctx, s, &model, &pell)?),
        Kind::BoundedEmpty => None,
    };
    let least = pell.least_degree.as_ref().and_then(BigInt::to_i64).filter(|d| *d > 0);
    let principal = unit.is_some() && least.is_some_and(|d| coefficient % d == 0);
    let reason = if principal {
        InfinityReason::UnitMultiple
    } else if unit.is_none() {
        InfinityReason::BoundedEmpty
    } else {
        InfinityReason::NondividingUnit
    };
    let factors = match (&unit, least) {
        (Some(u), Some(d)) if principal => alloc::vec![(u.argument.clone(), -(coefficient / d))],
        _ => Vec::new(),
    };
    ctx.allocate(if principal { 15 } else { 11 })?;
    Ok(Some(InfinityPrincipality {
        model,
        divisor: divisor.clone(),
        infinity,
        coefficient,
        pell,
        unit,
        principal,
        reason,
        factors,
    }))
}

mod verify;
pub use verify::*;

#[cfg(test)]
mod tests;
