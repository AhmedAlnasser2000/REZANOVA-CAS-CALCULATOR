// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L16 (PORT4 G9): residue algebras of a curve's orders, coefficient systems and L(0) (port of
//! `core/algebraic-residue-algebra.ts`, `core/algebraic-coefficient-system.ts` and `core/algebraic-global-functions.ts`).
//!
//! **Residue algebras.** For a monic irreducible p over C, k = C\[ρ\]/(p) (admitted by Trager's factorization over C, as
//! TypeScript does) and O/pO with the order's tables reduced. TypeScript's cyclic element: for s = 1, 2, … the element
//! (1, s, s², …) in the order basis, accepted when its powers times 1 are independent over k; then its monic relation
//! (O/pO ≅ k\[τ\]/(relation) as rings, ramified or not) and the relation's factorization over k, whose factors are the
//! places over p: degree f, multiplicity e, Σ e·f = n.
//!
//! **Coefficient systems.** A target and columns in K, their C(x) coordinates cleared to one common denominator (the
//! curve's LCM chain), one row per coefficient of x and per coordinate: the target is a C-combination of the columns
//! exactly when the system is consistent.
//!
//! **Global functions.** With the exact constants certified, L(0) = C: the basis 1, and a value is a member exactly when
//! its coordinates are a constant of C in the first slot and zero elsewhere.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::alg_conditions::{Condition, ConditionSource, conditions, construction_sources};
use crate::alg_curve::{CurveConstant, CurveCoordinates, CurveOrder, CurveScalar, CurveSetting};
use crate::alg_factor::{Factorization, extend, factor};
use crate::alg_lattice::{self, Denominators};
use crate::alg_matrix::{Matrix, invert_determinant, transpose};
use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::linear::LinearSystem;
use crate::poly::{Poly, exact_divide};
use crate::poly_module::PolyMatrix;
use crate::rational::Rational;
use crate::tower::Element;
use rezanova_bigint::BigInt;

// ---- Residue algebras (TypeScript's `CurveResidueAlgebra`). ----

/// O/pO as k\[τ\]/(relation) (TypeScript's `CurveResidueAlgebra`).
#[derive(Clone, Debug)]
pub struct ResidueAlgebra {
    /// C and k = C\[ρ\]/(p) (heights 1 and 2).
    pub base: AlgebraicTower<RationalField>,
    /// The order's multiplication tables reduced modulo p.
    pub multiplication: Vec<Matrix<CurveConstant>>,
    /// The accepted seed s.
    pub seed: u64,
    /// (1, s, s², …).
    pub primitive: Vec<CurveConstant>,
    /// tʲ·1 for j < n.
    pub powers: Vec<Vec<CurveConstant>>,
    /// The inverse of the powers' matrix (columns the powers).
    pub inverse: Matrix<CurveConstant>,
    /// t's monic relation over k, coefficients lowest first.
    pub relation: Poly<CurveConstant>,
    /// Its factorization over k.
    pub factorization: Factorization<RationalField>,
}

/// A polynomial over C reduced modulo p into k (TypeScript's `residueCurvePolynomial`).
pub fn residue(ctx: &mut Ctx, base: &AlgebraicTower<RationalField>, p: &Poly<CurveConstant>) -> Res<CurveConstant> {
    demand(base.height() == 2, Code::DomainMismatch, "curve residue constant map")?;
    let below = base.field(1)?;
    for c in p.coefficients() {
        below.check(c)?;
    }
    base.field(2)?.make(ctx, p.clone())
}

fn residue_tables(
    ctx: &mut Ctx,
    multiplication: &[PolyMatrix<CurveConstant>],
    base: &AlgebraicTower<RationalField>,
) -> Res<Vec<Matrix<CurveConstant>>> {
    let n = multiplication.len();
    ctx.allocate((n * n * n) as u64)?;
    let mut out = Vec::with_capacity(n);
    for matrix in multiplication {
        let mut rows = Vec::with_capacity(n);
        for row in matrix {
            let mut r = Vec::with_capacity(n);
            for p in row {
                r.push(residue(ctx, base, p)?);
            }
            rows.push(r);
        }
        out.push(rows);
    }
    Ok(out)
}

fn residue_product(
    ctx: &mut Ctx,
    base: &AlgebraicTower<RationalField>,
    multiplication: &[Matrix<CurveConstant>],
    a: &[CurveConstant],
    b: &[CurveConstant],
) -> Res<Vec<CurveConstant>> {
    let n = multiplication.len();
    demand(
        a.len() == n && b.len() == n,
        Code::VerificationFailed,
        "residue algebra product coverage",
    )?;
    let k = base.field(2)?;
    ctx.allocate(n as u64)?;
    let mut out = alloc::vec![k.zero(); n];
    for (ai, table) in a.iter().zip(multiplication) {
        if k.is_zero(ai) {
            continue;
        }
        for (acc, plane) in out.iter_mut().zip(table) {
            for (bj, m) in b.iter().zip(plane) {
                if k.is_zero(m) || k.is_zero(bj) {
                    continue;
                }
                let ab = k.mul(ctx, ai, bj)?;
                let t = k.mul(ctx, &ab, m)?;
                *acc = k.add(ctx, acc, &t)?;
            }
        }
    }
    Ok(out)
}

/// The coordinates of 1 in an order's basis: its lattice inverse's first column (TypeScript's `oneVector`, before
/// the reduction; the power basis starts with one).
pub fn one_coordinates(s: &CurveSetting<'_>, order: &CurveOrder) -> Vec<CurveScalar> {
    let f = s.chart_of(order.infinity);
    order
        .lattice
        .inverse
        .iter()
        .map(|row| row.first().cloned().unwrap_or_else(|| f.zero()))
        .collect()
}

fn one_vector(ctx: &mut Ctx, one: &[CurveScalar], base: &AlgebraicTower<RationalField>) -> Res<Vec<CurveConstant>> {
    ctx.allocate(one.len() as u64)?;
    let mut out = Vec::with_capacity(one.len());
    for v in one {
        demand(
            v.denominator().degree() == 0,
            Code::VerificationFailed,
            "one integral residue coordinates",
        )?;
        out.push(residue(ctx, base, v.numerator())?);
    }
    Ok(out)
}

fn seed_vector(ctx: &mut Ctx, base: &AlgebraicTower<RationalField>, seed: u64, n: usize) -> Res<Vec<CurveConstant>> {
    demand(seed > 0, Code::VerificationFailed, "residue primitive seed")?;
    let k = base.field(2)?;
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    let mut power = BigInt::from(1u64);
    let s = BigInt::from(seed);
    for _ in 0..n {
        out.push(k.of_integer(ctx, &power)?);
        power = crate::integer::imul(ctx, &power, &s)?;
    }
    Ok(out)
}

/// The powers 1, t, …, tⁿ⁻¹ of t times 1, and tⁿ·1.
type Powers = (Vec<Vec<CurveConstant>>, Vec<CurveConstant>);

fn powers_of(
    ctx: &mut Ctx,
    base: &AlgebraicTower<RationalField>,
    multiplication: &[Matrix<CurveConstant>],
    one: &[CurveConstant],
    generator: &[CurveConstant],
) -> Res<Powers> {
    let n = multiplication.len();
    let mut powers = Vec::with_capacity(n);
    let mut power = one.to_vec();
    for _ in 0..n {
        ctx.allocate(1)?;
        powers.push(power.clone());
        power = residue_product(ctx, base, multiplication, &power, generator)?;
    }
    Ok((powers, power))
}

/// The residue algebra of an order at p (TypeScript's `constructCurveResidueAlgebra`), checked once.
pub fn residue_algebra(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    order: &CurveOrder,
    prime: &Poly<CurveConstant>,
) -> Res<ResidueAlgebra> {
    let one = one_coordinates(s, order);
    residue_algebra_of(ctx, s.constants_tower(), &order.multiplication, &one, prime)
}

/// The residue algebra from an order's tables and the coordinates of 1 (all TypeScript's construction reads of the
/// order).
pub fn residue_algebra_of(
    ctx: &mut Ctx,
    constants: &AlgebraicTower<RationalField>,
    order_tables: &[PolyMatrix<CurveConstant>],
    one: &[CurveScalar],
    prime: &Poly<CurveConstant>,
) -> Res<ResidueAlgebra> {
    let mut base = constants.clone();
    let relation = base.ring(1, "rho")?.make(ctx, prime.coefficients().to_vec())?;
    extend(ctx, &mut base, "rho", relation)?;
    let multiplication = residue_tables(ctx, order_tables, &base)?;
    let n = order_tables.len();
    let one = one_vector(ctx, one, &base)?;
    let k = base.field(2)?;
    // TypeScript's loop always stops: every failure condition is a nonzero linear functional on O/pO, nonzero on
    // t_s as a polynomial in s of degree < n, so det(powers) is a nonzero polynomial in s of degree ≤ n(n − 1)²/2
    // (Gemini's review, checked; owner decision 2026-12-11). A guard that cannot fire.
    let bound = (n as u64).saturating_mul((n as u64).saturating_sub(1).pow(2)) / 2 + 1;
    let mut seed = 1u64;
    loop {
        demand(seed <= bound, Code::VerificationFailed, "residue primitive seed bound")?;
        let generator = seed_vector(ctx, &base, seed, n)?;
        let (powers, power) = powers_of(ctx, &base, &multiplication, &one, &generator)?;
        let matrix = transpose(ctx, &powers, n)?;
        let Some((inverse, _)) = invert_determinant(ctx, &k, &matrix)? else {
            let Some(next) = seed.checked_add(1) else {
                return fail(Code::InvalidInput, "residue primitive seed");
            };
            seed = next;
            ctx.tick(1)?;
            continue;
        };
        let mut coefficients = Vec::with_capacity(n + 1);
        for row in &inverse {
            let mut acc = k.zero();
            for (a, b) in row.iter().zip(&power) {
                let t = k.mul(ctx, a, b)?;
                acc = k.add(ctx, &acc, &t)?;
            }
            coefficients.push(k.neg(ctx, &acc)?);
        }
        coefficients.push(k.one());
        let relation = base.ring(2, "tau")?.make(ctx, coefficients)?;
        let Some(factorization) = factor(ctx, &base, 2, &relation)? else {
            return fail(Code::VerificationFailed, "nonzero residue algebra relation");
        };
        let proof = ResidueAlgebra {
            base,
            multiplication,
            seed,
            primitive: generator,
            powers,
            inverse,
            relation,
            factorization,
        };
        check_coverage(&proof, n)?;
        return Ok(proof);
    }
}

fn check_coverage(proof: &ResidueAlgebra, n: usize) -> Res<()> {
    let mut covered = 0u64;
    for (p, m) in &proof.factorization.factors {
        covered = covered.saturating_add(m.saturating_mul(p.degree().max(0) as u64));
    }
    demand(
        covered == n as u64,
        Code::VerificationFailed,
        "residue ramification/degree coverage",
    )
}

/// TypeScript's `verifyCurveResidueAlgebra`: the base, the reduced tables, the seed's powers, the inverse, the relation
/// and its factorization, and Σ e·f = n.
pub fn verify_residue_algebra(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    order: &CurveOrder,
    prime: &Poly<CurveConstant>,
    proof: &ResidueAlgebra,
) -> Res<()> {
    let n = order.lattice.dimension;
    demand(
        proof.base.height() == 2
            && proof.base.levels()[0] == s.constants_tower().levels()[0]
            && proof.base.level(2)?.relation.coefficients() == prime.coefficients(),
        Code::DomainMismatch,
        "residue base prime",
    )?;
    proof.base.verify_with(ctx, &mut crate::alg_factor::check_level)?;
    let expected = residue_tables(ctx, &order.multiplication, &proof.base)?;
    demand(
        proof.multiplication.len() == n && proof.powers.len() == n,
        Code::VerificationFailed,
        "residue algebra table/power coverage",
    )?;
    demand(
        proof.multiplication == expected,
        Code::VerificationFailed,
        "residue multiplication identities",
    )?;
    let generator = seed_vector(ctx, &proof.base, proof.seed, n)?;
    demand(
        generator == proof.primitive,
        Code::VerificationFailed,
        "residue primitive correspondence",
    )?;
    let one = one_vector(ctx, &one_coordinates(s, order), &proof.base)?;
    let (powers, power) = powers_of(ctx, &proof.base, &expected, &one, &generator)?;
    demand(
        powers == proof.powers,
        Code::VerificationFailed,
        "residue complete powers",
    )?;
    let k = proof.base.field(2)?;
    let matrix = transpose(ctx, &powers, n)?;
    let product = crate::alg_matrix::multiply(ctx, &k, &matrix, &proof.inverse, n)?;
    for (i, row) in product.iter().enumerate() {
        for (j, v) in row.iter().enumerate() {
            let e = if i == j { k.one() } else { k.zero() };
            demand(*v == e, Code::VerificationFailed, "matrix inverse coverage")?;
        }
    }
    demand(
        proof.relation.degree() == n as isize && proof.relation.coefficient(n) == Some(&k.one()),
        Code::VerificationFailed,
        "residue algebra defining degree",
    )?;
    for (i, row) in proof.inverse.iter().enumerate() {
        let mut acc = k.zero();
        for (a, b) in row.iter().zip(&power) {
            let t = k.mul(ctx, a, b)?;
            acc = k.add(ctx, &acc, &t)?;
        }
        let expected = k.neg(ctx, &acc)?;
        demand(
            proof.relation.coefficient(i).cloned().unwrap_or_else(|| k.zero()) == expected,
            Code::VerificationFailed,
            "residue defining reconstruction",
        )?;
    }
    crate::alg_factor::verify_factorization(ctx, &proof.base, 2, &proof.relation, &proof.factorization)?;
    check_coverage(proof, n)
}

/// A vector's coordinates in the powers of t (TypeScript's `curveResiduePowerCoordinates`).
pub fn power_coordinates(ctx: &mut Ctx, proof: &ResidueAlgebra, vector: &[CurveConstant]) -> Res<Vec<CurveConstant>> {
    let n = proof.multiplication.len();
    demand(vector.len() == n, Code::InvalidInput, "residue vector coverage")?;
    let k = proof.base.field(2)?;
    for v in vector {
        k.check(v)?;
    }
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for row in &proof.inverse {
        let mut acc = k.zero();
        for (a, b) in row.iter().zip(vector) {
            let t = k.mul(ctx, a, b)?;
            acc = k.add(ctx, &acc, &t)?;
        }
        out.push(acc);
    }
    Ok(out)
}

// ---- Coefficient systems (TypeScript's `AlgebraicCoefficientSystem`). ----

/// A target against columns, as one linear system over C (TypeScript's `AlgebraicCoefficientSystem`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CoefficientSystem {
    /// The common denominator of every coordinate.
    pub denominators: Denominators<CurveConstant>,
    /// The cleared polynomials' largest degree (−1 when all are zero).
    pub degree: i64,
    /// Rows per coordinate and coefficient of x, one column per column value.
    pub system: LinearSystem<CurveConstant>,
}

#[allow(clippy::type_complexity)]
fn cleared_vectors(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    target: &Alg<Element>,
    columns: &[Alg<Element>],
    denominators: Option<&Denominators<CurveConstant>>,
) -> Res<(Denominators<CurveConstant>, Vec<Vec<Poly<CurveConstant>>>)> {
    ctx.allocate(columns.len() as u64 + 1)?;
    let mut vectors = Vec::with_capacity(columns.len() + 1);
    vectors.push(s.coordinates(ctx, curve, target)?);
    for v in columns {
        vectors.push(s.coordinates(ctx, curve, v)?);
    }
    let r = &s.scalar.ring;
    let all: Vec<Poly<CurveConstant>> = vectors
        .iter()
        .flat_map(|row| row.iter().map(|v| v.denominator().clone()))
        .collect();
    let denominators = match denominators {
        Some(d) => {
            alg_lattice::verify_denominators(ctx, &s.rules, r, &all, d)?;
            d.clone()
        }
        None => alg_lattice::denominators(ctx, &s.rules, r, &all)?,
    };
    let mut polys = Vec::with_capacity(vectors.len());
    for row in &vectors {
        let mut cleared = Vec::with_capacity(row.len());
        for v in row {
            let q = exact_divide(ctx, r, &denominators.common, v.denominator())?;
            cleared.push(r.mul(ctx, v.numerator(), &q)?);
        }
        polys.push(cleared);
    }
    Ok((denominators, polys))
}

fn system_of(
    s: &CurveSetting<'_>,
    n: usize,
    polys: &[Vec<Poly<CurveConstant>>],
    degree: i64,
) -> Res<LinearSystem<CurveConstant>> {
    let width = (degree + 1).max(0) as usize;
    let Some(rows) = n.checked_mul(width) else {
        return fail(Code::InvalidInput, "complete algebraic coefficient dimensions");
    };
    let zero = s.c.zero();
    let entry = |p: &Poly<CurveConstant>, k: usize| p.coefficient(k).cloned().unwrap_or_else(|| zero.clone());
    let columns = polys.len().saturating_sub(1);
    let mut matrix = Vec::with_capacity(rows);
    let mut rhs = Vec::with_capacity(rows);
    for k in 0..rows {
        let (i, e) = (k / width, k % width);
        matrix.push(polys[1..].iter().map(|v| entry(&v[i], e)).collect());
        rhs.push(entry(&polys[0][i], e));
    }
    Ok(LinearSystem { columns, matrix, rhs })
}

/// TypeScript's `constructAlgebraicCoefficientSystem`.
pub fn coefficient_system(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    target: &Alg<Element>,
    columns: &[Alg<Element>],
) -> Res<CoefficientSystem> {
    let (denominators, polys) = cleared_vectors(ctx, s, curve, target, columns, None)?;
    let degree = polys.iter().flatten().map(|p| p.degree() as i64).max().unwrap_or(-1);
    ctx.allocate(((curve.degree as i64) * (degree + 1).max(0) * (columns.len() as i64 + 1)).max(0) as u64)?;
    let system = system_of(s, curve.degree, &polys, degree)?;
    Ok(CoefficientSystem {
        denominators,
        degree,
        system,
    })
}

/// TypeScript's `verifyAlgebraicCoefficientSystem`.
pub fn verify_coefficient_system(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    target: &Alg<Element>,
    columns: &[Alg<Element>],
    proof: &CoefficientSystem,
) -> Res<()> {
    let (_, polys) = cleared_vectors(ctx, s, curve, target, columns, Some(&proof.denominators))?;
    let degree = polys.iter().flatten().map(|p| p.degree() as i64).max().unwrap_or(-1);
    demand(
        degree == proof.degree,
        Code::VerificationFailed,
        "algebraic coefficient complete degree coverage",
    )?;
    let expected = system_of(s, curve.degree, &polys, degree)?;
    demand(
        expected.columns == proof.system.columns
            && expected.matrix.len() == proof.system.matrix.len()
            && expected.rhs.len() == proof.system.rhs.len(),
        Code::VerificationFailed,
        "algebraic coefficient matrix dimensions",
    )?;
    demand(
        expected.matrix == proof.system.matrix && expected.rhs == proof.system.rhs,
        Code::VerificationFailed,
        "algebraic coefficient exact matrix mapping",
    )
}

/// Σ columnsᵢ·coefficientsᵢ (TypeScript's `combineAlgebraicConstantColumns`).
pub fn combine_columns(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    coefficients: &[CurveConstant],
    columns: &[Alg<Element>],
) -> Res<Alg<Element>> {
    demand(
        coefficients.len() == columns.len(),
        Code::VerificationFailed,
        "algebraic constant family mapping dimensions",
    )?;
    let mut value = s.owner.zero();
    for (c, v) in coefficients.iter().zip(columns) {
        let k = s.scalar.from_coefficient(ctx, c.clone())?;
        let native = s.scalar_native(ctx, &k)?;
        let t = s.owner.mul(ctx, v, &native)?;
        value = s.owner.add(ctx, &value, &t)?;
    }
    Ok(value)
}

// ---- Global functions (TypeScript's `algebraic-global-functions`). ----

/// TypeScript's rule name for L(0) from full constants.
pub const GLOBAL_FUNCTION_RULE: &str = "algebraic-global-functions-full-constants-v1";

/// L(0) = C, with the construction's conditions (TypeScript's `AlgebraicGlobalFunctionSpace`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalFunctions {
    /// The basis: 1.
    pub basis: Vec<Alg<Element>>,
    /// The construction's conditions.
    pub conditions: Vec<Condition<Element>>,
}

/// TypeScript's `constructAlgebraicGlobalFunctionsWithin`.
pub fn global_functions(ctx: &mut Ctx, s: &CurveSetting<'_>) -> Res<GlobalFunctions> {
    let (tower, h) = (s.owner.tower, s.owner.h);
    let sources = construction_sources(ctx, tower, h)?;
    let conditions = conditions(ctx, tower, h, &sources)?;
    ctx.allocate(4 * conditions.len() as u64 + 6)?;
    Ok(GlobalFunctions {
        basis: vec![s.owner.one()],
        conditions,
    })
}

/// TypeScript's `reconstructAlgebraicGlobalFunctionsWithin`'s basis check: exactly the basis 1.
pub fn reconstruct_global(ctx: &mut Ctx, s: &CurveSetting<'_>, basis: &[Alg<Element>]) -> Res<Vec<Alg<Element>>> {
    demand(
        basis.len() == 1 && basis[0] == s.owner.one(),
        Code::VerificationFailed,
        "global space exact basis coverage",
    )?;
    ctx.allocate(4)?;
    Ok(basis.to_vec())
}

/// A value's coefficient in L(0)'s basis, or none (TypeScript's `AlgebraicGlobalFunctionCoordinate`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlobalCoordinate {
    /// The coefficient when the value is a constant.
    pub coefficient: Option<CurveConstant>,
    /// The conditions of the construction and the input.
    pub conditions: Vec<Condition<Element>>,
}

/// TypeScript's `coordinateAlgebraicGlobalFunctionWithin`.
pub fn global_coordinate(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &CurveCoordinates,
    input: &Alg<Element>,
) -> Res<GlobalCoordinate> {
    let values = s.coordinates(ctx, curve, input)?;
    demand(
        values.len() == curve.basis.len() && !values.is_empty(),
        Code::VerificationFailed,
        "global coordinate full field-basis coverage",
    )?;
    let f = &s.scalar;
    let mut coefficient = None;
    if values[1..].iter().all(|v| f.is_zero(v)) {
        let scalar: &CurveScalar = &values[0];
        if scalar.numerator().degree() <= 0 && scalar.denominator().degree() <= 0 {
            let n = scalar.numerator().coefficient(0).cloned().unwrap_or_else(|| s.c.zero());
            let d = s.scalar.ring.leading(scalar.denominator())?;
            let value = s.c.exact_divide(ctx, &n, &d)?;
            let k = f.from_coefficient(ctx, value.clone())?;
            demand(
                s.scalar_native(ctx, &k)? == *input,
                Code::VerificationFailed,
                "global coordinate inverse native reconstruction",
            )?;
            coefficient = Some(value);
        }
    }
    let (tower, h) = (s.owner.tower, s.owner.h);
    let mut sources = construction_sources(ctx, tower, h)?;
    ctx.allocate(1)?;
    sources.push(ConditionSource {
        level: h,
        value: input.clone(),
        path: String::from("global-functions.input"),
        nonzero: false,
    });
    let conditions = conditions(ctx, tower, h, &sources)?;
    Ok(GlobalCoordinate {
        coefficient,
        conditions,
    })
}

/// The constant field C's tower, as a value of C reached from rationals.
pub fn rational_constant(ctx: &mut Ctx, s: &CurveSetting<'_>, q: &Rational) -> Res<CurveConstant> {
    s.c.rational(ctx, q)
}

#[cfg(test)]
mod tests;
