// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Factors whose sign is known, dropped from case conditions (port of `core/parameters/tidy.ts`, W0C-1 PORT4; TIDY1
//! step 2, `docs/architecture/equation/tidy1-spec.md` §3).
//!
//! A condition on a polynomial E over ℚ in the parameters (`positive`, `nonnegative`, `nonzero`, `equal 0`,
//! `not-equal 0`) is split as E = k · ∏ pᵢ^eᵢ · R (rational content k > 0, monomial content, rest). A factor pᵢ whose
//! strict sign the known conditions on pᵢ alone prove (the opposite cannot hold) is dropped; a negative one raised to
//! an odd power flips `positive` and `nonnegative`. So c·I + c² > 0 with c > 0 becomes I + c > 0.
//!
//! Every rewrite is certified before it is used: with K the known conditions on the parameters of C and C′, both
//! K ∧ C ∧ ¬C′ and K ∧ C′ ∧ ¬C must be unsatisfiable. Anything undecided keeps C. The verifier repeats that check
//! itself and never calls this module.

use std::collections::BTreeSet;

use crate::core::algebra::rational::{r_inverse, r_sign};
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{
    MPoly, constant_value, exps, fraction_of, is_zero, monomial_content, negate, positive_lead, scale, times_monomial,
    to_expression,
};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, condition_negation};

/// Whether conditions can hold together: `Some(true)`, `Some(false)`, or `None` when not decidable (the assumption
/// module's own procedure).
pub type Satisfiable<'a> = dyn FnMut(&mut ExpressionStore, &[Condition]) -> Res<Option<bool>> + 'a;

fn expr_of(store: &mut ExpressionStore, c: &Condition) -> Res<ExprId> {
    match c.other {
        Some(o) => store.sub(c.expr, o),
        None => Ok(c.expr),
    }
}

/// The strict sign of parameter p, when the known conditions on p alone prove it (`strictSign`).
fn strict_sign(
    store: &mut ExpressionStore,
    p: &str,
    known: &[Condition],
    decide: &mut Satisfiable,
) -> Res<Option<i32>> {
    let mut own = Vec::new();
    for k in known {
        let e = expr_of(store, k)?;
        let f = store.free_symbols(&[e])?;
        if f.len() == 1 && f[0] == p {
            own.push(*k);
        }
    }
    if own.is_empty() {
        return Ok(None);
    }
    let x = store.symbol(p)?;
    let nx = store.neg(x)?;
    let mut with = own.clone();
    with.push(Condition::unary(ConditionKind::Nonnegative, nx));
    if decide(store, &with)? == Some(false) {
        return Ok(Some(1));
    }
    let mut with = own;
    with.push(Condition::unary(ConditionKind::Nonnegative, x));
    if decide(store, &with)? == Some(false) {
        return Ok(Some(-1));
    }
    Ok(None)
}

/// E as a polynomial over ℚ in its own symbols, or `None` (a denominator with a symbol, a function, π, …).
fn polynomial_of(store: &mut ExpressionStore, e: ExprId) -> Res<Option<MPoly>> {
    let mut vars = store.free_symbols(&[e])?;
    vars.sort();
    if vars.is_empty() {
        return Ok(None);
    }
    let Some(f) = fraction_of(store, e, &vars)? else {
        return Ok(None);
    };
    if f.den.terms.keys().any(|k| exps(k).iter().any(|x| *x != 0)) {
        return Ok(None);
    }
    let v = constant_value(&mut store.ctx, &f.den)?;
    let inv = r_inverse(&mut store.ctx, &v)?;
    Ok(Some(scale(&mut store.ctx, &f.num, &inv)?))
}

/// C with the factors of known strict sign dropped, certified equivalent under the known conditions; `None` when
/// unchanged (`tidyCondition`).
pub fn tidy_condition(
    store: &mut ExpressionStore,
    c: &Condition,
    known: &[Condition],
    decide: &mut Satisfiable,
) -> Res<Option<Condition>> {
    if c.kind == ConditionKind::InDomain {
        return Ok(None);
    }
    if let Some(o) = c.other
        && !store.number_value(o).is_some_and(|v| v.num.is_zero())
    {
        return Ok(None);
    }
    let Some(poly) = polynomial_of(store, c.expr)? else {
        return Ok(None);
    };
    let Some((k, exponents, rest)) = monomial_content(&mut store.ctx, &poly)? else {
        return Ok(None);
    };
    let mut sign = 1;
    let mut dropped = false;
    let mut kept = Vec::with_capacity(exponents.len());
    for (i, e) in exponents.iter().enumerate() {
        if *e == 0 {
            kept.push(0);
            continue;
        }
        match strict_sign(store, &poly.vars[i], known, decide)? {
            None => kept.push(*e),
            Some(s) => {
                dropped = true;
                if s < 0 && e % 2 == 1 {
                    sign = -sign;
                }
                kept.push(0);
            }
        }
    }
    let unit = k.num == k.den;
    if !dropped && unit {
        return Ok(None);
    }
    let rest = times_monomial(&mut store.ctx, &rest, &kept)?;
    if is_zero(&rest) || rest.terms.keys().all(|k| exps(k).iter().all(|x| *x == 0)) {
        return Ok(None);
    }
    let oriented = match c.kind {
        ConditionKind::Positive | ConditionKind::Nonnegative => {
            if sign < 0 {
                negate(&mut store.ctx, &rest)?
            } else {
                rest
            }
        }
        _ => positive_lead(&mut store.ctx, &rest)?,
    };
    let expr = to_expression(store, &oriented)?;
    let next = match c.kind {
        ConditionKind::Equal | ConditionKind::NotEqual => {
            let zero = store.integer(0u64)?;
            Condition::binary(c.kind, expr, zero)
        }
        _ => Condition::unary(c.kind, expr),
    };
    // The certificate: equivalent under the known conditions on the same parameters, both ways.
    let ec = expr_of(store, c)?;
    let mut params: BTreeSet<String> = store.free_symbols(&[ec])?.into_iter().collect();
    params.extend(store.free_symbols(&[expr])?);
    let mut facts = Vec::new();
    for kc in known {
        let e = expr_of(store, kc)?;
        let f = store.free_symbols(&[e])?;
        if !f.is_empty() && f.iter().all(|s| params.contains(s)) {
            facts.push(*kc);
        }
    }
    let not_next = condition_negation(store, &next)?;
    let not_c = condition_negation(store, c)?;
    let (Some(not_next), Some(not_c)) = (not_next, not_c) else {
        return Ok(None);
    };
    if r_sign(&mut store.ctx, &k)? <= 0 {
        return Ok(None);
    }
    let mut first = facts.clone();
    first.extend([*c, not_next]);
    if decide(store, &first)? != Some(false) {
        return Ok(None);
    }
    let mut second = facts;
    second.extend([next, not_c]);
    if decide(store, &second)? != Some(false) {
        return Ok(None);
    }
    Ok(Some(next))
}

/// A case's conditions tidied in order, each against the assumptions and the case's other conditions
/// (`tidyConditions`).
pub fn tidy_conditions(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    assumptions: &[Condition],
    decide: &mut Satisfiable,
) -> Res<Vec<Condition>> {
    let mut out = conditions.to_vec();
    for i in 0..out.len() {
        store.ctx.tick(1)?;
        let mut known = assumptions.to_vec();
        known.extend(out.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, c)| *c));
        if let Some(next) = tidy_condition(store, &out[i], &known, decide)? {
            out[i] = next;
        }
    }
    Ok(out)
}
