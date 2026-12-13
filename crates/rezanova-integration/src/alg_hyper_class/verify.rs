// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! TypeScript's checks of the hyperelliptic class records, in its order and with its reasons:
//! `verifyCantorPlaceTransportWithin`, `verifyCantorDivisorClassWithin`, `verifyCantorPrincipalityWithin`,
//! `verifyBalancedCurveModelWithin`, `verifyBalancedPlaceTransportWithin`, `verifyBalancedDivisorClassWithin`,
//! `verifyBalancedPrincipalityWithin`, `verifyHyperellipticPellUnitWithin`, `verifySplitHyperellipticInfinityWithin` and
//! `verifyHyperellipticInfinityPrincipalityWithin`. Each rebuilds the witness factors from the checked steps and compares
//! them with the record's; places and divisors are compared by value (TypeScript compares them by identity).

use super::*;
use crate::alg_conditions::verify_conditions;
use crate::alg_divisor::{equal_divisors, verify_divisor};
use crate::alg_ideal::Orders;
use crate::alg_models::{verify_ramified, verify_split};
use crate::alg_place::{equal_places, verify_place};
use crate::hyper_domain::verify_pell;

fn orders(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

/// Whether `prime` is u, the prime of the infinity chart.
fn is_u(s: &CurveSetting<'_>, prime: &Poly<CurveConstant>) -> bool {
    let r = &s.chart.ring;
    prime.coefficients() == [r.base.zero(), r.base.one()]
}

fn same_factors(a: &[WitnessFactor], b: &[WitnessFactor]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.1 == y.1 && x.0 == y.0)
}

fn same_place(ctx: &mut Ctx, s: &CurveSetting<'_>, a: &Rc<Place>, b: &Rc<Place>) -> Res<bool> {
    Ok(Rc::ptr_eq(a, b) || equal_places(ctx, s, a, b)?)
}

// ---- Cantor. ----

/// TypeScript's `verifyCantorPlaceTransportWithin`.
pub fn verify_cantor_transport(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    place: &Rc<Place>,
    proof: &CantorPlaceTransport,
) -> Res<()> {
    let domain = &model.domain;
    verify_ramified(ctx, s, &curve.coordinates, model)?;
    verify_place(ctx, s, orders(curve), place)?;
    demand(
        same_place(ctx, s, &proof.place, place)?,
        Code::VerificationFailed,
        "exact owned Cantor place request",
    )?;
    let unit = cantor::neutral(domain.ring(), domain.polynomial());
    if place.infinity {
        return demand(
            proof.kind == CantorPlaceKind::Infinity
                && proof.y_residue.is_none()
                && proof.principal_factor.is_none()
                && proof.reductions.is_empty()
                && place.ramification == 2
                && place.residue_degree == 1
                && place.degree == 1
                && is_u(s, &place.prime)
                && proof.initial == unit
                && proof.pair == unit,
            Code::VerificationFailed,
            "complete unique ramified infinity transport",
        );
    }
    if place.residue_degree == 2 {
        let expected = native_polynomial(ctx, s, &place.prime)?;
        demand(
            proof.kind == CantorPlaceKind::Inert
                && place.ramification == 1
                && place.degree == 2 * place.prime.degree().max(0) as u64
                && proof.y_residue.is_none()
                && proof.reductions.is_empty()
                && proof.principal_factor.as_ref() == Some(&expected)
                && proof.initial == unit
                && proof.pair == unit,
            Code::VerificationFailed,
            "complete inert closed-place principal transport",
        )?;
        // pO lies in this maximal ideal; both quotients have C-dimension 2·deg p, so they are equal.
        let residue = evaluate_integral(ctx, s, curve, place, &expected)?;
        return demand(
            place.residue.field(3)?.is_zero(&residue),
            Code::VerificationFailed,
            "inert base prime vanishes",
        );
    }
    let y = evaluate_integral(ctx, s, curve, place, &model.model.basis.y)?;
    demand(
        place.residue_degree == 1
            && (place.ramification == 1 || place.ramification == 2)
            && proof.kind == CantorPlaceKind::Split
            && proof.principal_factor.is_none()
            && proof.y_residue.as_ref() == Some(&y),
        Code::VerificationFailed,
        "complete finite Cantor residue branch",
    )?;
    domain.verify_pair(ctx, &proof.initial)?;
    let v = residue_polynomial(ctx, s, place, &y, &CANTOR)?;
    demand(
        proof.initial.u == place.prime && proof.initial.v == v,
        Code::VerificationFailed,
        "closed-place ideal/coordinate binding",
    )?;
    // (p, y − v) lies in the checked maximal ideal with quotient C[x]/p: equal, by the same residue degree.
    let mut previous = &proof.initial;
    ctx.allocate(14)?;
    for step in &proof.reductions {
        cantor::verify_reduction(ctx, domain.ring(), domain.polynomial(), domain.genus(), previous, step)?;
        previous = &step.result;
    }
    demand(
        previous.u.degree() <= domain.genus() as isize && *previous == proof.pair,
        Code::VerificationFailed,
        "complete closed-place reduction coverage",
    )
}

/// TypeScript's `verifyCantorDivisorClassWithin`.
pub fn verify_cantor_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    divisor: &Divisor,
    proof: &CantorDivisorClass,
) -> Res<()> {
    let domain = &model.domain;
    let y = &model.model.basis.y;
    verify_ramified(ctx, s, &curve.coordinates, model)?;
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    demand(
        equal_divisors(ctx, s, &proof.divisor, divisor)?
            && divisor.degree == 0
            && proof.terms.len() == divisor.entries.len()
            && proof.additions.len() == divisor.entries.len(),
        Code::VerificationFailed,
        "complete ordered Cantor divisor request",
    )?;
    let mut pair = cantor::neutral(domain.ring(), domain.polynomial());
    let mut factors = Vec::new();
    for ((entry, (transport, multiple)), addition) in divisor.entries.iter().zip(&proof.terms).zip(&proof.additions) {
        verify_cantor_transport(ctx, s, curve, model, &entry.place, transport)?;
        let coefficient = BigInt::from(entry.coefficient);
        cantor_transport_factors(ctx, s, y, &mut factors, transport, &coefficient)?;
        domain.verify_multiple(ctx, &transport.pair, &coefficient, multiple)?;
        factors.extend(cantor_multiple_factors(ctx, s, y, multiple)?);
        domain.verify_addition(ctx, &pair, &multiple.result, addition)?;
        cantor_addition_factors(ctx, s, y, &mut factors, addition)?;
        pair = addition.result.clone();
    }
    demand(
        pair == proof.pair && same_factors(&factors, &proof.factors),
        Code::VerificationFailed,
        "complete Cantor function/class reconstruction",
    )?;
    let sources = witness_sources(ctx, s, &factors, "cantor")?;
    verify_conditions(ctx, s.owner.tower, s.owner.h, &sources, &proof.conditions)
}

/// TypeScript's `verifyCantorPrincipalityWithin`.
pub fn verify_cantor_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &RamifiedModel<'_>,
    divisor: &Divisor,
    proof: &ClassPrincipality<CantorDivisorClass>,
) -> Res<()> {
    verify_ramified(ctx, s, &curve.coordinates, model)?;
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    if divisor.degree != 0 {
        return demand(
            !proof.principal && proof.reduction.is_none(),
            Code::VerificationFailed,
            "nonzero divisor degree obstruction",
        );
    }
    let Some(reduction) = &proof.reduction else {
        return fail(Code::VerificationFailed, "complete Cantor principality class required");
    };
    verify_cantor_class(ctx, s, curve, model, divisor, reduction)?;
    demand(
        proof.principal == (reduction.pair.u.degree() == 0),
        Code::VerificationFailed,
        "unique reduced class principality",
    )
}

// ---- Balanced. ----

/// TypeScript's `verifyBalancedCurveModelWithin`.
pub fn verify_balanced_model(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    expected: &SplitModel,
    proof: &BalancedCurveModel<'_>,
) -> Res<()> {
    verify_split(ctx, s, &curve.coordinates, expected)?;
    proof.domain.verify(ctx)?;
    let m = proof.domain.model();
    demand(
        proof.model == *expected && m.polynomial == expected.model.polynomial && m.plus.leading() == Some(&s.c.one()),
        Code::VerificationFailed,
        "balanced native curve and infinity correspondence",
    )
}

/// TypeScript's `verifyBalancedPlaceTransportWithin`.
pub fn verify_balanced_transport(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    place: &Rc<Place>,
    proof: &BalancedPlaceTransport,
) -> Res<()> {
    let domain = &source.domain;
    let r = domain.ring();
    let half = domain.model().genus.div_ceil(2) as i64;
    verify_balanced_model(ctx, s, curve, &source.model, source)?;
    verify_place(ctx, s, orders(curve), place)?;
    demand(
        same_place(ctx, s, &proof.place, place)?,
        Code::VerificationFailed,
        "balanced exact place request",
    )?;
    let (u, v, n);
    if place.infinity {
        let scaled = scaled_y(ctx, s, &source.model)?;
        let residue = evaluate_integral(ctx, s, curve, place, &scaled)?;
        let field = place.residue.field(3)?;
        let one = field.one();
        let minus = field.neg(ctx, &one)?;
        let (positive, negative) = (residue == one, residue == minus);
        let kind = if positive {
            BalancedPlaceKind::InfinityPlus
        } else {
            BalancedPlaceKind::InfinityMinus
        };
        demand(
            positive != negative
                && proof.kind == kind
                && proof.y_residue.as_ref() == Some(&residue)
                && place.ramification == 1
                && place.residue_degree == 1
                && place.degree == 1
                && proof.principal_factor.is_none()
                && is_u(s, &place.prime),
            Code::VerificationFailed,
            "complete split infinity place and residue",
        )?;
        u = r.one();
        v = r.zero();
        n = if positive { half } else { half - 1 };
    } else if place.residue_degree == 2 {
        let expected = native_polynomial(ctx, s, &place.prime)?;
        let vanishes = place
            .residue
            .field(3)?
            .is_zero(&evaluate_integral(ctx, s, curve, place, &expected)?);
        demand(
            proof.kind == BalancedPlaceKind::Inert
                && place.ramification == 1
                && place.degree == 2 * place.prime.degree().max(0) as u64
                && proof.y_residue.is_none()
                && proof.principal_factor.as_ref() == Some(&expected)
                && vanishes,
            Code::VerificationFailed,
            "complete inert balanced ideal dimension and factor",
        )?;
        // div(p) = P − deg p·(∞⁺ + ∞⁻).
        u = r.one();
        v = r.zero();
        n = half - place.prime.degree() as i64;
    } else {
        let residue = evaluate_integral(ctx, s, curve, place, &source.model.model.basis.y)?;
        demand(
            place.residue_degree == 1
                && (place.ramification == 1 || place.ramification == 2)
                && proof.kind == BalancedPlaceKind::Split
                && proof.principal_factor.is_none()
                && proof.y_residue.as_ref() == Some(&residue),
            Code::VerificationFailed,
            "complete balanced finite branch",
        )?;
        u = place.prime.clone();
        v = residue_polynomial(ctx, s, place, &residue, &BALANCED)?;
        n = half - u.degree() as i64;
    }
    domain.verify_normalization(ctx, &u, &v, &BigInt::from(n), &proof.normalization)?;
    ctx.allocate(14)?;
    demand(
        proof.result == proof.normalization.result,
        Code::VerificationFailed,
        "balanced place complete normalized class",
    )
}

/// TypeScript's `verifyBalancedDivisorClassWithin`.
pub fn verify_balanced_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    divisor: &Divisor,
    proof: &BalancedDivisorClass,
) -> Res<()> {
    let domain = &source.domain;
    let y = &source.model.model.basis.y;
    let one = BigInt::from(1i64);
    verify_balanced_model(ctx, s, curve, &source.model, source)?;
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    demand(
        equal_divisors(ctx, s, &proof.divisor, divisor)?
            && divisor.degree == 0
            && proof.terms.len() == divisor.entries.len()
            && proof.additions.len() == divisor.entries.len(),
        Code::VerificationFailed,
        "complete ordered balanced divisor request",
    )?;
    let mut result = balanced::neutral(ctx, domain.ring(), domain.model())?;
    let mut factors = Vec::new();
    for ((entry, (transport, multiple)), addition) in divisor.entries.iter().zip(&proof.terms).zip(&proof.additions) {
        verify_balanced_transport(ctx, s, curve, source, &entry.place, transport)?;
        let coefficient = BigInt::from(entry.coefficient);
        balanced_transport_factors(ctx, s, y, &mut factors, transport, &coefficient)?;
        domain.verify_multiple(ctx, &transport.result, &coefficient, multiple)?;
        let formal = balanced::multiple_functions(ctx, multiple)?;
        append_formal(ctx, s, y, &mut factors, &formal, &one)?;
        domain.verify_addition(ctx, &result, &multiple.result, addition)?;
        let formal = balanced::addition_functions(ctx, addition)?;
        append_formal(ctx, s, y, &mut factors, &formal, &one)?;
        result = addition.result.clone();
    }
    ctx.allocate(14)?;
    demand(
        result == proof.result && same_factors(&factors, &proof.factors),
        Code::VerificationFailed,
        "complete balanced function/class reconstruction",
    )?;
    let sources = witness_sources(ctx, s, &factors, "balanced")?;
    verify_conditions(ctx, s.owner.tower, s.owner.h, &sources, &proof.conditions)
}

/// TypeScript's `verifyBalancedPrincipalityWithin`.
pub fn verify_balanced_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    source: &BalancedCurveModel<'_>,
    divisor: &Divisor,
    proof: &ClassPrincipality<BalancedDivisorClass>,
) -> Res<()> {
    verify_balanced_model(ctx, s, curve, &source.model, source)?;
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    if divisor.degree != 0 {
        return demand(
            !proof.principal && proof.reduction.is_none(),
            Code::VerificationFailed,
            "nonzero balanced degree obstruction",
        );
    }
    let Some(reduction) = &proof.reduction else {
        return fail(Code::VerificationFailed, "complete balanced class required");
    };
    verify_balanced_class(ctx, s, curve, source, divisor, reduction)?;
    ctx.allocate(14)?;
    let neutral = balanced::neutral(ctx, source.domain.ring(), source.domain.model())?;
    demand(
        proof.principal == (reduction.result == neutral),
        Code::VerificationFailed,
        "unique balanced class principality",
    )
}

// ---- Pell. ----

/// TypeScript's `verifyHyperellipticPellUnitWithin`.
pub fn verify_pell_unit(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &SplitModel,
    proof: &PellUnit,
) -> Res<()> {
    verify_split(ctx, s, &curve.coordinates, model)?;
    let pell = &proof.pell;
    let h = &model.model.polynomial;
    verify_pell(ctx, &s.scalar.ring, h, &pell.maximum_degree, pell)?;
    let (Kind::Unit, Some(p), Some(q), Some(norm), Some(_)) = (
        &pell.kind,
        &pell.numerator,
        &pell.denominator,
        &pell.norm,
        &pell.least_degree,
    ) else {
        return fail(Code::VerificationFailed, "complete positive Pell unit");
    };
    demand(
        p.leading() == q.leading(),
        Code::VerificationFailed,
        "formal plus-root unit orientation",
    )?;
    let owner = &s.owner;
    let pn = native_polynomial(ctx, s, p)?;
    let qn = native_polynomial(ctx, s, q)?;
    let qy = owner.mul(ctx, &qn, &model.model.basis.y)?;
    let scalar = s.scalar.from_coefficient(ctx, norm.clone())?;
    let native_norm = s.scalar_native(ctx, &scalar)?;
    let argument = owner.add(ctx, &pn, &qy)?;
    let conjugate = owner.sub(ctx, &pn, &qy)?;
    let ok = proof.argument == argument
        && proof.conjugate == conjugate
        && proof.norm == native_norm
        && !owner.is_zero(&native_norm)
        && {
            let inverse_norm = owner.inverse(ctx, &native_norm)?;
            proof.inverse == owner.mul(ctx, &proof.conjugate, &inverse_norm)?
        };
    demand(
        ok,
        Code::VerificationFailed,
        "complete native Pell argument/conjugate/unit map",
    )?;
    // The checked coefficient norm and the native basis prove the inverse identity without expanding the product.
    let (tower, h) = (owner.tower, owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    for (value, path, nonzero) in [
        (&proof.argument, "pell.argument", true),
        (&proof.inverse, "pell.inverse", false),
    ] {
        sources.push(ConditionSource {
            level: h,
            value: value.clone(),
            path: path.into(),
            nonzero,
        });
    }
    verify_conditions(ctx, tower, h, &sources, &proof.conditions)
}

/// TypeScript's `verifySplitHyperellipticInfinityWithin`.
pub fn verify_split_infinity(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &SplitModel,
    proof: &SplitInfinity,
) -> Res<()> {
    verify_split(ctx, s, &curve.coordinates, model)?;
    for place in [&proof.positive, &proof.negative] {
        verify_place(ctx, s, orders(curve), place)?;
        demand(
            place.infinity
                && place.ramification == 1
                && place.residue_degree == 1
                && place.degree == 1
                && is_u(s, &place.prime),
            Code::VerificationFailed,
            "split unramified rational infinity place",
        )?;
    }
    demand(
        !equal_places(ctx, s, &proof.positive, &proof.negative)?,
        Code::VerificationFailed,
        "two distinct complete infinity places",
    )?;
    let expected = scaled_y(ctx, s, model)?;
    demand(
        expected == proof.scaled_y,
        Code::VerificationFailed,
        "exact infinity root coordinate",
    )?;
    let positive = evaluate_integral(ctx, s, curve, &proof.positive, &expected)?;
    let negative = evaluate_integral(ctx, s, curve, &proof.negative, &expected)?;
    let (fp, fn_) = (proof.positive.residue.field(3)?, proof.negative.residue.field(3)?);
    let minus = fn_.neg(ctx, &fn_.one())?;
    demand(
        proof.positive_residue == positive
            && positive == fp.one()
            && proof.negative_residue == negative
            && negative == minus,
        Code::VerificationFailed,
        "complete infinity orientation",
    )
}

/// TypeScript's `verifyHyperellipticInfinityPrincipalityWithin`.
pub fn verify_infinity_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    proof: &InfinityPrincipality,
) -> Res<()> {
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    demand(
        equal_divisors(ctx, s, &proof.divisor, divisor)? && divisor.degree == 0 && divisor.entries.len() == 2,
        Code::VerificationFailed,
        "Pell principality explicit ordered request",
    )?;
    verify_split(ctx, s, &curve.coordinates, &proof.model)?;
    verify_split_infinity(ctx, s, curve, &proof.model, &proof.infinity)?;
    demand(
        proof.coefficient != 0,
        Code::VerificationFailed,
        "nonzero infinity divisor coefficient",
    )?;
    for e in &divisor.entries {
        let positive = equal_places(ctx, s, &e.place, &proof.infinity.positive)?;
        let negative = equal_places(ctx, s, &e.place, &proof.infinity.negative)?;
        demand(
            positive != negative
                && e.coefficient
                    == if positive {
                        proof.coefficient
                    } else {
                        -proof.coefficient
                    },
            Code::VerificationFailed,
            "complete signed infinity divisor correspondence",
        )?;
    }
    let bound = BigInt::from(proof.coefficient.unsigned_abs() as i64);
    verify_pell(ctx, &s.scalar.ring, &proof.model.model.polynomial, &bound, &proof.pell)?;
    if proof.pell.kind == Kind::BoundedEmpty {
        return demand(
            !proof.principal
                && proof.reason == InfinityReason::BoundedEmpty
                && proof.unit.is_none()
                && proof.factors.is_empty(),
            Code::VerificationFailed,
            "complete infinity principality degree obstruction",
        );
    }
    let least = proof
        .pell
        .least_degree
        .as_ref()
        .and_then(BigInt::to_i64)
        .filter(|d| *d > 0);
    let (Some(unit), Some(degree)) = (&proof.unit, least) else {
        return fail(Code::VerificationFailed, "fundamental infinity unit");
    };
    demand(
        unit.pell == proof.pell,
        Code::VerificationFailed,
        "fundamental infinity unit",
    )?;
    verify_pell_unit(ctx, s, curve, &proof.model, unit)?;
    if proof.coefficient % degree != 0 {
        return demand(
            !proof.principal && proof.reason == InfinityReason::NondividingUnit && proof.factors.is_empty(),
            Code::VerificationFailed,
            "complete nondividing fundamental unit",
        );
    }
    demand(
        proof.principal
            && proof.reason == InfinityReason::UnitMultiple
            && proof.factors.len() == 1
            && proof.factors[0].0 == unit.argument
            && proof.factors[0].1 == -(proof.coefficient / degree),
        Code::VerificationFailed,
        "exact factored principal witness sign and exponent",
    )
}
