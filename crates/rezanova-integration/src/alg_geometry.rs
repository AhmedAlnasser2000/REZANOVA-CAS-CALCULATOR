// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L23 (PORT4 G10): the canonical divisor, the genus and the curve's geometry, and factored functions (ports of
//! `core/algebraic-canonical-geometry.ts`, `core/algebraic-curve-geometry.ts` and `core/algebraic-factored-function.ts`).
//!
//! - div(dx): the finite discriminant factored over C, the places over each factor and over u; (e − 1)·P at finite
//!   places (the tame different in characteristic zero; ramified places lie over the discriminant's primes) and
//!   (−e − 1)·P at infinity (dx = −u⁻²du); the genus from 2g − 2 = deg div(dx).
//! - The curve's geometry adds the zero divisor and L(0), which must be the constants (dimension one).
//! - A factored function c·Π fᵢ^kᵢ keeps its factors unexpanded with their principal divisors; its divisor is
//!   Σ kᵢ·div(fᵢ); it is expanded only on request.

extern crate alloc;

use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_divisor::{self, Divisor, DivisorEntry, PrincipalDivisor};
use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::alg_ideal::Orders;
use crate::alg_place::{self, PlaceDecomposition};
use crate::alg_rr::{self, RiemannRoch};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::tower::Element;

/// div(dx) and the genus (TypeScript's `AlgebraicCanonicalGeometry`).
#[derive(Clone, Debug)]
pub struct CanonicalGeometry {
    /// The finite discriminant over C.
    pub finite_factors: Factorization<RationalField>,
    /// The places over each factor.
    pub finite: Vec<PlaceDecomposition>,
    /// The places at infinity.
    pub infinity: PlaceDecomposition,
    /// div(dx).
    pub canonical: Divisor,
    /// g, from 2g − 2 = deg div(dx).
    pub genus: i64,
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn canonical_entries(finite: &[PlaceDecomposition], infinity: &PlaceDecomposition) -> Res<Vec<DivisorEntry>> {
    let mut out = Vec::new();
    let coefficient = |e: u64, infinity: bool| -> Res<i64> {
        let Ok(e) = i64::try_from(e) else {
            return fail(Code::InvalidInput, "divisor coefficient size");
        };
        Ok(if infinity { -e - 1 } else { e - 1 })
    };
    for d in finite {
        for place in &d.places {
            out.push(DivisorEntry {
                place: place.clone(),
                coefficient: coefficient(place.ramification, false)?,
            });
        }
    }
    for place in &infinity.places {
        out.push(DivisorEntry {
            place: place.clone(),
            coefficient: coefficient(place.ramification, true)?,
        });
    }
    Ok(out)
}

fn u_of(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<crate::poly::Poly<CurveConstant>> {
    s.chart.ring.x(ctx)
}

/// TypeScript's `constructAlgebraicCanonicalGeometryWithin`.
pub fn canonical_geometry(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<CanonicalGeometry> {
    let orders = orders_of(curve);
    let Some(finite_factors) = factor(ctx, s.constants_tower(), 1, &curve.finite.discriminant)? else {
        return fail(Code::VerificationFailed, "nonzero maximal-order discriminant");
    };
    let mut finite = Vec::with_capacity(finite_factors.factors.len());
    for (p, _) in &finite_factors.factors {
        finite.push(alg_place::decompose_places(ctx, s, orders, p, false)?);
    }
    let u = u_of(ctx, s)?;
    let infinity = alg_place::decompose_places(ctx, s, orders, &u, true)?;
    let entries = canonical_entries(&finite, &infinity)?;
    let canonical = alg_divisor::construct_divisor(ctx, s, &entries)?;
    let twice = canonical.degree.checked_add(2);
    let Some(twice) = twice.filter(|t| *t >= 0 && t % 2 == 0) else {
        return fail(Code::VerificationFailed, "canonical degree/genus parity");
    };
    ctx.allocate(5)?;
    Ok(CanonicalGeometry {
        finite_factors,
        finite,
        infinity,
        canonical,
        genus: twice / 2,
    })
}

/// TypeScript's `verifyCanonical`.
pub fn verify_canonical_geometry(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &CanonicalGeometry,
) -> Res<()> {
    let orders = orders_of(curve);
    verify_factorization(
        ctx,
        s.constants_tower(),
        1,
        &curve.finite.discriminant,
        &proof.finite_factors,
    )?;
    demand(
        proof.finite_factors.factors.len() == proof.finite.len(),
        Code::VerificationFailed,
        "canonical full finite ramification coverage",
    )?;
    for ((p, _), d) in proof.finite_factors.factors.iter().zip(&proof.finite) {
        alg_place::verify_decomposition(ctx, s, orders, p, false, d)?;
    }
    let u = u_of(ctx, s)?;
    alg_place::verify_decomposition(ctx, s, orders, &u, true, &proof.infinity)?;
    let entries = canonical_entries(&proof.finite, &proof.infinity)?;
    alg_divisor::verify_divisor(ctx, s, &entries, &proof.canonical)?;
    demand(
        proof.genus >= 0 && proof.genus.checked_mul(2).and_then(|g| g.checked_sub(2)) == Some(proof.canonical.degree),
        Code::VerificationFailed,
        "complete canonical degree/genus",
    )
}

/// The canonical geometry with L(0) (TypeScript's `AlgebraicCurveGeometry`).
#[derive(Clone, Debug)]
pub struct CurveGeometry {
    /// div(dx) and the genus.
    pub canonical: CanonicalGeometry,
    /// The zero divisor.
    pub zero: Divisor,
    /// L(0): the constants.
    pub global_functions: RiemannRoch,
}

/// TypeScript's `certifyAlgebraicCurveGeometryWithin` (without its per-operation cache, TypeScript plumbing).
pub fn curve_geometry(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<CurveGeometry> {
    let canonical = canonical_geometry(ctx, s, curve)?;
    let zero = alg_divisor::construct_divisor(ctx, s, &[])?;
    let global_functions = alg_rr::riemann_roch(ctx, s, curve, &zero)?;
    demand(
        global_functions.dimension == 1,
        Code::VerificationFailed,
        "full global functions equal actual constants",
    )?;
    ctx.allocate(1)?;
    Ok(CurveGeometry {
        canonical,
        zero,
        global_functions,
    })
}

/// TypeScript's `verifyGeometry`.
pub fn verify_curve_geometry(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &CurveGeometry,
) -> Res<()> {
    verify_canonical_geometry(ctx, s, curve, &proof.canonical)?;
    alg_divisor::verify_divisor(ctx, s, &[], &proof.zero)?;
    alg_rr::verify_riemann_roch(ctx, s, curve, &proof.zero, &proof.global_functions)?;
    demand(
        proof.global_functions.dimension == 1,
        Code::VerificationFailed,
        "full global functions equal actual constants",
    )
}

// ---- Factored functions (TypeScript's `algebraic-factored-function`). ----

/// One factor fᵏ with its principal divisor.
#[derive(Clone, Debug)]
pub struct FunctionFactor {
    /// f.
    pub value: Alg<Element>,
    /// k.
    pub exponent: i64,
    /// div(f).
    pub principal: PrincipalDivisor,
}

/// c·Π fᵢ^kᵢ, unexpanded (TypeScript's `AlgebraicFactoredFunction`).
#[derive(Clone, Debug)]
pub struct FactoredFunction {
    /// c ≠ 0.
    pub unit: CurveConstant,
    /// The factors, in input order.
    pub factors: Vec<FunctionFactor>,
    /// Σ kᵢ·div(fᵢ).
    pub divisor: Divisor,
}

fn termwise(ctx: &mut Ctx, s: &CurveSetting<'_>, factors: &[(&PrincipalDivisor, i64)]) -> Res<Divisor> {
    let mut divisor = alg_divisor::construct_divisor(ctx, s, &[])?;
    for (principal, k) in factors {
        let scaled = alg_divisor::scale_divisor(ctx, s, &principal.divisor, *k)?;
        divisor = alg_divisor::add_divisors(ctx, s, &divisor, &scaled)?;
    }
    Ok(divisor)
}

/// TypeScript's `constructAlgebraicFactoredFunctionWithin`.
pub fn factored_function(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    unit: &CurveConstant,
    input: &[(Alg<Element>, i64)],
) -> Res<FactoredFunction> {
    demand(
        !s.c.is_zero(unit),
        Code::DivisionByZero,
        "factored function constant unit",
    )?;
    ctx.allocate(input.len() as u64)?;
    let mut factors = Vec::with_capacity(input.len());
    for (value, exponent) in input {
        let principal = alg_divisor::principal_divisor(ctx, s, curve, value)?;
        factors.push(FunctionFactor {
            value: value.clone(),
            exponent: *exponent,
            principal,
        });
    }
    let pairs: Vec<(&PrincipalDivisor, i64)> = factors.iter().map(|f| (&f.principal, f.exponent)).collect();
    let divisor = termwise(ctx, s, &pairs)?;
    Ok(FactoredFunction {
        unit: unit.clone(),
        factors,
        divisor,
    })
}

/// TypeScript's `verifyAlgebraicFactoredFunctionWithin`.
pub fn verify_factored_function(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    unit: &CurveConstant,
    input: &[(Alg<Element>, i64)],
    proof: &FactoredFunction,
) -> Res<()> {
    demand(
        !s.c.is_zero(unit) && *unit == proof.unit && proof.factors.len() == input.len(),
        Code::VerificationFailed,
        "factored function unit/coverage",
    )?;
    for ((value, exponent), f) in input.iter().zip(&proof.factors) {
        demand(
            *value == f.value && *exponent == f.exponent,
            Code::VerificationFailed,
            "factored function ordered input",
        )?;
        alg_divisor::verify_principal_divisor(ctx, s, curve, &f.value, &f.principal)?;
    }
    let pairs: Vec<(&PrincipalDivisor, i64)> = proof.factors.iter().map(|f| (&f.principal, f.exponent)).collect();
    let divisor = termwise(ctx, s, &pairs)?;
    demand(
        alg_divisor::equal_divisors(ctx, s, &divisor, &proof.divisor)?,
        Code::VerificationFailed,
        "factored function termwise divisor",
    )
}

/// c·Π fᵢ^kᵢ expanded (TypeScript's `expandAlgebraicFactoredFunction`), by square-and-multiply per factor.
pub fn expand_factored(ctx: &mut Ctx, s: &CurveSetting<'_>, proof: &FactoredFunction) -> Res<Alg<Element>> {
    let owner = &s.owner;
    let scalar = s.scalar.from_coefficient(ctx, proof.unit.clone())?;
    let mut result = s.scalar_native(ctx, &scalar)?;
    for f in &proof.factors {
        let mut base = if f.exponent < 0 {
            owner.inverse(ctx, &f.value)?
        } else {
            f.value.clone()
        };
        let mut n = f.exponent.unsigned_abs();
        while n > 0 {
            if n % 2 == 1 {
                result = owner.mul(ctx, &result, &base)?;
            }
            n /= 2;
            if n > 0 {
                base = owner.mul(ctx, &base, &base)?;
            }
        }
    }
    Ok(result)
}

// ---- An independent check (owner decision, 2026-12-12, from the outside review). ----

/// The genus from the two charts' discriminants equals the canonical divisor's, whose degree is 2g − 2.
pub fn check_canonical_genus(s: &CurveSetting<'_>, curve: &AlgebraicCurve, proof: &CanonicalGeometry) -> Res<()> {
    let g = alg_rr::discriminant_genus(s, curve)?;
    demand(
        g == proof.genus && proof.canonical.degree == 2 * g - 2,
        Code::VerificationFailed,
        "genus from the two discriminants",
    )
}

#[cfg(test)]
mod tests;
