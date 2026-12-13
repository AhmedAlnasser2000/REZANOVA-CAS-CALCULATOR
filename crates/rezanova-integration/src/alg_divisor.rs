// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L21 (PORT4 G10): divisors and principal divisors (port of `core/algebraic-divisor.ts`).
//!
//! A divisor is a list of (place, coefficient), combined in input order by place equality (equal ideals), its degree
//! Σ c·deg P. The principal divisor of f: f's finite-order coordinates, the LCM δ of their denominators, the integral
//! vector δ·f and its norm N (the determinant of multiplication by δf); δ and N factored over C (Trager, G2b); the
//! places over every factor and over u at infinity (G10's `alg_place`); f's valuation at each; the divisor, of degree
//! zero; and the construction's conditions (G8). TypeScript's comment, the completeness argument: clearing by δ makes
//! every finite valuation non-negative, a finite zero divides N and a finite pole divides δ, so their factors together
//! with every place at infinity cover the support even when N cancels zeros and poles over one prime.

extern crate alloc;

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources};
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_factor::{Factorization, factor, verify_factorization};
use crate::alg_ideal::Orders;
use crate::alg_lattice::{self, Denominators};
use crate::alg_matrix::{Matrix, invert_determinant, multiply};
use crate::alg_place::{self, Place, PlaceDecomposition};
use crate::alg_valuation::{self, Valuation, norm_matrix};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::poly::Poly;
use crate::tower::Element;

/// One term c·P.
#[derive(Clone, Debug)]
pub struct DivisorEntry {
    /// P.
    pub place: Rc<Place>,
    /// c.
    pub coefficient: i64,
}

/// A divisor (TypeScript's `AlgebraicDivisor`).
#[derive(Clone, Debug)]
pub struct Divisor {
    /// The terms as given.
    pub input: Vec<DivisorEntry>,
    /// The terms combined by place, zero coefficients dropped, in first-appearance order.
    pub entries: Vec<DivisorEntry>,
    /// Σ c·deg P.
    pub degree: i64,
}

fn checked(value: Option<i64>) -> Res<i64> {
    match value {
        Some(v) => Ok(v),
        None => fail(Code::InvalidInput, "divisor coefficient size"),
    }
}

fn combine(ctx: &mut Ctx, s: &CurveSetting<'_>, input: &[DivisorEntry]) -> Res<Vec<DivisorEntry>> {
    ctx.allocate(input.len() as u64 * 2)?;
    let mut entries: Vec<DivisorEntry> = Vec::new();
    for entry in input {
        let mut found = None;
        for (i, e) in entries.iter().enumerate() {
            if alg_place::equal_places(ctx, s, &e.place, &entry.place)? {
                found = Some(i);
                break;
            }
        }
        match found {
            Some(i) => entries[i].coefficient = checked(entries[i].coefficient.checked_add(entry.coefficient))?,
            None => entries.push(entry.clone()),
        }
    }
    entries.retain(|e| e.coefficient != 0);
    Ok(entries)
}

fn degree_of(entries: &[DivisorEntry]) -> Res<i64> {
    let mut degree = 0i64;
    for e in entries {
        let d = i64::try_from(e.place.degree).ok();
        let term = checked(d.and_then(|d| e.coefficient.checked_mul(d)))?;
        degree = checked(degree.checked_add(term))?;
    }
    Ok(degree)
}

/// TypeScript's `constructAlgebraicDivisorWithin`.
pub fn construct_divisor(ctx: &mut Ctx, s: &CurveSetting<'_>, input: &[DivisorEntry]) -> Res<Divisor> {
    let entries = combine(ctx, s, input)?;
    let degree = degree_of(&entries)?;
    ctx.allocate(input.len() as u64 + 4)?;
    Ok(Divisor {
        input: input.to_vec(),
        entries,
        degree,
    })
}

/// TypeScript's `verifyAlgebraicDivisorWithin`.
pub fn verify_divisor(ctx: &mut Ctx, s: &CurveSetting<'_>, input: &[DivisorEntry], proof: &Divisor) -> Res<()> {
    demand(
        proof.input.len() == input.len(),
        Code::VerificationFailed,
        "divisor original ordered input",
    )?;
    for (a, b) in proof.input.iter().zip(input) {
        demand(
            a.coefficient == b.coefficient && alg_place::equal_places(ctx, s, &a.place, &b.place)?,
            Code::VerificationFailed,
            "divisor original ordered input",
        )?;
    }
    let expected = combine(ctx, s, input)?;
    demand(
        expected.len() == proof.entries.len(),
        Code::VerificationFailed,
        "divisor complete normalized support",
    )?;
    for (a, b) in expected.iter().zip(&proof.entries) {
        demand(
            a.coefficient == b.coefficient && alg_place::equal_places(ctx, s, &a.place, &b.place)?,
            Code::VerificationFailed,
            "divisor complete normalized support",
        )?;
    }
    demand(
        degree_of(&expected)? == proof.degree,
        Code::VerificationFailed,
        "divisor residue-weighted degree",
    )
}

/// Whether two divisors are equal as divisors (TypeScript's `equalAlgebraicDivisors`).
pub fn equal_divisors(ctx: &mut Ctx, s: &CurveSetting<'_>, a: &Divisor, b: &Divisor) -> Res<bool> {
    if a.degree != b.degree || a.entries.len() != b.entries.len() {
        return Ok(false);
    }
    for e in &a.entries {
        let mut found = false;
        for v in &b.entries {
            if e.coefficient == v.coefficient && alg_place::equal_places(ctx, s, &e.place, &v.place)? {
                found = true;
                break;
            }
        }
        if !found {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A + B (TypeScript's `addAlgebraicDivisorsWithin`): the entries of both, combined again.
pub fn add_divisors(ctx: &mut Ctx, s: &CurveSetting<'_>, a: &Divisor, b: &Divisor) -> Res<Divisor> {
    ctx.allocate((a.entries.len() + b.entries.len()) as u64)?;
    let mut input = a.entries.clone();
    input.extend(b.entries.iter().cloned());
    construct_divisor(ctx, s, &input)
}

/// k·D (TypeScript's `scaleAlgebraicDivisorWithin`).
pub fn scale_divisor(ctx: &mut Ctx, s: &CurveSetting<'_>, d: &Divisor, k: i64) -> Res<Divisor> {
    ctx.allocate(d.entries.len() as u64)?;
    let mut input = Vec::with_capacity(d.entries.len());
    for e in &d.entries {
        input.push(DivisorEntry {
            place: e.place.clone(),
            coefficient: checked(e.coefficient.checked_mul(k))?,
        });
    }
    construct_divisor(ctx, s, &input)
}

// ---- Principal divisors. ----

/// f on the finite chart cleared of denominators (TypeScript's `CurvePrincipalNormalization`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Normalization {
    /// f's finite-order coordinates.
    pub coordinates: Vec<CurveScalar>,
    /// The LCM chain of their denominators.
    pub denominators: Denominators<CurveConstant>,
    /// δ·f's coordinates.
    pub integral: Vec<CurveScalar>,
    /// Multiplication by δf.
    pub norm_matrix: Matrix<CurveScalar>,
    /// Its inverse (compared by value).
    pub norm_inverse: Matrix<CurveScalar>,
}

/// div(f) with its evidence (TypeScript's `AlgebraicPrincipalDivisor`).
#[derive(Clone, Debug)]
pub struct PrincipalDivisor {
    /// f.
    pub input: Alg<Element>,
    /// δ and δ·f.
    pub normalization: Normalization,
    /// δ over C.
    pub denominator_factors: Factorization<RationalField>,
    /// N over C.
    pub norm_factors: Factorization<RationalField>,
    /// The places over each support prime.
    pub finite: Vec<PlaceDecomposition>,
    /// The places at infinity.
    pub infinity: PlaceDecomposition,
    /// f's valuation at every one of those places.
    pub valuations: Vec<Valuation>,
    /// div(f).
    pub divisor: Divisor,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn normalize(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
) -> Res<(Normalization, Poly<CurveConstant>)> {
    let f = &s.scalar;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    let list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    let denominators = alg_lattice::denominators(ctx, &s.rules, &f.ring, &list)?;
    let scale = f.from_poly(denominators.common.clone());
    ctx.allocate(coordinates.len() as u64)?;
    let mut integral = Vec::with_capacity(coordinates.len());
    for v in &coordinates {
        integral.push(f.mul(ctx, v, &scale)?);
    }
    let matrix = norm_matrix(ctx, s, orders_of(curve), false, &integral)?;
    let Some((inverse, determinant)) = invert_determinant(ctx, f, &matrix)? else {
        return fail(Code::VerificationFailed, "principal nonzero integral norm");
    };
    demand(
        determinant.denominator().degree() == 0,
        Code::VerificationFailed,
        "principal integral polynomial norm",
    )?;
    Ok((
        Normalization {
            coordinates,
            denominators,
            integral,
            norm_matrix: matrix,
            norm_inverse: inverse,
        },
        determinant.numerator().clone(),
    ))
}

/// TypeScript's `verifyNormalization`: the normalization recomputed; the norm N.
fn verify_normalization(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    proof: &Normalization,
) -> Res<Poly<CurveConstant>> {
    let f = &s.scalar;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    demand(
        coordinates == proof.coordinates,
        Code::VerificationFailed,
        "principal coordinate coverage",
    )?;
    let list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    alg_lattice::verify_denominators(ctx, &s.rules, &f.ring, &list, &proof.denominators)?;
    let scale = f.from_poly(proof.denominators.common.clone());
    let mut integral = Vec::with_capacity(coordinates.len());
    for v in &coordinates {
        integral.push(f.mul(ctx, v, &scale)?);
    }
    demand(
        integral == proof.integral && integral.iter().all(|v| v.denominator().degree() == 0),
        Code::VerificationFailed,
        "principal integral numerator",
    )?;
    let matrix = norm_matrix(ctx, s, orders_of(curve), false, &integral)?;
    demand(
        matrix == proof.norm_matrix,
        Code::VerificationFailed,
        "matrix inverse coverage",
    )?;
    let product = multiply(ctx, f, &matrix, &proof.norm_inverse, matrix.len())?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { f.one() } else { f.zero() };
            demand(*v == expected, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    let Some((_, determinant)) = invert_determinant(ctx, f, &matrix)? else {
        return fail(Code::VerificationFailed, "principal nonzero integral norm");
    };
    demand(
        determinant.denominator().degree() == 0,
        Code::VerificationFailed,
        "principal integral polynomial norm",
    )?;
    Ok(determinant.numerator().clone())
}

fn support_primes(
    ctx: &mut Ctx,
    denominator: &Factorization<RationalField>,
    norm: &Factorization<RationalField>,
) -> Res<Vec<Poly<CurveConstant>>> {
    ctx.allocate((denominator.factors.len() + norm.factors.len()) as u64)?;
    let mut primes: Vec<Poly<CurveConstant>> = Vec::new();
    for (p, _) in denominator.factors.iter().chain(&norm.factors) {
        if !primes.contains(p) {
            primes.push(p.clone());
        }
    }
    Ok(primes)
}

fn condition_sources(ctx: &mut Ctx, s: &CurveSetting<'_>, input: &Alg<Element>) -> Res<Vec<ConditionSource<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    sources.push(ConditionSource {
        level: h,
        value: input.clone(),
        path: String::from("principal.input"),
        nonzero: false,
    });
    Ok(sources)
}

fn factor_over_c(ctx: &mut Ctx, s: &CurveSetting<'_>, p: &Poly<CurveConstant>) -> Res<Factorization<RationalField>> {
    match factor(ctx, s.constants_tower(), 1, p)? {
        Some(f) => Ok(f),
        None => fail(Code::VerificationFailed, "principal nonzero support polynomials"),
    }
}

fn u_of(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<Poly<CurveConstant>> {
    s.chart.ring.x(ctx)
}

/// div(f) (TypeScript's `principalAlgebraicDivisorWithin`).
pub fn principal_divisor(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
) -> Res<PrincipalDivisor> {
    demand(!s.owner.is_zero(input), Code::InvalidInput, "principal divisor of zero")?;
    let orders = orders_of(curve);
    let (normalization, norm) = normalize(ctx, s, curve, input)?;
    let denominator_factors = factor_over_c(ctx, s, &normalization.denominators.common)?;
    let norm_factors = factor_over_c(ctx, s, &norm)?;
    let primes = support_primes(ctx, &denominator_factors, &norm_factors)?;
    let mut finite = Vec::with_capacity(primes.len());
    for prime in &primes {
        finite.push(alg_place::decompose_places(ctx, s, orders, prime, false)?);
    }
    let u = u_of(ctx, s)?;
    let infinity = alg_place::decompose_places(ctx, s, orders, &u, true)?;
    let places: Vec<Rc<Place>> = finite
        .iter()
        .flat_map(|d| d.places.iter().cloned())
        .chain(infinity.places.iter().cloned())
        .collect();
    ctx.allocate(places.len() as u64)?;
    let mut valuations = Vec::with_capacity(places.len());
    for place in &places {
        valuations.push(alg_valuation::valuation(ctx, s, curve, place, input)?);
    }
    let entries: Vec<DivisorEntry> = valuations
        .iter()
        .map(|v| DivisorEntry {
            place: v.place.clone(),
            coefficient: v.value,
        })
        .collect();
    let divisor = construct_divisor(ctx, s, &entries)?;
    demand(
        divisor.degree == 0,
        Code::VerificationFailed,
        "principal divisor has degree zero",
    )?;
    let sources = condition_sources(ctx, s, input)?;
    let conditions = conditions(ctx, s.owner.tower, s.owner.h, &sources)?;
    Ok(PrincipalDivisor {
        input: input.clone(),
        normalization,
        denominator_factors,
        norm_factors,
        finite,
        infinity,
        valuations,
        divisor,
        conditions,
    })
}

/// TypeScript's `verifyAlgebraicPrincipalDivisorWithin`.
pub fn verify_principal_divisor(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    proof: &PrincipalDivisor,
) -> Res<()> {
    demand(
        !s.owner.is_zero(input) && *input == proof.input,
        Code::VerificationFailed,
        "principal exact nonzero input",
    )?;
    let orders = orders_of(curve);
    let norm = verify_normalization(ctx, s, curve, input, &proof.normalization)?;
    let tower = s.constants_tower();
    verify_factorization(
        ctx,
        tower,
        1,
        &proof.normalization.denominators.common,
        &proof.denominator_factors,
    )?;
    verify_factorization(ctx, tower, 1, &norm, &proof.norm_factors)?;
    let primes = support_primes(ctx, &proof.denominator_factors, &proof.norm_factors)?;
    demand(
        primes.len() == proof.finite.len(),
        Code::VerificationFailed,
        "principal complete finite support",
    )?;
    for (prime, d) in primes.iter().zip(&proof.finite) {
        alg_place::verify_decomposition(ctx, s, orders, prime, false, d)?;
    }
    let u = u_of(ctx, s)?;
    alg_place::verify_decomposition(ctx, s, orders, &u, true, &proof.infinity)?;
    let places: Vec<Rc<Place>> = proof
        .finite
        .iter()
        .flat_map(|d| d.places.iter().cloned())
        .chain(proof.infinity.places.iter().cloned())
        .collect();
    demand(
        places.len() == proof.valuations.len(),
        Code::VerificationFailed,
        "principal complete valuation coverage",
    )?;
    for (place, v) in places.iter().zip(&proof.valuations) {
        alg_valuation::verify_valuation(ctx, s, curve, place, input, v)?;
    }
    let entries: Vec<DivisorEntry> = proof
        .valuations
        .iter()
        .map(|v| DivisorEntry {
            place: v.place.clone(),
            coefficient: v.value,
        })
        .collect();
    verify_divisor(ctx, s, &entries, &proof.divisor)?;
    demand(
        proof.divisor.degree == 0,
        Code::VerificationFailed,
        "principal divisor has degree zero",
    )?;
    let sources = condition_sources(ctx, s, input)?;
    crate::alg_conditions::verify_conditions(ctx, s.owner.tower, s.owner.h, &sources, &proof.conditions)
}

// ---- An independent check (owner decision, 2026-12-12, from the outside review). ----

/// For every base prime p of the support, Σ_{P | p} f_P·v_P(f) = v_p(N(f)); at infinity Σ_{P | ∞} f_P·v_P(f) =
/// v_∞(N(f)); N(f) = N(δf)/δⁿ read from the record's two factorizations. The norm counts each place by its residue
/// degree, independently of how the valuations were found (successive powers), so a missed place or a wrong valuation
/// fails here; every factor's prime must have its decomposition.
pub fn check_norm_identity(curve: &AlgebraicCurve, proof: &PrincipalDivisor) -> Res<()> {
    let n = curve.coordinates.degree as i128;
    let multiplicity = |f: &Factorization<RationalField>, p: &Poly<CurveConstant>| -> i128 {
        f.factors.iter().filter(|(q, _)| q == p).map(|(_, m)| *m as i128).sum()
    };
    let degree = |f: &Factorization<RationalField>| -> i128 {
        f.factors
            .iter()
            .map(|(q, m)| q.degree().max(0) as i128 * *m as i128)
            .sum()
    };
    let weighted = |d: &PlaceDecomposition| -> Res<i128> {
        let mut sum = 0i128;
        for place in &d.places {
            let Some(v) = proof.valuations.iter().find(|v| Rc::ptr_eq(&v.place, place)) else {
                return fail(Code::VerificationFailed, "principal divisor valuation coverage");
            };
            sum += place.residue_degree as i128 * v.value as i128;
        }
        Ok(sum)
    };
    for (p, _) in proof
        .denominator_factors
        .factors
        .iter()
        .chain(&proof.norm_factors.factors)
    {
        demand(
            proof.finite.iter().any(|d| d.input == *p),
            Code::VerificationFailed,
            "principal divisor support coverage",
        )?;
    }
    for d in &proof.finite {
        let expected =
            multiplicity(&proof.norm_factors, &d.input) - n * multiplicity(&proof.denominator_factors, &d.input);
        demand(
            weighted(d)? == expected,
            Code::VerificationFailed,
            "principal divisor norm identity at a finite prime",
        )?;
    }
    let at_infinity = n * degree(&proof.denominator_factors) - degree(&proof.norm_factors);
    demand(
        weighted(&proof.infinity)? == at_infinity,
        Code::VerificationFailed,
        "principal divisor norm identity at infinity",
    )
}

#[cfg(test)]
mod tests;
