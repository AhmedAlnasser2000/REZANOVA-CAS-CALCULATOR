// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Folds of a defined number-only real value that the canonical builders keep for domain reasons or cannot see by
//! structure alone (port of `representation/defined-folds.ts`): 0·t → 0 for a defined t; (u^a)^n → u^{a·n}; exp(c·log
//! A + rest) → A^c·exp(rest) when c is an integer or A > 0; odd symmetry and principal-branch inverses; a function
//! argument → its kernel normal form when strictly smaller; then sums expanded at every level, to a fixed point.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, r_multiply, rational};
use crate::core::execution::Res;
use crate::core::representation::angles::expand_deep;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::{Oracle, kernel_normal_form};

/// The folds above, repeated to a fixed point; `positive` decides A > 0 for a defined number-only A.
pub fn fold_defined(store: &mut ExpressionStore, id: ExprId, positive: &mut Oracle<'_>) -> Res<ExprId> {
    let mut current = expand_deep(store, id)?;
    loop {
        store.ctx.tick(1)?;
        let once = fold_once(store, current, positive)?;
        let next = expand_deep(store, once)?;
        if next == current {
            return Ok(current);
        }
        current = next;
    }
}

/// Number-only with a certified enclosure.
pub(crate) fn defined(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.is_empty() && matches!(enclose(store, id, 64)?, Enclosed::Bounds(_)))
}

fn fold_once(store: &mut ExpressionStore, id: ExprId, positive: &mut Oracle<'_>) -> Res<ExprId> {
    let mut done: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let node = store.node(n).clone();
        let rebuilt = match &node {
            Node::Add(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                store.add(&xs)?
            }
            Node::Mul(args) => {
                let xs: Vec<ExprId> = args.iter().map(|c| done[c]).collect();
                let zero = xs
                    .iter()
                    .any(|a| store.number_value(*a).is_some_and(|v| v.num.is_zero()));
                let mut all = zero;
                if zero {
                    for a in &xs {
                        if store.number_value(*a).is_none() && !defined(store, *a)? {
                            all = false;
                            break;
                        }
                    }
                }
                if all { store.integer(0)? } else { store.mul(&xs)? }
            }
            Node::Pow { base, exponent } => {
                let base = done[base];
                let exponent = done[exponent];
                let n2 = store.number_value(exponent).cloned();
                let inner = store.node(base).clone();
                let a = match &inner {
                    Node::Pow { exponent, .. } => store.number_value(*exponent).cloned(),
                    _ => None,
                };
                let folds = match (&inner, &a, &n2) {
                    (Node::Pow { .. }, Some(_), Some(n2)) if n2.den.is_one() => defined(store, base)?,
                    _ => false,
                };
                if folds {
                    let Node::Pow { base: inner_base, .. } = inner else {
                        unreachable!("a power")
                    };
                    let p = r_multiply(&mut store.ctx, a.as_ref().expect("a"), n2.as_ref().expect("n"))?;
                    let pn = store.number(p)?;
                    store.pow(inner_base, pn)?
                } else {
                    store.pow(base, exponent)?
                }
            }
            Node::Apply { func: Func::Exp, arg } => {
                let a = normal_argument(store, done[arg])?;
                fold_exp_logs(store, a, positive)?
            }
            Node::Apply { func, arg } => {
                let a = normal_argument(store, done[arg])?;
                fold_apply(store, *func, a)?
            }
            _ => n,
        };
        done.insert(n, rebuilt);
    }
    Ok(done[&id])
}

/// f(u) with odd symmetry (sin, tan, asin, atan) and principal-branch inverses certified by an enclosure.
fn fold_apply(store: &mut ExpressionStore, func: Func, arg: ExprId) -> Res<ExprId> {
    let node = store.node(arg).clone();
    if matches!(func, Func::Sin | Func::Tan | Func::Asin | Func::Atan)
        && let Node::Mul(args) = &node
        && store.number_value(args[0]).is_some_and(|c| c.num.is_negative())
    {
        let na = store.neg(arg)?;
        let f = store.apply(func, na)?;
        return store.neg(f);
    }
    let ctx = &mut store.ctx;
    let mut r = |n: i64, d: i64| rational(ctx, BigInt::from(n), BigInt::from(d));
    let table: [(Func, Func, Rational, Rational); 3] = [
        (Func::Atan, Func::Tan, r(-1, 2)?, r(1, 2)?),
        (Func::Asin, Func::Sin, r(-1, 2)?, r(1, 2)?),
        (Func::Acos, Func::Cos, r(0, 1)?, r(1, 1)?),
    ];
    if let Some((_, of, lo, hi)) = table.iter().find(|(f, ..)| *f == func)
        && let Node::Apply { func: inner, arg: u } = node
        && inner == *of
        && store.free_symbols(&[u])?.is_empty()
    {
        let pi = store.constant("pi")?;
        let ratio = store.div(u, pi)?;
        if let Enclosed::Bounds(b) = enclose(store, ratio, 64)?
            && r_compare(&mut store.ctx, &b.lo, lo)? == Ordering::Greater
            && r_compare(&mut store.ctx, &b.hi, hi)? == Ordering::Less
        {
            return Ok(u);
        }
    }
    store.apply(func, arg)
}

/// A function argument in its kernel normal form when that is strictly smaller (so repeating this ends).
fn normal_argument(store: &mut ExpressionStore, arg: ExprId) -> Res<ExprId> {
    if store.number_value(arg).is_some() || !defined(store, arg)? {
        return Ok(arg);
    }
    let Some(normal) = kernel_normal_form(store, arg, None)? else {
        return Ok(arg);
    };
    let a = store.postorder(&[normal])?.len();
    let b = store.postorder(&[arg])?.len();
    Ok(if a < b { normal } else { arg })
}

/// exp(Σ terms) with every c·log A term (c an integer, or A > 0) taken out as A^c.
fn fold_exp_logs(store: &mut ExpressionStore, arg: ExprId, positive: &mut Oracle<'_>) -> Res<ExprId> {
    let terms = match store.node(arg) {
        Node::Add(args) => args.clone(),
        _ => vec![arg],
    };
    let mut kept = Vec::new();
    let mut factors = Vec::new();
    for t in terms {
        let (c, inner) = match store.node(t) {
            Node::Mul(args) if args.len() == 2 && store.number_value(args[0]).is_some() => {
                (store.number_value(args[0]).cloned(), args[1])
            }
            _ => (None, t),
        };
        let usable = match store.node(inner).clone() {
            Node::Apply {
                func: Func::Log,
                arg: a,
            } => defined(store, a)? && (c.as_ref().is_none_or(|c| c.den.is_one()) || positive(store, a)?),
            _ => false,
        };
        if usable {
            let Node::Apply { arg: a, .. } = store.node(inner).clone() else {
                unreachable!("a log")
            };
            factors.push(match c {
                None => a,
                Some(c) => {
                    let cn = store.number(c)?;
                    store.pow(a, cn)?
                }
            });
        } else {
            kept.push(t);
        }
    }
    if factors.is_empty() {
        return store.exp(arg);
    }
    let mut parts = vec![store.integer(0)?];
    parts.extend(kept);
    let rest = store.add(&parts)?;
    let e = store.exp(rest)?;
    factors.push(e);
    store.mul(&factors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::execution::Ctx;

    #[test]
    fn folds_reach_a_fixed_point() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let mut yes = |_: &mut ExpressionStore, _: ExprId| -> Res<bool> { Ok(true) };
        // atan(tan(1/4)) → 1/4.
        let q = s.fraction(1, 4).unwrap();
        let t = s.apply(Func::Tan, q).unwrap();
        let a = s.apply(Func::Atan, t).unwrap();
        assert_eq!(fold_defined(&mut s, a, &mut yes).unwrap(), q);
        // exp(2·ln 3 + 1) → 9·e.
        let three = s.integer(3).unwrap();
        let l3 = s.log(three).unwrap();
        let two = s.integer(2).unwrap();
        let t2 = s.mul(&[two, l3]).unwrap();
        let one = s.integer(1).unwrap();
        let arg = s.add(&[t2, one]).unwrap();
        let e = s.exp(arg).unwrap();
        let folded = fold_defined(&mut s, e, &mut yes).unwrap();
        let nine = s.integer(9).unwrap();
        let ee = s.exp(one).unwrap();
        let expected = s.mul(&[nine, ee]).unwrap();
        assert_eq!(folded, expected);
    }
}
