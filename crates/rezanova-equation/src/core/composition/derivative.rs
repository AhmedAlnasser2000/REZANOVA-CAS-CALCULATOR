// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The derivative d/dx (port of `core/composition/derivative.ts`, W0C-1 PORT3) over the core's vocabulary, by an
//! explicit pass over the graph, so depth costs only budget. It is used only where the expression is defined and
//! differentiable: the range engine cuts the line at domain breakpoints and at the zeros of absolute-value and radical
//! arguments first.
//!
//! Rules: sums, products (Leibniz), uⁿ and u^{p/q} (power rule), exp, log, |u| = u·u′/|u|, sin, cos, tan, asin, acos,
//! atan, and W(u)′ = e^{−W}·u′/(1 + W) on both branches. `None` for a construct outside the vocabulary. Every store
//! call is made in TypeScript's order, as node identities follow creation order.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{r_subtract, rational};
use crate::core::execution::Res;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};

fn depends(store: &mut ExpressionStore, id: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.iter().any(|s| s == x))
}

/// d`f`/d`x`, or `None` outside the vocabulary.
pub fn derivative(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<Option<ExprId>> {
    let mut d: BTreeMap<ExprId, Option<ExprId>> = BTreeMap::new();
    let zero = store.integer(0)?;
    let one = store.integer(1)?;
    for n in store.postorder(&[f])? {
        store.ctx.tick(1)?;
        if !depends(store, n, x)? {
            d.insert(n, Some(zero));
            continue;
        }
        let get = |d: &BTreeMap<ExprId, Option<ExprId>>, c: ExprId| d.get(&c).copied().flatten();
        let out = match store.node(n).clone() {
            Node::Symbol(name) => Some(if name == x { one } else { zero }),
            Node::Add(args) => {
                let parts: Option<Vec<ExprId>> = args.iter().map(|&a| get(&d, a)).collect();
                match parts {
                    Some(parts) => Some(store.add(&parts)?),
                    None => None,
                }
            }
            Node::Mul(args) => {
                let parts: Option<Vec<ExprId>> = args.iter().map(|&a| get(&d, a)).collect();
                match parts {
                    Some(parts) => {
                        let mut terms = Vec::with_capacity(args.len());
                        for (i, &p) in parts.iter().enumerate() {
                            let mut factors = vec![p];
                            factors.extend(args.iter().enumerate().filter(|&(j, _)| j != i).map(|(_, &a)| a));
                            terms.push(store.mul(&factors)?);
                        }
                        Some(store.add(&terms)?)
                    }
                    None => None,
                }
            }
            Node::Pow { base, exponent } => {
                let e = store.number_value(exponent).cloned();
                let du = get(&d, base);
                match (e, du) {
                    (Some(e), Some(du)) if !depends(store, exponent, x)? => {
                        let one_q = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
                        let lowered = r_subtract(&mut store.ctx, &e, &one_q)?;
                        let k = store.number(lowered)?;
                        let p = store.pow(base, k)?;
                        Some(store.mul(&[exponent, p, du])?)
                    }
                    _ => None,
                }
            }
            Node::Apply { func, arg: u } => match get(&d, u) {
                None => None,
                Some(du) => {
                    let minus_half = store.fraction(-1, 2)?;
                    Some(match func {
                        Func::Exp => store.mul(&[n, du])?,
                        Func::Log => store.div(du, u)?,
                        Func::Abs => {
                            let m = store.mul(&[u, du])?;
                            store.div(m, n)?
                        }
                        Func::Sin => {
                            let c = store.cos(u)?;
                            store.mul(&[c, du])?
                        }
                        Func::Cos => {
                            let s = store.sin(u)?;
                            let m = store.mul(&[s, du])?;
                            store.neg(m)?
                        }
                        Func::Tan => {
                            let two = store.integer(2)?;
                            let sq = store.pow(n, two)?;
                            let s = store.add(&[one, sq])?;
                            store.mul(&[s, du])?
                        }
                        Func::Asin | Func::Acos => {
                            let two = store.integer(2)?;
                            let sq = store.pow(u, two)?;
                            let s = store.sub(one, sq)?;
                            let r = store.pow(s, minus_half)?;
                            let m = store.mul(&[du, r])?;
                            if func == Func::Asin { m } else { store.neg(m)? }
                        }
                        Func::Atan => {
                            let two = store.integer(2)?;
                            let sq = store.pow(u, two)?;
                            let s = store.add(&[one, sq])?;
                            store.div(du, s)?
                        }
                        Func::Lambertw | Func::Lambertwm1 => {
                            let neg = store.neg(n)?;
                            let e = store.exp(neg)?;
                            let m = store.mul(&[e, du])?;
                            let s = store.add(&[one, n])?;
                            store.div(m, s)?
                        }
                    })
                }
            },
            _ => None,
        };
        d.insert(n, out);
    }
    Ok(d.get(&f).copied().flatten())
}
