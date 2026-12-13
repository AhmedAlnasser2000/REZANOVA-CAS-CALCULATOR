// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L8 (PORT4 G3): the places of a reduced curve over a prime of one chart (port of `core/reduced-place.ts`).
//!
//! For a prime p of F_q[x] (or u at infinity), O/pO is an algebra of dimension n over the residue field F_q[ρ]/(p).
//! TypeScript looks for a cyclic element: first the vectors (1, v, v², …) for each field element v in index order,
//! then every coefficient vector in order; the first whose powers 1, θ, …, θ^{n−1} are a basis is kept (in the tame
//! case one exists). Its characteristic polynomial factors over the residue field ([`crate::fq_factor`]); each factor
//! is a place, its multiplicity the ramification index, its degree the residue degree, and the place's ideal is
//! the kernel of O → F_q[ρ][σ]/(factor) plus pO. The seed decides the factors' order, so it is TypeScript's; the
//! evidence is the residue algebra recomputed, each place's kernel and ideal, Σ e·f = n, and the product of the
//! places' ideals to their ramification equal to pO.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::{Inversion, Matrix, invert, transpose};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_factor::{FqFactorization, factor_fq, verify_factor_fq};
use crate::integer::{iadd, imul, isub};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Poly, PolyRing};
use crate::reduced_curve::{
    CurveIdeal, CurveOrder, CurveValue, CurveView, construct_ideal, equal_ideals, multiply_ideals, order_coordinates,
    reconstruct_ideal, unit_ideal, verify_product,
};

/// O/pO with a cyclic element (TypeScript's `ReducedResidueAlgebra`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidueAlgebra {
    /// The residue field F_q[ρ]/(p).
    pub base: Fq,
    /// tables[i][k][j]: the order's multiplication modulo p.
    pub tables: Vec<Matrix<FqE>>,
    /// TypeScript's seed: −(index + 1) for the powers of a field element, else a coefficient vector's index.
    pub seed: BigInt,
    /// The cyclic element's coordinates.
    pub primitive: Vec<FqE>,
    /// Its powers 1, θ, …, θ^{n−1}.
    pub powers: Vec<Vec<FqE>>,
    /// The inverse of the powers' matrix.
    pub inverse: Matrix<FqE>,
    /// The characteristic polynomial (monic, in τ).
    pub relation: Poly<FqE>,
    /// Its factorization over the residue field.
    pub factors: FqFactorization,
}

/// A place of a reduced curve (TypeScript's `ReducedPlace`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    /// The chart.
    pub infinity: bool,
    /// The prime below it.
    pub prime: Poly<FqE>,
    /// Its position among the prime's places.
    pub index: usize,
    /// The residue algebra over the prime.
    pub algebra: ResidueAlgebra,
    /// The residue field: the factor's extension of the prime's residue field.
    pub residue: Fq,
    /// The kernel of O → residue field.
    pub kernel: LinearSolution<FqE>,
    /// The place's ideal.
    pub ideal: CurveIdeal,
    /// e.
    pub ramification: u64,
    /// f over the prime's residue field.
    pub residue_degree: u64,
    /// f · deg p.
    pub degree: u64,
}

/// The places over one prime (TypeScript's `ReducedPlaceDecomposition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceDecomposition {
    /// The chart.
    pub infinity: bool,
    /// The prime.
    pub prime: Poly<FqE>,
    /// The places, in TypeScript's order.
    pub places: Vec<Place>,
}

fn residue_poly(ctx: &mut Ctx, base: &Fq, p: &Poly<FqE>) -> Res<FqE> {
    let ring = base.parent_ring()?;
    let lifted = ring.make(ctx, p.coefficients().to_vec())?;
    base.from_parent_poly(ctx, &lifted)
}

fn ring_tables(ctx: &mut Ctx, order: &CurveOrder, base: &Fq) -> Res<Vec<Matrix<FqE>>> {
    let mut out = Vec::with_capacity(order.multiplication.len());
    for matrix in &order.multiplication {
        let mut rows = Vec::with_capacity(matrix.len());
        for row in matrix {
            let mut r = Vec::with_capacity(row.len());
            for p in row {
                r.push(residue_poly(ctx, base, p)?);
            }
            rows.push(r);
        }
        out.push(rows);
    }
    Ok(out)
}

#[allow(
    clippy::needless_range_loop,
    reason = "the sum over i and j at each k reads three index sets"
)]
fn product(ctx: &mut Ctx, base: &Fq, tables: &[Matrix<FqE>], a: &[FqE], b: &[FqE]) -> Res<Vec<FqE>> {
    let n = tables.len();
    demand(
        a.len() == n && b.len() == n,
        Code::VerificationFailed,
        "reduced residue product coverage",
    )?;
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let mut acc = base.zero();
        for i in 0..n {
            if base.is_zero(&a[i]) {
                continue;
            }
            for j in 0..n {
                if base.is_zero(&b[j]) || base.is_zero(&tables[i][k][j]) {
                    continue;
                }
                let ab = base.mul(ctx, &a[i], &b[j])?;
                let t = base.mul(ctx, &ab, &tables[i][k][j])?;
                acc = base.add(ctx, &acc, &t)?;
            }
        }
        out.push(acc);
    }
    Ok(out)
}

fn one(ctx: &mut Ctx, order: &CurveOrder, base: &Fq) -> Res<Vec<FqE>> {
    let mut out = Vec::with_capacity(order.lattice.inverse.len());
    for row in &order.lattice.inverse {
        let v = &row[0];
        demand(
            v.denominator().degree() == 0,
            Code::VerificationFailed,
            "reduced one residue coordinates",
        )?;
        out.push(residue_poly(ctx, base, v.numerator())?);
    }
    Ok(out)
}

fn seed_vector(ctx: &mut Ctx, base: &Fq, seed: &BigInt, n: usize) -> Res<Vec<FqE>> {
    ctx.allocate(n as u64)?;
    if seed.is_negative() {
        let index = isub(ctx, &seed.abs(), &BigInt::from(1u64))?;
        demand(
            &index < base.size(),
            Code::VerificationFailed,
            "finite moment generator index",
        )?;
        let value = base.element(ctx, &index)?;
        let mut power = base.one();
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            out.push(power.clone());
            power = base.mul(ctx, &power, &value)?;
        }
        return Ok(out);
    }
    let mut remaining = seed.clone();
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        let Some((q, r)) = remaining.checked_div_rem_floor(base.size()) else {
            return fail(Code::VerificationFailed, "finite field size");
        };
        out.push(base.element(ctx, &r)?);
        remaining = q;
    }
    demand(
        remaining.is_zero(),
        Code::VerificationFailed,
        "finite complete generator enumeration index",
    )?;
    Ok(out)
}

fn powers_of(
    ctx: &mut Ctx,
    order: &CurveOrder,
    base: &Fq,
    tables: &[Matrix<FqE>],
    primitive: &[FqE],
) -> Res<(Vec<Vec<FqE>>, Vec<FqE>)> {
    let n = tables.len();
    let mut power = one(ctx, order, base)?;
    let mut powers = Vec::with_capacity(n);
    for _ in 0..n {
        powers.push(power.clone());
        power = product(ctx, base, tables, &power, primitive)?;
    }
    Ok((powers, power))
}

fn residue_coordinates(ctx: &mut Ctx, base: &Fq, inverse: &Matrix<FqE>, vector: &[FqE]) -> Res<Vec<FqE>> {
    demand(
        vector.len() == inverse.len(),
        Code::VerificationFailed,
        "finite residue coordinate dimensions",
    )?;
    let mut out = Vec::with_capacity(inverse.len());
    for row in inverse {
        let mut acc = base.zero();
        for (a, b) in row.iter().zip(vector) {
            let t = base.mul(ctx, a, b)?;
            acc = base.add(ctx, &acc, &t)?;
        }
        out.push(acc);
    }
    Ok(out)
}

fn relation_of(ctx: &mut Ctx, base: &Fq, inverse: &Matrix<FqE>, power: &[FqE]) -> Res<Poly<FqE>> {
    let cs = residue_coordinates(ctx, base, inverse, power)?;
    let ring = PolyRing::new(base.clone(), "tau")?;
    let mut c = Vec::with_capacity(cs.len() + 1);
    for v in &cs {
        c.push(base.neg(ctx, v)?);
    }
    c.push(base.one());
    ring.make(ctx, c)
}

fn residue_algebra(ctx: &mut Ctx, order: &CurveOrder, prime: &Poly<FqE>, constants: &Fq) -> Res<ResidueAlgebra> {
    let ring = PolyRing::new(constants.clone(), "rho")?;
    let modulus = ring.make(ctx, prime.coefficients().to_vec())?;
    let base = Fq::extension_proven(ctx, constants, "rho", &modulus)?;
    let tables = ring_tables(ctx, order, &base)?;
    let n = tables.len();
    let size = base.size().clone();
    let mut limit = BigInt::from(1u64);
    for _ in 0..n {
        limit = imul(ctx, &limit, &size)?;
    }
    let total = iadd(ctx, &size, &limit)?;
    let mut attempt = BigInt::ZERO;
    while attempt < total {
        ctx.tick(1)?;
        let seed = if attempt < size {
            let plus = iadd(ctx, &attempt, &BigInt::from(1u64))?;
            -plus
        } else {
            isub(ctx, &attempt, &size)?
        };
        attempt = iadd(ctx, &attempt, &BigInt::from(1u64))?;
        let primitive = seed_vector(ctx, &base, &seed, n)?;
        let (powers, power) = powers_of(ctx, order, &base, &tables, &primitive)?;
        let matrix = transpose(ctx, &powers, n)?;
        let Inversion::Inverse { inverse, .. } = invert(ctx, &base, &matrix)? else {
            continue;
        };
        let relation = relation_of(ctx, &base, &inverse, &power)?;
        let tau = PolyRing::new(base.clone(), "tau")?;
        let factors = factor_fq(ctx, &tau, &relation)?;
        let proof = ResidueAlgebra {
            base,
            tables,
            seed,
            primitive,
            powers,
            inverse,
            relation,
            factors,
        };
        verify_residue_algebra(ctx, order, prime, constants, &proof)?;
        return Ok(proof);
    }
    fail(Code::VerificationFailed, "complete tame residue generator enumeration")
}

/// TypeScript's `verifyReducedResidueAlgebra`: the residue field, the tables, the seed's vector and powers, the
/// inverse, the relation and its factorization.
pub fn verify_residue_algebra(
    ctx: &mut Ctx,
    order: &CurveOrder,
    prime: &Poly<FqE>,
    constants: &Fq,
    proof: &ResidueAlgebra,
) -> Res<()> {
    let base = &proof.base;
    demand(
        base.parent() == Some(constants) && base.modulus().map(|m| m.coefficients()) == Some(prime.coefficients()),
        Code::DomainMismatch,
        "complete finite residue base",
    )?;
    let tables = ring_tables(ctx, order, base)?;
    demand(
        tables == proof.tables,
        Code::VerificationFailed,
        "finite residue multiplication coverage",
    )?;
    let n = tables.len();
    let primitive = seed_vector(ctx, base, &proof.seed, n)?;
    demand(
        primitive == proof.primitive,
        Code::VerificationFailed,
        "finite residue primitive/powers",
    )?;
    let (powers, power) = powers_of(ctx, order, base, &tables, &primitive)?;
    demand(
        powers == proof.powers,
        Code::VerificationFailed,
        "finite residue complete powers",
    )?;
    let matrix = transpose(ctx, &powers, n)?;
    let check = crate::alg_matrix::multiply(ctx, base, &matrix, &proof.inverse, n)?;
    let unit: Matrix<FqE> = (0..n)
        .map(|i| (0..n).map(|j| if i == j { base.one() } else { base.zero() }).collect())
        .collect();
    demand(check == unit, Code::VerificationFailed, "finite residue inverse")?;
    let relation = relation_of(ctx, base, &proof.inverse, &power)?;
    demand(
        relation == proof.relation,
        Code::VerificationFailed,
        "finite residue relation",
    )?;
    let tau = PolyRing::new(base.clone(), "tau")?;
    verify_factor_fq(ctx, &tau, &relation, &proof.factors)?;
    demand(
        matches!(proof.factors, FqFactorization::Factors { .. }),
        Code::VerificationFailed,
        "complete finite residue factors",
    )
}

fn map_request(ctx: &mut Ctx, algebra: &ResidueAlgebra, field: &Fq) -> Res<LinearSystem<FqE>> {
    let n = algebra.tables.len();
    let b = &algebra.base;
    let ring = field.parent_ring()?;
    let d = field.degree();
    let mut columns = Vec::with_capacity(n);
    for j in 0..n {
        let unit: Vec<FqE> = (0..n).map(|i| if i == j { b.one() } else { b.zero() }).collect();
        let coords = residue_coordinates(ctx, b, &algebra.inverse, &unit)?;
        let poly = ring.make(ctx, coords)?;
        let value = field.from_parent_poly(ctx, &poly)?;
        let reduced = field.to_parent_poly(ctx, &value)?;
        columns.push(
            (0..d)
                .map(|i| reduced.coefficient(i).cloned().unwrap_or_else(|| b.zero()))
                .collect::<Vec<_>>(),
        );
    }
    let matrix = transpose(ctx, &columns, d)?;
    Ok(LinearSystem {
        columns: n,
        matrix,
        rhs: vec![b.zero(); d],
    })
}

fn ideal_input(
    ctx: &mut Ctx,
    order: &CurveOrder,
    base: &Fq,
    prime: &Poly<FqE>,
    kernel: &LinearSolution<FqE>,
) -> Res<Matrix<crate::fq_lattice::FqFraction>> {
    let Outcome::Consistent { nullspace, .. } = &kernel.outcome else {
        return fail(Code::VerificationFailed, "complete finite residue kernel");
    };
    let f = &order.field;
    let one = f.ring.one();
    let n = order.lattice.dimension;
    let p = f.make(ctx, prime, &one)?;
    ctx.allocate(((n + nullspace.len()) * n) as u64)?;
    let mut rows = Vec::with_capacity(n + nullspace.len());
    for row in nullspace {
        let mut out = Vec::with_capacity(n);
        for v in row {
            let lifted = lift(ctx, order, base, v)?;
            out.push(f.make(ctx, &lifted, &one)?);
        }
        rows.push(out);
    }
    for i in 0..n {
        rows.push((0..n).map(|j| if i == j { p.clone() } else { f.zero() }).collect());
    }
    Ok(rows)
}

/// A residue-field element (a polynomial in ρ over the constants) read as a polynomial in the chart's variable.
fn lift(ctx: &mut Ctx, order: &CurveOrder, base: &Fq, v: &FqE) -> Res<Poly<FqE>> {
    let p = base.to_parent_poly(ctx, v)?;
    order.field.ring.make(ctx, p.coefficients().to_vec())
}

#[allow(
    clippy::too_many_arguments,
    reason = "TypeScript's reconstruction takes the place's parts one by one"
)]
fn reconstruct_place(
    ctx: &mut Ctx,
    curve: &CurveView,
    order: &CurveOrder,
    prime: &Poly<FqE>,
    algebra: &ResidueAlgebra,
    index: usize,
    residue: &Fq,
    kernel: &LinearSolution<FqE>,
    ideal: &CurveIdeal,
) -> Res<(u64, u64, u64)> {
    let FqFactorization::Factors { factors, .. } = &algebra.factors else {
        return fail(Code::VerificationFailed, "finite place factor index");
    };
    let Some(factor) = factors.get(index) else {
        return fail(Code::VerificationFailed, "finite place factor index");
    };
    demand(
        residue.parent() == Some(&algebra.base)
            && residue.modulus().map(|m| m.coefficients()) == Some(factor.polynomial.coefficients()),
        Code::DomainMismatch,
        "finite place residue construction",
    )?;
    let request = map_request(ctx, algebra, residue)?;
    verify_linear_solution(ctx, &algebra.base, &request, kernel)?;
    let n = curve.algebra.dimension;
    let d = residue.degree();
    let nullity = match &kernel.outcome {
        Outcome::Consistent { nullspace, .. } => nullspace.len(),
        Outcome::Inconsistent { .. } => usize::MAX,
    };
    demand(
        kernel.pivots.len() == d && nullity == n - d,
        Code::VerificationFailed,
        "finite place surjective map/complete kernel",
    )?;
    let input = ideal_input(ctx, order, &algebra.base, prime, kernel)?;
    reconstruct_ideal(ctx, &curve.algebra, order, &input, &ideal.lattice)?;
    let f = d as u64;
    Ok((factor.multiplicity, f, f * prime.degree() as u64))
}

/// The places over `prime` (TypeScript's `decomposeReducedPlaces`; at infinity the prime is u), checked.
pub fn decompose_places(
    ctx: &mut Ctx,
    curve: &CurveView,
    prime: &Poly<FqE>,
    infinity: bool,
) -> Res<PlaceDecomposition> {
    let order = curve.order(infinity);
    if infinity {
        let x = order.field.ring.x(ctx)?;
        demand(
            *prime == x,
            Code::InvalidInput,
            "finite infinity chart localized at zero",
        )?;
    }
    let constants = &curve.algebra.constants;
    let algebra = residue_algebra(ctx, order, prime, constants)?;
    let FqFactorization::Factors { factors, .. } = &algebra.factors else {
        return fail(Code::VerificationFailed, "finite place complete factors");
    };
    let mut places = Vec::with_capacity(factors.len());
    for (index, factor) in factors.iter().enumerate() {
        let residue = Fq::extension(
            ctx,
            &algebra.base,
            "sigma",
            &factor.polynomial,
            factor.irreducibility.clone(),
        )?;
        let request = map_request(ctx, &algebra, &residue)?;
        let kernel = solve_linear_system(ctx, &algebra.base, &request)?;
        let input = ideal_input(ctx, order, &algebra.base, prime, &kernel)?;
        let ideal = construct_ideal(ctx, &curve.algebra, order, &input)?;
        let (ramification, residue_degree, degree) =
            reconstruct_place(ctx, curve, order, prime, &algebra, index, &residue, &kernel, &ideal)?;
        places.push(Place {
            infinity,
            prime: prime.clone(),
            index,
            algebra: algebra.clone(),
            residue,
            kernel,
            ideal,
            ramification,
            residue_degree,
            degree,
        });
    }
    let proof = PlaceDecomposition {
        infinity,
        prime: prime.clone(),
        places,
    };
    verify_decomposition(ctx, curve, prime, infinity, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyReducedPlaceDecomposition`: the residue algebra, each place in order, Σ e·f = n, and the
/// product of the places' ideals to their ramification equal to pO.
pub fn verify_decomposition(
    ctx: &mut Ctx,
    curve: &CurveView,
    prime: &Poly<FqE>,
    infinity: bool,
    proof: &PlaceDecomposition,
) -> Res<()> {
    let order = curve.order(infinity);
    demand(
        proof.infinity == infinity && proof.prime == *prime,
        Code::DomainMismatch,
        "finite place decomposition expected request",
    )?;
    let Some(first) = proof.places.first() else {
        return fail(Code::VerificationFailed, "finite place factor coverage");
    };
    let algebra = &first.algebra;
    verify_residue_algebra(ctx, order, prime, &curve.algebra.constants, algebra)?;
    let FqFactorization::Factors { factors, .. } = &algebra.factors else {
        return fail(Code::VerificationFailed, "finite place factor coverage");
    };
    demand(
        proof.places.len() == factors.len(),
        Code::VerificationFailed,
        "finite place factor coverage",
    )?;
    let unit = unit_ideal(ctx, &curve.algebra, order)?;
    let mut product = unit.clone();
    let mut degree = 0u64;
    for (i, place) in proof.places.iter().enumerate() {
        demand(
            place.infinity == infinity && place.index == i && place.algebra == *algebra && place.prime == *prime,
            Code::DomainMismatch,
            "finite place ordered correspondence",
        )?;
        let (e, f, d) = reconstruct_place(
            ctx,
            curve,
            order,
            prime,
            algebra,
            i,
            &place.residue,
            &place.kernel,
            &place.ideal,
        )?;
        demand(
            e == place.ramification && f == place.residue_degree && d == place.degree,
            Code::VerificationFailed,
            "finite place e/f/degree",
        )?;
        degree += e * f;
        for _ in 0..e {
            let next = multiply_ideals(ctx, &curve.algebra, order, &product, &place.ideal)?;
            verify_product(ctx, &curve.algebra, order, &product, &place.ideal, &next)?;
            product = next;
        }
    }
    demand(
        degree == curve.algebra.dimension as u64,
        Code::VerificationFailed,
        "finite complete sum e f/product",
    )?;
    let f = &order.field;
    let one = f.ring.one();
    let p = f.make(ctx, prime, &one)?;
    let mut rows = Vec::with_capacity(unit.lattice.input.len());
    for row in &unit.lattice.input {
        let mut out = Vec::with_capacity(row.len());
        for v in row {
            out.push(f.mul(ctx, v, &p)?);
        }
        rows.push(out);
    }
    let principal = construct_ideal(ctx, &curve.algebra, order, &rows)?;
    demand(
        equal_ideals(ctx, order, &product, &principal)?,
        Code::VerificationFailed,
        "finite complete prime ideal product",
    )
}

/// Checks one supplied place without any place or residue search (TypeScript's `verifyReducedPlace`): its residue
/// algebra, then its residue field, kernel, ideal, ramification and degrees reconstructed.
pub fn verify_place(ctx: &mut Ctx, curve: &CurveView, place: &Place) -> Res<()> {
    ctx.tick(1)?;
    let order = curve.order(place.infinity);
    verify_residue_algebra(ctx, order, &place.prime, &curve.algebra.constants, &place.algebra)?;
    let (e, f, d) = reconstruct_place(
        ctx,
        curve,
        order,
        &place.prime,
        &place.algebra,
        place.index,
        &place.residue,
        &place.kernel,
        &place.ideal,
    )?;
    demand(
        e == place.ramification && f == place.residue_degree && d == place.degree,
        Code::VerificationFailed,
        "finite place e/f/degree",
    )
}

/// The residue at a place of a value integral on its chart (TypeScript's `evaluateReducedPlaceIntegral`): the
/// value's coordinates in the chart order's basis, each reduced modulo the prime, then read in the cyclic element's
/// power basis as an element of the place's residue field.
pub fn evaluate_integral(ctx: &mut Ctx, curve: &CurveView, place: &Place, input: &CurveValue) -> Res<FqE> {
    ctx.tick(1)?;
    let base = &place.algebra.base;
    let order = curve.order(place.infinity);
    let coordinates = order_coordinates(ctx, order, input)?;
    let mut vector = Vec::with_capacity(coordinates.len());
    for v in &coordinates {
        let numerator = residue_poly(ctx, base, v.numerator())?;
        let denominator = residue_poly(ctx, base, v.denominator())?;
        vector.push(base.exact_divide(ctx, &numerator, &denominator)?);
    }
    let cs = residue_coordinates(ctx, base, &place.algebra.inverse, &vector)?;
    let ring = place.residue.parent_ring()?;
    let p = ring.make(ctx, cs)?;
    place.residue.from_parent_poly(ctx, &p)
}

/// Whether two places are the same (TypeScript's `equalReducedPlaces`: the same chart and equal ideals).
pub fn equal_places(ctx: &mut Ctx, curve: &CurveView, a: &Place, b: &Place) -> Res<bool> {
    if a.infinity != b.infinity {
        return Ok(false);
    }
    equal_ideals(ctx, curve.order(a.infinity), &a.ideal, &b.ideal)
}

#[cfg(test)]
mod tests;
