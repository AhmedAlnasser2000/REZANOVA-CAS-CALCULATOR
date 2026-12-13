// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Radical elimination by the tower norm (port of `constraints/elimination.ts`).
//!
//! With f = N/D in tower form, the norm R(x) = det(multiplication by N on ℚ[x][w]/(tower)) is the product of N over
//! every assignment of the tower's roots (with multiplicity), so every real zero of f (one assignment: the real
//! branch, with D ≠ 0) is a root of R. R is computed exactly: the matrix entries are polynomials in x, so
//! deg R ≤ Σ_columns max entry degree; R is evaluated (Bareiss determinant over ℚ) at that many integer points plus
//! one and interpolated. Each real root of R is a candidate, kept only when exact evaluation of f there is 0 (outside
//! the domain or nonzero: dropped). The step is forward-only; the exact confirmation makes the list complete and
//! sound. R ≡ 0 with N ≢ 0 means dependent radicals (a zero divisor), refused.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::linear::determinant;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_add, r_divide, r_multiply, r_subtract, rational};
use crate::core::decision::rational_form::{LeafPoly, Refusal, owners};
use crate::core::decision::univariate::zeros_of;
use crate::core::execution::{Ctx, Res};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};

use super::tower::{SPoly, TowerForm, TowerLevel, monomial, multiply, reduce, tower_form};

/// What elimination finds.
#[derive(Clone, Debug)]
pub enum Eliminated {
    /// The real zeros, confirmed exactly.
    Values(Vec<ExprId>),
    /// The expression is zero wherever it is defined.
    All,
    /// Not decided here.
    Refused(Refusal),
}

/// Mixed-radix basis of monomials w^β with βᵢ < dᵢ.
struct Basis {
    size: usize,
    strides: Vec<usize>,
    degrees: Vec<usize>,
}

impl Basis {
    fn new(tower: &[TowerLevel]) -> Basis {
        let mut strides = Vec::with_capacity(tower.len());
        let mut size = 1usize;
        for level in tower {
            strides.push(size);
            size *= level.degree as usize;
        }
        Basis {
            size,
            strides,
            degrees: tower.iter().map(|l| l.degree as usize).collect(),
        }
    }

    fn index(&self, exponents: &[u64]) -> usize {
        exponents
            .iter()
            .enumerate()
            .fold(0, |acc, (i, &v)| acc + v as usize * self.strides[i])
    }

    fn mono(&self, j: usize) -> Vec<u64> {
        let mut out = vec![0u64];
        for (i, &d) in self.degrees.iter().enumerate() {
            out.push(((j / self.strides[i]) % d) as u64);
        }
        out
    }
}

/// Multiplication matrix of N: entry (row, column) is a dense polynomial in x.
fn multiplication_matrix(ctx: &mut Ctx, n: &SPoly, tower: &[TowerLevel]) -> Res<Vec<Vec<Vec<Rational>>>> {
    let b = Basis::new(tower);
    ctx.allocate((b.size * b.size) as u64)?;
    let mut m: Vec<Vec<Vec<Rational>>> = vec![vec![Vec::new(); b.size]; b.size];
    #[allow(
        clippy::needless_range_loop,
        reason = "column j is written in the row each term picks"
    )]
    for j in 0..b.size {
        let mono = monomial(ctx, &b.mono(j))?;
        let p = multiply(ctx, n, &mono)?;
        let product = reduce(ctx, &p, tower)?;
        for t in product.values() {
            let exps: Vec<u64> = (0..tower.len())
                .map(|i| t.mono.get(i + 1).copied().unwrap_or(0))
                .collect();
            let row = b.index(&exps);
            let d = t.mono.first().copied().unwrap_or(0) as usize;
            ctx.allocate(d as u64 + 1)?;
            while m[row][j].len() <= d {
                let z = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
                m[row][j].push(z);
            }
            m[row][j][d] = r_add(ctx, &m[row][j][d], &t.c)?;
        }
    }
    Ok(m)
}

fn horner(ctx: &mut Ctx, p: &[Rational], x: &Rational) -> Res<Rational> {
    let mut acc = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
    for c in p.iter().rev() {
        let m = r_multiply(ctx, &acc, x)?;
        acc = r_add(ctx, &m, c)?;
    }
    Ok(acc)
}

/// Newton interpolation through (xᵢ, yᵢ), in monomial coefficients.
fn interpolate(ctx: &mut Ctx, xs: &[Rational], ys: &[Rational]) -> Res<Vec<Rational>> {
    let n = xs.len();
    let mut a = ys.to_vec();
    for k in 1..n {
        for i in (k..n).rev() {
            ctx.tick(1)?;
            let num = r_subtract(ctx, &a[i], &a[i - 1])?;
            let den = r_subtract(ctx, &xs[i], &xs[i - k])?;
            a[i] = r_divide(ctx, &num, &den)?;
        }
    }
    let mut p: Vec<Rational> = vec![a[n - 1].clone()];
    for i in (0..n.saturating_sub(1)).rev() {
        // p ← p·(x − xᵢ) + aᵢ
        let mut next = Vec::with_capacity(p.len() + 1);
        for _ in 0..=p.len() {
            next.push(rational(ctx, BigInt::ZERO, BigInt::ONE)?);
        }
        for (k, c) in p.iter().enumerate() {
            next[k + 1] = r_add(ctx, &next[k + 1], c)?;
            let m = r_multiply(ctx, c, &xs[i])?;
            next[k] = r_subtract(ctx, &next[k], &m)?;
        }
        next[0] = r_add(ctx, &next[0], &a[i])?;
        p = next;
    }
    Ok(p)
}

/// The norm R(x) of N over the tower (exact).
pub fn tower_norm(ctx: &mut Ctx, n: &SPoly, tower: &[TowerLevel]) -> Res<Vec<Rational>> {
    let m = multiplication_matrix(ctx, n, tower)?;
    let size = m.len();
    let mut bound = 0usize;
    for j in 0..size {
        bound += m.iter().map(|row| row[j].len().saturating_sub(1)).max().unwrap_or(0);
    }
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for i in 0..=bound {
        ctx.tick(1)?;
        let v = if i % 2 == 1 {
            (i as i64 + 1) / 2
        } else {
            -(i as i64) / 2
        };
        let point = rational(ctx, BigInt::from(v), BigInt::ONE)?;
        let mut evaluated = Vec::with_capacity(size);
        for row in &m {
            let mut r = Vec::with_capacity(row.len());
            for entry in row {
                r.push(horner(ctx, entry, &point)?);
            }
            evaluated.push(r);
        }
        ys.push(determinant(ctx, &evaluated)?);
        xs.push(point);
    }
    interpolate(ctx, &xs, &ys)
}

/// The real zeros of f in x, by eliminating its radicals.
pub fn eliminate_radicals(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<Eliminated> {
    let (num, tower) = match tower_form(store, f, x)? {
        TowerForm::Refused(r) => return Ok(Eliminated::Refused(r)),
        TowerForm::UndefinedEverywhere => return Ok(Eliminated::Values(Vec::new())),
        TowerForm::Form { num, tower, .. } => (num, tower),
    };
    if num.is_empty() {
        return Ok(Eliminated::All);
    }
    let r = tower_norm(&mut store.ctx, &num, &tower)?;
    let norm = poly::make::<QQ>(&mut store.ctx, r)?;
    if norm.is_empty() {
        return Ok(Eliminated::Refused(Refusal::new(
            owners::CONSTRAINTS,
            "dependent radicals (the elimination norm vanishes identically)",
        )));
    }
    let mut values = Vec::new();
    for z in zeros_of(store, &LeafPoly::Rational(norm), EvaluationDomain::Real)? {
        let c = match &z {
            ExactValue::Rational(v) => store.number(v.clone())?,
            ExactValue::Algebraic(root) => store.algebraic(root)?,
        };
        let s = store.substitute(f, &BTreeMap::from([(x.to_string(), c)]))?;
        match evaluate_exact(store, s, EvaluationDomain::Real)? {
            Evaluation::Undefined(_) => continue,
            Evaluation::NotExact(_, detail) => {
                return Ok(Eliminated::Refused(Refusal::new(
                    owners::CONSTRAINTS,
                    format!("a candidate cannot be confirmed exactly ({detail})"),
                )));
            }
            Evaluation::Exact(ExactValue::Rational(v)) if v.num.is_zero() => values.push(c),
            Evaluation::Exact(_) => {}
        }
    }
    Ok(Eliminated::Values(values))
}
