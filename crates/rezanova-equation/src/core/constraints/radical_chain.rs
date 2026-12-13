// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real zeros of a radical chain by isolating and squaring (port of `constraints/radical-chain.ts`; no algebraic
//! arithmetic on nested radicals). With r = √A the outermost square root and f = Q·r + P, Q a nonzero rational and P
//! free of radicals (each radical sits alone inside the next: √(x + √(x + √x)) − 1), f = 0 ⇔ Q²·A − P² = 0 ∧ −P·Q ≥ 0
//! (A = P²/Q² ≥ 0 follows). Repeating to a polynomial F leaves sign conditions that are polynomials in x, so a
//! candidate root of F is a zero exactly when every condition holds there (`sign_at_real`, exact). None when f is not
//! such a chain (the tower elimination takes it then).

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::rational::{Rational, r_multiply, rational};
use crate::core::algebraic::root_of::{RootOf, sign_at_real};
use crate::core::decision::rational_form::LeafPoly;
use crate::core::decision::univariate::zeros_of;
use crate::core::execution::{Ctx, Res};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, constant_value, degree_in, fraction_of, to_expression};
use crate::core::representation::evaluate::{EvaluationDomain, ExactValue};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};

/// A radical chain squared away.
#[derive(Clone, Debug)]
pub struct RadicalChain {
    /// The polynomial left when every radical is squared away.
    pub f: Vec<Rational>,
    /// Sign conditions (each ≥ 0) collected on the way, polynomials in x.
    pub conditions: Vec<Vec<Rational>>,
}

fn constant_poly(m: &MPoly) -> bool {
    m.terms.keys().all(|k| k.split(',').all(|e| e == "0"))
}

fn scale_by(ctx: &mut Ctx, m: &MPoly, c: &Rational) -> Res<MPoly> {
    let mut terms = InsertionMap::new();
    for (k, v) in m.terms.iter() {
        terms.insert(k.clone(), r_multiply(ctx, v, c)?);
    }
    Ok(MPoly {
        vars: m.vars.clone(),
        terms,
    })
}

/// e with the node r replaced by the symbol `name`.
fn replace(store: &mut ExpressionStore, e: ExprId, r: ExprId, name: &str) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        let get = |c: &ExprId| done[c];
        let out = if n == r {
            store.symbol(name)?
        } else {
            match store.node(n).clone() {
                Node::Add(args) => {
                    let a: Vec<ExprId> = args.iter().map(get).collect();
                    store.add(&a)?
                }
                Node::Mul(args) => {
                    let a: Vec<ExprId> = args.iter().map(get).collect();
                    store.mul(&a)?
                }
                Node::Pow { base, exponent } => store.pow(get(&base), get(&exponent))?,
                Node::Apply { func, arg } => store.apply(func, get(&arg))?,
                _ => n,
            }
        };
        done.insert(n, out);
    }
    Ok(done[&e])
}

fn base_of(store: &ExpressionStore, n: ExprId) -> ExprId {
    match store.node(n) {
        Node::Pow { base, .. } => *base,
        _ => n,
    }
}

/// f = 0 ⇔ F = 0 ∧ every condition ≥ 0 (over ℝ), when f is a chain of square roots; None otherwise.
pub fn radical_chain(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<Option<RadicalChain>> {
    let rho = if x == "ρ" { "ρ1" } else { "ρ" };
    let vars = vec![rho.to_string(), x.to_string()];
    let mut conditions: Vec<MPoly> = Vec::new();
    let mut e = f;
    loop {
        store.ctx.tick(1)?;
        // Fractional powers of the target: square roots only.
        let mut fractional = Vec::new();
        for n in store.postorder(&[e])? {
            if let Node::Pow { base, exponent } = store.node(n).clone()
                && store.number_value(exponent).is_some_and(|q| !q.den.is_one())
                && store.free_symbols(&[base])?.iter().any(|s| s == x)
            {
                fractional.push(n);
            }
        }
        let radicals: Vec<ExprId> = fractional
            .iter()
            .copied()
            .filter(|&n| {
                let Node::Pow { exponent, .. } = store.node(n) else {
                    return false;
                };
                store
                    .number_value(*exponent)
                    .is_some_and(|q| q.num.is_one() && q.den == BigInt::from(2))
            })
            .collect();
        if radicals.len() != fractional.len() {
            return Ok(None);
        }
        if radicals.is_empty() {
            break;
        }
        // The outermost radical: one inside no other radical's radicand.
        let mut inside: BTreeSet<ExprId> = BTreeSet::new();
        for &n in &radicals {
            let b = base_of(store, n);
            for m in store.postorder(&[b])? {
                if m != n {
                    inside.insert(m);
                }
            }
        }
        let top: Vec<ExprId> = radicals.iter().copied().filter(|n| !inside.contains(n)).collect();
        if top.len() != 1 {
            return Ok(None);
        }
        let r = top[0];
        let a = base_of(store, r);
        let replaced = replace(store, e, r, rho)?;
        let Some(form) = fraction_of(store, replaced, &vars)? else {
            return Ok(None);
        };
        if !constant_poly(&form.den) || degree_in(&form.num, 0) != 1 {
            return Ok(None);
        }
        let cs = coefficients_in(&form.num, 0);
        let (p, q) = (&cs[0], &cs[1]);
        if !constant_poly(q) {
            return Ok(None);
        }
        let ctx = &mut store.ctx;
        let q = constant_value(ctx, q)?;
        let c = rational(ctx, -(&q.num * &q.den), BigInt::ONE)?;
        conditions.push(scale_by(ctx, p, &c)?);
        // Next equation: Q²·A − P² (P free of radicals, so the radicals left are those inside A).
        let qq = r_multiply(ctx, &q, &q)?;
        let qq = store.number(qq)?;
        let m = store.mul(&[qq, a])?;
        let pe = to_expression(store, p)?;
        let two = store.integer(2)?;
        let sq = store.pow(pe, two)?;
        e = store.sub(m, sq)?;
    }
    if conditions.is_empty() {
        return Ok(None);
    }
    let Some(fx) = fraction_of(store, e, &[x.to_string()])? else {
        return Ok(None);
    };
    if !constant_poly(&fx.den) {
        return Ok(None);
    }
    let ctx = &mut store.ctx;
    let mut coefficients = Vec::new();
    for c in coefficients_in(&fx.num, 0) {
        coefficients.push(constant_value(ctx, &c)?);
    }
    let big_f = poly::make::<QQ>(ctx, coefficients)?;
    if poly::degree(&big_f) <= 0 {
        return Ok(None);
    }
    let mut out = Vec::with_capacity(conditions.len());
    for m in &conditions {
        let mut coefficients = Vec::new();
        for c in coefficients_in(m, 1) {
            coefficients.push(constant_value(ctx, &c)?);
        }
        out.push(poly::make::<QQ>(ctx, coefficients)?);
    }
    Ok(Some(RadicalChain {
        f: big_f,
        conditions: out,
    }))
}

fn sign_of(ctx: &mut Ctx, g: &[Rational], z: &ExactValue) -> Res<Option<i32>> {
    match z {
        ExactValue::Rational(v) => {
            let r = poly::evaluate::<QQ>(ctx, g, v)?;
            Ok(Some(r.num.signum()))
        }
        ExactValue::Algebraic(RootOf::Real(root)) => Ok(Some(sign_at_real(ctx, g, root)?)),
        ExactValue::Algebraic(_) => Ok(None),
    }
}

/// Whether a real value x₀ is a zero of the chain: F(x₀) = 0 and every condition ≥ 0, exactly.
pub fn chain_zero_at(ctx: &mut Ctx, chain: &RadicalChain, z: &ExactValue) -> Res<bool> {
    if sign_of(ctx, &chain.f, z)? != Some(0) {
        return Ok(false);
    }
    for g in &chain.conditions {
        if !matches!(sign_of(ctx, g, z)?, Some(s) if s >= 0) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Real zeros of a radical chain (None when f is not one: the tower elimination takes it then).
pub fn radical_chain_zeros(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<Option<Vec<ExprId>>> {
    let Some(chain) = radical_chain(store, f, x)? else {
        return Ok(None);
    };
    let mut kept = Vec::new();
    for z in zeros_of(store, &LeafPoly::Rational(chain.f.clone()), EvaluationDomain::Real)? {
        if chain_zero_at(&mut store.ctx, &chain, &z)? {
            kept.push(z);
        }
    }
    let mut out = Vec::with_capacity(kept.len());
    for z in kept {
        out.push(match z {
            ExactValue::Rational(v) => store.number(v)?,
            ExactValue::Algebraic(root) => store.algebraic(&root)?,
        });
    }
    Ok(Some(out))
}
