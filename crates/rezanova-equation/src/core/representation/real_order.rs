// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact signs and order of real number-only expressions (port of `representation/real-order.ts`).
//!
//! Exact evaluation decides algebraic values. Otherwise certified enclosures are refined (precision doubling) until 0
//! is excluded, which terminates for every nonzero value and runs only under the budget. Callers ask only about values
//! that are provably nonzero by structure or by transcendence theorems; exact zeros that exact evaluation cannot see
//! are recognized first (angles, logarithms, kernel identities).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::{Code, Ctx, EqError, Res, demand};
use crate::core::representation::angles::{angle_linear_is_zero, expand_deep};
use crate::core::representation::defined_folds::fold_defined;
use crate::core::representation::enclosure::{Enclosed, enclose, minus_inverse_e};
use crate::core::representation::evaluate::{
    Evaluation, EvaluationDomain, ExactValue, NotExactReason, as_root, evaluate_exact,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, ISOLATED_VARIABLE, Node};
use crate::core::representation::kernel_identity::kernel_identity_holds;
use crate::core::representation::log_zero::{algebraic_log_is_zero, log_combination_is_zero};

/// The first precision tried.
pub const START_BITS: u64 = 32;

/// The sign of an exact real value.
pub fn exact_sign(ctx: &mut Ctx, v: &ExactValue) -> Res<i8> {
    match v {
        ExactValue::Rational(r) => Ok(r.num.signum() as i8),
        ExactValue::Algebraic(RootOf::Complex(_)) => Err(EqError {
            code: Code::InvalidInput,
            reason: "sign of a non-real value",
        }),
        ExactValue::Algebraic(RootOf::Real(root)) => {
            let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
            let RootOf::Real(z) = as_root(ctx, &ExactValue::Rational(zero))? else {
                unreachable!("a rational root is real")
            };
            Ok(match compare_real(ctx, root, &z)? {
                Ordering::Less => -1,
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            })
        }
    }
}

/// The sign of a real number-only value (−1, 0 or 1), memoized per store.
pub fn real_sign(store: &mut ExpressionStore, id: ExprId) -> Res<i8> {
    if let Some(known) = store.memo.signs.get(&id) {
        return Ok(*known);
    }
    let s = compute_sign(store, id)?;
    store.memo.signs.insert(id, s);
    Ok(s)
}

fn has_isolated(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    Ok(store
        .postorder(&[e])?
        .iter()
        .any(|n| matches!(store.node(*n), Node::Isolated { .. })))
}

/// The sign of c·z + t where z is an isolated zero and t a number-only value without isolated zeros, decided exactly;
/// None when `id` is not of that form.
fn isolated_sign(store: &mut ExpressionStore, id: ExprId) -> Res<Option<i8>> {
    if !has_isolated(store, id)? {
        return Ok(None);
    }
    let terms = match store.node(id) {
        Node::Add(args) => args.clone(),
        _ => vec![id],
    };
    let mut holders = Vec::new();
    for t in &terms {
        if has_isolated(store, *t)? {
            holders.push(*t);
        }
    }
    if holders.len() != 1 {
        return Ok(None);
    }
    let holder = holders[0];
    let (c, z) = match store.node(holder).clone() {
        Node::Isolated { .. } => (store.integer(1)?, holder),
        Node::Mul(args)
            if args.len() == 2
                && store.number_value(args[0]).is_some()
                && matches!(store.node(args[1]), Node::Isolated { .. }) =>
        {
            (args[0], args[1])
        }
        _ => return Ok(None),
    };
    let Node::Isolated { expr, lo, hi, lo_sign } = store.node(z).clone() else {
        unreachable!("an isolated zero")
    };
    let cs: i8 = if store.number_value(c).expect("a number").num.is_negative() {
        -1
    } else {
        1
    };
    let rest: Vec<ExprId> = terms.iter().copied().filter(|t| *t != holder).collect();
    let sum = store.add(&rest)?;
    let neg = store.neg(sum)?;
    let point = store.div(neg, c)?;
    // z vs the point p: z > p ⇔ c·z + t has the sign of c.
    let lo_n = store.number(lo)?;
    let d = store.sub(lo_n, point)?;
    let z_vs_p: i8 = if real_sign(store, d)? >= 0 {
        1
    } else {
        let hi_n = store.number(hi)?;
        let d = store.sub(hi_n, point)?;
        if real_sign(store, d)? <= 0 {
            -1
        } else {
            let mut at = BTreeMap::new();
            at.insert(ISOLATED_VARIABLE.to_string(), point);
            let v = store.substitute(expr, &at)?;
            let s = real_sign(store, v)?;
            if s == 0 {
                0
            } else if s == lo_sign {
                1
            } else {
                -1
            }
        }
    };
    Ok(Some(z_vs_p * cs))
}

fn compute_sign(store: &mut ExpressionStore, id: ExprId) -> Res<i8> {
    if let Some(s) = isolated_sign(store, id)? {
        return Ok(s);
    }
    // A cheap certified enclosure first: when it excludes 0 the sign is settled without exact evaluation.
    if store.free_symbols(&[id])?.is_empty()
        && let Enclosed::Bounds(quick) = enclose(store, id, START_BITS * 2)?
    {
        if quick.lo.num.is_positive() {
            return Ok(1);
        }
        if quick.hi.num.is_negative() {
            return Ok(-1);
        }
    }
    let e = evaluate_exact(store, id, EvaluationDomain::Real)?;
    if let Evaluation::Exact(v) = &e {
        return exact_sign(&mut store.ctx, v);
    }
    demand(
        matches!(e, Evaluation::NotExact(reason, _) if reason != NotExactReason::FreeSymbol),
        Code::InvalidInput,
        "sign of an undefined or symbolic value",
    )?;
    // Exact zeros that exact evaluation cannot see are recognized before refining, unless a first enclosure already
    // excludes 0.
    let mut tested = false;
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        if bits > START_BITS && !tested {
            tested = true;
            if angle_linear_is_zero(store, id)? == Some(true) || algebraic_log_is_zero(store, id)? == Some(true) {
                return Ok(0);
            }
            // The same value with sums expanded inside function arguments too; the expanded form is a fixed point,
            // so this recursion happens at most once.
            let deep = expand_deep(store, id)?;
            if deep != id {
                return real_sign(store, deep);
            }
            let mut positive = |s: &mut ExpressionStore, a: ExprId| -> Res<bool> { Ok(real_sign(s, a)? > 0) };
            if log_combination_is_zero(store, id, &mut positive)? == Some(true) {
                return Ok(0);
            }
            let folded = fold_defined(store, id, &mut positive)?;
            if folded != id {
                return real_sign(store, folded);
            }
            let zero = store.integer(0)?;
            if kernel_identity_holds(store, id, zero)? == Some(true) {
                return Ok(0);
            }
        }
        match enclose(store, id, bits)? {
            Enclosed::Bounds(b) => {
                if b.lo.num.is_positive() {
                    return Ok(1);
                }
                if b.hi.num.is_negative() {
                    return Ok(-1);
                }
            }
            Enclosed::Unknown => {}
            _ => {
                return Err(EqError {
                    code: Code::InvalidInput,
                    reason: "cannot enclose",
                });
            }
        }
        bits *= 2;
    }
}

/// The order of two real number-only values.
pub fn real_compare(store: &mut ExpressionStore, a: ExprId, b: ExprId) -> Res<i8> {
    if a == b {
        return Ok(0);
    }
    let d = store.sub(a, b)?;
    real_sign(store, d)
}

/// Position of a real value relative to −1/e (never equal for algebraic values, by Lindemann–Weierstrass).
pub fn compare_with_minus_inverse_e(store: &mut ExpressionStore, id: ExprId) -> Res<i8> {
    let mut bits = START_BITS;
    loop {
        store.ctx.tick(1)?;
        let b = enclose(store, id, bits)?;
        let t = minus_inverse_e(&mut store.ctx, bits)?;
        match b {
            Enclosed::Bounds(b) => {
                if compare_rational(&mut store.ctx, &b.hi, &t.lo)? == Ordering::Less {
                    return Ok(-1);
                }
                if compare_rational(&mut store.ctx, &t.hi, &b.lo)? == Ordering::Less {
                    return Ok(1);
                }
            }
            Enclosed::Unknown => {}
            _ => {
                return Err(EqError {
                    code: Code::InvalidInput,
                    reason: "cannot enclose",
                });
            }
        }
        bits *= 2;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signs_of_transcendental_values() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let pi = s.pi().unwrap();
        let three = s.integer(3).unwrap();
        let d = s.sub(pi, three).unwrap();
        assert_eq!(real_sign(&mut s, d).unwrap(), 1);
        // sin(π/6) − 1/2 = 0 exactly.
        let sixth = s.fraction(1, 6).unwrap();
        let p6 = s.mul(&[sixth, pi]).unwrap();
        let sn = s.sin(p6).unwrap();
        let half = s.fraction(1, 2).unwrap();
        let z = s.sub(sn, half).unwrap();
        assert_eq!(real_sign(&mut s, z).unwrap(), 0);
        // ln 2 + ln 3 − ln 6 = 0 exactly.
        let two = s.integer(2).unwrap();
        let six = s.integer(6).unwrap();
        let l2 = s.log(two).unwrap();
        let l3 = s.log(three).unwrap();
        let l6 = s.log(six).unwrap();
        let m6 = s.neg(l6).unwrap();
        let z = s.add(&[l2, l3, m6]).unwrap();
        assert_eq!(real_sign(&mut s, z).unwrap(), 0);
        assert_eq!(real_compare(&mut s, l2, l3).unwrap(), -1);
        let one = s.integer(1).unwrap();
        let m = s.neg(one).unwrap();
        assert_eq!(compare_with_minus_inverse_e(&mut s, m).unwrap(), -1);
        assert_eq!(compare_with_minus_inverse_e(&mut s, l2).unwrap(), 1);
    }
}
