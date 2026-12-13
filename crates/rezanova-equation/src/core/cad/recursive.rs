// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Recursive dense polynomials for cylindrical algebraic decomposition: the arithmetic lives in
//! `algebra/recursive.rs` (moved there by W2c, `docs/architecture/equation/w2-spec.md` §6.2) and is re-exported here;
//! this module keeps the conversions from sparse polynomials and to expressions.

use rezanova_bigint::BigInt;

pub use crate::core::algebra::recursive::*;

use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::rational::rational;
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::parameters::mpoly::{MPoly, exps};
use crate::core::representation::expression::{ExprId, ExpressionStore};

/// A sparse rational polynomial as an integer polynomial of level n, scaled by a positive integer (relation signs are
/// kept): variable `vars[i]` of `a` becomes x_{levels[i]} (levels[i] ≥ 1 for every variable that occurs).
pub fn from_mpoly(ctx: &mut Ctx, a: &MPoly, levels: &[usize], n: usize) -> Res<RPoly> {
    let mut den = BigInt::ONE;
    for c in a.terms.values() {
        let p = imul(ctx, &den, &c.den)?;
        let g = igcd(ctx, &den, &c.den)?;
        den = iexact(ctx, &p, &g)?;
    }
    let mut list = Vec::new();
    for (k, c) in a.terms.iter() {
        let mut e = vec![0; n];
        for (i, d) in exps(k).iter().enumerate() {
            if *d > 0 {
                demand(levels[i] >= 1, Code::InvalidInput, "a variable without a level")?;
                e[levels[i] - 1] = *d as usize;
            }
        }
        let q = iexact(ctx, &den, &c.den)?;
        list.push((e, imul(ctx, &c.num, &q)?));
    }
    from_terms(ctx, &list, n)
}

/// Σ c·x^e as an expression, with xⱼ named `names[j − 1]`.
pub fn to_expression(store: &mut ExpressionStore, a: &RPoly, n: usize, names: &[String]) -> Res<ExprId> {
    let mut parts = Vec::new();
    for (e, c) in terms(a, n) {
        let r = rational(&mut store.ctx, c, BigInt::ONE)?;
        let mut factors = vec![store.number(r)?];
        for (i, d) in e.iter().enumerate() {
            if *d != 0 {
                let s = store.symbol(&names[i])?;
                let di = store.integer(*d as i64)?;
                factors.push(store.pow(s, di)?);
            }
        }
        parts.push(store.mul(&factors)?);
    }
    if parts.is_empty() {
        store.integer(0)
    } else {
        store.add(&parts)
    }
}
