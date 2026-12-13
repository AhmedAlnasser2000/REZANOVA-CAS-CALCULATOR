// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real radicals of the target (port of `constraints/radicals.ts`).
//!
//! Semantics (ℝ): v^{p/q} with p/q reduced is (the real q-th root of v)^p, defined for v ≥ 0 when q is even and for
//! every v when q is odd (v ≠ 0 when p < 0).
//!
//! - Inversion: v^{p/q} = c ⇔ r^p = c for the real root r of v; r ranges over the real |p|-th roots of c (or of 1/c),
//!   kept nonnegative for even q, and then v = r^q. Every step is an equivalence.
//! - Same-base lattice: radicals v^{pᵢ/qᵢ} of one base become integer powers of t = v^{1/L} with L = lcm(qᵢ); t ≥ 0
//!   exactly when L is even (then some qᵢ is even and the domain already requires v ≥ 0). v = t^L is a bijection on
//!   that domain, so the substitution is an equivalence. When the variable also appears outside the radicals, v must
//!   be affine, v = a·x + b with an exact a ≠ 0, and x = (t^L − b)/a.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::Rational;
use crate::core::execution::Res;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::real_order::real_sign;

use crate::core::generators::lattice::{polynomial_coefficients, replace_subexpressions};

/// A radical kernel v^{p/q}.
#[derive(Clone, Debug)]
pub struct RadicalKernel {
    /// The kernel node.
    pub kernel: ExprId,
    /// v.
    pub base: ExprId,
    /// p/q, q > 1.
    pub exponent: Rational,
}

/// The kernel as a radical, when it is one.
pub fn as_radical(store: &ExpressionStore, kernel: ExprId) -> Option<RadicalKernel> {
    let Node::Pow { base, exponent } = store.node(kernel) else {
        return None;
    };
    let e = store.number_value(*exponent)?;
    (e.den > BigInt::ONE).then(|| RadicalKernel {
        kernel,
        base: *base,
        exponent: e.clone(),
    })
}

/// The real n-th roots of a closed form c (n ≥ 1).
pub fn real_nth_roots(store: &mut ExpressionStore, c: ExprId, n: &BigInt) -> Res<Vec<ExprId>> {
    let s = real_sign(store, c)?;
    if n.is_one() {
        return Ok(vec![c]);
    }
    if s == 0 {
        return Ok(vec![store.integer(0)?]);
    }
    if n.is_odd() {
        return Ok(vec![if s > 0 {
            store.root(c, n)?
        } else {
            let m = store.neg(c)?;
            let r = store.root(m, n)?;
            store.neg(r)?
        }]);
    }
    if s < 0 {
        return Ok(Vec::new());
    }
    let r = store.root(c, n)?;
    Ok(vec![r, store.neg(r)?])
}

/// A goal h = level.
#[derive(Clone, Copy, Debug)]
pub struct Goal {
    /// h.
    pub h: ExprId,
    /// The level.
    pub level: ExprId,
}

/// Goals for v^{p/q} = c.
pub fn invert_radical(store: &mut ExpressionStore, r: &RadicalKernel, c: ExprId) -> Res<Vec<Goal>> {
    let (p, q) = (r.exponent.num.clone(), r.exponent.den.clone());
    let mut target = c;
    if p.is_negative() {
        if real_sign(store, c)? == 0 {
            return Ok(Vec::new());
        }
        let one = store.integer(1)?;
        target = store.div(one, c)?;
    }
    let mut roots = Vec::new();
    for s in real_nth_roots(store, target, &p.abs())? {
        if q.is_odd() || real_sign(store, s)? >= 0 {
            roots.push(s);
        }
    }
    let mut out = Vec::with_capacity(roots.len());
    for s in roots {
        let qq = store.integer(q.clone())?;
        out.push(Goal {
            h: r.base,
            level: store.pow(s, qq)?,
        });
    }
    Ok(out)
}

/// A same-base substitution.
#[derive(Clone, Debug)]
pub struct SameBase {
    /// The substituted expression in τ.
    pub expression: ExprId,
    /// L.
    pub order: BigInt,
    /// The common base.
    pub base: ExprId,
}

/// Substitute v^{p/q} → τ^{(p/q)·L} (and, when the target also appears outside the radicals, x → (τ^L − b)/a). None
/// unless every radical shares one base, affine with an exact nonzero slope when the target is outside.
pub fn same_base_substitution(
    store: &mut ExpressionStore,
    h: ExprId,
    radicals: &[RadicalKernel],
    variable: &str,
    outside: bool,
    tau: ExprId,
) -> Res<Option<SameBase>> {
    let base = radicals[0].base;
    if radicals.iter().any(|r| r.base != base) {
        return Ok(None);
    }
    let mut l = BigInt::ONE;
    for r in radicals {
        let ctx = &mut store.ctx;
        let p = imul(ctx, &l, &r.exponent.den)?;
        let g = igcd(ctx, &l, &r.exponent.den)?;
        l = iquot(ctx, &p, &g)?;
    }
    let mut x_of = None;
    if outside {
        let Some(c) = polynomial_coefficients(store, base, variable)? else {
            return Ok(None);
        };
        if c.len() != 2 {
            return Ok(None);
        }
        match evaluate_exact(store, c[1], EvaluationDomain::Real)? {
            Evaluation::Exact(ExactValue::Rational(v)) if v.num.is_zero() => return Ok(None),
            Evaluation::Exact(_) => {}
            _ => return Ok(None),
        }
        let li = store.integer(l.clone())?;
        let p = store.pow(tau, li)?;
        let s = store.sub(p, c[0])?;
        x_of = Some(store.div(s, c[1])?);
    }
    let mut map = BTreeMap::new();
    for r in radicals {
        let ctx = &mut store.ctx;
        let m = imul(ctx, &r.exponent.num, &l)?;
        let k = iquot(ctx, &m, &r.exponent.den)?;
        let k = store.integer(k)?;
        map.insert(r.kernel, store.pow(tau, k)?);
    }
    let mut expression = replace_subexpressions(store, h, &map)?;
    if let Some(x_of) = x_of {
        expression = store.substitute(expression, &BTreeMap::from([(variable.to_string(), x_of)]))?;
    }
    Ok(Some(SameBase {
        expression,
        order: l,
        base,
    }))
}
