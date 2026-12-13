// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L24 (PORT4 G10): good reduction of a curve over its exact constants, and a place's integral model at a good prime
//! (ports of `core/algebraic-good-reduction.ts` and `core/algebraic-place-integral-model.ts`).
//!
//! A reduction at a prime 𝔩 of C (G4's number reductions, residue field 𝔽_q) is good when: ℓ > n (tame); θ's relation
//! and both orders' Hermite bases reduce (no denominator vanishes, full rank mod 𝔩); the reduced orders (G3's
//! constructions from the reduced lattice inputs) have exactly the reduced bases; both are maximal (G3: Trager's
//! corollary); G3's smooth model glues them; and the reduced genus equals the curve's (G10's canonical geometry). A
//! failed hypothesis is a rejection ([`Code::Rejected`]); the search over ℓ = n + 1, n + 2, … (TypeScript's factor
//! primes) and the primes of C over each skips rejections only, as TypeScript does.
//!
//! A place's integral model: an integral basis of the place ideal (its Hermite basis, else subsets of its generators
//! in lexicographic order) whose transition to the Hermite basis is polynomial both ways and whose reduction is a given
//! reduced ideal.

extern crate alloc;

use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, Constants, CurveOrder as SourceOrder, CurveScalar, CurveSetting};
use crate::alg_geometry::{self, CurveGeometry};
use crate::alg_lattice;
use crate::alg_matrix::{Matrix, invert_determinant, transpose};
use crate::alg_place::Place;
use crate::execution::{Code, Ctx, Error, Res, demand, fail};
use crate::field::Ring;
use crate::fq_lattice::{FqFrac, FqFraction, lattice};
use crate::nf_reduce::{NumberReduction, number_reductions, reduce_constant};
use crate::poly::{Poly, PolyRing};
use crate::reduced_curve::{self, CurveAlgebra, CurveIdeal as ReducedIdeal, CurveOrder, chart_field, construct_order};
use crate::reduced_model::{CurveModel, construct_model, verify_model};
use crate::reduced_normality::certify_maximality;
use rezanova_bigint::BigInt;

/// A certified good reduction (TypeScript's `AlgebraicGoodReduction`).
#[derive(Clone, Debug)]
pub struct GoodReduction {
    /// The curve's canonical geometry and global functions.
    pub geometry: CurveGeometry,
    /// The prime of C and its residue field.
    pub number: NumberReduction,
    /// The reduced curve's smooth model (its view: the algebra, both orders, the genus).
    pub model: CurveModel,
}

fn rejected<T>(reason: &str) -> Res<T> {
    fail(Code::Rejected, reason)
}

fn require(condition: bool, reason: &str) -> Res<()> {
    if condition { Ok(()) } else { rejected(reason) }
}

/// A scalar of C(x) or C(u) reduced into 𝔽_q(x) or 𝔽_q(u) (TypeScript's `reduceCurveScalar`).
pub fn reduce_scalar(
    ctx: &mut Ctx,
    k: &Constants<'_>,
    number: &NumberReduction,
    target: &FqFrac,
    value: &CurveScalar,
) -> Res<FqFraction> {
    let r = &target.ring;
    let convert = |ctx: &mut Ctx, p: &Poly<crate::alg_curve::CurveConstant>| -> Res<Poly<crate::fq::FqE>> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(reduce_constant(ctx, number, k, c)?);
        }
        r.make(ctx, out)
    };
    let numerator = convert(ctx, value.numerator())?;
    let denominator = convert(ctx, value.denominator())?;
    require(!denominator.is_zero(), "curve coefficient denominator reduction")?;
    target.make(ctx, &numerator, &denominator)
}

pub(crate) fn reduce_rows(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    number: &NumberReduction,
    target: &FqFrac,
    rows: &Matrix<CurveScalar>,
) -> Res<Matrix<FqFraction>> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        let mut r = Vec::with_capacity(row.len());
        for v in row {
            r.push(reduce_scalar(ctx, &s.c, number, target, v)?);
        }
        out.push(r);
    }
    Ok(out)
}

fn chart_fields(number: &NumberReduction) -> Res<(FqFrac, FqFrac)> {
    Ok((chart_field(&number.residue, "x")?, chart_field(&number.residue, "u")?))
}

fn reduced_algebra(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    number: &NumberReduction,
    finite: &FqFrac,
) -> Res<CurveAlgebra> {
    let ring = PolyRing::new(finite.clone(), "y")?;
    let mut coefficients = Vec::with_capacity(curve.coordinates.relation.len());
    for v in &curve.coordinates.relation {
        coefficients.push(reduce_scalar(ctx, &s.c, number, finite, v)?);
    }
    let relation = ring.make(ctx, coefficients)?;
    CurveAlgebra::new(number.residue.clone(), finite.clone(), ring, relation)
}

fn reduced_order(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    number: &NumberReduction,
    algebra: &CurveAlgebra,
    source: &SourceOrder,
    field: &FqFrac,
) -> Res<CurveOrder> {
    let n = algebra.dimension;
    let basis = reduce_rows(ctx, s, number, field, &source.lattice.basis)?;
    let transposed = transpose(ctx, &basis, n)?;
    require(
        invert_determinant(ctx, field, &transposed)?.is_some(),
        "reduced order basis rank",
    )?;
    let input = reduce_rows(ctx, s, number, field, &source.lattice.input)?;
    let l = lattice(ctx, field, &input, n)?;
    let order = construct_order(ctx, algebra, source.infinity, field, &l)?;
    require(
        order.lattice.basis == basis,
        "complete flat integral-order basis correspondence",
    )?;
    Ok(order)
}

/// TypeScript's `constructAlgebraicGoodReductionWithin`: one prime of C.
pub fn construct_good_reduction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    geometry: &CurveGeometry,
    number: &NumberReduction,
) -> Res<GoodReduction> {
    let n = curve.coordinates.degree as u64;
    require(number.prime.characteristic() > n, "tame residue characteristic")?;
    let (finite_field, infinity_field) = chart_fields(number)?;
    let algebra = reduced_algebra(ctx, s, curve, number, &finite_field)?;
    let finite = reduced_order(ctx, s, number, &algebra, &curve.finite, &finite_field)?;
    let infinity = reduced_order(ctx, s, number, &algebra, &curve.infinity, &infinity_field)?;
    let finite_maximality = certify_maximality(ctx, &algebra, &finite)?;
    let infinity_maximality = certify_maximality(ctx, &algebra, &infinity)?;
    let model = construct_model(
        ctx,
        &algebra,
        &finite,
        &infinity,
        finite_maximality,
        infinity_maximality,
    )?;
    let genus = i64::try_from(model.view.genus).unwrap_or(i64::MAX);
    require(genus == geometry.canonical.genus, "reduced genus correspondence")?;
    Ok(GoodReduction {
        geometry: geometry.clone(),
        number: number.clone(),
        model,
    })
}

/// TypeScript's `verifyGoodReductionEvidence`.
pub fn verify_good_reduction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &GoodReduction,
) -> Res<()> {
    alg_geometry::verify_curve_geometry(ctx, s, curve, &proof.geometry)?;
    let view = &proof.model.view;
    let n = curve.coordinates.degree;
    demand(
        view.algebra.constants == proof.number.residue
            && view.algebra.dimension == n
            && i64::try_from(view.genus).ok() == Some(proof.geometry.canonical.genus),
        Code::VerificationFailed,
        "complete reduction dimensions/genus/owners",
    )?;
    let (finite_field, infinity_field) = chart_fields(&proof.number)?;
    let expected = reduced_algebra(ctx, s, curve, &proof.number, &finite_field)?;
    demand(
        expected.relation == view.algebra.relation,
        Code::VerificationFailed,
        "full reduced defining relation",
    )?;
    verify_model(ctx, &proof.model)?;
    for (source, order, field) in [
        (&curve.finite, &view.finite, &finite_field),
        (&curve.infinity, &view.infinity, &infinity_field),
    ] {
        let input = reduce_rows(ctx, s, &proof.number, field, &source.lattice.input)?;
        let basis = reduce_rows(ctx, s, &proof.number, field, &source.lattice.basis)?;
        demand(
            input == order.lattice.input && basis == order.lattice.basis,
            Code::VerificationFailed,
            "complete original order coefficient/basis specialization",
        )?;
        let mut tables_match = source.multiplication.len() == order.multiplication.len();
        for (a, b) in source.multiplication.iter().zip(&order.multiplication) {
            for (ra, rb) in a.iter().zip(b) {
                for (pa, pb) in ra.iter().zip(rb) {
                    let mut coefficients = Vec::with_capacity(pa.coefficients().len());
                    for c in pa.coefficients() {
                        coefficients.push(reduce_constant(ctx, &proof.number, &s.c, c)?);
                    }
                    let reduced = field.ring.make(ctx, coefficients)?;
                    tables_match &= reduced == *pb;
                }
            }
        }
        demand(
            tables_match,
            Code::VerificationFailed,
            "complete native/reduced order multiplication correspondence",
        )?;
    }
    Ok(())
}

fn skip_rejected<T>(result: Res<T>) -> Res<Option<T>> {
    match result {
        Ok(v) => Ok(Some(v)),
        Err(Error {
            code: Code::Rejected, ..
        }) => Ok(None),
        Err(e) => Err(e),
    }
}

/// TypeScript's `findAlgebraicGoodReductionWithin`: the first good prime from n + 1 up, `accept` given each
/// candidate (its rejection moves on, as TypeScript's).
pub fn find_good_reduction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    excluded: Option<u64>,
    additional_excluded: &[u64],
    accept: &mut dyn FnMut(&mut Ctx, &GoodReduction) -> Res<()>,
) -> Res<GoodReduction> {
    for &c in additional_excluded {
        demand(c > 1, Code::InvalidInput, "excluded residue characteristic")?;
    }
    let geometry = alg_geometry::curve_geometry(ctx, s, curve)?;
    let mut prime = curve.coordinates.degree as u64 + 1;
    loop {
        ctx.tick(additional_excluded.len() as u64)?;
        let candidate = prime;
        prime = prime.checked_add(1).ok_or_else(|| Error {
            code: Code::InvalidInput,
            reason: "good reduction prime".into(),
        })?;
        if Some(candidate) == excluded || additional_excluded.contains(&candidate) {
            continue;
        }
        let p = BigInt::from(candidate);
        if !crate::reduced_class::is_factor_prime(ctx, &p)? {
            continue;
        }
        let Some(reductions) = skip_rejected(number_reductions(ctx, &s.c, &p))? else {
            continue;
        };
        for number in &reductions {
            let attempt = construct_good_reduction(ctx, s, curve, &geometry, number).and_then(|proof| {
                accept(ctx, &proof)?;
                Ok(proof)
            });
            if let Some(proof) = skip_rejected(attempt)? {
                return Ok(proof);
            }
        }
    }
}

// ---- A place's integral model (TypeScript's `algebraic-place-integral-model`). ----

/// An integral basis of a place ideal matching a reduced ideal (TypeScript's `AlgebraicPlaceIntegralModel`).
#[derive(Clone, Debug)]
pub struct PlaceIntegralModel {
    /// The chosen generators' indices, or `None` for the Hermite basis.
    pub indices: Option<Vec<usize>>,
    /// Their coordinates in the Hermite basis.
    pub matrix: Matrix<CurveScalar>,
    /// Its inverse (compared by value).
    pub correspondence: Matrix<CurveScalar>,
    /// Their reduction's ideal.
    pub ideal: ReducedIdeal,
}

fn selected(place: &Place, indices: Option<&[usize]>) -> Res<Matrix<CurveScalar>> {
    let l = &place.ideal.lattice;
    let Some(indices) = indices else {
        return Ok(l.basis.clone());
    };
    let n = l.dimension;
    let increasing = indices.windows(2).all(|w| w[0] < w[1]);
    demand(
        indices.len() == n && increasing && indices.iter().all(|&i| i < l.input.len()),
        Code::VerificationFailed,
        "complete source integral basis indices",
    )?;
    Ok(indices.iter().map(|&i| l.input[i].clone()).collect())
}

fn polynomial(matrix: &Matrix<CurveScalar>) -> bool {
    matrix
        .iter()
        .all(|row| row.iter().all(|v| v.denominator().degree() == 0))
}

fn coordinate_matrix(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    place: &Place,
    rows: &Matrix<CurveScalar>,
) -> Res<Matrix<CurveScalar>> {
    let f = s.chart_of(place.infinity);
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(alg_lattice::coordinates(ctx, &s.rules, f, &place.ideal.lattice, row)?);
    }
    Ok(out)
}

fn reduced_order_of(reduction: &GoodReduction, infinity: bool) -> &CurveOrder {
    reduction.model.view.order(infinity)
}

fn try_basis(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    place: &Place,
    expected: &ReducedIdeal,
    indices: Option<&[usize]>,
) -> Res<Option<PlaceIntegralModel>> {
    let rows = selected(place, indices)?;
    let matrix = coordinate_matrix(ctx, s, place, &rows)?;
    let f = s.chart_of(place.infinity);
    let Some((correspondence, _)) = invert_determinant(ctx, f, &matrix)? else {
        return Ok(None);
    };
    if !polynomial(&matrix) || !polynomial(&correspondence) {
        return Ok(None);
    }
    let order = reduced_order_of(reduction, place.infinity);
    let attempt = (|| -> Res<Option<PlaceIntegralModel>> {
        let mapped = reduce_rows(ctx, s, &reduction.number, &order.field, &rows)?;
        let ideal = reduced_curve::construct_ideal(ctx, &reduction.model.view.algebra, order, &mapped)?;
        if !reduced_curve::equal_ideals(ctx, order, &ideal, expected)? {
            return Ok(None);
        }
        Ok(Some(PlaceIntegralModel {
            indices: indices.map(<[usize]>::to_vec),
            matrix: matrix.clone(),
            correspondence: correspondence.clone(),
            ideal,
        }))
    })();
    Ok(skip_rejected(attempt)?.flatten())
}

/// TypeScript's `constructAlgebraicPlaceIntegralModel`.
pub fn place_integral_model(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    place: &Place,
    expected: &ReducedIdeal,
) -> Res<PlaceIntegralModel> {
    if let Some(model) = try_basis(ctx, s, reduction, place, expected, None)? {
        return Ok(model);
    }
    let n = place.ideal.lattice.dimension;
    let count = place.ideal.lattice.input.len();
    ctx.allocate(n as u64)?;
    let mut indices: Vec<usize> = (0..n).collect();
    // Every n-subset of the generators in lexicographic order (none when there are fewer than n).
    if n <= count {
        loop {
            if let Some(model) = try_basis(ctx, s, reduction, place, expected, Some(&indices))? {
                return Ok(model);
            }
            let mut k = n;
            while k > 0 && indices[k - 1] == count - n + k - 1 {
                ctx.tick(1)?;
                k -= 1;
            }
            if k == 0 {
                break;
            }
            indices[k - 1] += 1;
            for j in k..n {
                indices[j] = indices[j - 1] + 1;
            }
        }
    }
    rejected("no integral complete source-place basis at this reduction")
}

/// TypeScript's `verifyAlgebraicPlaceIntegralModel`.
pub fn verify_place_integral_model(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    reduction: &GoodReduction,
    place: &Place,
    expected: &ReducedIdeal,
    proof: &PlaceIntegralModel,
) -> Res<()> {
    let rows = selected(place, proof.indices.as_deref())?;
    let matrix = coordinate_matrix(ctx, s, place, &rows)?;
    let f = s.chart_of(place.infinity);
    let product = crate::alg_matrix::multiply(ctx, f, &matrix, &proof.correspondence, matrix.len())?;
    let identity = product.iter().enumerate().all(|(i, row)| {
        row.iter()
            .enumerate()
            .all(|(j, v)| *v == if i == j { f.one() } else { f.zero() })
    });
    demand(
        matrix == proof.matrix && identity && polynomial(&matrix) && polynomial(&proof.correspondence),
        Code::VerificationFailed,
        "complete polynomial integral-model basis correspondence",
    )?;
    let order = reduced_order_of(reduction, place.infinity);
    let mapped = reduce_rows(ctx, s, &reduction.number, &order.field, &rows)?;
    reduced_curve::reconstruct_ideal(ctx, &reduction.model.view.algebra, order, &mapped, &proof.ideal.lattice)?;
    demand(
        reduced_curve::equal_ideals(ctx, order, &proof.ideal, expected)?,
        Code::VerificationFailed,
        "full generic/special source ideal basis correspondence",
    )
}

#[cfg(test)]
mod tests;
