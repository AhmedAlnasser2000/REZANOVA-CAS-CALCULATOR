// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Injective cancellation (`EQUATION-COMPOSITION1`, port of `composition/injective.ts`): a goal a·f(U) + b·f(V) = 0
//! with constants a, b and the same outer function f becomes a goal on U and V alone, an equivalence on the natural
//! domain (whose conditions the problem already records):
//! - f(U) = f(V) for f injective on its domain — atan, log, asin, acos, W₀, W₋₁, and powers u^{p/q} with odd p and odd
//!   q, or with even q — gives U = V;
//! - u^{p/q} with even p and odd q gives |U| = |V|: U = V or U = −V;
//! - a·e^U + b·e^V = 0 gives U − V = ln(−b/a) when −b/a > 0, and no zero otherwise.
//!
//! Chains cancel one level per goal, so any depth is handled by the worklist. Returns the replacement goals (each
//! "= 0"), or None when the shape does not apply.

use crate::core::decision::rational_form::{Recognition, rational_form};
use crate::core::execution::Res;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;

const INJECTIVE: [Func; 6] = [
    Func::Atan,
    Func::Log,
    Func::Asin,
    Func::Acos,
    Func::Lambertw,
    Func::Lambertwm1,
];

struct Term {
    constant: ExprId,
    core: ExprId,
}

fn mentions(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[f])?.iter().any(|s| s == x))
}

fn partition(store: &mut ExpressionStore, factors: &[ExprId], x: &str) -> Res<(Vec<ExprId>, Vec<ExprId>)> {
    let mut dependent = Vec::new();
    let mut constant = Vec::new();
    for &f in factors {
        if mentions(store, f, x)? {
            dependent.push(f);
        } else {
            constant.push(f);
        }
    }
    Ok((dependent, constant))
}

fn split(store: &mut ExpressionStore, t: ExprId, x: &str) -> Res<Option<Term>> {
    let factors = match store.node(t) {
        Node::Mul(args) => args.clone(),
        _ => vec![t],
    };
    let (dependent, constant) = partition(store, &factors, x)?;
    if dependent.len() != 1 {
        return Ok(None);
    }
    Ok(Some(Term {
        constant: store.mul(&constant)?,
        core: dependent[0],
    }))
}

/// The replacement goals of an injective cancellation, or None.
pub fn cancel_injective(store: &mut ExpressionStore, h: ExprId, x: &str) -> Res<Option<Vec<ExprId>>> {
    // A nonzero constant factor does not change the zeros: c·(a·f(U) + b·f(V)).
    if let Node::Mul(args) = store.node(h).clone() {
        let (dependent, constant) = partition(store, &args, x)?;
        let constant = store.mul(&constant)?;
        if dependent.len() == 1 && store.number_value(constant).is_some_and(|v| !v.num.is_zero()) {
            return cancel_injective(store, dependent[0], x);
        }
        return Ok(None);
    }
    let Node::Add(args) = store.node(h).clone() else {
        return Ok(None);
    };
    if args.len() != 2 {
        return Ok(None);
    }
    let a = split(store, args[0], x)?;
    let b = split(store, args[1], x)?;
    let (Some(a), Some(b)) = (a, b) else {
        return Ok(None);
    };
    let opposite = |store: &mut ExpressionStore| -> Res<bool> {
        let s = store.add(&[a.constant, b.constant])?;
        Ok(store.number_value(s).is_some_and(|v| v.num.is_zero()))
    };
    match (store.node(a.core).clone(), store.node(b.core).clone()) {
        (Node::Apply { func: fa, arg: ua }, Node::Apply { func: fb, arg: ub }) if fa == fb => {
            if fa == Func::Exp {
                let q = store.div(b.constant, a.constant)?;
                let ratio = store.neg(q)?;
                if real_sign(store, ratio)? <= 0 {
                    return Ok(Some(Vec::new()));
                }
                let d = store.sub(ua, ub)?;
                let l = store.log(ratio)?;
                return Ok(Some(vec![store.sub(d, l)?]));
            }
            if INJECTIVE.contains(&fa) && opposite(store)? {
                return Ok(Some(vec![store.sub(ua, ub)?]));
            }
            Ok(None)
        }
        (Node::Pow { base: ba, exponent: ea }, Node::Pow { base: bb, exponent: eb })
            if ea == eb && opposite(store)? =>
        {
            let Some(r) = store.number_value(ea).cloned() else {
                return Ok(None);
            };
            // Polynomial bases with an integer exponent stay with the polynomial algebra.
            if r.den.is_one()
                && matches!(rational_form(store, ba, x)?, Recognition::Form(_))
                && matches!(rational_form(store, bb, x)?, Recognition::Form(_))
            {
                return Ok(None);
            }
            let (even_p, even_q) = (r.num.is_even(), r.den.is_even());
            if even_q || !even_p {
                return Ok(Some(vec![store.sub(ba, bb)?]));
            }
            let d = store.sub(ba, bb)?;
            Ok(Some(vec![d, store.add(&[ba, bb])?]))
        }
        _ => Ok(None),
    }
}
