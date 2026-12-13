// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L31 (PORT4 G12): divisors of the curve over C specialized at a good reduction (port of
//! `core/algebraic-divisor-specialization.ts`).
//!
//! A place P over the base prime p of C\[x\] (u at infinity): its ideal's generators reduced give an ideal of the
//! reduced chart order; P's integral model (G10) shows that this ideal is the spread of P's ideal; p keeps its degree
//! and stays square-free modulo the prime of C; the places over each factor (G3), the valuations of the reduced ideal's
//! basis there (a coefficient is their minimum, never negative), and the product of those places to their coefficients
//! equal to the reduced ideal; the special divisor has P's degree. An invertible ideal of the smooth model with a
//! complete product and unchanged degree is its Cartier divisor's specialization; specialization is additive and maps
//! principal divisors to principal divisors, so on degree-zero divisors it is the reduction's class map. A failed
//! hypothesis is a rejection ([`Code::Rejected`]): the search for a good prime moves on, as TypeScript's does.
//!
//! The build checks every hypothesis as it goes; the verifiers recompute each step on their own (TypeScript also
//! re-verifies inside each build, which the separate verifiers make redundant here).

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::CurveSetting;
use crate::alg_divisor::{self, Divisor as SourceDivisor};
use crate::alg_matrix::Matrix;
use crate::alg_place::Place as SourcePlace;
use crate::alg_reduction::{
    GoodReduction, PlaceIntegralModel, place_integral_model, reduce_rows, verify_place_integral_model,
};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::fq::FqE;
use crate::fq_factor::{FqFactorization, factor_fq, verify_factor_fq};
use crate::fq_lattice::FqFraction;
use crate::integer::imul;
use crate::nf_reduce::reduce_constant;
use crate::poly::Poly;
use crate::reduced_curve::{
    CurveIdeal, CurveValue, CurveView, construct_ideal, equal_ideals, ideal_basis, multiply_ideals, native,
    power_ideal, reconstruct_ideal, unit_ideal,
};
use crate::reduced_divisor::{Divisor, DivisorEntry, Valuation, construct_divisor, valuation};
use crate::reduced_place::{Place, PlaceDecomposition, decompose_places, equal_places, verify_decomposition};

/// A place specialized (TypeScript's `AlgebraicPlaceSpecialization`; the ideal powers and products are recomputed by
/// the verifier, not kept).
#[derive(Clone, Debug)]
pub struct PlaceSpecialization {
    /// The reduced ideal of the place's generators.
    pub ideal: CurveIdeal,
    /// The place's integral model matching it.
    pub model: PlaceIntegralModel,
    /// The reduced base prime's factorization (square-free).
    pub factors: FqFactorization,
    /// The places over each factor, in its order.
    pub decompositions: Vec<PlaceDecomposition>,
    /// valuations\[i\]\[j\]: the j-th basis value of the ideal at the i-th reduced place.
    pub valuations: Vec<Vec<Valuation>>,
    /// The special divisor.
    pub divisor: Divisor,
}

/// A divisor specialized (TypeScript's `AlgebraicDivisorSpecialization`).
#[derive(Clone, Debug)]
pub struct DivisorSpecialization {
    /// One specialization per requested term, in order.
    pub places: Vec<PlaceSpecialization>,
    /// Σ coefficient · special divisor.
    pub divisor: Divisor,
}

fn require(condition: bool, reason: &str) -> Res<()> {
    if condition {
        Ok(())
    } else {
        fail(Code::Rejected, reason)
    }
}

fn ideal_input(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    place: &SourcePlace,
) -> Res<Matrix<FqFraction>> {
    let order = reduction.model.view.order(place.infinity);
    reduce_rows(ctx, s, &reduction.number, &order.field, &place.ideal.lattice.input)
}

fn base_prime(ctx: &mut Ctx, s: &CurveSetting<'_>, reduction: &GoodReduction, place: &SourcePlace) -> Res<Poly<FqE>> {
    let r = &reduction.model.view.order(place.infinity).field.ring;
    let mut coefficients = Vec::with_capacity(place.prime.coefficients().len());
    for c in place.prime.coefficients() {
        coefficients.push(reduce_constant(ctx, &reduction.number, &s.c, c)?);
    }
    r.make(ctx, coefficients)
}

fn basis_values(ctx: &mut Ctx, view: &CurveView, infinity: bool, ideal: &CurveIdeal) -> Res<Vec<CurveValue>> {
    let rows = ideal_basis(ctx, view.order(infinity), ideal)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        out.push(native(ctx, &view.algebra, infinity, row)?);
    }
    Ok(out)
}

fn least(row: &[Valuation]) -> Res<BigInt> {
    let Some(first) = row.first() else {
        return fail(
            Code::VerificationFailed,
            "complete specialized ideal generator valuations",
        );
    };
    let mut out = first.value.clone();
    for v in &row[1..] {
        if v.value < out {
            out = v.value.clone();
        }
    }
    Ok(out)
}

fn product_is(
    ctx: &mut Ctx,
    view: &CurveView,
    infinity: bool,
    entries: &[DivisorEntry],
    ideal: &CurveIdeal,
) -> Res<bool> {
    let order = view.order(infinity);
    let mut product = unit_ideal(ctx, &view.algebra, order)?;
    for e in entries {
        let power = power_ideal(ctx, &view.algebra, order, &e.place.ideal, &e.coefficient)?;
        product = multiply_ideals(ctx, &view.algebra, order, &product, &power)?;
        ctx.allocate(2)?;
    }
    equal_ideals(ctx, order, &product, ideal)
}

/// TypeScript's `specializeAlgebraicPlace`.
pub fn specialize_place(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    source: &SourcePlace,
) -> Res<PlaceSpecialization> {
    let view = &reduction.model.view;
    let infinity = source.infinity;
    let order = view.order(infinity);
    let input = ideal_input(ctx, s, reduction, source)?;
    let ideal = construct_ideal(ctx, &view.algebra, order, &input)?;
    let prime = base_prime(ctx, s, reduction, source)?;
    let model = place_integral_model(ctx, s, reduction, source, &ideal)?;
    require(
        prime.degree() == source.prime.degree(),
        "place base prime degree preservation",
    )?;
    let factors = factor_fq(ctx, &order.field.ring, &prime)?;
    let FqFactorization::Factors { factors: list, .. } = &factors else {
        return fail(Code::VerificationFailed, "nonzero specialization base prime");
    };
    require(
        list.iter().all(|f| f.multiplicity == 1),
        "place base-prime separability",
    )?;
    let mut decompositions = Vec::with_capacity(list.len());
    for f in list {
        decompositions.push(decompose_places(ctx, view, &f.polynomial, infinity)?);
    }
    let values = basis_values(ctx, view, infinity, &ideal)?;
    let mut valuations = Vec::new();
    let mut entries = Vec::new();
    for place in decompositions.iter().flat_map(|d| &d.places) {
        let mut row = Vec::with_capacity(values.len());
        for v in &values {
            row.push(valuation(ctx, view, place, v)?);
        }
        let coefficient = least(&row)?;
        valuations.push(row);
        entries.push(DivisorEntry {
            place: Rc::new(place.clone()),
            coefficient,
        });
    }
    require(
        entries.iter().all(|e| !e.coefficient.is_negative()),
        "integral place specialization",
    )?;
    let divisor = construct_divisor(ctx, view, &entries)?;
    require(
        divisor.degree == BigInt::from(source.degree),
        "flat place specialization degree",
    )?;
    require(
        product_is(ctx, view, infinity, &entries, &ideal)?,
        "complete reduced place ideal decomposition",
    )?;
    Ok(PlaceSpecialization {
        ideal,
        model,
        factors,
        decompositions,
        valuations,
        divisor,
    })
}

/// The divisor built from `input` is `proof`, entry by entry in order.
fn check_divisor(ctx: &mut Ctx, view: &CurveView, input: &[DivisorEntry], proof: &Divisor, reason: &str) -> Res<()> {
    let expected = construct_divisor(ctx, view, input)?;
    let mut same = expected.degree == proof.degree
        && expected.entries.len() == proof.entries.len()
        && expected.input.len() == proof.input.len();
    if same {
        for (e, v) in expected
            .entries
            .iter()
            .zip(&proof.entries)
            .chain(expected.input.iter().zip(&proof.input))
        {
            if e.coefficient != v.coefficient || !equal_places(ctx, view, &e.place, &v.place)? {
                same = false;
                break;
            }
        }
    }
    demand(same, Code::VerificationFailed, reason)
}

/// TypeScript's `verifyAlgebraicPlaceSpecialization`.
pub fn verify_place_specialization(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    source: &SourcePlace,
    proof: &PlaceSpecialization,
) -> Res<()> {
    let view = &reduction.model.view;
    let infinity = source.infinity;
    let order = view.order(infinity);
    demand(
        proof.ideal.infinity == infinity,
        Code::DomainMismatch,
        "specialized chart",
    )?;
    let input = ideal_input(ctx, s, reduction, source)?;
    reconstruct_ideal(ctx, &view.algebra, order, &input, &proof.ideal.lattice)?;
    verify_place_integral_model(ctx, s, reduction, source, &proof.ideal, &proof.model)?;
    let prime = base_prime(ctx, s, reduction, source)?;
    verify_factor_fq(ctx, &order.field.ring, &prime, &proof.factors)?;
    let FqFactorization::Factors { factors, .. } = &proof.factors else {
        return fail(Code::VerificationFailed, "complete separable base-prime specialization");
    };
    demand(
        prime.degree() == source.prime.degree()
            && factors.iter().all(|f| f.multiplicity == 1)
            && proof.decompositions.len() == factors.len(),
        Code::VerificationFailed,
        "complete separable base-prime specialization",
    )?;
    for (f, d) in factors.iter().zip(&proof.decompositions) {
        verify_decomposition(ctx, view, &f.polynomial, infinity, d)?;
    }
    let places: Vec<&Place> = proof.decompositions.iter().flat_map(|d| &d.places).collect();
    let values = basis_values(ctx, view, infinity, &proof.ideal)?;
    demand(
        proof.valuations.len() == places.len(),
        Code::VerificationFailed,
        "complete place valuation/product coverage",
    )?;
    let mut entries = Vec::with_capacity(places.len());
    for (place, row) in places.into_iter().zip(&proof.valuations) {
        demand(
            row.len() == values.len() && !row.is_empty(),
            Code::VerificationFailed,
            "complete specialized ideal generator valuations",
        )?;
        for (v, claimed) in values.iter().zip(row) {
            let actual = valuation(ctx, view, place, v)?;
            demand(
                actual == *claimed,
                Code::VerificationFailed,
                "specialized ideal generator valuation",
            )?;
        }
        let coefficient = least(row)?;
        demand(
            !coefficient.is_negative(),
            Code::VerificationFailed,
            "integral special divisor",
        )?;
        entries.push(DivisorEntry {
            place: Rc::new(place.clone()),
            coefficient,
        });
    }
    demand(
        product_is(ctx, view, infinity, &entries, &proof.ideal)?,
        Code::VerificationFailed,
        "complete specialized ideal factorization",
    )?;
    check_divisor(ctx, view, &entries, &proof.divisor, "complete ordered special divisor")?;
    demand(
        proof.divisor.degree == BigInt::from(source.degree),
        Code::VerificationFailed,
        "flat source/residue place degree correspondence",
    )
}

fn scaled(ctx: &mut Ctx, places: &[PlaceSpecialization], source: &SourceDivisor) -> Res<Vec<DivisorEntry>> {
    let mut out = Vec::new();
    for (p, e) in places.iter().zip(&source.input) {
        let c = BigInt::from(e.coefficient);
        for t in &p.divisor.entries {
            out.push(DivisorEntry {
                place: t.place.clone(),
                coefficient: imul(ctx, &t.coefficient, &c)?,
            });
        }
    }
    Ok(out)
}

/// TypeScript's `specializeAlgebraicDivisorWithin`: each requested term's place, then Σ c · its special divisor.
pub fn specialize_divisor(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    source: &SourceDivisor,
) -> Res<DivisorSpecialization> {
    let mut places = Vec::with_capacity(source.input.len());
    for e in &source.input {
        places.push(specialize_place(ctx, s, reduction, &e.place)?);
    }
    let entries = scaled(ctx, &places, source)?;
    let divisor = construct_divisor(ctx, &reduction.model.view, &entries)?;
    demand(
        divisor.degree == BigInt::from(source.degree),
        Code::VerificationFailed,
        "divisor specialization degree",
    )?;
    Ok(DivisorSpecialization { places, divisor })
}

/// TypeScript's `verifyAlgebraicDivisorSpecialization` (the good reduction itself is G10's to verify).
pub fn verify_divisor_specialization(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    source: &SourceDivisor,
    proof: &DivisorSpecialization,
) -> Res<()> {
    alg_divisor::verify_divisor(ctx, s, &source.input, source)?;
    demand(
        proof.places.len() == source.input.len(),
        Code::VerificationFailed,
        "complete ordered divisor specialization",
    )?;
    for (e, p) in source.input.iter().zip(&proof.places) {
        verify_place_specialization(ctx, s, reduction, &e.place, p)?;
    }
    let entries = scaled(ctx, &proof.places, source)?;
    check_divisor(
        ctx,
        &reduction.model.view,
        &entries,
        &proof.divisor,
        "complete ordered divisor specialization",
    )?;
    demand(
        proof.divisor.degree == BigInt::from(source.degree),
        Code::VerificationFailed,
        "divisor specialization degree",
    )
}

#[cfg(test)]
mod tests;
