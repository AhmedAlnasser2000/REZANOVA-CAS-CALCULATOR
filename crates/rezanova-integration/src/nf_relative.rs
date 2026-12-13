// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L9 (PORT4 G4): number fields over number fields (ports of `core/relative-number-field.ts` and
//! `core/constant-minimal-polynomial.ts`).
//!
//! A relative field: a target T = Q(β) seen over an embedded source S = Q(α) of degree a dividing T's degree b, with
//! the basis βⁱ·ι(αʲ) (i < b/a, j < a), the inverse of its coordinate matrix over Q (any producer measured fastest:
//! the inverse is unique), and β's relation over S read from that inverse, TypeScript's answer.
//!
//! The minimal polynomial of a value θ of a field K over a subfield C of its tower (owner decision, 2026-12-10): the
//! degree m is guessed first, from the rank of all the columns θᵏ·cʲ modulo a word prime (a rank modulo p is never
//! above the true rank, so the guess is at most m); then two exact solves over Q in TypeScript's C-span coordinates:
//! θᵐ in the span of θᵏ·cʲ (k < m) gives the relation (unique, the columns being independent), and θᵐ⁻¹ outside the
//! span of θᵏ·cʲ (k < m − 1) proves no relation of lower degree exists. TypeScript's per-degree list of eliminations is
//! its evidence format and is not kept; the polynomial is TypeScript's.

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_embed::Embedding;
use crate::alg_matrix::{Matrix, invert_once};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system};
use crate::nf_prime::{Primes, Zp};
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

/// A number field.
pub type NumberField<'t> = AlgebraicField<'t, RationalField>;

/// T over an embedded S (TypeScript's `RelativeNumberField`).
#[derive(Clone, Debug, PartialEq)]
pub struct RelativeField {
    /// b / a.
    pub degree: usize,
    /// β⁰, …, β^{degree − 1}.
    pub powers: Vec<Alg<Rational>>,
    /// The basis's coordinate matrix (column i·a + j: βⁱ·ι(αʲ)).
    pub matrix: Matrix<Rational>,
    /// Its inverse.
    pub inverse: Matrix<Rational>,
    /// β's monic relation over S (variable `relativeConstant`).
    pub relation: Poly<Alg<Rational>>,
}

fn check_simple(k: &NumberField<'_>) -> Res<usize> {
    demand(k.h == 1, Code::DomainMismatch, "relative constant embedding")?;
    k.degree()
}

/// `inverse` · `vector`.
fn apply(ctx: &mut Ctx, inverse: &Matrix<Rational>, vector: &[Rational]) -> Res<Vec<Rational>> {
    let q = RationalField;
    let mut out = Vec::with_capacity(inverse.len());
    for row in inverse {
        let mut sum = q.zero();
        for (a, b) in row.iter().zip(vector) {
            ctx.tick(1)?;
            let t = q.mul(ctx, a, b)?;
            sum = q.add(ctx, &sum, &t)?;
        }
        out.push(sum);
    }
    Ok(out)
}

/// S's element with these power coefficients.
fn element(ctx: &mut Ctx, s: &NumberField<'_>, cs: &[Rational]) -> Res<Alg<Rational>> {
    let ring = PolyRing::new(s.tower.field(0)?, "z")?;
    let p = ring.make(ctx, cs.iter().cloned().map(Alg::Base).collect())?;
    s.make(ctx, p)
}

/// T over S, given the embedding e: S → T (TypeScript's `constructRelativeNumberFieldWithin`).
pub fn relative_field(
    ctx: &mut Ctx,
    s: &NumberField<'_>,
    t: &NumberField<'_>,
    e: &Embedding<Rational>,
) -> Res<RelativeField> {
    ctx.producer("relative_field")?;
    let (a, b) = (check_simple(s)?, check_simple(t)?);
    demand(
        b % a == 0,
        Code::VerificationFailed,
        "relative constant degree quotient",
    )?;
    let degree = b / a;
    ctx.allocate((b + degree + a) as u64)?;
    let (alpha, beta) = (s.generator(ctx)?, t.generator(ctx)?);
    let (mut powers, mut columns, mut power) = (Vec::with_capacity(degree), Vec::with_capacity(b), t.one());
    for _ in 0..degree {
        powers.push(power.clone());
        let mut c = s.one();
        for _ in 0..a {
            let image = e.map(ctx, s, t, &c)?;
            let v = t.mul(ctx, &power, &image)?;
            columns.push(t.coordinates(ctx, &v)?);
            c = s.mul(ctx, &c, &alpha)?;
        }
        power = t.mul(ctx, &power, &beta)?;
    }
    let matrix: Matrix<Rational> = (0..b).map(|k| columns.iter().map(|c| c[k].clone()).collect()).collect();
    let Some(inverse) = invert_once(ctx, &RationalField, &matrix)? else {
        return fail(Code::VerificationFailed, "relative constant full basis rank");
    };
    let vector = t.coordinates(ctx, &power)?;
    let next = apply(ctx, &inverse, &vector)?;
    let mut coefficients = Vec::with_capacity(degree + 1);
    for chunk in next.chunks(a) {
        let v = element(ctx, s, chunk)?;
        coefficients.push(s.neg(ctx, &v)?);
    }
    coefficients.push(s.one());
    let relation = PolyRing::new(*s, "relativeConstant")?.make(ctx, coefficients)?;
    Ok(RelativeField {
        degree,
        powers,
        matrix,
        inverse,
        relation,
    })
}

/// A value of T as its coefficients in β's powers over S (TypeScript's `relativeNumberFieldCoordinates`).
pub fn relative_coordinates(
    ctx: &mut Ctx,
    rel: &RelativeField,
    s: &NumberField<'_>,
    t: &NumberField<'_>,
    v: &Alg<Rational>,
) -> Res<Vec<Alg<Rational>>> {
    let a = check_simple(s)?;
    let vector = t.coordinates(ctx, v)?;
    let expanded = apply(ctx, &rel.inverse, &vector)?;
    expanded.chunks(a).map(|chunk| element(ctx, s, chunk)).collect()
}

/// The value with these coefficients (TypeScript's `relativeNumberFieldValue`).
pub fn relative_value(
    ctx: &mut Ctx,
    rel: &RelativeField,
    s: &NumberField<'_>,
    t: &NumberField<'_>,
    e: &Embedding<Rational>,
    values: &[Alg<Rational>],
) -> Res<Alg<Rational>> {
    demand(
        values.len() == rel.degree,
        Code::InvalidInput,
        "relative constant complete coefficients",
    )?;
    let mut out = t.zero();
    for (v, p) in values.iter().zip(&rel.powers) {
        let image = e.map(ctx, s, t, v)?;
        let term = t.mul(ctx, p, &image)?;
        out = t.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// θ's minimal polynomial over C (TypeScript's `ConstantMinimalPolynomial`, without its elimination list).
#[derive(Clone, Debug, PartialEq)]
pub struct ConstantMinimal {
    /// θ⁰, …, θᵐ.
    pub powers: Vec<Alg<Rational>>,
    /// The monic relation over C (variable `residue`).
    pub polynomial: Poly<Alg<Rational>>,
    /// The solve at m (consistent).
    pub relation: LinearSolution<Rational>,
    /// The solve at m − 1 (inconsistent), for m > 1.
    pub minimality: Option<LinearSolution<Rational>>,
}

/// The columns θᵏ·ι(cʲ) (k < i, j < d) with θⁱ as the right-hand side.
fn system(
    ctx: &mut Ctx,
    c: &NumberField<'_>,
    k: &NumberField<'_>,
    lift: &Embedding<Rational>,
    powers: &[Alg<Rational>],
    i: usize,
) -> Res<LinearSystem<Rational>> {
    let (d, n) = (c.degree()?, k.dimension()?);
    ctx.allocate((i * d * n) as u64)?;
    let gamma = c.generator(ctx)?;
    let mut columns = Vec::with_capacity(i * d);
    for p in &powers[..i] {
        let mut scalar = c.one();
        for _ in 0..d {
            let image = lift.map(ctx, c, k, &scalar)?;
            let v = k.mul(ctx, p, &image)?;
            columns.push(k.coordinates(ctx, &v)?);
            scalar = c.mul(ctx, &scalar, &gamma)?;
        }
    }
    Ok(LinearSystem {
        columns: i * d,
        matrix: (0..n)
            .map(|r| columns.iter().map(|col| col[r].clone()).collect())
            .collect(),
        rhs: k.coordinates(ctx, &powers[i])?,
    })
}

/// The rank of a rational matrix modulo the first word prime dividing none of its denominators.
fn modular_rank(ctx: &mut Ctx, m: &Matrix<Rational>) -> Res<usize> {
    let mut primes = Primes::new();
    'primes: loop {
        let zp = Zp::new(primes.next_prime(ctx)?)?;
        let mut rows = Vec::with_capacity(m.len());
        for row in m {
            let mut r = Vec::with_capacity(row.len());
            for q in row {
                match zp.rational(ctx, q)? {
                    Some(v) => r.push(v),
                    None => continue 'primes,
                }
            }
            rows.push(r);
        }
        let columns = rows.first().map(Vec::len).unwrap_or(0);
        let mut rank = 0;
        for j in 0..columns {
            ctx.tick(rows.len() as u64)?;
            let Some(p) = (rank..rows.len()).find(|&i| rows[i][j] != 0) else {
                continue;
            };
            rows.swap(rank, p);
            let inverse = zp.inv(rows[rank][j]).unwrap_or(0);
            let pivot = rows[rank].clone();
            for row in rows.iter_mut().skip(rank + 1) {
                let f = zp.mul(row[j], inverse);
                if f != 0 {
                    for (x, y) in row.iter_mut().zip(&pivot) {
                        *x = zp.sub(*x, zp.mul(f, *y));
                    }
                }
            }
            rank += 1;
        }
        return Ok(rank);
    }
}

/// θ's minimal polynomial over the subfield C (height `hs`) of its field K (height h ≥ hs) of one tower (TypeScript's
/// `constantMinimalPolynomialWithin`).
pub fn constant_minimal_polynomial(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<RationalField>,
    hs: usize,
    h: usize,
    input: &Alg<Rational>,
) -> Res<ConstantMinimal> {
    ctx.producer("constant_minimal_polynomial")?;
    let (c, k) = (tower.field(hs)?, tower.field(h)?);
    check_simple(&c)?;
    k.check(input)?;
    let (d, n) = (c.degree()?, k.dimension()?);
    demand(
        n % d == 0,
        Code::VerificationFailed,
        "constant relative degree quotient",
    )?;
    let lift = Embedding::ancestor(ctx, hs, h)?;
    let top = n / d;
    let mut powers = vec![k.one()];
    for i in 1..=top {
        let next = k.mul(ctx, &powers[i - 1], input)?;
        powers.push(next);
    }
    let all = system(ctx, &c, &k, &lift, &powers, top)?;
    let mut m = (modular_rank(ctx, &all.matrix)? / d).max(1);
    let relation = loop {
        demand(
            m <= top,
            Code::VerificationFailed,
            "finite constant extension lacks its complete minimal relation",
        )?;
        let sys = system(ctx, &c, &k, &lift, &powers, m)?;
        let s = solve_linear_system(ctx, &RationalField, &sys)?;
        if matches!(s.outcome, Outcome::Consistent { .. }) {
            break s;
        }
        m += 1;
    };
    let minimality = if m > 1 {
        let sys = system(ctx, &c, &k, &lift, &powers, m - 1)?;
        let s = solve_linear_system(ctx, &RationalField, &sys)?;
        demand(
            matches!(s.outcome, Outcome::Inconsistent { .. }),
            Code::VerificationFailed,
            "constant minimal polynomial first dependence",
        )?;
        Some(s)
    } else {
        None
    };
    let Outcome::Consistent { particular, nullspace } = &relation.outcome else {
        return fail(Code::VerificationFailed, "minimal polynomial complete final relation");
    };
    demand(
        nullspace.is_empty(),
        Code::VerificationFailed,
        "constant minimal polynomial unique relation",
    )?;
    let mut coefficients = Vec::with_capacity(m + 1);
    for chunk in particular.chunks(d) {
        let v = element(ctx, &c, chunk)?;
        coefficients.push(c.neg(ctx, &v)?);
    }
    coefficients.push(c.one());
    let polynomial = PolyRing::new(c, "residue")?.make(ctx, coefficients)?;
    powers.truncate(m + 1);
    Ok(ConstantMinimal {
        powers,
        polynomial,
        relation,
        minimality,
    })
}
