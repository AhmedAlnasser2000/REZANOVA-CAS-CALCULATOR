// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L25 (PORT4 G11): Trager's integral-basis Hermite reduction of f·dx on a curve over its exact constants (port of
//! `core/algebraic-hermite.ts`, solved by the split decided at G11's planning).
//!
//! - The connection: an integral basis w (the finite order's), E·wᵢ′ = Σⱼ Mᵢⱼwⱼ with E the common denominator of the
//!   derivatives' coordinates, square-free (checked).
//! - The reduction: f = Σ aⱼwⱼ / D with E | D; while D has a repeated component, take the highest one v^m (m > 1),
//!   u = D / v^m, ℓ = m − 1, t = u·v/E, and solve Σᵢ bᵢ·(t·Mᵢⱼ − ℓ·u·v′·δᵢⱼ) ≡ aⱼ mod v for bᵢ of degree < deg v
//!   (unique, Trager); the correction Σ bᵢwᵢ / v^ℓ; the new numerators (aⱼ − uv·bⱼ′ + ℓuv′bⱼ − t·Σᵢ bᵢMᵢⱼ)/v over
//!   D / v. Until D is square-free: f = g′ + h with h's denominator square-free.
//! - The split (owner, 2026-12-12; results identical, the solution being unique): v = v₁·v₂ with v₁ = gcd(v, E).
//!   Modulo v₂, t ≡ 0, so bⱼ ≡ aⱼ·(−ℓuv′)⁻¹ — one inverse for all n coordinates. Modulo v₁, the operator's nonzero
//!   pattern splits the unknowns into strongly connected blocks, solved in dependency order, each a dense system of
//!   size |block|·deg v₁ over C (TypeScript solves one system of size n·deg v). The parts are joined by the Chinese
//!   remainder theorem and the full congruence is checked.
//! - The check: every step's congruence and exact transition, f = g′ + h exactly, D square-free at the end.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_conditions::Condition;
use crate::alg_curve::{AlgebraicCurve, Constants, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_derivative::differentiate;
use crate::alg_differential::{integration_conditions, verify_integration_conditions};
use crate::alg_lattice;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Poly, PolyRing, divide, exact_divide, extended_gcd, gcd, monic};
use crate::square_free::square_free;
use crate::tower::Element;
use rezanova_bigint::BigInt;

type P = Poly<CurveConstant>;

/// A map from a value of K to its coordinates over C(x) in some basis.
pub type CoordinateMap<'c> = dyn FnMut(&mut Ctx, &Alg<Element>) -> Res<Vec<CurveScalar>> + 'c;

/// E·wᵢ′ = Σⱼ Mᵢⱼwⱼ for a basis w (TypeScript's `AlgebraicConnection`, kept to its results).
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    /// wᵢ.
    pub basis: Vec<Alg<Element>>,
    /// wᵢ′.
    pub derivatives: Vec<Alg<Element>>,
    /// Mᵢⱼ.
    pub matrix: Vec<Vec<P>>,
    /// E, monic and square-free.
    pub denominator: P,
}

/// The derivative of an element of K.
pub fn derivative(ctx: &mut Ctx, s: &CurveSetting<'_>, value: &Alg<Element>) -> Res<Alg<Element>> {
    Ok(differentiate(ctx, s.owner.tower, s.owner.h, value)?.value)
}

/// The finite order's basis as functions.
pub fn finite_basis(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<Vec<Alg<Element>>> {
    let rows = &curve.finite.lattice.basis;
    ctx.allocate(rows.len() as u64)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        out.push(s.order_native(ctx, &curve.coordinates, false, row)?);
    }
    Ok(out)
}

/// The connection of a basis, given a map to its coordinates over C(x).
pub fn connection_of(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    basis: Vec<Alg<Element>>,
    coordinates: &mut CoordinateMap<'_>,
) -> Res<Connection> {
    let r = &s.scalar.ring;
    let n = basis.len();
    ctx.allocate((n * n + 2 * n) as u64)?;
    let mut derivatives = Vec::with_capacity(n);
    let mut rows = Vec::with_capacity(n);
    for w in &basis {
        let d = derivative(ctx, s, w)?;
        let row = coordinates(ctx, &d)?;
        demand(
            row.len() == n,
            Code::VerificationFailed,
            "connection derivative coordinate correspondence",
        )?;
        derivatives.push(d);
        rows.push(row);
    }
    let list: Vec<P> = rows.iter().flatten().map(|v| v.denominator().clone()).collect();
    let e = alg_lattice::denominators(ctx, &s.rules, r, &list)?.common;
    let de = r.derivative(ctx, &e)?;
    demand(
        gcd(ctx, r, &e, &de)?.degree() == 0,
        Code::VerificationFailed,
        "connection square-free denominator",
    )?;
    let mut matrix = Vec::with_capacity(n);
    for row in &rows {
        let mut out = Vec::with_capacity(n);
        for v in row {
            let k = exact_divide(ctx, r, &e, v.denominator())?;
            out.push(r.mul(ctx, v.numerator(), &k)?);
        }
        matrix.push(out);
    }
    Ok(Connection {
        basis,
        derivatives,
        matrix,
        denominator: e,
    })
}

/// The finite integral basis's connection (TypeScript's `constructAlgebraicConnectionWithin`), checked.
pub fn connection(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve) -> Res<Connection> {
    let basis = finite_basis(ctx, s, curve)?;
    let mut coordinates =
        |ctx: &mut Ctx, v: &Alg<Element>| s.order_coordinates(ctx, &curve.coordinates, &curve.finite, v);
    let proof = connection_of(ctx, s, basis, &mut coordinates)?;
    verify_connection(ctx, s, &proof)?;
    Ok(proof)
}

/// Checks a connection: E·wᵢ′ = Σⱼ Mᵢⱼwⱼ exactly, E square-free and monic.
pub fn verify_connection(ctx: &mut Ctx, s: &CurveSetting<'_>, proof: &Connection) -> Res<()> {
    let r = &s.scalar.ring;
    let n = proof.basis.len();
    demand(
        proof.derivatives.len() == n && proof.matrix.len() == n && proof.matrix.iter().all(|row| row.len() == n),
        Code::VerificationFailed,
        "connection full integral basis coverage",
    )?;
    let e = &proof.denominator;
    demand(
        !e.is_zero() && monic(ctx, r, e)? == *e,
        Code::VerificationFailed,
        "connection monic denominator",
    )?;
    let de = r.derivative(ctx, e)?;
    demand(
        gcd(ctx, r, e, &de)?.degree() == 0,
        Code::VerificationFailed,
        "connection square-free denominator",
    )?;
    let e_native = poly_native(ctx, s, e)?;
    for i in 0..n {
        let d = derivative(ctx, s, &proof.basis[i])?;
        demand(
            d == proof.derivatives[i],
            Code::VerificationFailed,
            "connection derivative",
        )?;
        let left = s.owner.mul(ctx, &e_native, &d)?;
        let right = combine(ctx, s, &proof.matrix[i], &proof.basis)?;
        demand(
            left == right,
            Code::VerificationFailed,
            "connection exact derivative identity",
        )?;
    }
    Ok(())
}

/// A polynomial of C\[x\] as an element of K.
pub fn poly_native(ctx: &mut Ctx, s: &CurveSetting<'_>, p: &P) -> Res<Alg<Element>> {
    let v = s.scalar.from_poly(p.clone());
    s.scalar_native(ctx, &v)
}

/// Σ cᵢ·wᵢ for polynomials cᵢ.
pub fn combine(ctx: &mut Ctx, s: &CurveSetting<'_>, coefficients: &[P], basis: &[Alg<Element>]) -> Res<Alg<Element>> {
    let mut out = s.owner.zero();
    for (c, w) in coefficients.iter().zip(basis) {
        if c.is_zero() {
            continue;
        }
        let k = poly_native(ctx, s, c)?;
        let t = s.owner.mul(ctx, &k, w)?;
        out = s.owner.add(ctx, &out, &t)?;
    }
    Ok(out)
}

/// Σ (aᵢ/D)·wᵢ.
pub fn value(ctx: &mut Ctx, s: &CurveSetting<'_>, basis: &[Alg<Element>], a: &[P], d: &P) -> Res<Alg<Element>> {
    let numerator = combine(ctx, s, a, basis)?;
    let denominator = poly_native(ctx, s, d)?;
    s.owner.exact_divide(ctx, &numerator, &denominator)
}

/// A value's numerators over the common denominator of its coordinates and `extra` (TypeScript's clearing).
pub fn clear(ctx: &mut Ctx, s: &CurveSetting<'_>, coordinates: &[CurveScalar], extra: &P) -> Res<(Vec<P>, P)> {
    let r = &s.scalar.ring;
    let mut list: Vec<P> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    list.push(extra.clone());
    let d = alg_lattice::denominators(ctx, &s.rules, r, &list)?.common;
    let mut a = Vec::with_capacity(coordinates.len());
    for v in coordinates {
        let k = exact_divide(ctx, r, &d, v.denominator())?;
        a.push(r.mul(ctx, v.numerator(), &k)?);
    }
    Ok((a, d))
}

// ---- One Hermite step. ----

/// One step: the highest repeated component v^m of the denominator and the solution of its congruence.
#[derive(Clone, Debug, PartialEq)]
pub struct HermiteStep {
    /// v.
    pub v: P,
    /// m (> 1).
    pub multiplicity: u64,
    /// u = D / v^m.
    pub u: P,
    /// bᵢ, of degree < deg v.
    pub coefficients: Vec<P>,
    /// Σ bᵢwᵢ / v^(m−1).
    pub correction: Alg<Element>,
}

fn reduce_mod(ctx: &mut Ctx, r: &PolyRing<Constants<'_>>, a: &P, m: &P) -> Res<P> {
    Ok(divide(ctx, r, a, m)?.remainder)
}

fn constant(ctx: &mut Ctx, s: &CurveSetting<'_>, k: i64) -> Res<CurveConstant> {
    s.c.of_integer(ctx, &BigInt::from(k))
}

fn multiplicity_i64(m: u64) -> Res<i64> {
    match i64::try_from(m) {
        Ok(v) => Ok(v),
        Err(_) => fail(Code::InvalidInput, "Hermite multiplicity size"),
    }
}

/// The operator Aᵢⱼ = t·Mᵢⱼ − ℓ·u·v′·δᵢⱼ.
pub(crate) fn operator(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    connection: &Connection,
    u: &P,
    v: &P,
    ell: u64,
) -> Res<Vec<Vec<P>>> {
    let r = &s.scalar.ring;
    let uv = r.mul(ctx, u, v)?;
    let t = exact_divide(ctx, r, &uv, &connection.denominator)?;
    let dv = r.derivative(ctx, v)?;
    let udv = r.mul(ctx, u, &dv)?;
    let minus_ell = constant(ctx, s, -multiplicity_i64(ell)?)?;
    let diagonal = r.scale(ctx, &udv, &minus_ell)?;
    let n = connection.matrix.len();
    let mut out = Vec::with_capacity(n);
    for (i, row) in connection.matrix.iter().enumerate() {
        let mut o = Vec::with_capacity(n);
        for (j, m) in row.iter().enumerate() {
            let mut p = r.mul(ctx, &t, m)?;
            if i == j {
                p = r.add(ctx, &p, &diagonal)?;
            }
            o.push(p);
        }
        out.push(o);
    }
    Ok(out)
}

/// Solves Σ_{i ∈ block} bᵢ·Aᵢⱼ ≡ rhsⱼ (j ∈ block) modulo m for bᵢ of degree < deg m; the solution must be unique.
pub(crate) fn solve_block(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    a: &[Vec<P>],
    block: &[usize],
    rhs: &[P],
    m: &P,
) -> Res<Vec<P>> {
    let r = &s.scalar.ring;
    let c = &s.c;
    let d = m.degree() as usize;
    let size = block.len() * d;
    ctx.allocate((size * size + 2 * size) as u64)?;
    // Column (i, k): the coefficients of x^k·A_{i j} mod m, for each equation j of the block.
    let mut columns: Vec<Vec<CurveConstant>> = Vec::with_capacity(size);
    for &i in block {
        for k in 0..d {
            let monomial = r.monomial(ctx, c.one(), k)?;
            let mut column = Vec::with_capacity(size);
            for &j in block {
                let p = r.mul(ctx, &a[i][j], &monomial)?;
                let p = reduce_mod(ctx, r, &p, m)?;
                for l in 0..d {
                    column.push(p.coefficient(l).cloned().unwrap_or_else(|| c.zero()));
                }
            }
            columns.push(column);
        }
    }
    let mut b = Vec::with_capacity(size);
    for p in rhs {
        let p = reduce_mod(ctx, r, p, m)?;
        for l in 0..d {
            b.push(p.coefficient(l).cloned().unwrap_or_else(|| c.zero()));
        }
    }
    let matrix: Vec<Vec<CurveConstant>> = (0..size)
        .map(|row| columns.iter().map(|col| col[row].clone()).collect())
        .collect();
    let system = LinearSystem {
        columns: size,
        matrix,
        rhs: b,
    };
    let solution = solve_linear_system(ctx, c, &system)?;
    let Outcome::Consistent { particular, nullspace } = solution.outcome else {
        return fail(
            Code::VerificationFailed,
            "complete integral-basis Hermite system is uniquely solvable",
        );
    };
    demand(
        nullspace.is_empty(),
        Code::VerificationFailed,
        "complete integral-basis Hermite system is uniquely solvable",
    )?;
    let mut out = Vec::with_capacity(block.len());
    for chunk in particular.chunks(d.max(1)) {
        out.push(r.make(ctx, chunk.to_vec())?);
    }
    Ok(out)
}

/// The strongly connected blocks of the pattern {i → j : Aᵢⱼ ≢ 0, i ≠ j}, in an order where every equation's other
/// unknowns are already solved.
fn blocks(pattern: &[Vec<bool>]) -> Vec<Vec<usize>> {
    let n = pattern.len();
    let mut reach = pattern.to_vec();
    for (i, row) in reach.iter_mut().enumerate() {
        row[i] = true;
    }
    for k in 0..n {
        let through = reach[k].clone();
        for row in reach.iter_mut().filter(|row| row[k]) {
            for (cell, t) in row.iter_mut().zip(&through) {
                *cell |= *t;
            }
        }
    }
    let mut assigned = vec![false; n];
    let mut components: Vec<Vec<usize>> = Vec::new();
    for i in 0..n {
        if assigned[i] {
            continue;
        }
        let component: Vec<usize> = (0..n).filter(|&j| reach[i][j] && reach[j][i]).collect();
        for &j in &component {
            assigned[j] = true;
        }
        components.push(component);
    }
    // Equation j involves the unknowns i with i → j; a block is ready once all its outside unknowns are solved.
    let mut done = vec![false; n];
    let mut order = Vec::with_capacity(components.len());
    let mut left: Vec<Vec<usize>> = components;
    while !left.is_empty() {
        let position = left
            .iter()
            .position(|block| {
                block
                    .iter()
                    .all(|&j| (0..n).all(|i| !pattern[i][j] || block.contains(&i) || done[i]))
            })
            .unwrap_or(0);
        let block = left.remove(position);
        for &j in &block {
            done[j] = true;
        }
        order.push(block);
    }
    order
}

/// The unique bᵢ of degree < deg v with Σᵢ bᵢAᵢⱼ ≡ aⱼ mod v, by the split.
fn solve_step(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    connection: &Connection,
    a: &[P],
    u: &P,
    v: &P,
    ell: u64,
) -> Res<Vec<P>> {
    let r = &s.scalar.ring;
    let n = a.len();
    let op = operator(ctx, s, connection, u, v, ell)?;
    let v1 = gcd(ctx, r, v, &connection.denominator)?;
    let v2 = exact_divide(ctx, r, v, &v1)?;
    // Modulo v₂: t ≡ 0, one inverse of −ℓuv′.
    let mut b2 = vec![r.zero(); n];
    if v2.degree() > 0 {
        let diagonal = reduce_mod(ctx, r, &op[0][0], &v2)?;
        // The diagonal entry modulo v₂ is −ℓuv′ (t·M₀₀ ≡ 0); checked against the definition.
        let dv = r.derivative(ctx, v)?;
        let udv = r.mul(ctx, u, &dv)?;
        let minus_ell = constant(ctx, s, -multiplicity_i64(ell)?)?;
        let expected = r.scale(ctx, &udv, &minus_ell)?;
        let expected = reduce_mod(ctx, r, &expected, &v2)?;
        demand(
            diagonal == expected,
            Code::VerificationFailed,
            "Hermite coprime part decouples",
        )?;
        let bezout = extended_gcd(ctx, r, &expected, &v2)?;
        demand(
            bezout.gcd.degree() == 0,
            Code::VerificationFailed,
            "Hermite coprime unit",
        )?;
        for j in 0..n {
            let p = r.mul(ctx, &a[j], &bezout.s)?;
            b2[j] = reduce_mod(ctx, r, &p, &v2)?;
        }
    }
    // Modulo v₁: blocks in dependency order.
    let mut b1 = vec![r.zero(); n];
    if v1.degree() > 0 {
        let mut reduced = Vec::with_capacity(n);
        for row in &op {
            let mut o = Vec::with_capacity(n);
            for p in row {
                o.push(reduce_mod(ctx, r, p, &v1)?);
            }
            reduced.push(o);
        }
        let pattern: Vec<Vec<bool>> = (0..n)
            .map(|i| (0..n).map(|j| i != j && !reduced[i][j].is_zero()).collect())
            .collect();
        for block in blocks(&pattern) {
            let mut rhs = Vec::with_capacity(block.len());
            for &j in &block {
                let mut p = a[j].clone();
                for i in 0..n {
                    if !block.contains(&i) && !reduced[i][j].is_zero() {
                        let t = r.mul(ctx, &b1[i], &reduced[i][j])?;
                        p = r.sub(ctx, &p, &t)?;
                    }
                }
                rhs.push(p);
            }
            let solved = solve_block(ctx, s, &reduced, &block, &rhs, &v1)?;
            for (&i, value) in block.iter().zip(solved) {
                b1[i] = value;
            }
        }
    }
    // The Chinese remainder theorem: b ≡ b₁ (v₁), b ≡ b₂ (v₂).
    let b = if v1.degree() <= 0 {
        b2
    } else if v2.degree() <= 0 {
        b1
    } else {
        let bezout = extended_gcd(ctx, r, &v1, &v2)?;
        demand(
            bezout.gcd.degree() == 0,
            Code::VerificationFailed,
            "Hermite coprime split",
        )?;
        let mut out = Vec::with_capacity(n);
        for (x1, x2) in b1.iter().zip(&b2) {
            let diff = r.sub(ctx, x2, x1)?;
            let k = r.mul(ctx, &diff, &bezout.s)?;
            let k = reduce_mod(ctx, r, &k, &v2)?;
            let lift = r.mul(ctx, &v1, &k)?;
            out.push(r.add(ctx, x1, &lift)?);
        }
        out
    };
    check_congruence(ctx, s, &op, a, &b, v)?;
    Ok(b)
}

/// Σᵢ bᵢAᵢⱼ ≡ aⱼ mod v with deg bᵢ < deg v.
fn check_congruence(ctx: &mut Ctx, s: &CurveSetting<'_>, op: &[Vec<P>], a: &[P], b: &[P], v: &P) -> Res<()> {
    let r = &s.scalar.ring;
    for (j, aj) in a.iter().enumerate() {
        let mut p = r.neg(ctx, aj)?;
        for (i, bi) in b.iter().enumerate() {
            let t = r.mul(ctx, bi, &op[i][j])?;
            p = r.add(ctx, &p, &t)?;
        }
        demand(
            reduce_mod(ctx, r, &p, v)?.is_zero(),
            Code::VerificationFailed,
            "Hermite exact modular congruence",
        )?;
    }
    demand(
        b.iter().all(|bi| bi.degree() < v.degree()),
        Code::VerificationFailed,
        "Hermite coefficient degree",
    )
}

/// The numerators after a step: (aⱼ − uv·bⱼ′ + ℓuv′bⱼ − t·Σᵢ bᵢMᵢⱼ) / v.
pub(crate) fn next_numerators(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    connection: &Connection,
    a: &[P],
    step: &HermiteStep,
) -> Res<Vec<P>> {
    let r = &s.scalar.ring;
    let ell = step.multiplicity - 1;
    let uv = r.mul(ctx, &step.u, &step.v)?;
    let t = exact_divide(ctx, r, &uv, &connection.denominator)?;
    let dv = r.derivative(ctx, &step.v)?;
    let udv = r.mul(ctx, &step.u, &dv)?;
    let ell_c = constant(ctx, s, multiplicity_i64(ell)?)?;
    let plus = r.scale(ctx, &udv, &ell_c)?;
    let mut out = Vec::with_capacity(a.len());
    for (j, aj) in a.iter().enumerate() {
        let db = r.derivative(ctx, &step.coefficients[j])?;
        let k = r.mul(ctx, &uv, &db)?;
        let mut p = r.sub(ctx, aj, &k)?;
        let k = r.mul(ctx, &plus, &step.coefficients[j])?;
        p = r.add(ctx, &p, &k)?;
        for (i, bi) in step.coefficients.iter().enumerate() {
            let k = r.mul(ctx, bi, &connection.matrix[i][j])?;
            let k = r.mul(ctx, &t, &k)?;
            p = r.sub(ctx, &p, &k)?;
        }
        out.push(exact_divide(ctx, r, &p, &step.v)?);
    }
    Ok(out)
}

// ---- The reduction (TypeScript's `reduceAlgebraicHermiteWithin`). ----

/// f = g′ + h with h's denominator square-free (TypeScript's `AlgebraicHermite`, kept to its results and steps).
#[derive(Clone, Debug, PartialEq)]
pub struct Hermite {
    /// f.
    pub input: Alg<Element>,
    /// f's numerators over D (E | D).
    pub numerators: Vec<P>,
    /// D.
    pub denominator: P,
    /// The steps.
    pub steps: Vec<HermiteStep>,
    /// g.
    pub field_part: Alg<Element>,
    /// g′.
    pub derivative: Alg<Element>,
    /// h's numerators over its square-free denominator.
    pub remainder_numerators: Vec<P>,
    /// h's denominator.
    pub remainder_denominator: P,
    /// h.
    pub remainder: Alg<Element>,
    /// The step's conditions (input, g).
    pub conditions: Vec<Condition<Element>>,
}

fn highest(ctx: &mut Ctx, s: &CurveSetting<'_>, d: &P) -> Res<Option<(P, u64)>> {
    let r = &s.scalar.ring;
    let decomposition = square_free(ctx, r, d)?;
    Ok(decomposition
        .factors
        .last()
        .filter(|f| f.multiplicity > 1)
        .map(|f| (f.factor.clone(), f.multiplicity)))
}

/// TypeScript's `reduceAlgebraicHermiteWithin`, with the connection of the curve's finite basis as input.
pub fn reduce_hermite(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    connection: &Connection,
    input: &Alg<Element>,
) -> Res<Hermite> {
    s.owner.check(input)?;
    let r = &s.scalar.ring;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    let (numerators, denominator) = clear(ctx, s, &coordinates, &connection.denominator)?;
    let (mut a, mut d) = (numerators.clone(), denominator.clone());
    let mut steps = Vec::new();
    let mut field_part = s.owner.zero();
    while let Some((v, m)) = highest(ctx, s, &d)? {
        let vm = r.power(ctx, &v, m)?;
        let u = exact_divide(ctx, r, &d, &vm)?;
        let coefficients = solve_step(ctx, s, connection, &a, &u, &v, m - 1)?;
        let vl = r.power(ctx, &v, m - 1)?;
        let correction = value(ctx, s, &connection.basis, &coefficients, &vl)?;
        let step = HermiteStep {
            v,
            multiplicity: m,
            u,
            coefficients,
            correction,
        };
        let next = next_numerators(ctx, s, connection, &a, &step)?;
        d = exact_divide(ctx, r, &d, &step.v)?;
        a = next;
        field_part = s.owner.add(ctx, &field_part, &step.correction)?;
        ctx.allocate(6)?;
        steps.push(step);
    }
    let derivative = derivative(ctx, s, &field_part)?;
    let remainder = value(ctx, s, &connection.basis, &a, &d)?;
    let conditions = integration_conditions(ctx, s, input, core::slice::from_ref(&field_part))?;
    let proof = Hermite {
        input: input.clone(),
        numerators,
        denominator,
        steps,
        field_part,
        derivative,
        remainder_numerators: a,
        remainder_denominator: d,
        remainder,
        conditions,
    };
    verify_hermite(ctx, s, curve, connection, input, &proof)?;
    Ok(proof)
}

/// Checks a Hermite reduction: the clearing, every step (highest repeated component, congruence, exact transition),
/// D square-free at the end, f = g′ + h.
pub fn verify_hermite(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    connection: &Connection,
    input: &Alg<Element>,
    proof: &Hermite,
) -> Res<()> {
    let r = &s.scalar.ring;
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "Hermite expected native input",
    )?;
    let coordinates = s.order_coordinates(ctx, &curve.coordinates, &curve.finite, input)?;
    let (numerators, denominator) = clear(ctx, s, &coordinates, &connection.denominator)?;
    demand(
        numerators == proof.numerators && denominator == proof.denominator,
        Code::VerificationFailed,
        "Hermite initial exact denominator clearing",
    )?;
    let (mut a, mut d) = (numerators, denominator);
    let mut field_part = s.owner.zero();
    for step in &proof.steps {
        let Some((v, m)) = highest(ctx, s, &d)? else {
            return fail(Code::VerificationFailed, "Hermite complete highest repeated component");
        };
        demand(
            v == step.v && m == step.multiplicity,
            Code::VerificationFailed,
            "Hermite complete highest repeated component",
        )?;
        let vm = r.power(ctx, &v, m)?;
        demand(
            exact_divide(ctx, r, &d, &vm)? == step.u,
            Code::VerificationFailed,
            "Hermite repeated denominator reconstruction",
        )?;
        let op = operator(ctx, s, connection, &step.u, &v, m - 1)?;
        check_congruence(ctx, s, &op, &a, &step.coefficients, &v)?;
        let vl = r.power(ctx, &v, m - 1)?;
        let correction = value(ctx, s, &connection.basis, &step.coefficients, &vl)?;
        demand(
            correction == step.correction,
            Code::VerificationFailed,
            "Hermite native correction",
        )?;
        a = next_numerators(ctx, s, connection, &a, step)?;
        d = exact_divide(ctx, r, &d, &v)?;
        field_part = s.owner.add(ctx, &field_part, &correction)?;
    }
    let dd = r.derivative(ctx, &d)?;
    demand(
        gcd(ctx, r, &d, &dd)?.degree() == 0,
        Code::VerificationFailed,
        "Hermite final square-free denominator",
    )?;
    let remainder = value(ctx, s, &connection.basis, &a, &d)?;
    demand(
        field_part == proof.field_part
            && a == proof.remainder_numerators
            && d == proof.remainder_denominator
            && remainder == proof.remainder,
        Code::VerificationFailed,
        "Hermite complete final mapping",
    )?;
    let g = derivative(ctx, s, &field_part)?;
    demand(g == proof.derivative, Code::VerificationFailed, "Hermite derivative")?;
    let sum = s.owner.add(ctx, &g, &remainder)?;
    demand(sum == *input, Code::VerificationFailed, "Hermite full explicit target")?;
    verify_integration_conditions(ctx, s, input, core::slice::from_ref(&field_part), &proof.conditions)
}

#[cfg(test)]
mod tests;
