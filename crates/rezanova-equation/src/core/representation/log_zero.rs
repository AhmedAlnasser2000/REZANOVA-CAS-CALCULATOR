// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact zero tests of sums of logarithms (port of `representation/log-zero.ts`).
//!
//! `algebraic_log_is_zero`: a + Σ cⱼ·ln αⱼ with a real algebraic, rational cⱼ and real algebraic αⱼ > 0 is never zero
//! for a ≠ 0 (Lindemann–Weierstrass), and for a = 0 zero exactly when ∏ αⱼ^{L·cⱼ} = 1. `log_combination_is_zero`:
//! r + Σ cⱼ·ln αⱼ with closed-form αⱼ > 0 is zero when ∏ αⱼ^{L·cⱼ} = e^{−L·r} holds as a kernel identity.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, r_add, r_multiply, r_negate, rational};
use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::{Ctx, Res};
use crate::core::representation::angles::{exact_or_none, expand_constant, expand_deep};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{ExactValue, as_root};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::{Oracle, kernel_identity_holds};

/// Whether a + Σ cⱼ·ln αⱼ (real algebraic a, αⱼ > 0) is zero; None when the value is not of that form. Memoized per
/// store.
pub fn algebraic_log_is_zero(store: &mut ExpressionStore, id: ExprId) -> Res<Option<bool>> {
    if let Some(known) = store.memo.log_zero.get(&id) {
        return Ok(*known);
    }
    let z = test(store, id)?;
    store.memo.log_zero.insert(id, z);
    Ok(z)
}

fn is_zero(v: &ExactValue) -> bool {
    matches!(v, ExactValue::Rational(r) if r.num.is_zero())
}

fn is_one(v: &ExactValue) -> bool {
    matches!(v, ExactValue::Rational(r) if r.num.is_one() && r.den.is_one())
}

/// `c·rest` split off a two-factor product with a numeric first factor.
fn coefficient_of(store: &ExpressionStore, t: ExprId) -> (Option<Rational>, ExprId) {
    if let Node::Mul(args) = store.node(t)
        && args.len() == 2
        && let Some(c) = store.number_value(args[0])
    {
        return (Some(c.clone()), args[1]);
    }
    (None, t)
}

fn lcm_of(ctx: &mut Ctx, logs: &[(Rational, ExprId)]) -> Res<BigInt> {
    let mut l = BigInt::ONE;
    for (c, _) in logs {
        let p = imul(ctx, &l, &c.den)?;
        let g = igcd(ctx, &l, &c.den)?;
        l = iquot(ctx, &p, &g)?;
    }
    Ok(l)
}

/// ∏ αⱼ^{L·cⱼ}.
fn power_product(store: &mut ExpressionStore, logs: &[(Rational, ExprId)], l: &BigInt) -> Res<ExprId> {
    let mut factors = Vec::with_capacity(logs.len());
    for (c, arg) in logs {
        let p = imul(&mut store.ctx, &c.num, l)?;
        let k = iquot(&mut store.ctx, &p, &c.den)?;
        let ki = store.integer(k)?;
        factors.push(store.pow(*arg, ki)?);
    }
    store.mul(&factors)
}

fn test(store: &mut ExpressionStore, raw: ExprId) -> Res<Option<bool>> {
    let id = expand_constant(store, raw)?;
    let terms = match store.node(id) {
        Node::Add(args) => args.clone(),
        _ => vec![id],
    };
    let mut algebraic = Vec::new();
    let mut logs: Vec<(Rational, ExprId)> = Vec::new();
    for t in terms {
        store.ctx.tick(1)?;
        if exact_or_none(store, t)?.is_some() {
            algebraic.push(t);
            continue;
        }
        let (coefficient, rest) = coefficient_of(store, t);
        let Node::Apply { func: Func::Log, arg } = store.node(rest).clone() else {
            return Ok(None);
        };
        let v = exact_or_none(store, arg)?;
        let positive = match &v {
            None => false,
            Some(ExactValue::Rational(r)) => r.num.is_positive(),
            Some(ExactValue::Algebraic(RootOf::Real(root))) => {
                let ctx = &mut store.ctx;
                let zero = rational(ctx, BigInt::ZERO, BigInt::ONE)?;
                let RootOf::Real(z) = as_root(ctx, &ExactValue::Rational(zero))? else {
                    unreachable!("a rational root is real")
                };
                compare_real(ctx, root, &z)? == Ordering::Greater
            }
            Some(ExactValue::Algebraic(RootOf::Complex(_))) => false,
        };
        if !positive {
            return Ok(None);
        }
        let c = match coefficient {
            Some(c) => c,
            None => rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?,
        };
        logs.push((c, arg));
    }
    if logs.is_empty() {
        return Ok(None);
    }
    let zero = store.integer(0)?;
    algebraic.push(zero);
    let sum = store.add(&algebraic)?;
    let Some(a) = exact_or_none(store, sum)? else {
        return Ok(None);
    };
    if !is_zero(&a) {
        return Ok(Some(false));
    }
    let l = lcm_of(&mut store.ctx, &logs)?;
    let product = power_product(store, &logs, &l)?;
    Ok(exact_or_none(store, product)?.map(|p| is_one(&p)))
}

/// Whether r + Σ cⱼ·ln αⱼ (rational r and cⱼ, closed-form αⱼ > 0 as `positive` certifies) is zero: Some(true) is exact,
/// and no identity gives None, never Some(false).
pub fn log_combination_is_zero(
    store: &mut ExpressionStore,
    raw: ExprId,
    positive: &mut Oracle<'_>,
) -> Res<Option<bool>> {
    let id = expand_deep(store, raw)?;
    let terms = match store.node(id) {
        Node::Add(args) => args.clone(),
        _ => vec![id],
    };
    let mut r = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
    let mut logs: Vec<(Rational, ExprId)> = Vec::new();
    for t in terms {
        store.ctx.tick(1)?;
        if let Some(v) = store.number_value(t).cloned() {
            r = r_add(&mut store.ctx, &r, &v)?;
            continue;
        }
        let (coefficient, inner) = match coefficient_of(store, t) {
            (Some(c), inner) => (c, inner),
            (None, inner) => (rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?, inner),
        };
        let Node::Apply { func: Func::Log, arg } = store.node(inner).clone() else {
            return Ok(None);
        };
        if !store.free_symbols(&[arg])?.is_empty() {
            return Ok(None);
        }
        if !matches!(enclose(store, arg, 64)?, Enclosed::Bounds(_)) || !positive(store, arg)? {
            return Ok(None);
        }
        logs.push((coefficient, arg));
    }
    if logs.is_empty() {
        return Ok(None);
    }
    let l = lcm_of(&mut store.ctx, &logs)?;
    let lhs = power_product(store, &logs, &l)?;
    let ctx = &mut store.ctx;
    let nr = r_negate(ctx, &r)?;
    let lr = rational(ctx, l, BigInt::ONE)?;
    let e = r_multiply(ctx, &nr, &lr)?;
    let en = store.number(e)?;
    let rhs = store.exp(en)?;
    kernel_identity_holds(store, lhs, rhs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logs_of_algebraic_numbers() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        // ln 2 + ln 3 − ln 6 = 0; ln 2 − ln 3 ≠ 0; 1 + ln 2 ≠ 0.
        let two = s.integer(2).unwrap();
        let three = s.integer(3).unwrap();
        let six = s.integer(6).unwrap();
        let l2 = s.log(two).unwrap();
        let l3 = s.log(three).unwrap();
        let l6 = s.log(six).unwrap();
        let m6 = s.neg(l6).unwrap();
        let z = s.add(&[l2, l3, m6]).unwrap();
        assert_eq!(algebraic_log_is_zero(&mut s, z).unwrap(), Some(true));
        let m3 = s.neg(l3).unwrap();
        let nz = s.add(&[l2, m3]).unwrap();
        assert_eq!(algebraic_log_is_zero(&mut s, nz).unwrap(), Some(false));
        // ln(e²) − 2 = 0 as a combination (the builder may already fold it; then it is a number).
        let e2 = {
            let two = s.integer(2).unwrap();
            s.exp(two).unwrap()
        };
        let a = s.add(&[e2, two]).unwrap();
        let b = s.sub(e2, two).unwrap();
        let la = s.log(a).unwrap();
        let lb = s.log(b).unwrap();
        let ab = s.mul(&[a, b]).unwrap();
        let lab = s.log(ab).unwrap();
        let mlab = s.neg(lab).unwrap();
        let sum = s.add(&[la, lb, mlab]).unwrap();
        let mut yes = |_: &mut ExpressionStore, _: ExprId| -> Res<bool> { Ok(true) };
        assert_eq!(log_combination_is_zero(&mut s, sum, &mut yes).unwrap(), Some(true));
    }
}
