// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L16 (PORT4 G9): fractional ideals of a curve's chart orders (port of `core/algebraic-fractional-ideal.ts`).
//!
//! An ideal is a lattice in the order's basis coordinates over C\[x\] (or C\[u\] at infinity), stable under the order:
//! every basis row times every unit vector stays inside. Products take the n² pairwise products of basis rows as
//! generators (TypeScript's route, step for step); an inverse is the preimage {v : M·v integral} of the n²×n matrix of
//! multiplication by each basis row, checked by I·I⁻¹ = O; an intersection is [`crate::alg_lattice::intersect`].
//! G3's reduced ideals ([`crate::reduced_curve`]) port a different TypeScript file, with other records and reasons.

use alloc::vec::Vec;

use crate::alg_curve::{CurveConstant, CurveField, CurveOrder, CurveRules, CurveScalar, CurveSetting};
use crate::alg_lattice::{self, Intersection, Lattice, Preimage};
use crate::alg_matrix::Matrix;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::Poly;

/// An ideal of one chart's order (TypeScript's `CurveFractionalIdeal`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveIdeal {
    /// The chart: the infinity order's or the finite one's.
    pub infinity: bool,
    /// Its lattice in the order's coordinates.
    pub lattice: Lattice<CurveConstant>,
}

fn order_of<'o>(finite: &'o CurveOrder, infinity: &'o CurveOrder, at_infinity: bool) -> &'o CurveOrder {
    if at_infinity { infinity } else { finite }
}

/// The two chart orders of a curve.
#[derive(Clone, Copy, Debug)]
pub struct Orders<'o> {
    /// The finite chart's order.
    pub finite: &'o CurveOrder,
    /// The infinity chart's order.
    pub infinity: &'o CurveOrder,
}

impl<'o> Orders<'o> {
    /// The order of a chart.
    pub fn of(&self, infinity: bool) -> &'o CurveOrder {
        order_of(self.finite, self.infinity, infinity)
    }
}

/// a·b in an order's basis coordinates (TypeScript's `multiplyCurveOrderVectors`).
pub fn multiply_vectors(
    ctx: &mut Ctx,
    f: &CurveField<'_>,
    order: &CurveOrder,
    a: &[CurveScalar],
    b: &[CurveScalar],
) -> Res<Vec<CurveScalar>> {
    let n = order.lattice.dimension;
    demand(
        a.len() == n && b.len() == n,
        Code::InvalidInput,
        "order product coordinate coverage",
    )?;
    ctx.allocate(n as u64)?;
    let mut out = alloc::vec![f.zero(); n];
    for (ai, table) in a.iter().zip(&order.multiplication) {
        if f.is_zero(ai) {
            continue;
        }
        for (acc, plane) in out.iter_mut().zip(table) {
            for (bj, m) in b.iter().zip(plane) {
                if m.is_zero() || f.is_zero(bj) {
                    continue;
                }
                let ab = f.mul(ctx, ai, bj)?;
                let t = f.mul(ctx, &ab, &f.from_poly(m.clone()))?;
                *acc = f.add(ctx, acc, &t)?;
            }
        }
    }
    Ok(out)
}

/// The j-th unit vector of an order.
pub fn unit_vector(f: &CurveField<'_>, order: &CurveOrder, j: usize) -> Vec<CurveScalar> {
    (0..order.lattice.dimension)
        .map(|i| if i == j { f.one() } else { f.zero() })
        .collect()
}

/// Whether a coordinate vector lies in a lattice (TypeScript's `curveIdealContainsVector`).
pub fn contains(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    infinity: bool,
    lattice: &Lattice<CurveConstant>,
    value: &[CurveScalar],
) -> Res<bool> {
    lattice_contains(ctx, &s.rules, s.chart_of(infinity), lattice, value)
}

/// Whether a coordinate vector lies in a lattice over `chart`.
pub fn lattice_contains(
    ctx: &mut Ctx,
    rules: &CurveRules,
    chart: &CurveField<'_>,
    lattice: &Lattice<CurveConstant>,
    value: &[CurveScalar],
) -> Res<bool> {
    let c = alg_lattice::coordinates(ctx, rules, chart, lattice, value)?;
    Ok(c.iter().all(|v| v.denominator().degree() == 0))
}

/// Mutual inclusion of two lattices over `chart` (TypeScript's `equalCurveIdeals` on one order).
pub fn lattices_equal(
    ctx: &mut Ctx,
    rules: &CurveRules,
    chart: &CurveField<'_>,
    a: &Lattice<CurveConstant>,
    b: &Lattice<CurveConstant>,
) -> Res<bool> {
    for row in &a.basis {
        if !lattice_contains(ctx, rules, chart, b, row)? {
            return Ok(false);
        }
    }
    for row in &b.basis {
        if !lattice_contains(ctx, rules, chart, a, row)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The ideal of `input`'s rows given its lattice, checked to be an order ideal (TypeScript's `reconstructCurveIdeal`).
pub fn reconstruct_ideal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    infinity: bool,
    input: &Matrix<CurveScalar>,
    proof: &Lattice<CurveConstant>,
) -> Res<CurveIdeal> {
    let order = orders.of(infinity);
    let f = s.chart_of(infinity);
    let n = order.lattice.dimension;
    alg_lattice::verify_lattice(ctx, &s.rules, f, input, n, proof)?;
    for row in &proof.basis {
        for j in 0..n {
            let product = multiply_vectors(ctx, f, order, row, &unit_vector(f, order, j))?;
            demand(
                contains(ctx, s, infinity, proof, &product)?,
                Code::InvalidInput,
                "fractional lattice is not an order ideal",
            )?;
        }
    }
    ctx.allocate(4)?;
    Ok(CurveIdeal {
        infinity,
        lattice: proof.clone(),
    })
}

/// The ideal spanned by `vectors` (TypeScript's `constructCurveIdeal`).
pub fn construct_ideal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    infinity: bool,
    vectors: &Matrix<CurveScalar>,
) -> Res<CurveIdeal> {
    let n = orders.of(infinity).lattice.dimension;
    let lattice = alg_lattice::lattice(ctx, &s.rules, s.chart_of(infinity), vectors, n)?;
    reconstruct_ideal(ctx, s, orders, infinity, vectors, &lattice)
}

fn unit_rows(f: &CurveField<'_>, order: &CurveOrder) -> Matrix<CurveScalar> {
    (0..order.lattice.dimension).map(|j| unit_vector(f, order, j)).collect()
}

/// The order itself (TypeScript's `unitCurveIdeal`).
pub fn unit_ideal(ctx: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, infinity: bool) -> Res<CurveIdeal> {
    let rows = unit_rows(s.chart_of(infinity), orders.of(infinity));
    construct_ideal(ctx, s, orders, infinity, &rows)
}

/// TypeScript's `verifyCurveIdeal`.
pub fn verify_ideal(ctx: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, ideal: &CurveIdeal) -> Res<()> {
    reconstruct_ideal(ctx, s, orders, ideal.infinity, &ideal.lattice.input, &ideal.lattice).map(|_| ())
}

/// Whether two ideals of one order are equal (TypeScript's `equalCurveIdeals`).
pub fn equal_ideals(ctx: &mut Ctx, s: &CurveSetting<'_>, a: &CurveIdeal, b: &CurveIdeal) -> Res<bool> {
    demand(a.infinity == b.infinity, Code::DomainMismatch, "ideal equality chart")?;
    lattices_equal(ctx, &s.rules, s.chart_of(a.infinity), &a.lattice, &b.lattice)
}

fn product_vectors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    a: &CurveIdeal,
    b: &CurveIdeal,
) -> Res<Matrix<CurveScalar>> {
    demand(
        a.infinity == b.infinity,
        Code::DomainMismatch,
        "ideal product construction/chart",
    )?;
    let order = orders.of(a.infinity);
    let f = s.chart_of(a.infinity);
    ctx.allocate((a.lattice.dimension * b.lattice.dimension) as u64)?;
    let mut out = Vec::with_capacity(a.lattice.basis.len() * b.lattice.basis.len());
    for x in &a.lattice.basis {
        for y in &b.lattice.basis {
            out.push(multiply_vectors(ctx, f, order, x, y)?);
        }
    }
    Ok(out)
}

/// a·b with its operands (TypeScript's `CurveIdealProduct`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealProduct {
    /// a.
    pub left: CurveIdeal,
    /// b.
    pub right: CurveIdeal,
    /// a·b.
    pub result: CurveIdeal,
}

/// a·b (TypeScript's `multiplyCurveIdeals`).
pub fn multiply_ideals(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    a: &CurveIdeal,
    b: &CurveIdeal,
) -> Res<IdealProduct> {
    let rows = product_vectors(ctx, s, orders, a, b)?;
    let result = construct_ideal(ctx, s, orders, a.infinity, &rows)?;
    Ok(IdealProduct {
        left: a.clone(),
        right: b.clone(),
        result,
    })
}

/// TypeScript's `verifyCurveIdealProduct`.
pub fn verify_product(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    a: &CurveIdeal,
    b: &CurveIdeal,
    proof: &IdealProduct,
) -> Res<()> {
    demand(
        equal_ideals(ctx, s, &proof.left, a)?
            && equal_ideals(ctx, s, &proof.right, b)?
            && proof.result.infinity == a.infinity,
        Code::DomainMismatch,
        "ideal product checked expected operands",
    )?;
    let rows = product_vectors(ctx, s, orders, a, b)?;
    reconstruct_ideal(ctx, s, orders, a.infinity, &rows, &proof.result.lattice).map(|_| ())
}

/// a⁻¹ with its evidence (TypeScript's `CurveIdealInverse`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealInverse {
    /// a.
    pub input: CurveIdeal,
    /// The preimage lattices of the multiplication constraints.
    pub preimage: Preimage<CurveConstant>,
    /// a⁻¹.
    pub result: CurveIdeal,
    /// a·a⁻¹, the unit order.
    pub product: IdealProduct,
}

/// The n²×n matrix of multiplication by each basis row (TypeScript's `inverseConstraints`).
fn inverse_constraints(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    ideal: &CurveIdeal,
) -> Res<Matrix<CurveScalar>> {
    let order = orders.of(ideal.infinity);
    let f = s.chart_of(ideal.infinity);
    let n = order.lattice.dimension;
    ctx.allocate((n * n * n) as u64)?;
    let mut out = Vec::with_capacity(ideal.lattice.basis.len() * n);
    for row in &ideal.lattice.basis {
        let mut columns = Vec::with_capacity(n);
        for j in 0..n {
            columns.push(multiply_vectors(ctx, f, order, row, &unit_vector(f, order, j))?);
        }
        for i in 0..n {
            out.push(columns.iter().map(|c| c[i].clone()).collect());
        }
    }
    Ok(out)
}

/// a⁻¹ (TypeScript's `invertCurveIdeal`).
pub fn invert_ideal(ctx: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, ideal: &CurveIdeal) -> Res<IdealInverse> {
    let f = s.chart_of(ideal.infinity);
    let n = ideal.lattice.dimension;
    let constraints = inverse_constraints(ctx, s, orders, ideal)?;
    let preimage = alg_lattice::preimage(ctx, &s.rules, f, &constraints, n)?;
    let result = reconstruct_ideal(ctx, s, orders, ideal.infinity, &preimage.result.input, &preimage.result)?;
    let product = multiply_ideals(ctx, s, orders, ideal, &result)?;
    let proof = IdealInverse {
        input: ideal.clone(),
        preimage,
        result,
        product,
    };
    check_unit_product(ctx, s, orders, &proof)?;
    Ok(proof)
}

fn check_unit_product(ctx: &mut Ctx, s: &CurveSetting<'_>, orders: Orders<'_>, proof: &IdealInverse) -> Res<()> {
    let product = &proof.product.result;
    demand(
        product
            .lattice
            .basis
            .iter()
            .all(|row| row.iter().all(|v| v.denominator().degree() == 0)),
        Code::VerificationFailed,
        "ideal inverse product integrality",
    )?;
    let order = orders.of(proof.input.infinity);
    let f = s.chart_of(proof.input.infinity);
    for j in 0..order.lattice.dimension {
        demand(
            contains(ctx, s, product.infinity, &product.lattice, &unit_vector(f, order, j))?,
            Code::VerificationFailed,
            "ideal inverse product is the complete unit order",
        )?;
    }
    Ok(())
}

/// TypeScript's `verifyCurveIdealInverse`.
pub fn verify_inverse(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    ideal: &CurveIdeal,
    proof: &IdealInverse,
) -> Res<()> {
    demand(
        equal_ideals(ctx, s, &proof.input, ideal)? && proof.result.lattice == proof.preimage.result,
        Code::DomainMismatch,
        "ideal inverse input/mapping",
    )?;
    let f = s.chart_of(ideal.infinity);
    let constraints = inverse_constraints(ctx, s, orders, ideal)?;
    alg_lattice::verify_preimage(ctx, &s.rules, f, &constraints, ideal.lattice.dimension, &proof.preimage)?;
    verify_product(ctx, s, orders, ideal, &proof.result, &proof.product)?;
    check_unit_product(ctx, s, orders, proof)
}

/// a ∩ b (TypeScript's `CurveIdealIntersection`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealIntersection {
    /// a.
    pub left: CurveIdeal,
    /// b.
    pub right: CurveIdeal,
    /// The lattice intersection.
    pub lattice: Intersection<CurveConstant>,
    /// a ∩ b.
    pub result: CurveIdeal,
}

/// a ∩ b (TypeScript's `intersectCurveIdeals`).
pub fn intersect_ideals(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    a: &CurveIdeal,
    b: &CurveIdeal,
) -> Res<IdealIntersection> {
    demand(
        a.infinity == b.infinity,
        Code::DomainMismatch,
        "ideal intersection chart",
    )?;
    let lattice = alg_lattice::intersect(ctx, &s.rules, s.chart_of(a.infinity), &a.lattice, &b.lattice)?;
    let result = reconstruct_ideal(ctx, s, orders, a.infinity, &lattice.result.input, &lattice.result)?;
    Ok(IdealIntersection {
        left: a.clone(),
        right: b.clone(),
        lattice,
        result,
    })
}

/// TypeScript's `verifyCurveIdealIntersection`.
pub fn verify_intersection(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    a: &CurveIdeal,
    b: &CurveIdeal,
    proof: &IdealIntersection,
) -> Res<()> {
    demand(
        proof.left == *a
            && proof.right == *b
            && a.infinity == b.infinity
            && proof.result.lattice == proof.lattice.result,
        Code::DomainMismatch,
        "ideal intersection operands",
    )?;
    alg_lattice::verify_intersection(
        ctx,
        &s.rules,
        s.chart_of(a.infinity),
        &a.lattice,
        &b.lattice,
        &proof.lattice,
    )
}

/// The ideal's basis in the power basis's C(x) coordinates (TypeScript's `curveIdealPowerBasis`).
pub fn power_basis(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    ideal: &CurveIdeal,
) -> Res<Matrix<CurveScalar>> {
    let order = orders.of(ideal.infinity);
    let f = s.chart_of(ideal.infinity);
    let n = ideal.lattice.dimension;
    ctx.allocate((n * n) as u64)?;
    let mut out = Vec::with_capacity(ideal.lattice.basis.len());
    for row in &ideal.lattice.basis {
        let mut converted = alloc::vec![f.zero(); n];
        for (v, basis_row) in row.iter().zip(&order.lattice.basis) {
            for (acc, b) in converted.iter_mut().zip(basis_row) {
                let t = f.mul(ctx, v, b)?;
                *acc = f.add(ctx, acc, &t)?;
            }
        }
        out.push(converted);
    }
    Ok(out)
}

/// Polynomial coordinates as fractions (TypeScript's `polynomialCurveIdealVector`).
pub fn polynomial_vector(f: &CurveField<'_>, vector: &[Poly<CurveConstant>]) -> Vec<CurveScalar> {
    vector.iter().map(|p| f.from_poly(p.clone())).collect()
}

// ---- Powers (PORT4 G10; TypeScript's `algebraic-ideal-power`). ----

/// One bit of a binary power: the multiplication when the bit is set, the squaring while bits remain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerStep {
    /// value · base, when the bit is set.
    pub multiply: Option<IdealProduct>,
    /// base · base, while bits remain.
    pub square: Option<IdealProduct>,
}

/// Iᵏ for any integer k (TypeScript's `CurveIdealPower`): negative exponents through the inverse first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdealPower {
    /// I.
    pub input: CurveIdeal,
    /// k.
    pub exponent: i64,
    /// The order, the start of the product.
    pub unit: CurveIdeal,
    /// I⁻¹, when k < 0.
    pub inverse: Option<IdealInverse>,
    /// The bits, lowest first.
    pub steps: Vec<PowerStep>,
    /// Iᵏ.
    pub result: CurveIdeal,
}

/// Iᵏ by binary powering (TypeScript's `powerCurveIdeal`).
pub fn power_ideal(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    input: &CurveIdeal,
    exponent: i64,
) -> Res<IdealPower> {
    let unit = unit_ideal(ctx, s, orders, input.infinity)?;
    let inverse = if exponent < 0 {
        Some(invert_ideal(ctx, s, orders, input)?)
    } else {
        None
    };
    let mut base = inverse.as_ref().map_or_else(|| input.clone(), |i| i.result.clone());
    let mut value = unit.clone();
    let mut n = exponent.unsigned_abs();
    let mut steps = Vec::new();
    while n > 0 {
        let multiply = if n % 2 == 1 {
            Some(multiply_ideals(ctx, s, orders, &value, &base)?)
        } else {
            None
        };
        if let Some(m) = &multiply {
            value = m.result.clone();
        }
        n /= 2;
        let square = if n > 0 {
            Some(multiply_ideals(ctx, s, orders, &base, &base)?)
        } else {
            None
        };
        if let Some(q) = &square {
            base = q.result.clone();
        }
        ctx.allocate(3)?;
        steps.push(PowerStep { multiply, square });
    }
    Ok(IdealPower {
        input: input.clone(),
        exponent,
        unit,
        inverse,
        steps,
        result: value,
    })
}

/// TypeScript's `verifyCurveIdealPower`.
pub fn verify_power(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    orders: Orders<'_>,
    input: &CurveIdeal,
    exponent: i64,
    proof: &IdealPower,
) -> Res<()> {
    demand(
        equal_ideals(ctx, s, &proof.input, input)?
            && proof.exponent == exponent
            && proof.inverse.is_some() == (exponent < 0),
        Code::VerificationFailed,
        "ideal power exact request/sign",
    )?;
    let f = s.chart_of(proof.unit.infinity);
    let n = proof.unit.lattice.dimension;
    let identity: Matrix<CurveScalar> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect();
    reconstruct_ideal(ctx, s, orders, proof.unit.infinity, &identity, &proof.unit.lattice)?;
    if let Some(inverse) = &proof.inverse {
        verify_inverse(ctx, s, orders, input, inverse)?;
    }
    let mut base = proof
        .inverse
        .as_ref()
        .map_or_else(|| input.clone(), |i| i.result.clone());
    let mut value = proof.unit.clone();
    let mut n = exponent.unsigned_abs();
    let mut index = 0;
    while n > 0 {
        let Some(step) = proof.steps.get(index) else {
            return fail(Code::VerificationFailed, "ideal power bit coverage");
        };
        index += 1;
        demand(
            step.multiply.is_some() == (n % 2 == 1),
            Code::VerificationFailed,
            "ideal power multiply bit",
        )?;
        if let Some(m) = &step.multiply {
            verify_product(ctx, s, orders, &value, &base, m)?;
            value = m.result.clone();
        }
        n /= 2;
        demand(
            step.square.is_some() == (n > 0),
            Code::VerificationFailed,
            "ideal power square coverage",
        )?;
        if let Some(q) = &step.square {
            verify_product(ctx, s, orders, &base, &base, q)?;
            base = q.result.clone();
        }
    }
    demand(
        index == proof.steps.len() && value == proof.result,
        Code::VerificationFailed,
        "ideal power complete result",
    )
}

#[cfg(test)]
mod tests;
