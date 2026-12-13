// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Log-linear constants q₀ + Σ cᵢ·ln rᵢ with rational q₀, cᵢ and rational rᵢ > 0 (port of
//! `generators/constants.ts`).
//!
//! Exactness: over a coprime base b₁ … bₘ of the integers involved (pairwise coprime, hence multiplicatively
//! independent), ln b₁ … ln bₘ are ℚ-linearly independent, and by Baker's theorem so are 1, ln b₁ … ln bₘ (even over
//! the algebraic numbers). Coordinates in that basis therefore decide equality, proportionality and zero exactly. The
//! base is built by gcd splitting; no integer is factored.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, iquot, irem};
use crate::core::algebra::rational::{Rational, r_add, r_divide, r_multiply, r_subtract, rational};
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

/// A log-linear constant; `logs` is keyed by the canonical text of rᵢ, in insertion order.
#[derive(Clone, Debug)]
pub struct LogLinear {
    /// q₀.
    pub constant: Rational,
    /// rᵢ ↦ (rᵢ, cᵢ).
    pub logs: InsertionMap<String, (Rational, Rational)>,
}

fn int(n: i64) -> BigInt {
    BigInt::from(n)
}

/// Read a number-only expression as a log-linear constant, or None when it is not one.
pub fn parse_log_linear(store: &mut ExpressionStore, id: ExprId) -> Res<Option<LogLinear>> {
    let mut constant = rational(&mut store.ctx, int(0), int(1))?;
    let mut logs: InsertionMap<String, (Rational, Rational)> = InsertionMap::new();
    // Work list of (expression, rational multiplier); numeric factors distribute over sums.
    let one = rational(&mut store.ctx, int(1), int(1))?;
    let mut work: Vec<(ExprId, Rational)> = vec![(id, one)];
    while let Some((t, scale)) = work.pop() {
        store.ctx.tick(1)?;
        if let Some(v) = store.number_value(t).cloned() {
            let m = r_multiply(&mut store.ctx, &scale, &v)?;
            constant = r_add(&mut store.ctx, &constant, &m)?;
            continue;
        }
        match store.node(t).clone() {
            Node::Add(args) => {
                for a in args {
                    work.push((a, scale.clone()));
                }
                continue;
            }
            Node::Mul(args) if args.len() == 2 && store.number_value(args[0]).is_some() => {
                let c = store.number_value(args[0]).cloned().expect("checked");
                let m = r_multiply(&mut store.ctx, &scale, &c)?;
                work.push((args[1], m));
                continue;
            }
            Node::Apply { func: Func::Log, arg } => {
                let Some(base) = store.number_value(arg).cloned() else {
                    return Ok(None);
                };
                if !base.num.is_positive() {
                    return Ok(None);
                }
                let key = base.text();
                let coefficient = match logs.get(&key) {
                    Some((_, prior)) => {
                        let prior = prior.clone();
                        r_add(&mut store.ctx, &prior, &scale)?
                    }
                    None => scale,
                };
                logs.insert(key, (base, coefficient));
            }
            _ => return Ok(None),
        }
    }
    Ok(Some(LogLinear { constant, logs }))
}

/// The expression q₀ + Σ cᵢ·ln rᵢ.
pub fn log_linear_expression(store: &mut ExpressionStore, v: &LogLinear) -> Res<ExprId> {
    let mut terms = Vec::new();
    for (base, coefficient) in v.logs.values() {
        let c = store.number(coefficient.clone())?;
        let b = store.number(base.clone())?;
        let l = store.log(b)?;
        terms.push(store.mul(&[c, l])?);
    }
    let mut args = vec![store.number(v.constant.clone())?];
    args.extend(terms);
    store.add(&args)
}

fn dedup_above_one(values: impl IntoIterator<Item = BigInt>) -> Vec<BigInt> {
    let mut out: Vec<BigInt> = Vec::new();
    for v in values {
        if v > BigInt::ONE && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// Pairwise coprime integers > 1 whose products give every input (gcd splitting).
pub fn coprime_base(ctx: &mut Ctx, values: &[BigInt]) -> Res<Vec<BigInt>> {
    let mut list = dedup_above_one(values.iter().cloned());
    loop {
        ctx.tick(1)?;
        let mut split = None;
        'search: for i in 0..list.len() {
            for j in i + 1..list.len() {
                let g = igcd(ctx, &list[i], &list[j])?;
                if g > BigInt::ONE {
                    split = Some((i, j, g));
                    break 'search;
                }
            }
        }
        let Some((i, j, g)) = split else {
            list.sort();
            return Ok(list);
        };
        let mut next: Vec<BigInt> = list
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != i && *k != j)
            .map(|(_, v)| v.clone())
            .collect();
        next.push(iquot(ctx, &list[i], &g)?);
        next.push(iquot(ctx, &list[j], &g)?);
        next.push(g);
        list = dedup_above_one(next);
    }
}

/// Exponents of n over a coprime base that generates it (checked to divide out completely).
fn exponents(ctx: &mut Ctx, n: &BigInt, base: &[BigInt]) -> Res<Vec<BigInt>> {
    let mut rest = n.clone();
    let mut out = Vec::with_capacity(base.len());
    for b in base {
        let mut e = int(0);
        while rest > BigInt::ONE && irem(ctx, &rest, b)?.is_zero() {
            rest = iquot(ctx, &rest, b)?;
            e = &e + &BigInt::ONE;
        }
        out.push(e);
    }
    demand(
        rest == BigInt::ONE,
        Code::VerificationFailed,
        "coprime base does not generate an input",
    )?;
    Ok(out)
}

/// The coprime base and each value's coordinates in the basis (1, ln b₁, …, ln bₘ).
pub fn coordinate_system(ctx: &mut Ctx, values: &[&LogLinear]) -> Res<(Vec<BigInt>, Vec<Vec<Rational>>)> {
    let mut ints = Vec::new();
    for v in values {
        for (base, _) in v.logs.values() {
            ints.push(base.num.clone());
            ints.push(base.den.clone());
        }
    }
    let base = coprime_base(ctx, &ints)?;
    let mut vectors = Vec::with_capacity(values.len());
    for v in values {
        let mut vec = vec![v.constant.clone()];
        for _ in &base {
            vec.push(rational(ctx, int(0), int(1))?);
        }
        for (r, coefficient) in v.logs.values() {
            let up = exponents(ctx, &r.num, &base)?;
            let down = exponents(ctx, &r.den, &base)?;
            for j in 0..base.len() {
                let e = rational(ctx, &up[j] - &down[j], int(1))?;
                let m = r_multiply(ctx, coefficient, &e)?;
                vec[j + 1] = r_add(ctx, &vec[j + 1], &m)?;
            }
        }
        vectors.push(vec);
    }
    Ok((base, vectors))
}

/// Each value's coordinates.
pub fn coordinates(ctx: &mut Ctx, values: &[&LogLinear]) -> Res<Vec<Vec<Rational>>> {
    Ok(coordinate_system(ctx, values)?.1)
}

/// Whether the value is zero.
pub fn is_zero(ctx: &mut Ctx, v: &LogLinear) -> Res<bool> {
    Ok(coordinates(ctx, &[v])?[0].iter().all(|c| c.num.is_zero()))
}

/// λ with a = λ·b, when it exists (b ≠ 0).
pub fn ratio(ctx: &mut Ctx, a: &LogLinear, b: &LogLinear) -> Res<Option<Rational>> {
    let vs = coordinates(ctx, &[a, b])?;
    let (x, y) = (&vs[0], &vs[1]);
    let Some(pivot) = y.iter().position(|c| !c.num.is_zero()) else {
        return Ok(None);
    };
    let lambda = r_divide(ctx, &x[pivot], &y[pivot])?;
    for (i, c) in x.iter().enumerate() {
        let m = r_multiply(ctx, &lambda, &y[i])?;
        if !r_subtract(ctx, c, &m)?.num.is_zero() {
            return Ok(None);
        }
    }
    Ok(Some(lambda))
}

/// e^v is algebraic exactly when the rational part vanishes (Lindemann–Weierstrass); then e^v = ∏ rᵢ^cᵢ.
pub fn has_algebraic_exponential(v: &LogLinear) -> bool {
    v.constant.num.is_zero()
}

/// v = c·ln b for a single coprime-base integer b > 1 (no rational part), when it has that form: (c, b).
pub fn single_log_term(ctx: &mut Ctx, v: &LogLinear) -> Res<Option<(Rational, Rational)>> {
    let (base, vectors) = coordinate_system(ctx, &[v])?;
    let vec = &vectors[0];
    if !vec[0].num.is_zero() {
        return Ok(None);
    }
    let nonzero: Vec<(BigInt, Rational)> = base
        .iter()
        .enumerate()
        .filter(|(j, _)| !vec[j + 1].num.is_zero())
        .map(|(j, b)| (b.clone(), vec[j + 1].clone()))
        .collect();
    if nonzero.len() != 1 {
        return Ok(None);
    }
    let (b, c) = nonzero.into_iter().next().expect("one");
    Ok(Some((c, rational(ctx, b, int(1))?)))
}
