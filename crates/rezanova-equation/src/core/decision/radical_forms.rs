// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Radical presentation of algebraic values (port of `decision/radical-forms.ts`). A closed form is attached only when
//! exact evaluation proves it is the same root; the RootOf stays the identity. Covered: roots of quadratics,
//! (−b ± √(b² − 4ac))/(2a) or ±√(−c/a) when b = 0, and real roots of binomials a·xⁿ − b, ±(b/a)^(1/n).

use rezanova_bigint::BigInt;

use crate::core::algebraic::root_of::RootOf;
use crate::core::execution::Res;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::solution_set::PointValue;

fn candidates(store: &mut ExpressionStore, root: &RootOf) -> Res<Vec<ExprId>> {
    let s = store;
    let m = root.poly().to_vec();
    let n = m.len() - 1;
    if n == 2 {
        let (c, b, a) = (&m[0], &m[1], &m[2]);
        let d = &(b * b) - &(&(&BigInt::from(4) * a) * c);
        if b.is_zero() {
            let f = s.fraction(-c, a.clone())?;
            let r = s.sqrt(f)?;
            return Ok(vec![r, s.neg(r)?]);
        }
        let mut out = Vec::with_capacity(2);
        for sign in [1i64, -1] {
            let mb = s.integer(-b)?;
            let sg = s.integer(sign)?;
            let di = s.integer(d.clone())?;
            let sq = s.sqrt(di)?;
            let t = s.mul(&[sg, sq])?;
            let top = s.add(&[mb, t])?;
            let two_a = s.integer(&BigInt::from(2) * a)?;
            out.push(s.div(top, two_a)?);
        }
        return Ok(out);
    }
    if n >= 3 && m[1..n].iter().all(|c| c.is_zero()) && matches!(root, RootOf::Real(_)) {
        let a = m[n].clone();
        let b = -&m[0];
        let ratio = s.fraction(b.abs(), a)?;
        let principal = s.root(ratio, &BigInt::from(n as u64))?;
        if b.is_positive() {
            return Ok(if n.is_multiple_of(2) {
                vec![principal, s.neg(principal)?]
            } else {
                vec![principal]
            });
        }
        if b.is_negative() && !n.is_multiple_of(2) {
            return Ok(vec![s.neg(principal)?]);
        }
    }
    Ok(Vec::new())
}

/// Whether `form` evaluates exactly to `root`.
pub fn form_matches(store: &mut ExpressionStore, form: ExprId, root: &RootOf) -> Res<bool> {
    let domain = if matches!(root, RootOf::Real(_)) {
        EvaluationDomain::Real
    } else {
        EvaluationDomain::Complex
    };
    match evaluate_exact(store, form, domain)? {
        Evaluation::Exact(ExactValue::Algebraic(r)) => store.roots.same(&mut store.ctx, &r, root),
        _ => Ok(false),
    }
}

/// The algebraic value with a proven radical form attached when one of the candidates matches.
pub fn attach_form(store: &mut ExpressionStore, v: &PointValue) -> Res<PointValue> {
    let PointValue::Algebraic { root, form } = v else {
        return Ok(v.clone());
    };
    if form.is_some() {
        return Ok(v.clone());
    }
    for f in candidates(store, root)? {
        if form_matches(store, f, root)? {
            return Ok(PointValue::Algebraic {
                root: root.clone(),
                form: Some(f),
            });
        }
    }
    Ok(v.clone())
}
