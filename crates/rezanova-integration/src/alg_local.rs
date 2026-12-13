// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L22 (PORT4 G10): local parameters, uniformizers and local expansions at places (ports of `core/algebraic-local.ts`
//! and `core/algebraic-covered-uniformizer.ts`).
//!
//! - The local parameter: the first element of the place ideal's power basis whose valuation is 1 (P localizes to a
//!   principal maximal ideal, so one of its basis elements generates it).
//! - The covered uniformizer: the base prime itself when e = 1 (v_P(p) = e), else the local parameter.
//! - The expansion of a regular function to precision m: the quotient O/Pᵐ by its Hermite slots, the lifts
//!   θʲ·ρⁱ·πᵏ (θ the residue algebra's seed element, ρ the chart variable, π the parameter), their coordinate matrix
//!   inverted over C, the input's denominator order, the extended power P^(m + e·v_p(δ)), the digits by one linear solve
//!   over C, the residue digits, the lift, and the error's valuation ≥ m.

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_ideal::{self, CurveIdeal, IdealPower, Orders};
use crate::alg_lattice::{self, Denominators};
use crate::alg_matrix::{Matrix, invert_determinant, multiply, transpose};
use crate::alg_place::Place;
use crate::alg_valuation::{self, PolynomialOrder, Valuation, polynomial_order, verify_polynomial_order};
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Poly, divide};
use crate::rational::Rational;
use crate::tower::Element;

/// A uniformizer with its valuation (TypeScript's `AlgebraicLocalParameter`).
#[derive(Clone, Debug)]
pub struct LocalParameter {
    /// The power-basis index.
    pub index: usize,
    /// The function.
    pub value: Alg<Element>,
    /// v_P(value) = 1.
    pub valuation: Valuation,
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn parameter_value(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Place,
    index: usize,
) -> Res<Alg<Element>> {
    let basis = alg_ideal::power_basis(ctx, s, orders_of(curve), &place.ideal)?;
    let Some(row) = basis.get(index) else {
        return fail(Code::VerificationFailed, "local parameter basis index");
    };
    s.order_native(ctx, &curve.coordinates, place.infinity, row)
}

/// TypeScript's `algebraicLocalParameterWithin`.
pub fn local_parameter(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
) -> Res<LocalParameter> {
    for index in 0..place.ideal.lattice.dimension {
        let value = parameter_value(ctx, s, curve, place, index)?;
        let valuation = alg_valuation::valuation(ctx, s, curve, place, &value)?;
        if valuation.value == 1 {
            return Ok(LocalParameter {
                index,
                value,
                valuation,
            });
        }
    }
    fail(Code::VerificationFailed, "complete maximal ideal lacks a uniformizer")
}

/// TypeScript's `verifyAlgebraicLocalParameterWithin`.
pub fn verify_local_parameter(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    proof: &LocalParameter,
) -> Res<()> {
    let expected = parameter_value(ctx, s, curve, place, proof.index)?;
    demand(
        proof.value == expected,
        Code::VerificationFailed,
        "local parameter native conversion",
    )?;
    alg_valuation::verify_valuation(ctx, s, curve, place, &proof.value, &proof.valuation)?;
    demand(
        proof.valuation.value == 1,
        Code::VerificationFailed,
        "local parameter exact order one",
    )
}

// ---- Covered uniformizers (TypeScript's `algebraic-covered-uniformizer`). ----

/// A uniformizer at a place of a complete decomposition (TypeScript's `AlgebraicCoveredUniformizer`).
#[derive(Clone, Debug)]
pub enum CoveredUniformizer {
    /// e = 1: the base prime, of order e = 1.
    BasePrime {
        /// p (at infinity u = 1/x) as a function.
        value: Alg<Element>,
    },
    /// e > 1: the local parameter.
    IdealBasis {
        /// The function.
        value: Alg<Element>,
        /// Its evidence.
        evidence: Box<LocalParameter>,
    },
}

fn base_prime_value(ctx: &mut Ctx, s: &CurveSetting<'_>, place: &Place) -> Res<Alg<Element>> {
    let f = s.chart_of(place.infinity);
    let value = f.from_poly(place.prime.clone());
    let scalar = if place.infinity {
        s.reciprocal(ctx, &s.scalar, &value)?
    } else {
        value
    };
    s.scalar_native(ctx, &scalar)
}

/// TypeScript's `constructAlgebraicCoveredUniformizerWithin`.
pub fn covered_uniformizer(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
) -> Res<CoveredUniformizer> {
    ctx.allocate(4)?;
    if place.ramification == 1 {
        return Ok(CoveredUniformizer::BasePrime {
            value: base_prime_value(ctx, s, place)?,
        });
    }
    let evidence = local_parameter(ctx, s, curve, place)?;
    Ok(CoveredUniformizer::IdealBasis {
        value: evidence.value.clone(),
        evidence: Box::new(evidence),
    })
}

/// TypeScript's `verifyAlgebraicCoveredUniformizerWithin`.
pub fn verify_covered_uniformizer(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    proof: &CoveredUniformizer,
) -> Res<()> {
    match proof {
        CoveredUniformizer::BasePrime { value } => {
            let expected = base_prime_value(ctx, s, place)?;
            demand(
                place.ramification == 1 && *value == expected,
                Code::VerificationFailed,
                "covered unramified base-prime uniformizer",
            )
        }
        CoveredUniformizer::IdealBasis { value, evidence } => {
            demand(
                *value == evidence.value,
                Code::VerificationFailed,
                "covered ideal uniformizer binding",
            )?;
            verify_local_parameter(ctx, s, curve, place, evidence)
        }
    }
}

// ---- Expansions. ----

/// A coordinate of O/Pᵐ: a row of the power's Hermite basis and a power of the variable below its diagonal degree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    /// The row.
    pub row: usize,
    /// The power.
    pub power: usize,
}

fn quotient_slots(ctx: &mut Ctx, ideal: &CurveIdeal) -> Res<Vec<Slot>> {
    let basis = &ideal.lattice.basis;
    let mut degrees = Vec::with_capacity(basis.len());
    for (i, row) in basis.iter().enumerate() {
        demand(
            row.iter().all(|v| v.denominator().degree() == 0),
            Code::VerificationFailed,
            "local integral quotient lattice",
        )?;
        let d = row.get(i).map_or(-1, |v| v.numerator().degree());
        demand(d >= 0, Code::VerificationFailed, "local quotient dimension")?;
        degrees.push(d as usize);
    }
    let size: usize = degrees.iter().sum();
    ctx.allocate(size as u64)?;
    let mut slots = Vec::with_capacity(size);
    for (row, &d) in degrees.iter().enumerate() {
        for power in 0..d {
            ctx.tick(1)?;
            slots.push(Slot { row, power });
        }
    }
    Ok(slots)
}

fn quotient_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    ideal: &CurveIdeal,
    vector: &[CurveScalar],
    slots: &[Slot],
) -> Res<Vec<CurveConstant>> {
    let r = &s.chart_of(ideal.infinity).ring;
    let n = ideal.lattice.dimension;
    demand(vector.len() == n, Code::InvalidInput, "local quotient vector")?;
    ctx.allocate((n + slots.len()) as u64)?;
    let mut remainder = Vec::with_capacity(n);
    for v in vector {
        demand(
            v.denominator().degree() == 0,
            Code::VerificationFailed,
            "local quotient polynomial input",
        )?;
        remainder.push(v.numerator().clone());
    }
    for i in 0..n {
        let row = &ideal.lattice.basis[i];
        let quotient = divide(ctx, r, &remainder[i], row[i].numerator())?.quotient;
        for j in i..n {
            let t = r.mul(ctx, &quotient, row[j].numerator())?;
            remainder[j] = r.sub(ctx, &remainder[j], &t)?;
        }
    }
    let c = &s.c;
    Ok(slots
        .iter()
        .map(|slot| {
            remainder[slot.row]
                .coefficients()
                .get(slot.power)
                .cloned()
                .unwrap_or_else(|| c.zero())
        })
        .collect())
}

fn residue_lifts(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, place: &Place) -> Res<Vec<Alg<Element>>> {
    let order = if place.infinity { &curve.infinity } else { &curve.finite };
    let owner = &s.owner;
    let mut theta = owner.zero();
    let mut seed = Rational::one();
    let step = Rational::integer(rezanova_bigint::BigInt::from(place.algebra.seed));
    for row in &order.lattice.basis {
        let b = s.order_native(ctx, &curve.coordinates, place.infinity, row)?;
        let constant = s.c.rational(ctx, &seed)?;
        let constant = s.scalar.ring.constant(ctx, constant)?;
        let k = s.scalar_native(ctx, &s.scalar.from_poly(constant))?;
        let t = owner.mul(ctx, &k, &b)?;
        theta = owner.add(ctx, &theta, &t)?;
        seed = crate::field::RationalField.mul(ctx, &seed, &step)?;
    }
    let f = s.chart_of(place.infinity);
    let variable = f.from_poly(f.ring.x(ctx)?);
    let rho_scalar = if place.infinity {
        s.reciprocal(ctx, &s.scalar, &variable)?
    } else {
        variable
    };
    let rho = s.scalar_native(ctx, &rho_scalar)?;
    let a = place.algebra.base.field(2)?.modulus()?.degree().max(0) as usize;
    let b = place.residue.field(3)?.modulus()?.degree().max(0) as usize;
    ctx.allocate((a * b) as u64)?;
    let mut values = Vec::with_capacity(a * b);
    let mut sigma_power = owner.one();
    for _ in 0..b {
        let mut rho_power = owner.one();
        for _ in 0..a {
            values.push(owner.mul(ctx, &sigma_power, &rho_power)?);
            rho_power = owner.mul(ctx, &rho_power, &rho)?;
        }
        sigma_power = owner.mul(ctx, &sigma_power, &theta)?;
    }
    Ok(values)
}

fn digit_lifts(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Place,
    parameter: &Alg<Element>,
    precision: usize,
) -> Res<Vec<Alg<Element>>> {
    let residue = residue_lifts(ctx, s, curve, place)?;
    let owner = &s.owner;
    let Some(size) = residue.len().checked_mul(precision) else {
        return fail(Code::InvalidInput, "local digit dimensions");
    };
    ctx.allocate(size as u64)?;
    let mut out = Vec::with_capacity(size);
    let mut power = owner.one();
    for _ in 0..precision {
        for r in &residue {
            out.push(owner.mul(ctx, &power, r)?);
        }
        power = owner.mul(ctx, &power, parameter)?;
    }
    Ok(out)
}

/// A regular function's expansion at a place (TypeScript's `AlgebraicLocalExpansion`).
#[derive(Clone, Debug)]
pub struct LocalExpansion {
    /// The place.
    pub place: Rc<Place>,
    /// The function.
    pub input: Alg<Element>,
    /// m.
    pub precision: u64,
    /// Its valuation (≥ 0), absent for zero.
    pub regular: Option<Valuation>,
    /// π.
    pub parameter: LocalParameter,
    /// Pᵐ.
    pub power: IdealPower,
    /// O/Pᵐ's coordinates.
    pub slots: Vec<Slot>,
    /// θʲ·ρⁱ·πᵏ.
    pub lifts: Vec<Alg<Element>>,
    /// The lifts' coordinate matrix.
    pub digit_matrix: Matrix<CurveConstant>,
    /// Its inverse over C (compared by value).
    pub digit_inverse: Matrix<CurveConstant>,
    /// The input's denominators.
    pub denominators: Denominators<CurveConstant>,
    /// v_p(δ).
    pub denominator_order: PolynomialOrder,
    /// P^(m + e·v_p(δ)).
    pub extended: IdealPower,
    /// Its coordinates.
    pub extended_slots: Vec<Slot>,
    /// The digits' solve over C.
    pub elimination: LinearSolution<CurveConstant>,
    /// The digits over C.
    pub coefficients: Vec<CurveConstant>,
    /// The residue digits.
    pub digits: Vec<Alg<Rational>>,
    /// Σ digits · lifts.
    pub lift: Alg<Element>,
    /// v_P(input − lift) ≥ m, absent when they are equal.
    pub error: Option<Valuation>,
}

#[allow(clippy::too_many_arguments)]
fn request(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Place,
    input: &Alg<Element>,
    denominators: &Denominators<CurveConstant>,
    lifts: &[Alg<Element>],
    extended: &CurveIdeal,
    slots: &[Slot],
) -> Res<LinearSystem<CurveConstant>> {
    let order = if place.infinity { &curve.infinity } else { &curve.finite };
    let f = s.chart_of(place.infinity);
    let scale = f.from_poly(denominators.common.clone());
    let scaled = |ctx: &mut Ctx, value: &Alg<Element>| -> Res<Vec<CurveScalar>> {
        let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, value)?;
        let mut out = Vec::with_capacity(coordinates.len());
        for c in &coordinates {
            out.push(f.mul(ctx, &scale, c)?);
        }
        Ok(out)
    };
    let mut columns = Vec::with_capacity(lifts.len());
    for v in lifts {
        let vector = scaled(ctx, v)?;
        columns.push(quotient_coordinates(ctx, s, extended, &vector, slots)?);
    }
    let target = scaled(ctx, input)?;
    let rhs = quotient_coordinates(ctx, s, extended, &target, slots)?;
    Ok(LinearSystem {
        columns: lifts.len(),
        matrix: transpose(ctx, &columns, slots.len())?,
        rhs,
    })
}

fn digits_of(
    ctx: &mut Ctx,
    place: &Place,
    coefficients: &[CurveConstant],
    precision: usize,
) -> Res<Vec<Alg<Rational>>> {
    let base = &place.algebra.base;
    let c = base.field(1)?;
    let k = base.field(2)?;
    let field = place.residue.field(3)?;
    let a = k.modulus()?.degree().max(0) as usize;
    let b = field.modulus()?.degree().max(0) as usize;
    ctx.allocate((precision * (a * b + b)) as u64)?;
    let mut out = Vec::with_capacity(precision);
    for j in 0..precision {
        let mut level2 = Vec::with_capacity(b);
        for kk in 0..b {
            let coefficients: Vec<CurveConstant> = (0..a)
                .map(|i| {
                    coefficients
                        .get(j * a * b + kk * a + i)
                        .cloned()
                        .unwrap_or_else(|| c.zero())
                })
                .collect();
            let p = base.ring(1, "rho")?.make(ctx, coefficients)?;
            level2.push(k.make(ctx, p)?);
        }
        let p = place.residue.ring(2, "sigma")?.make(ctx, level2)?;
        out.push(field.make(ctx, p)?);
    }
    Ok(out)
}

fn precision_size(precision: u64) -> Res<usize> {
    match usize::try_from(precision) {
        Ok(m) if precision <= 1u64 << 53 => Ok(m),
        _ => fail(Code::InvalidInput, "local-precision-index"),
    }
}

fn digit_matrix(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Place,
    power: &CurveIdeal,
    lifts: &[Alg<Element>],
    slots: &[Slot],
) -> Res<Matrix<CurveConstant>> {
    let order = if place.infinity { &curve.infinity } else { &curve.finite };
    let mut columns = Vec::with_capacity(lifts.len());
    for v in lifts {
        let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, v)?;
        columns.push(quotient_coordinates(ctx, s, power, &coordinates, slots)?);
    }
    transpose(ctx, &columns, slots.len())
}

/// TypeScript's `expandAlgebraicPlaceWithin`.
pub fn expand(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    input: &Alg<Element>,
    precision: u64,
) -> Res<LocalExpansion> {
    let m = precision_size(precision)?;
    let orders = orders_of(curve);
    let order = if place.infinity { &curve.infinity } else { &curve.finite };
    let f = s.chart_of(place.infinity);
    let regular = if s.owner.is_zero(input) {
        None
    } else {
        Some(alg_valuation::valuation(ctx, s, curve, place, input)?)
    };
    demand(
        regular.as_ref().is_none_or(|v| v.value >= 0),
        Code::InvalidInput,
        "local expansion requires a regular function",
    )?;
    let parameter = local_parameter(ctx, s, curve, place)?;
    let Ok(exponent) = i64::try_from(precision) else {
        return fail(Code::InvalidInput, "local-precision-index");
    };
    let power = alg_ideal::power_ideal(ctx, s, orders, &place.ideal, exponent)?;
    let slots = quotient_slots(ctx, &power.result)?;
    let lifts = digit_lifts(ctx, s, curve, place, &parameter.value, m)?;
    let matrix = digit_matrix(ctx, s, curve, place, &power.result, &lifts, &slots)?;
    let inverse = invert_determinant(ctx, &s.c, &matrix)?;
    let expected = precision.checked_mul(place.degree);
    let Some((digit_inverse, _)) = inverse.filter(|_| expected == Some(slots.len() as u64)) else {
        return fail(Code::VerificationFailed, "complete local digit basis");
    };
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, input)?;
    let list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    let denominators = alg_lattice::denominators(ctx, &s.rules, &f.ring, &list)?;
    let denominator_order = polynomial_order(ctx, &f.ring, &denominators.common, &place.prime)?;
    let r = place.ramification.saturating_mul(denominator_order.order());
    let Some(total) = i64::try_from(r).ok().and_then(|r| exponent.checked_add(r)) else {
        return fail(Code::InvalidInput, "local-precision-index");
    };
    let extended = alg_ideal::power_ideal(ctx, s, orders, &place.ideal, total)?;
    let extended_slots = quotient_slots(ctx, &extended.result)?;
    let system = request(
        ctx,
        s,
        curve,
        place,
        input,
        &denominators,
        &lifts,
        &extended.result,
        &extended_slots,
    )?;
    let elimination = solve_linear_system(ctx, &s.c, &system)?;
    let coefficients = match &elimination.outcome {
        Outcome::Consistent { particular, nullspace } if nullspace.is_empty() => particular.clone(),
        _ => return fail(Code::VerificationFailed, "complete regular local lift"),
    };
    let digits = digits_of(ctx, place, &coefficients, m)?;
    let lift = combine(ctx, s, &coefficients, &lifts)?;
    let difference = s.owner.sub(ctx, input, &lift)?;
    let error = if s.owner.is_zero(&difference) {
        None
    } else {
        Some(alg_valuation::valuation(ctx, s, curve, place, &difference)?)
    };
    let Ok(m_i64) = i64::try_from(precision) else {
        return fail(Code::InvalidInput, "local-precision-index");
    };
    demand(
        error.as_ref().is_none_or(|e| e.value >= m_i64),
        Code::VerificationFailed,
        "local remainder precision",
    )?;
    Ok(LocalExpansion {
        place: place.clone(),
        input: input.clone(),
        precision,
        regular,
        parameter,
        power,
        slots,
        lifts,
        digit_matrix: matrix,
        digit_inverse,
        denominators,
        denominator_order,
        extended,
        extended_slots,
        elimination,
        coefficients,
        digits,
        lift,
        error,
    })
}

fn combine(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    coefficients: &[CurveConstant],
    lifts: &[Alg<Element>],
) -> Res<Alg<Element>> {
    let mut lift = s.owner.zero();
    for (k, v) in coefficients.iter().zip(lifts) {
        let scalar = s.scalar.from_coefficient(ctx, k.clone())?;
        let native = s.scalar_native(ctx, &scalar)?;
        let t = s.owner.mul(ctx, &native, v)?;
        lift = s.owner.add(ctx, &lift, &t)?;
    }
    Ok(lift)
}

/// TypeScript's `verifyAlgebraicLocalExpansionWithin`.
pub fn verify_expansion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    place: &Rc<Place>,
    input: &Alg<Element>,
    precision: u64,
    proof: &LocalExpansion,
) -> Res<()> {
    let m = precision_size(precision)?;
    let orders = orders_of(curve);
    let order = if place.infinity { &curve.infinity } else { &curve.finite };
    let f = s.chart_of(place.infinity);
    demand(
        Rc::ptr_eq(&proof.place, place) && proof.precision == precision && proof.input == *input,
        Code::VerificationFailed,
        "local expansion exact request",
    )?;
    match &proof.regular {
        None => demand(
            s.owner.is_zero(input),
            Code::VerificationFailed,
            "local zero regularity",
        )?,
        Some(v) => {
            alg_valuation::verify_valuation(ctx, s, curve, place, input, v)?;
            demand(v.value >= 0, Code::VerificationFailed, "local regularity")?;
        }
    }
    verify_local_parameter(ctx, s, curve, place, &proof.parameter)?;
    let Ok(exponent) = i64::try_from(precision) else {
        return fail(Code::InvalidInput, "local-precision-index");
    };
    alg_ideal::verify_power(ctx, s, orders, &place.ideal, exponent, &proof.power)?;
    let slots = quotient_slots(ctx, &proof.power.result)?;
    let lifts = digit_lifts(ctx, s, curve, place, &proof.parameter.value, m)?;
    demand(
        precision.checked_mul(place.degree) == Some(slots.len() as u64) && slots == proof.slots && lifts == proof.lifts,
        Code::VerificationFailed,
        "local full filtered basis coverage",
    )?;
    let matrix = digit_matrix(ctx, s, curve, place, &proof.power.result, &lifts, &slots)?;
    demand(
        matrix == proof.digit_matrix,
        Code::VerificationFailed,
        "matrix inverse coverage",
    )?;
    let product = multiply(ctx, &s.c, &matrix, &proof.digit_inverse, matrix.len())?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { s.c.one() } else { s.c.zero() };
            demand(*v == expected, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, order, input)?;
    let list: Vec<Poly<CurveConstant>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    alg_lattice::verify_denominators(ctx, &s.rules, &f.ring, &list, &proof.denominators)?;
    verify_polynomial_order(
        ctx,
        &f.ring,
        &proof.denominators.common,
        &place.prime,
        &proof.denominator_order,
    )?;
    let r = place.ramification.saturating_mul(proof.denominator_order.order());
    let Some(total) = i64::try_from(r).ok().and_then(|r| exponent.checked_add(r)) else {
        return fail(Code::InvalidInput, "local-precision-index");
    };
    alg_ideal::verify_power(ctx, s, orders, &place.ideal, total, &proof.extended)?;
    let extended_slots = quotient_slots(ctx, &proof.extended.result)?;
    demand(
        extended_slots == proof.extended_slots,
        Code::VerificationFailed,
        "local denominator-clearing coverage",
    )?;
    let system = request(
        ctx,
        s,
        curve,
        place,
        input,
        &proof.denominators,
        &lifts,
        &proof.extended.result,
        &extended_slots,
    )?;
    verify_linear_solution(ctx, &s.c, &system, &proof.elimination)?;
    let unique = match &proof.elimination.outcome {
        Outcome::Consistent { particular, nullspace } => nullspace.is_empty() && *particular == proof.coefficients,
        Outcome::Inconsistent { .. } => false,
    };
    demand(
        unique && proof.coefficients.len() == lifts.len(),
        Code::VerificationFailed,
        "local unique coefficients",
    )?;
    let digits = digits_of(ctx, place, &proof.coefficients, m)?;
    demand(
        digits == proof.digits,
        Code::VerificationFailed,
        "local residue digit mapping",
    )?;
    let lift = combine(ctx, s, &proof.coefficients, &lifts)?;
    demand(
        lift == proof.lift,
        Code::VerificationFailed,
        "local exact lift reconstruction",
    )?;
    let difference = s.owner.sub(ctx, input, &lift)?;
    match &proof.error {
        None => demand(
            s.owner.is_zero(&difference),
            Code::VerificationFailed,
            "local exact zero error",
        ),
        Some(e) => {
            alg_valuation::verify_valuation(ctx, s, curve, place, &difference, e)?;
            demand(
                e.value >= exponent,
                Code::VerificationFailed,
                "local remainder precision",
            )
        }
    }
}

#[cfg(test)]
mod tests;
