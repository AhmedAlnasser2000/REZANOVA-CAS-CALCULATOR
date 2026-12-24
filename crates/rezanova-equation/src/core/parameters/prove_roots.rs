// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The zeros of a polynomial of any degree over ℂ with letters in its coefficients, in one case of a list
//! (EQUATION-CHECK1, `docs/architecture/equation/check1-spec.md` §6 Part 7): "x is any root of x⁵ + ax + 1", with or
//! without single values and excluded ones.
//!
//! p(x) is divided by each claimed polynomial, and by x − v for each claimed value v, as often as the remainder is
//! zero, then by the excluded polynomials. Each claimed one must divide it once at least. When a constant is left that
//! is not zero in the case, p = c·∏ gᵢ^mᵢ, so the zeros of p are those of the gᵢ and no others. No claimed zero may
//! be excluded: a claimed polynomial and an excluded one, one of them linear, are compared at the linear one's zero.

use crate::core::execution::Res;
use crate::core::parameters::surd::Under;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::ConditionKind;

/// Whether the zeros of `p` that are no zeros of the `excluded` polynomials are exactly those of `claimed`. Coefficients
/// are constant first, and every leading one is not zero in the case.
pub(super) fn zeros_are(
    store: &mut ExpressionStore,
    case: &Under,
    p: &[ExprId],
    excluded: &[Vec<ExprId>],
    claimed: &[Vec<ExprId>],
) -> Res<bool> {
    let mut left = p.to_vec();
    for g in claimed {
        if g.len() < 2 || !divide_out(store, case, &mut left, g)? {
            return Ok(false);
        }
        for q in excluded {
            if !apart(store, case, g, q)? {
                return Ok(false);
            }
        }
    }
    for q in excluded.iter().filter(|q| q.len() > 1) {
        if left.len() > 1 {
            divide_out(store, case, &mut left, q)?;
        }
    }
    Ok(left.len() == 1)
}

/// Divides `p` by `g` as often as it goes, and says whether it did at all.
fn divide_out(store: &mut ExpressionStore, case: &Under, p: &mut Vec<ExprId>, g: &[ExprId]) -> Res<bool> {
    let mut once = false;
    while p.len() >= g.len() {
        let Some(q) = quotient(store, case, p, g)? else { break };
        *p = q;
        once = true;
    }
    Ok(once)
}

/// p/g when the remainder is zero in the case.
fn quotient(store: &mut ExpressionStore, case: &Under, p: &[ExprId], g: &[ExprId]) -> Res<Option<Vec<ExprId>>> {
    let top = *g.last().expect("a leading coefficient");
    let mut rest = p.to_vec();
    let mut out = vec![store.integer(0)?; p.len() - g.len() + 1];
    for k in (0..out.len()).rev() {
        store.ctx.tick(1)?;
        let c = store.div(rest[k + g.len() - 1], top)?;
        out[k] = c;
        for (i, a) in g.iter().enumerate().take(g.len() - 1) {
            let t = store.mul(&[c, *a])?;
            rest[k + i] = store.sub(rest[k + i], t)?;
        }
    }
    for r in &rest[..g.len() - 1] {
        if !case.zero(store, *r)? {
            return Ok(None);
        }
    }
    Ok(Some(out))
}

/// Whether g and q have no common zero in the case, shown where one of them has degree 1 or less.
fn apart(store: &mut ExpressionStore, case: &Under, g: &[ExprId], q: &[ExprId]) -> Res<bool> {
    let (linear, other) = if q.len() <= 2 { (q, g) } else { (g, q) };
    match linear {
        [] => Ok(false),
        [c] => case.is(store, ConditionKind::Nonzero, *c),
        [b, a] => {
            let e = store.div(*b, *a)?;
            let e = store.neg(e)?;
            // Horner's rule.
            let mut v = store.integer(0)?;
            for c in other.iter().rev() {
                let t = store.mul(&[v, e])?;
                v = store.add(&[t, *c])?;
            }
            case.nonzero(store, v)
        }
        _ => Ok(false),
    }
}
