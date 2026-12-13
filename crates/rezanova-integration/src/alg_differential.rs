// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L25 (PORT4 G11): differentials f·dx on a curve over its exact constants, and the complete list of places where
//! they can have poles (ports of `core/algebraic-differential.ts` and `core/algebraic-pole-coverage.ts`).
//!
//! - The differential's certificate: div(f) (G10's principal divisor) plus div(dx) (G10's canonical divisor), its
//!   degree checked against 2g − 2; zero has no divisor. The primitive's pole bound: −c − 1 at every place with
//!   coefficient c < −1 (optionally only at infinity).
//! - Pole coverage: f's coordinates in the finite order cleared by their common denominator δ; δ factored over C;
//!   the places over each factor, then those of div(dx) (finite, then infinity), each once in first-appearance order;
//!   at each one v_P(f) and the differential's order v_P(f) + K_P.
//!
//! The curve's geometry is an input (computed once per curve by the caller), not rebuilt per differential.

extern crate alloc;

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources, verify_conditions};
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_divisor::{
    Divisor, DivisorEntry, PrincipalDivisor, construct_divisor, principal_divisor, verify_divisor,
    verify_principal_divisor,
};
use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::alg_geometry::{CanonicalGeometry, CurveGeometry};
use crate::alg_ideal::Orders;
use crate::alg_lattice::{self, Denominators};
use crate::alg_place::{self, Place, PlaceDecomposition};
use crate::alg_valuation::{self, Valuation};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::tower::Element;

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

/// The condition sources of an integration step: the construction, the input and the values it returns (TypeScript's
/// `algebraicIntegrationConditionSources`).
pub fn integration_sources(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    input: &Alg<Element>,
    returned: &[Alg<Element>],
) -> Res<Vec<ConditionSource<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    ctx.allocate(returned.len() as u64 + 1)?;
    let mut out = construction_sources(ctx, tower, h)?;
    out.push(ConditionSource {
        level: h,
        value: input.clone(),
        path: String::from("integration.input"),
        nonzero: false,
    });
    for (i, value) in returned.iter().enumerate() {
        out.push(ConditionSource {
            level: h,
            value: value.clone(),
            path: format!("integration.returned.{i}"),
            nonzero: false,
        });
    }
    Ok(out)
}

/// The conditions of an integration step.
pub fn integration_conditions(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    input: &Alg<Element>,
    returned: &[Alg<Element>],
) -> Res<Vec<Condition<Element>>> {
    let sources = integration_sources(ctx, s, input, returned)?;
    conditions(ctx, s.owner.tower, s.owner.h, &sources)
}

/// Checks an integration step's conditions by recomputing them.
pub fn verify_integration_conditions(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    input: &Alg<Element>,
    returned: &[Alg<Element>],
    actual: &[Condition<Element>],
) -> Res<()> {
    let sources = integration_sources(ctx, s, input, returned)?;
    verify_conditions(ctx, s.owner.tower, s.owner.h, &sources, actual)
}

// ---- The differential (TypeScript's `algebraic-differential`). ----

/// f·dx with its divisor (TypeScript's `AlgebraicDifferential`, the curve's geometry kept by the caller).
#[derive(Clone, Debug)]
pub struct Differential {
    /// f.
    pub input: Alg<Element>,
    /// div(f), none for f = 0.
    pub principal: Option<PrincipalDivisor>,
    /// div(f) + div(dx), none for f = 0.
    pub divisor: Option<Divisor>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn differential_entries(principal: &PrincipalDivisor, geometry: &CurveGeometry) -> Vec<DivisorEntry> {
    principal
        .divisor
        .entries
        .iter()
        .chain(&geometry.canonical.canonical.entries)
        .cloned()
        .collect()
}

/// TypeScript's `certifyAlgebraicDifferentialWithin`.
pub fn certify_differential(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    input: &Alg<Element>,
) -> Res<Differential> {
    s.owner.check(input)?;
    let (principal, divisor) = if s.owner.is_zero(input) {
        (None, None)
    } else {
        let principal = principal_divisor(ctx, s, curve, input)?;
        let entries = differential_entries(&principal, geometry);
        let divisor = construct_divisor(ctx, s, &entries)?;
        (Some(principal), Some(divisor))
    };
    let conditions = integration_conditions(ctx, s, input, &[])?;
    let proof = Differential {
        input: input.clone(),
        principal,
        divisor,
        conditions,
    };
    verify_differential(ctx, s, curve, geometry, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyAlgebraicDifferentialWithin` (the geometry checked by its own verifier, once per curve).
pub fn verify_differential(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    input: &Alg<Element>,
    proof: &Differential,
) -> Res<()> {
    s.owner.check(input)?;
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "differential complete expected input",
    )?;
    if s.owner.is_zero(input) {
        demand(
            proof.principal.is_none() && proof.divisor.is_none(),
            Code::VerificationFailed,
            "zero differential explicit representation",
        )?;
    } else {
        let (Some(principal), Some(divisor)) = (&proof.principal, &proof.divisor) else {
            return fail(Code::VerificationFailed, "differential complete divisor evidence");
        };
        verify_principal_divisor(ctx, s, curve, input, principal)?;
        let entries = differential_entries(principal, geometry);
        verify_divisor(ctx, s, &entries, divisor)?;
        demand(
            divisor.degree == geometry.canonical.canonical.degree,
            Code::VerificationFailed,
            "differential canonical degree",
        )?;
    }
    verify_integration_conditions(ctx, s, input, &[], &proof.conditions)
}

/// The primitive's pole bound: −c − 1 at every place where the differential has coefficient c < −1, optionally only
/// at infinity (TypeScript's `differentialPrimitiveBoundEntries`).
pub fn primitive_bound_entries(proof: &Differential, infinity_only: bool) -> Res<Vec<DivisorEntry>> {
    let mut out = Vec::new();
    for e in proof.divisor.iter().flat_map(|d| &d.entries) {
        if e.coefficient < -1 && (!infinity_only || e.place.infinity) {
            let Some(coefficient) = e.coefficient.checked_neg().and_then(|c| c.checked_sub(1)) else {
                return fail(Code::InvalidInput, "divisor coefficient size");
            };
            out.push(DivisorEntry {
                place: e.place.clone(),
                coefficient,
            });
        }
    }
    Ok(out)
}

// ---- Pole coverage (TypeScript's `algebraic-pole-coverage`). ----

/// TypeScript's rule name.
pub const POLE_COVERAGE_RULE: &str = "algebraic-integral-coordinates-pole-coverage-v1";

/// f's finite-order coordinates cleared of denominators (TypeScript's `AlgebraicPoleCoordinates`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PoleCoordinates {
    /// f's coordinates.
    pub coordinates: Vec<CurveScalar>,
    /// The LCM chain of their denominators.
    pub denominators: Denominators<CurveConstant>,
    /// δ·f's coordinates (polynomials).
    pub integral: Vec<CurveScalar>,
}

/// One candidate place (TypeScript's `AlgebraicPoleEntry`).
#[derive(Clone, Debug)]
pub struct PoleEntry {
    /// The place.
    pub place: Rc<Place>,
    /// v_P(f), none for f = 0.
    pub valuation: Option<Valuation>,
    /// v_P(f) + K_P, none for f = 0.
    pub order: Option<i64>,
}

/// Every place where f·dx can have a pole (TypeScript's `AlgebraicPoleCoverage`, the canonical geometry kept by the
/// caller).
#[derive(Clone, Debug)]
pub struct PoleCoverage {
    /// f.
    pub input: Alg<Element>,
    /// f's coordinates and their common denominator δ.
    pub normalization: PoleCoordinates,
    /// δ over C.
    pub denominator_factors: Factorization<RationalField>,
    /// The places over each factor of δ.
    pub finite: Vec<PlaceDecomposition>,
    /// Every candidate place, in order.
    pub entries: Vec<PoleEntry>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn pole_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
) -> Res<PoleCoordinates> {
    let f = &s.scalar;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    ctx.allocate(coordinates.len() as u64 * 2 + 3)?;
    let list: Vec<_> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    let denominators = alg_lattice::denominators(ctx, &s.rules, &f.ring, &list)?;
    let scale = f.from_poly(denominators.common.clone());
    let mut integral = Vec::with_capacity(coordinates.len());
    for v in &coordinates {
        integral.push(f.mul(ctx, &scale, v)?);
    }
    Ok(PoleCoordinates {
        coordinates,
        denominators,
        integral,
    })
}

fn candidates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    finite: &[PlaceDecomposition],
    geometry: &CanonicalGeometry,
) -> Res<Vec<Rc<Place>>> {
    let mut out: Vec<Rc<Place>> = Vec::new();
    let all = finite
        .iter()
        .chain(&geometry.finite)
        .chain(core::iter::once(&geometry.infinity));
    for d in all {
        for place in &d.places {
            ctx.tick(1)?;
            let mut seen = false;
            for p in &out {
                if alg_place::equal_places(ctx, s, p, place)? {
                    seen = true;
                    break;
                }
            }
            if !seen {
                out.push(place.clone());
            }
        }
    }
    ctx.allocate(out.len() as u64 * 2)?;
    Ok(out)
}

/// K_P: the canonical divisor's coefficient at a place (0 off its support).
pub fn canonical_order(ctx: &mut Ctx, s: &CurveSetting<'_>, geometry: &CanonicalGeometry, place: &Place) -> Res<i64> {
    for e in &geometry.canonical.entries {
        if alg_place::equal_places(ctx, s, &e.place, place)? {
            return Ok(e.coefficient);
        }
    }
    Ok(0)
}

fn order_of(value: &Valuation, canonical: i64) -> Res<i64> {
    match value.value.checked_add(canonical) {
        Some(v) => Ok(v),
        None => fail(Code::InvalidInput, "differential order size"),
    }
}

/// TypeScript's `certifyAlgebraicPoleCoverageWithin`.
pub fn pole_coverage(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CanonicalGeometry,
    input: &Alg<Element>,
) -> Res<PoleCoverage> {
    s.owner.check(input)?;
    let normalization = pole_coordinates(ctx, s, curve, input)?;
    let Some(denominator_factors) = factor(ctx, s.constants_tower(), 1, &normalization.denominators.common)? else {
        return fail(Code::VerificationFailed, "pole nonzero common denominator");
    };
    ctx.allocate(denominator_factors.factors.len() as u64)?;
    let mut finite = Vec::with_capacity(denominator_factors.factors.len());
    for (p, _) in &denominator_factors.factors {
        finite.push(alg_place::decompose_places(ctx, s, orders_of(curve), p, false)?);
    }
    let zero = s.owner.is_zero(input);
    let mut entries = Vec::new();
    for place in candidates(ctx, s, &finite, geometry)? {
        ctx.allocate(3)?;
        if zero {
            entries.push(PoleEntry {
                place,
                valuation: None,
                order: None,
            });
            continue;
        }
        let valuation = alg_valuation::valuation(ctx, s, curve, &place, input)?;
        let order = order_of(&valuation, canonical_order(ctx, s, geometry, &place)?)?;
        entries.push(PoleEntry {
            place,
            valuation: Some(valuation),
            order: Some(order),
        });
    }
    let conditions = integration_conditions(ctx, s, input, &[])?;
    let proof = PoleCoverage {
        input: input.clone(),
        normalization,
        denominator_factors,
        finite,
        entries,
        conditions,
    };
    verify_pole_coverage(ctx, s, curve, geometry, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyAlgebraicPoleCoverageWithin` (the canonical geometry checked by its own verifier, once per
/// curve).
pub fn verify_pole_coverage(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CanonicalGeometry,
    input: &Alg<Element>,
    proof: &PoleCoverage,
) -> Res<()> {
    s.owner.check(input)?;
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "pole explicit rule/input binding",
    )?;
    let expected = pole_coordinates(ctx, s, curve, input)?;
    demand(
        expected == proof.normalization,
        Code::VerificationFailed,
        "pole complete integral-basis coordinate coverage",
    )?;
    demand(
        proof
            .normalization
            .integral
            .iter()
            .all(|v| v.denominator().degree() == 0),
        Code::VerificationFailed,
        "pole exact polynomial numerator reconstruction",
    )?;
    verify_factorization(
        ctx,
        s.constants_tower(),
        1,
        &proof.normalization.denominators.common,
        &proof.denominator_factors,
    )?;
    demand(
        proof.finite.len() == proof.denominator_factors.factors.len(),
        Code::VerificationFailed,
        "pole complete denominator factor/place coverage",
    )?;
    for ((p, _), d) in proof.denominator_factors.factors.iter().zip(&proof.finite) {
        alg_place::verify_decomposition(ctx, s, orders_of(curve), p, false, d)?;
    }
    let all = candidates(ctx, s, &proof.finite, geometry)?;
    demand(
        proof.entries.len() == all.len(),
        Code::VerificationFailed,
        "pole complete finite/infinity entry coverage",
    )?;
    let zero = s.owner.is_zero(input);
    for (entry, place) in proof.entries.iter().zip(&all) {
        demand(
            alg_place::equal_places(ctx, s, &entry.place, place)?,
            Code::VerificationFailed,
            "pole ordered place correspondence",
        )?;
        match (&entry.valuation, entry.order) {
            (None, None) if zero => {}
            (Some(v), Some(order)) if !zero => {
                alg_valuation::verify_valuation(ctx, s, curve, &entry.place, input, v)?;
                let expected = order_of(v, canonical_order(ctx, s, geometry, place)?)?;
                demand(
                    order == expected,
                    Code::VerificationFailed,
                    "pole exact differential order",
                )?;
            }
            _ => return fail(Code::VerificationFailed, "pole nonzero valuation coverage"),
        }
    }
    verify_integration_conditions(ctx, s, input, &[], &proof.conditions)
}

/// A divisor's coefficient at a place (0 off its support).
pub fn divisor_coefficient(ctx: &mut Ctx, s: &CurveSetting<'_>, divisor: &Divisor, place: &Place) -> Res<i64> {
    for e in &divisor.entries {
        if alg_place::equal_places(ctx, s, &e.place, place)? {
            return Ok(e.coefficient);
        }
    }
    Ok(0)
}

/// Whether a divisor's entries are ≥ −1 everywhere (at most simple poles), optionally only off infinity.
pub fn simple_poles(divisor: Option<&Divisor>, finite_only: bool) -> bool {
    divisor
        .into_iter()
        .flat_map(|d| &d.entries)
        .all(|e| e.coefficient >= -1 || (finite_only && e.place.infinity))
}

#[cfg(test)]
mod tests;
