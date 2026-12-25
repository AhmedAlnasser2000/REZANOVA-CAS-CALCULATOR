// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! How the unknown stands in an expression: as a quotient of two polynomials whose coefficients are expressions
//! without it, or inside functions and roots (the *atoms*).

use std::collections::{BTreeMap, BTreeSet};

use crate::core::execution::Res;
use crate::core::representation::closed_zero::closed_form_is_zero;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::kernel_identity::kernel_identity_holds;

/// The highest degree read here.
const DEGREE: usize = 24;

/// Coefficients by the power of the unknown; none of them holds it. The last one is not shown to be zero.
pub type Poly = Vec<ExprId>;

/// N/D.
#[derive(Clone)]
pub struct Ratio {
    /// N.
    pub num: Poly,
    /// D.
    pub den: Poly,
}

/// Whether the unknown `x` occurs in `e`.
pub fn holds(store: &mut ExpressionStore, e: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[e])?.iter().any(|n| n == x))
}

/// Whether the value `e`, which exists, is shown to be zero.
pub fn is_zero(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    if let Some(q) = store.number_value(e) {
        return Ok(q.num.is_zero());
    }
    if store.free_symbols(&[e])?.is_empty() {
        return closed_form_is_zero(store, e);
    }
    let zero = store.integer(0)?;
    Ok(kernel_identity_holds(store, e, zero)? == Some(true))
}

fn trimmed(store: &mut ExpressionStore, mut p: Poly) -> Res<Poly> {
    while let Some(last) = p.last().copied() {
        if !is_zero(store, last)? {
            break;
        }
        p.pop();
    }
    Ok(p)
}

fn sum(store: &mut ExpressionStore, a: &Poly, b: &Poly) -> Res<Poly> {
    let zero = store.integer(0)?;
    let mut out = Vec::with_capacity(a.len().max(b.len()));
    for i in 0..a.len().max(b.len()) {
        let (p, q) = (a.get(i).copied().unwrap_or(zero), b.get(i).copied().unwrap_or(zero));
        out.push(store.add2(p, q)?);
    }
    trimmed(store, out)
}

/// The product of two polynomials; `None` above [`DEGREE`].
pub fn times(store: &mut ExpressionStore, a: &Poly, b: &Poly) -> Res<Option<Poly>> {
    if a.is_empty() || b.is_empty() {
        return Ok(Some(Vec::new()));
    }
    let n = a.len() + b.len() - 1;
    if n > DEGREE + 1 {
        return Ok(None);
    }
    let mut parts: Vec<Vec<ExprId>> = vec![Vec::new(); n];
    for (i, p) in a.iter().enumerate() {
        for (j, q) in b.iter().enumerate() {
            store.ctx.tick(1)?;
            parts[i + j].push(store.mul2(*p, *q)?);
        }
    }
    let mut out = Vec::with_capacity(n);
    for p in parts {
        out.push(store.add(&p)?);
    }
    trimmed(store, out).map(Some)
}

/// `e` as a quotient of polynomials in `x`; `None` where x stands inside a function or a root.
pub fn ratio(store: &mut ExpressionStore, e: ExprId, x: &str) -> Res<Option<Ratio>> {
    let one = store.integer(1)?;
    let mut of: BTreeMap<ExprId, Ratio> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        if !holds(store, n, x)? {
            let num = trimmed(store, vec![n])?;
            of.insert(n, Ratio { num, den: vec![one] });
            continue;
        }
        let new = match store.node(n).clone() {
            Node::Symbol(_) => Some(Ratio {
                num: vec![store.integer(0)?, one],
                den: vec![one],
            }),
            Node::Add(args) => {
                let mut total = Ratio {
                    num: Vec::new(),
                    den: vec![one],
                };
                for a in &args {
                    let Some(next) = added(store, &total, &of[a])? else {
                        return Ok(None);
                    };
                    total = next;
                }
                Some(total)
            }
            Node::Mul(args) => {
                let mut total = Ratio {
                    num: vec![one],
                    den: vec![one],
                };
                for a in &args {
                    let (num, den) = (
                        times(store, &total.num, &of[a].num)?,
                        times(store, &total.den, &of[a].den)?,
                    );
                    let (Some(num), Some(den)) = (num, den) else {
                        return Ok(None);
                    };
                    total = Ratio { num, den };
                }
                Some(total)
            }
            Node::Pow { base, exponent } => {
                let n = store
                    .number_value(exponent)
                    .filter(|q| q.den.is_one())
                    .and_then(|q| q.num.to_i64());
                match n {
                    Some(n) if n.unsigned_abs() as usize <= DEGREE => power(store, &of[&base], n)?,
                    _ => None,
                }
            }
            _ => None,
        };
        let Some(new) = new else { return Ok(None) };
        of.insert(n, new);
    }
    Ok(of.remove(&e))
}

fn added(store: &mut ExpressionStore, a: &Ratio, b: &Ratio) -> Res<Option<Ratio>> {
    if a.den == b.den {
        return Ok(Some(Ratio {
            num: sum(store, &a.num, &b.num)?,
            den: a.den.clone(),
        }));
    }
    let (Some(p), Some(q), Some(den)) = (
        times(store, &a.num, &b.den)?,
        times(store, &b.num, &a.den)?,
        times(store, &a.den, &b.den)?,
    ) else {
        return Ok(None);
    };
    Ok(Some(Ratio {
        num: sum(store, &p, &q)?,
        den,
    }))
}

fn power(store: &mut ExpressionStore, a: &Ratio, n: i64) -> Res<Option<Ratio>> {
    let one = vec![store.integer(1)?];
    let (mut num, mut den) = (one.clone(), one);
    for _ in 0..n.unsigned_abs() {
        let (Some(p), Some(q)) = (times(store, &num, &a.num)?, times(store, &den, &a.den)?) else {
            return Ok(None);
        };
        (num, den) = (p, q);
    }
    if n < 0 {
        std::mem::swap(&mut num, &mut den);
    }
    Ok((!den.is_empty()).then_some(Ratio { num, den }))
}

/// The largest parts of `e` that hold `x` and are not sums, products or whole powers: x itself, sin x, √x.
pub fn atoms(store: &mut ExpressionStore, e: ExprId, x: &str) -> Res<BTreeSet<ExprId>> {
    let mut out = BTreeSet::new();
    let mut open = vec![e];
    let mut seen = BTreeSet::new();
    while let Some(n) = open.pop() {
        store.ctx.tick(1)?;
        if !seen.insert(n) || !holds(store, n, x)? {
            continue;
        }
        match store.node(n).clone() {
            Node::Add(args) | Node::Mul(args) => open.extend(args),
            Node::Pow { base, exponent } if store.number_value(exponent).is_some_and(|q| q.den.is_one()) => {
                open.push(base);
            }
            _ => {
                out.insert(n);
            }
        }
    }
    Ok(out)
}
