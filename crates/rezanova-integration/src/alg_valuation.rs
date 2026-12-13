// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L20 (PORT4 G10): valuations at places (port of `core/algebraic-valuation.ts`).
//!
//! - A polynomial's order at a prime p of C\[x\]: repeated division by p, each quotient kept, then a Bézout certificate
//!   that the last quotient is prime to p (TypeScript's `curvePolynomialOrder`).
//! - v_P(f) for a place P over p: f's order coordinates, the LCM δ of their denominators (G9's chain), the integral
//!   vector δ·f, the norm matrix (multiplication by δf in the order basis) inverted and its determinant N, the orders of
//!   N and δ at p, then TypeScript's powers P, P², … by successive ideal products until δf leaves Pᵏ (the failed power
//!   kept as evidence, the count bounded by v_p(N)/f), and v_P(f) = k − e·v_p(δ).
//!
//! TypeScript's route step for step (owner, 2026-12-11): the powers are its record. The verifiers replay them.

extern crate alloc;

use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, Constants, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_ideal::{self, CurveIdeal, IdealProduct, Orders};
use crate::alg_lattice::{self, Denominators};
use crate::alg_matrix::{Matrix, invert_determinant, multiply};
use crate::alg_place::Place;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::{Bezout, Poly, PolyRing, divide, extended_gcd};
use crate::quotient::verify_bezout;
use crate::tower::Element;

/// A polynomial's order at a prime with its evidence (TypeScript's `CurvePolynomialOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialOrder {
    /// The polynomial.
    pub input: Poly<CurveConstant>,
    /// The prime.
    pub prime: Poly<CurveConstant>,
    /// input/p, input/p², …: the order is their number.
    pub quotients: Vec<Poly<CurveConstant>>,
    /// The last quotient, prime to p.
    pub last: Poly<CurveConstant>,
    /// s·last + t·p = 1.
    pub coprime: Bezout<CurveConstant>,
}

impl PolynomialOrder {
    /// The order: the number of quotients.
    pub fn order(&self) -> u64 {
        self.quotients.len() as u64
    }
}

/// TypeScript's `curvePolynomialOrder`.
pub fn polynomial_order(
    ctx: &mut Ctx,
    r: &PolyRing<Constants<'_>>,
    input: &Poly<CurveConstant>,
    prime: &Poly<CurveConstant>,
) -> Res<PolynomialOrder> {
    demand(
        !input.is_zero() && prime.degree() > 0,
        Code::InvalidInput,
        "finite polynomial order",
    )?;
    let mut quotients = Vec::new();
    let mut current = input.clone();
    loop {
        let division = divide(ctx, r, &current, prime)?;
        if !division.remainder.is_zero() {
            break;
        }
        demand(
            division.quotient.degree() < current.degree(),
            Code::VerificationFailed,
            "polynomial valuation degree progress",
        )?;
        ctx.allocate(1)?;
        quotients.push(division.quotient.clone());
        current = division.quotient;
    }
    let coprime = extended_gcd(ctx, r, &current, prime)?;
    verify_bezout(ctx, r, &current, prime, &coprime)?;
    demand(
        coprime.gcd == r.one(),
        Code::VerificationFailed,
        "valuation exact terminal coprimality",
    )?;
    Ok(PolynomialOrder {
        input: input.clone(),
        prime: prime.clone(),
        quotients,
        last: current,
        coprime,
    })
}

/// TypeScript's `verifyCurvePolynomialOrder`.
pub fn verify_polynomial_order(
    ctx: &mut Ctx,
    r: &PolyRing<Constants<'_>>,
    input: &Poly<CurveConstant>,
    prime: &Poly<CurveConstant>,
    proof: &PolynomialOrder,
) -> Res<()> {
    demand(
        !input.is_zero() && prime.degree() > 0 && *input == proof.input && *prime == proof.prime,
        Code::VerificationFailed,
        "polynomial valuation request",
    )?;
    let mut current = input.clone();
    for q in &proof.quotients {
        let product = r.mul(ctx, q, prime)?;
        demand(
            !q.is_zero() && q.degree() < current.degree() && product == current,
            Code::VerificationFailed,
            "valuation quotient reconstruction",
        )?;
        current = q.clone();
    }
    demand(
        current == proof.last,
        Code::VerificationFailed,
        "valuation final quotient",
    )?;
    verify_bezout(ctx, r, &current, prime, &proof.coprime)?;
    demand(
        proof.coprime.gcd == r.one(),
        Code::VerificationFailed,
        "valuation exact terminal coprimality",
    )
}

/// v_P(f) with its evidence (TypeScript's `AlgebraicValuation`).
#[derive(Clone, Debug)]
pub struct Valuation {
    /// The place.
    pub place: Rc<Place>,
    /// f.
    pub input: Alg<Element>,
    /// f's coordinates in the place's order.
    pub coordinates: Vec<CurveScalar>,
    /// The LCM chain of their denominators.
    pub denominators: Denominators<CurveConstant>,
    /// δ·f's coordinates.
    pub integral: Vec<CurveScalar>,
    /// The multiplication-by-δf matrix.
    pub norm_matrix: Matrix<CurveScalar>,
    /// Its inverse (compared by value).
    pub norm_inverse: Matrix<CurveScalar>,
    /// v_p(N), N = det of the norm matrix.
    pub norm_order: PolynomialOrder,
    /// v_p(δ).
    pub denominator_order: PolynomialOrder,
    /// The order as an ideal.
    pub unit: CurveIdeal,
    /// P, P², …, the first power not containing δf included.
    pub powers: Vec<IdealProduct>,
    /// The number of powers containing δf.
    pub integral_order: u64,
    /// v_P(f) = integral_order − e·v_p(δ).
    pub value: i64,
}

fn integral_coordinates(
    ctx: &mut Ctx,
    f: &crate::alg_curve::CurveField<'_>,
    coordinates: &[CurveScalar],
    denominator: &Poly<CurveConstant>,
) -> Res<Vec<CurveScalar>> {
    let scale = f.from_poly(denominator.clone());
    ctx.allocate(coordinates.len() as u64)?;
    let mut out = Vec::with_capacity(coordinates.len());
    for v in coordinates {
        out.push(f.mul(ctx, v, &scale)?);
    }
    Ok(out)
}

/// Multiplication by a vector in an order's basis, as a matrix (TypeScript's `normMatrix`).
pub fn norm_matrix(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    infinity: bool,
    integral: &[CurveScalar],
) -> Res<Matrix<CurveScalar>> {
    let order = orders.of(infinity);
    let f = s.chart_of(infinity);
    let n = order.lattice.dimension;
    ctx.allocate((n * n) as u64)?;
    let mut columns = Vec::with_capacity(n);
    for j in 0..n {
        let unit = alg_ideal::unit_vector(f, order, j);
        columns.push(alg_ideal::multiply_vectors(ctx, f, order, integral, &unit)?);
    }
    Ok((0..n).map(|i| columns.iter().map(|c| c[i].clone()).collect()).collect())
}

/// TypeScript's `verifyUnitCurveIdeal`: the ideal is the order.
pub fn verify_unit_ideal(ctx: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, ideal: &CurveIdeal) -> Res<()> {
    let f = s.chart_of(ideal.infinity);
    let n = ideal.lattice.dimension;
    ctx.allocate((n * n) as u64)?;
    let identity: Matrix<CurveScalar> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect();
    alg_ideal::reconstruct_ideal(ctx, s, orders, ideal.infinity, &identity, &ideal.lattice).map(|_| ())
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

/// v_P(f) (TypeScript's `algebraicValuationWithin`).
pub fn valuation(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    input: &Alg<Element>,
) -> Res<Valuation> {
    demand(
        !s.owner.is_zero(input),
        Code::InvalidInput,
        "zero has no finite valuation",
    )?;
    let orders = orders_of(curve);
    let infinity = place.infinity;
    let order = orders.of(infinity);
    let f = s.chart_of(infinity);
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, input)?;
    let denominator_list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    let denominators = alg_lattice::denominators(ctx, &s.rules, &f.ring, &denominator_list)?;
    let integral = integral_coordinates(ctx, f, &coordinates, &denominators.common)?;
    let matrix = norm_matrix(ctx, s, orders, infinity, &integral)?;
    let Some((inverse, determinant)) = invert_determinant(ctx, f, &matrix)? else {
        return fail(Code::VerificationFailed, "nonzero function norm");
    };
    demand(
        determinant.denominator().degree() == 0,
        Code::VerificationFailed,
        "integral function polynomial norm",
    )?;
    let norm_order = polynomial_order(ctx, &f.ring, determinant.numerator(), &place.prime)?;
    let denominator_order = polynomial_order(ctx, &f.ring, &denominators.common, &place.prime)?;
    let unit = alg_ideal::unit_ideal(ctx, s, orders, infinity)?;
    let upper = norm_order.order() / place.residue_degree.max(1);
    let mut powers = Vec::new();
    let mut power = unit.clone();
    let mut integral_order = 0u64;
    loop {
        let step = alg_ideal::multiply_ideals(ctx, s, orders, &power, &place.ideal)?;
        ctx.allocate(1)?;
        power = step.result.clone();
        powers.push(step);
        if !alg_ideal::contains(ctx, s, infinity, &power.lattice, &integral)? {
            break;
        }
        integral_order += 1;
        demand(
            integral_order <= upper,
            Code::VerificationFailed,
            "valuation norm bound",
        )?;
    }
    let value = value_of(integral_order, place.ramification, denominator_order.order())?;
    Ok(Valuation {
        place: place.clone(),
        input: input.clone(),
        coordinates,
        denominators,
        integral,
        norm_matrix: matrix,
        norm_inverse: inverse,
        norm_order,
        denominator_order,
        unit,
        powers,
        integral_order,
        value,
    })
}

fn value_of(integral_order: u64, ramification: u64, denominator_order: u64) -> Res<i64> {
    // Both are at most n·deg of a polynomial: far inside i64.
    let k = i64::try_from(integral_order).unwrap_or(i64::MAX);
    let pole = i64::try_from(ramification.saturating_mul(denominator_order)).unwrap_or(i64::MAX);
    Ok(k.saturating_sub(pole))
}

/// TypeScript's `verifyAlgebraicValuationWithin`.
pub fn verify_valuation(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    input: &Alg<Element>,
    proof: &Valuation,
) -> Res<()> {
    demand(
        !s.owner.is_zero(input) && Rc::ptr_eq(&proof.place, place) && proof.input == *input,
        Code::VerificationFailed,
        "valuation exact input/place",
    )?;
    let orders = orders_of(curve);
    let infinity = place.infinity;
    let order = orders.of(infinity);
    let f = s.chart_of(infinity);
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, input)?;
    demand(
        coordinates == proof.coordinates,
        Code::VerificationFailed,
        "valuation coordinate coverage",
    )?;
    let denominator_list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    alg_lattice::verify_denominators(ctx, &s.rules, &f.ring, &denominator_list, &proof.denominators)?;
    let integral = integral_coordinates(ctx, f, &coordinates, &proof.denominators.common)?;
    demand(
        integral == proof.integral && integral.iter().all(|v| v.denominator().degree() == 0),
        Code::VerificationFailed,
        "valuation integral reconstruction",
    )?;
    let matrix = norm_matrix(ctx, s, orders, infinity, &integral)?;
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
        return fail(Code::VerificationFailed, "nonzero function norm");
    };
    demand(
        determinant.denominator().degree() == 0,
        Code::VerificationFailed,
        "valuation integral norm",
    )?;
    verify_polynomial_order(ctx, &f.ring, determinant.numerator(), &place.prime, &proof.norm_order)?;
    verify_polynomial_order(
        ctx,
        &f.ring,
        &proof.denominators.common,
        &place.prime,
        &proof.denominator_order,
    )?;
    verify_unit_ideal(ctx, s, orders, &proof.unit)?;
    demand(
        !proof.powers.is_empty(),
        Code::VerificationFailed,
        "valuation missing failed power",
    )?;
    let mut power = proof.unit.clone();
    let mut k = 0u64;
    for (i, step) in proof.powers.iter().enumerate() {
        alg_ideal::verify_product(ctx, s, orders, &power, &place.ideal, step)?;
        power = step.result.clone();
        let belongs = alg_ideal::contains(ctx, s, infinity, &power.lattice, &integral)?;
        demand(
            belongs == (i + 1 < proof.powers.len()),
            Code::VerificationFailed,
            "valuation membership/failure coverage",
        )?;
        if belongs {
            k += 1;
        }
    }
    let bound_ok = k
        .checked_mul(place.residue_degree)
        .is_some_and(|v| v <= proof.norm_order.order());
    let value = value_of(k, place.ramification, proof.denominator_order.order())?;
    demand(
        k == proof.integral_order && bound_ok && proof.value == value,
        Code::VerificationFailed,
        "valuation exact integer mapping",
    )
}

#[cfg(test)]
mod tests;
