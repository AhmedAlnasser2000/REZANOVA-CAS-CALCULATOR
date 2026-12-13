// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L22 (PORT4 G10): Riemann–Roch spaces of divisors and principality (ports of `core/algebraic-riemann-roch.ts`,
//! `core/algebraic-rr-constant-projection.ts`, `core/algebraic-principality.ts` and `core/algebraic-rr-principality.ts`).
//!
//! - L(D): on each chart the order times Π P^(−c) over D's places on that chart (ideal powers, then products, in D's
//!   entry order), the product's power basis as a lattice; G9's Hess reduction on the two lattices; the reduced rows'
//!   inverse over C(x); the space's basis as functions; the construction's conditions.
//! - A value's coordinates in L(D): the inverse applied to its coordinates, each a polynomial of degree ≤ −wᵢ, read at
//!   Hess's indices, the value rebuilt exactly.
//! - The constant projection: the coordinates of 1 remove the constant direction from a particular solution.
//! - Principality: degree ≠ 0, not principal; otherwise L(−D): empty, not principal; else its first basis element is a
//!   witness (its principal divisor demanded equal to D in the first rule; implied by degree in the second).

extern crate alloc;

use alloc::boxed::Box;
use alloc::format;
use alloc::vec::Vec;

use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources, verify_conditions};
use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_divisor::{self, Divisor, DivisorEntry, PrincipalDivisor};
use crate::alg_hess::{HessSpace, solve_hess, verify_hess};
use crate::alg_ideal::{self, CurveIdeal, IdealPower, IdealProduct, Orders};
use crate::alg_lattice::{self, Lattice};
use crate::alg_matrix::{Matrix, invert_determinant, multiply, transpose};
use crate::alg_residue::combine_columns;
use crate::alg_valuation::verify_unit_ideal;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::tower::Element;

/// One place's factor of a chart's ideal.
#[derive(Clone, Debug)]
pub struct LatticeComponent {
    /// The entry's index in the divisor.
    pub index: usize,
    /// P^(−c).
    pub power: IdealPower,
    /// The running product times it.
    pub product: IdealProduct,
}

/// One chart's ideal of a divisor and its lattice (TypeScript's `AlgebraicDivisorLattice`).
#[derive(Clone, Debug)]
pub struct DivisorLattice {
    /// The chart.
    pub infinity: bool,
    /// The order.
    pub unit: CurveIdeal,
    /// The factors, in the divisor's order.
    pub components: Vec<LatticeComponent>,
    /// The product.
    pub ideal: CurveIdeal,
    /// Its power basis as a lattice.
    pub lattice: Lattice<CurveConstant>,
}

/// L(D) (TypeScript's `AlgebraicRiemannRoch`).
#[derive(Clone, Debug)]
pub struct RiemannRoch {
    /// D.
    pub divisor: Divisor,
    /// The finite chart's lattice.
    pub finite: DivisorLattice,
    /// The infinity chart's lattice.
    pub infinity: DivisorLattice,
    /// Hess's reduction.
    pub hess: HessSpace<CurveConstant>,
    /// The inverse of the reduced rows' transpose over C(x) (compared by value).
    pub inverse: Matrix<CurveScalar>,
    /// The basis as functions.
    pub basis: Vec<Alg<Element>>,
    /// ℓ(D).
    pub dimension: usize,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

fn orders_of(curve: &AlgebraicCurve) -> Orders<'_> {
    Orders {
        finite: &curve.finite,
        infinity: &curve.infinity,
    }
}

fn divisor_lattice(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    infinity: bool,
) -> Res<DivisorLattice> {
    let orders = orders_of(curve);
    let unit = alg_ideal::unit_ideal(ctx, s, orders, infinity)?;
    let mut components = Vec::new();
    let mut ideal = unit.clone();
    for (index, e) in divisor.entries.iter().enumerate() {
        if e.place.infinity != infinity {
            continue;
        }
        let Some(exponent) = e.coefficient.checked_neg() else {
            return fail(Code::InvalidInput, "divisor coefficient size");
        };
        let power = alg_ideal::power_ideal(ctx, s, orders, &e.place.ideal, exponent)?;
        let product = alg_ideal::multiply_ideals(ctx, s, orders, &ideal, &power.result)?;
        ctx.allocate(4)?;
        ideal = product.result.clone();
        components.push(LatticeComponent { index, power, product });
    }
    let rows = alg_ideal::power_basis(ctx, s, orders, &ideal)?;
    let lattice = alg_lattice::lattice(ctx, &s.rules, s.chart_of(infinity), &rows, curve.coordinates.degree)?;
    Ok(DivisorLattice {
        infinity,
        unit,
        components,
        ideal,
        lattice,
    })
}

fn verify_divisor_lattice(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    infinity: bool,
    proof: &DivisorLattice,
) -> Res<()> {
    let orders = orders_of(curve);
    demand(
        proof.infinity == infinity && proof.unit.infinity == infinity,
        Code::VerificationFailed,
        "divisor lattice chart",
    )?;
    verify_unit_ideal(ctx, s, orders, &proof.unit)?;
    let mut ideal = proof.unit.clone();
    let mut k = 0;
    for (i, e) in divisor.entries.iter().enumerate() {
        if e.place.infinity != infinity {
            continue;
        }
        let Some(component) = proof.components.get(k).filter(|c| c.index == i) else {
            return fail(Code::VerificationFailed, "divisor lattice full place coverage");
        };
        k += 1;
        let Some(exponent) = e.coefficient.checked_neg() else {
            return fail(Code::InvalidInput, "divisor coefficient size");
        };
        alg_ideal::verify_power(ctx, s, orders, &e.place.ideal, exponent, &component.power)?;
        alg_ideal::verify_product(ctx, s, orders, &ideal, &component.power.result, &component.product)?;
        ideal = component.product.result.clone();
    }
    demand(
        k == proof.components.len() && ideal == proof.ideal,
        Code::VerificationFailed,
        "divisor lattice complete product",
    )?;
    let rows = alg_ideal::power_basis(ctx, s, orders, &ideal)?;
    alg_lattice::verify_lattice(
        ctx,
        &s.rules,
        s.chart_of(infinity),
        &rows,
        curve.coordinates.degree,
        &proof.lattice,
    )
}

fn sources(ctx: &mut Ctx, s: &CurveSetting<'_>, basis: &[Alg<Element>]) -> Res<Vec<ConditionSource<Element>>> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut out = construction_sources(ctx, tower, h)?;
    ctx.allocate(basis.len() as u64)?;
    for (i, value) in basis.iter().enumerate() {
        out.push(ConditionSource {
            level: h,
            value: value.clone(),
            path: format!("riemann-roch.basis.{i}"),
            nonzero: false,
        });
    }
    Ok(out)
}

/// L(D) (TypeScript's `solveAlgebraicRiemannRochWithin`).
pub fn riemann_roch(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
) -> Res<RiemannRoch> {
    let finite = divisor_lattice(ctx, s, curve, divisor, false)?;
    let infinity = divisor_lattice(ctx, s, curve, divisor, true)?;
    let hess = solve_hess(ctx, &s.rules, &s.scalar, &finite.lattice, &s.chart, &infinity.lattice)?;
    let n = curve.coordinates.degree;
    let transposed = transpose(ctx, &hess.reduced, n)?;
    let Some((inverse, _)) = invert_determinant(ctx, &s.scalar, &transposed)? else {
        return fail(Code::VerificationFailed, "Riemann–Roch reduced field basis");
    };
    let mut basis = Vec::with_capacity(hess.basis.len());
    for vector in &hess.basis {
        basis.push(s.native(ctx, &curve.coordinates, vector)?);
    }
    let sources = sources(ctx, s, &basis)?;
    let conditions = conditions(ctx, s.owner.tower, s.owner.h, &sources)?;
    let dimension = basis.len();
    Ok(RiemannRoch {
        divisor: divisor.clone(),
        finite,
        infinity,
        hess,
        inverse,
        basis,
        dimension,
        conditions,
    })
}

/// TypeScript's `verifyAlgebraicRiemannRochWithin`.
pub fn verify_riemann_roch(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    proof: &RiemannRoch,
) -> Res<()> {
    alg_divisor::verify_divisor(ctx, s, &divisor.input, divisor)?;
    verify_divisor_lattice(ctx, s, curve, divisor, false, &proof.finite)?;
    verify_divisor_lattice(ctx, s, curve, divisor, true, &proof.infinity)?;
    verify_hess(
        ctx,
        &s.rules,
        &s.scalar,
        &proof.finite.lattice,
        &s.chart,
        &proof.infinity.lattice,
        &proof.hess,
    )?;
    let n = curve.coordinates.degree;
    let transposed = transpose(ctx, &proof.hess.reduced, n)?;
    let product = multiply(ctx, &s.scalar, &transposed, &proof.inverse, n)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let expected = if i == j { s.scalar.one() } else { s.scalar.zero() };
            demand(*v == expected, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    demand(
        proof.dimension == proof.hess.basis.len() && proof.basis.len() == proof.dimension,
        Code::VerificationFailed,
        "Riemann–Roch complete dimension",
    )?;
    for (value, vector) in proof.basis.iter().zip(&proof.hess.basis) {
        let expected = s.native(ctx, &curve.coordinates, vector)?;
        demand(
            *value == expected,
            Code::VerificationFailed,
            "Riemann–Roch native basis conversion",
        )?;
    }
    let sources = sources(ctx, s, &proof.basis)?;
    verify_conditions(ctx, s.owner.tower, s.owner.h, &sources, &proof.conditions)
}

/// A value's coordinates in L(D)'s basis (TypeScript's `algebraicRiemannRochCoordinatesWithin`).
pub fn riemann_roch_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    proof: &RiemannRoch,
    value: &Alg<Element>,
) -> Res<Vec<CurveConstant>> {
    let f = &s.scalar;
    let vector = s.coordinates(ctx, &curve.coordinates, value)?;
    ctx.allocate((vector.len() + proof.dimension) as u64)?;
    let mut polynomials = Vec::with_capacity(proof.inverse.len());
    for (i, row) in proof.inverse.iter().enumerate() {
        let mut out = f.zero();
        for (a, b) in row.iter().zip(&vector) {
            let t = f.mul(ctx, a, b)?;
            out = f.add(ctx, &out, &t)?;
        }
        let bound = proof.hess.weights.get(i).map_or(i64::MIN, |w| -w);
        demand(
            out.denominator().degree() == 0 && (out.numerator().is_zero() || out.numerator().degree() as i64 <= bound),
            Code::InvalidInput,
            "value outside complete Riemann–Roch space",
        )?;
        polynomials.push(out.numerator().clone());
    }
    let c = &s.c;
    let mut result = Vec::with_capacity(proof.hess.indices.len());
    for &(row, power) in &proof.hess.indices {
        let p = polynomials.get(row);
        result.push(
            p.and_then(|p| p.coefficients().get(power))
                .cloned()
                .unwrap_or_else(|| c.zero()),
        );
    }
    let mut rebuilt = s.owner.zero();
    for (coefficient, b) in result.iter().zip(&proof.basis) {
        let scalar = f.from_coefficient(ctx, coefficient.clone())?;
        let native = s.scalar_native(ctx, &scalar)?;
        let term = s.owner.mul(ctx, &native, b)?;
        rebuilt = s.owner.add(ctx, &rebuilt, &term)?;
    }
    demand(
        *value == rebuilt,
        Code::VerificationFailed,
        "Riemann–Roch exact coordinate reconstruction",
    )?;
    Ok(result)
}

// ---- The constant projection (TypeScript's `algebraic-rr-constant-projection`). ----

/// A particular solution with the constant direction removed (TypeScript's `AlgebraicConstantProjection`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantProjection {
    /// The function.
    pub primitive: Alg<Element>,
    /// Its coordinates.
    pub coordinates: Vec<CurveConstant>,
    /// The coordinates of 1.
    pub constant_coordinates: Vec<CurveConstant>,
    /// The first nonzero coordinate of 1.
    pub projection_index: usize,
}

/// TypeScript's `normalizeAlgebraicPrimitiveCoordinates`: ℓ(1) = 1 on the first nonzero coordinate of 1.
pub fn constant_projection(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    space: &RiemannRoch,
    particular: &[CurveConstant],
) -> Res<ConstantProjection> {
    let c = &s.c;
    let one = s.owner.one();
    let constant_coordinates = riemann_roch_coordinates(ctx, s, curve, space, &one)?;
    let index = constant_coordinates.iter().position(|v| !c.is_zero(v));
    let Some(projection_index) = index.filter(|_| particular.len() == space.dimension) else {
        return fail(
            Code::VerificationFailed,
            "complete primitive constant projection dimensions",
        );
    };
    let scalar = c.exact_divide(
        ctx,
        &particular[projection_index],
        &constant_coordinates[projection_index],
    )?;
    ctx.allocate(particular.len() as u64 + 4)?;
    let mut coordinates = Vec::with_capacity(particular.len());
    for (v, k) in particular.iter().zip(&constant_coordinates) {
        let t = c.mul(ctx, &scalar, k)?;
        coordinates.push(c.sub(ctx, v, &t)?);
    }
    let primitive = combine_columns(ctx, s, &coordinates, &space.basis)?;
    Ok(ConstantProjection {
        primitive,
        coordinates,
        constant_coordinates,
        projection_index,
    })
}

/// TypeScript's `verifyAlgebraicConstantProjection`.
pub fn verify_constant_projection(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    space: &RiemannRoch,
    particular: &[CurveConstant],
    proof: &ConstantProjection,
) -> Res<()> {
    let expected = constant_projection(ctx, s, curve, space, particular)?;
    demand(
        *proof == expected,
        Code::VerificationFailed,
        "complete canonical primitive constant projection",
    )
}

// ---- Principality (TypeScript's `algebraic-principality` and `algebraic-rr-principality`). ----

/// TypeScript's rule name for the Riemann–Roch principality decision.
pub const PRINCIPALITY_RULE: &str = "algebraic-principality-riemann-roch-v1";

/// A principality decision (TypeScript's `AlgebraicPrincipality`).
#[derive(Clone, Debug)]
pub enum Principality {
    /// deg D ≠ 0.
    NonzeroDegree,
    /// L(−D) = 0.
    ZeroSpace {
        /// −D.
        negative: Divisor,
        /// L(−D).
        space: Box<RiemannRoch>,
    },
    /// D = div(witness).
    Principal {
        /// −D.
        negative: Divisor,
        /// L(−D).
        space: Box<RiemannRoch>,
        /// Its first basis element.
        witness: Alg<Element>,
        /// div(witness), demanded equal to D.
        principal: Box<PrincipalDivisor>,
    },
}

/// TypeScript's `decideAlgebraicPrincipalityWithin`.
pub fn decide_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
) -> Res<Principality> {
    if divisor.degree != 0 {
        return Ok(Principality::NonzeroDegree);
    }
    let negative = alg_divisor::scale_divisor(ctx, s, divisor, -1)?;
    let space = riemann_roch(ctx, s, curve, &negative)?;
    let Some(witness) = space.basis.first().cloned() else {
        return Ok(Principality::ZeroSpace {
            negative,
            space: Box::new(space),
        });
    };
    let principal = alg_divisor::principal_divisor(ctx, s, curve, &witness)?;
    demand(
        alg_divisor::equal_divisors(ctx, s, divisor, &principal.divisor)?,
        Code::VerificationFailed,
        "principality witness exact divisor",
    )?;
    Ok(Principality::Principal {
        negative,
        space: Box::new(space),
        witness,
        principal: Box::new(principal),
    })
}

fn verify_negative(ctx: &mut Ctx, s: &CurveSetting<'_>, divisor: &Divisor, negative: &Divisor) -> Res<()> {
    let mut input = Vec::with_capacity(divisor.entries.len());
    for e in &divisor.entries {
        let Some(c) = e.coefficient.checked_neg() else {
            return fail(Code::InvalidInput, "divisor coefficient size");
        };
        input.push(DivisorEntry {
            place: e.place.clone(),
            coefficient: c,
        });
    }
    alg_divisor::verify_divisor(ctx, s, &input, negative)
}

/// TypeScript's `verifyAlgebraicPrincipalityWithin`.
pub fn verify_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    decision: &Principality,
) -> Res<()> {
    alg_divisor::verify_divisor(ctx, s, &divisor.input, divisor)?;
    match decision {
        Principality::NonzeroDegree => demand(
            divisor.degree != 0,
            Code::VerificationFailed,
            "principality nonzero degree",
        ),
        Principality::ZeroSpace { negative, space } => {
            demand(
                divisor.degree == 0,
                Code::VerificationFailed,
                "principality degree-zero reduction",
            )?;
            verify_negative(ctx, s, divisor, negative)?;
            verify_riemann_roch(ctx, s, curve, negative, space)?;
            demand(
                space.dimension == 0,
                Code::VerificationFailed,
                "complete zero Riemann–Roch obstruction",
            )
        }
        Principality::Principal {
            negative,
            space,
            witness,
            principal,
        } => {
            demand(
                divisor.degree == 0,
                Code::VerificationFailed,
                "principality degree-zero reduction",
            )?;
            verify_negative(ctx, s, divisor, negative)?;
            verify_riemann_roch(ctx, s, curve, negative, space)?;
            demand(
                space.dimension > 0 && space.basis.first() == Some(witness),
                Code::VerificationFailed,
                "principality representative",
            )?;
            alg_divisor::verify_principal_divisor(ctx, s, curve, witness, principal)?;
            demand(
                alg_divisor::equal_divisors(ctx, s, divisor, &principal.divisor)?,
                Code::VerificationFailed,
                "principality complete witness equality",
            )
        }
    }
}

/// The Riemann–Roch principality decision without the witness's divisor (TypeScript's `AlgebraicRrPrincipality`).
#[derive(Clone, Debug)]
pub struct RrPrincipality {
    /// −D.
    pub negative: Divisor,
    /// L(−D).
    pub space: RiemannRoch,
    /// The first basis element when L(−D) ≠ 0: then D = div(witness) (deg 0 and div(f) − D ≥ 0 at every place).
    pub witness: Option<Alg<Element>>,
}

/// TypeScript's `decideAlgebraicRrPrincipalityWithin`.
pub fn decide_rr_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
) -> Res<RrPrincipality> {
    demand(
        divisor.degree == 0,
        Code::InvalidInput,
        "degree-zero RR principality request",
    )?;
    let negative = alg_divisor::scale_divisor(ctx, s, divisor, -1)?;
    let space = riemann_roch(ctx, s, curve, &negative)?;
    let witness = space.basis.first().cloned();
    Ok(RrPrincipality {
        negative,
        space,
        witness,
    })
}

/// TypeScript's `verifyAlgebraicRrPrincipalityWithin`.
pub fn verify_rr_principality(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    proof: &RrPrincipality,
) -> Res<()> {
    alg_divisor::verify_divisor(ctx, s, &divisor.input, divisor)?;
    demand(
        divisor.degree == 0,
        Code::VerificationFailed,
        "complete RR principality request/rule",
    )?;
    verify_negative(ctx, s, divisor, &proof.negative)?;
    verify_riemann_roch(ctx, s, curve, &proof.negative, &proof.space)?;
    match &proof.witness {
        None => demand(
            proof.space.dimension == 0,
            Code::VerificationFailed,
            "complete RR nonprincipality",
        ),
        Some(w) => demand(
            proof.space.dimension > 0 && proof.space.basis.first() == Some(w) && !s.owner.is_zero(w),
            Code::VerificationFailed,
            "complete RR principal representative",
        ),
    }
}

// ---- Independent checks (owner decision, 2026-12-12, from the outside review). ----

/// The genus from the two charts' discriminants: 2g − 2 = −2n + deg d_fin + ord_{u=0} d_∞ (Riemann–Hurwitz over C(x),
/// with Dedekind's discriminant theorem in characteristic zero: v_p(d) = Σ_{P | p} f_P·(e_P − 1)).
pub fn discriminant_genus(s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<i64> {
    let n = curve.coordinates.degree as i64;
    let finite = curve.finite.discriminant.degree();
    let infinity = curve
        .infinity
        .discriminant
        .coefficients()
        .iter()
        .position(|c| !s.c.is_zero(c));
    let (Some(at_zero), true) = (infinity, finite >= 0) else {
        return fail(Code::VerificationFailed, "nonzero chart discriminants");
    };
    let twice = finite as i64 + at_zero as i64 - 2 * n + 2;
    demand(
        twice >= 0 && twice % 2 == 0,
        Code::VerificationFailed,
        "discriminant genus parity",
    )?;
    Ok(twice / 2)
}

/// Hess's weight identity Σw = g + n − 1 − deg D and ℓ(D) = Σ max(0, 1 − w) (Hess 2002), with g from the
/// discriminants.
pub fn check_weight_identity(s: &CurveSetting<'_>, curve: &AlgebraicCurve, proof: &RiemannRoch) -> Res<()> {
    let g = discriminant_genus(s, curve)?;
    let n = curve.coordinates.degree as i64;
    let sum: i64 = proof.hess.weights.iter().sum();
    let dimension: i64 = proof.hess.weights.iter().map(|w| (1 - w).max(0)).sum();
    demand(
        sum == g + n - 1 - proof.divisor.degree && dimension == proof.dimension as i64,
        Code::VerificationFailed,
        "Riemann–Roch weight identity",
    )
}

#[cfg(test)]
mod tests;
