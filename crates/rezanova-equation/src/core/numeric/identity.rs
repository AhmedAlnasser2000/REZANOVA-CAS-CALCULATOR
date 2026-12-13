// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact zero tests for values built from one certified isolated zero z (port of `core/numeric/identity.ts`, W0C-1
//! PORT4), as a system's coordinates are after exact elimination: x = 2 − e^z, y = z with z the root of
//! y − sin(2 − eʸ). Substituting such a point into an equation gives h(z); refinement can never prove h(z) = 0, so
//! the zero is proven by identity in z's own variable ξ instead: h(ξ) ≡ 0, or h(ξ) ≡ c·f(ξ) for a nonzero number c,
//! where f is z's defining expression (f(z) = 0 by z's certificate). Identities are checked on a form with numeric
//! multiples distributed over sums, so c·(a + b) and c·a + c·b intern alike.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_divide, rational};
use crate::core::execution::Res;
use crate::core::generators::lattice::replace_subexpressions;
use crate::core::numeric::krawczyk::point_key;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, ISOLATED_VARIABLE, Node, point_variable};

/// The expression rebuilt with numeric multiples distributed over sums (`distribute`, post-order over the shared
/// graph).
pub fn distribute(store: &mut ExpressionStore, id: ExprId) -> Res<ExprId> {
    let mut out: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[id])? {
        store.ctx.tick(1)?;
        let r = match store.node(n).clone() {
            Node::Add(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| out[c]).collect();
                store.add(&a)?
            }
            Node::Mul(args) => {
                let a: Vec<ExprId> = args.iter().map(|c| out[c]).collect();
                let mut r = store.mul(&a)?;
                if let Node::Mul(p) = store.node(r).clone()
                    && p.len() == 2
                    && store.number_value(p[0]).is_some()
                    && let Node::Add(sum) = store.node(p[1]).clone()
                {
                    let mut terms = Vec::with_capacity(sum.len());
                    for s in sum {
                        terms.push(store.mul(&[p[0], s])?);
                    }
                    r = store.add(&terms)?;
                }
                r
            }
            Node::Pow { base, exponent } => store.pow(out[&base], out[&exponent])?,
            Node::Apply { func, arg } => store.apply(func, out[&arg])?,
            _ => n,
        };
        out.insert(n, r);
    }
    Ok(out[&id])
}

/// The isolated zeros and isolated-point coordinates inside an expression (`isolatedLeaves`).
pub fn isolated_leaves(store: &mut ExpressionStore, id: ExprId) -> Res<Vec<ExprId>> {
    Ok(store
        .postorder(&[id])?
        .into_iter()
        .filter(|&n| matches!(store.node(n), Node::Isolated { .. } | Node::IsolatedPoint { .. }))
        .collect())
}

/// A sum's terms as (coefficient, rest) pairs (`terms`).
fn terms(store: &mut ExpressionStore, id: ExprId) -> Res<Vec<(Rational, ExprId)>> {
    let list = match store.node(id) {
        Node::Add(args) => args.clone(),
        _ => vec![id],
    };
    let mut out = Vec::new();
    for t in list {
        if store.number_value(t).is_some() {
            continue;
        }
        if let Node::Mul(args) = store.node(t).clone()
            && let Some(c) = store.number_value(args[0]).cloned()
        {
            let rest = store.mul(&args[1..])?;
            out.push((c, rest));
        } else {
            let one = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE)?;
            out.push((one, t));
        }
    }
    Ok(out)
}

/// Whether h ≡ c·f for some nonzero number c, both already distributed (`multipleOf`).
fn multiple_of(store: &mut ExpressionStore, h: ExprId, f: ExprId) -> Res<bool> {
    let hs = terms(store, h)?;
    for (tc, trest) in terms(store, f)? {
        let Some((mc, _)) = hs.iter().find(|(_, rest)| *rest == trest) else {
            continue;
        };
        let q = r_divide(&mut store.ctx, mc, &tc)?;
        let c = store.number(q)?;
        let cf = store.mul(&[c, f])?;
        let d = store.sub(h, cf)?;
        let d = distribute(store, d)?;
        return Ok(store.number_value(d).is_some_and(|v| v.num.is_zero()));
    }
    Ok(false)
}

/// Whether a value built from one isolated zero, or from the coordinates of one isolated point, is exactly 0 by
/// identity (`vanishesByIdentity`): with the leaves replaced by their bound variables, it is identically 0 or a
/// nonzero numeric multiple of the zero's expression (of one of the point's equations). `false` stands for
/// TypeScript's `undefined`: no identity holds.
pub fn vanishes_by_identity(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    let leaves = isolated_leaves(store, id)?;
    let Some(&first_id) = leaves.first() else {
        return Ok(false);
    };
    let (replaced, defining) = match store.node(first_id).clone() {
        Node::Isolated { expr, .. } => {
            if leaves.len() != 1 {
                return Ok(false);
            }
            let xi = store.symbol(ISOLATED_VARIABLE)?;
            let map = BTreeMap::from([(first_id, xi)]);
            (replace_subexpressions(store, id, &map)?, vec![expr])
        }
        Node::IsolatedPoint { system, bounds, .. } => {
            // Every leaf a coordinate of the same point (same system and box).
            let key = point_key(&system, &bounds);
            let same = leaves.iter().all(|&n| match store.node(n) {
                Node::IsolatedPoint { system, bounds, .. } => point_key(system, bounds) == key,
                _ => false,
            });
            if !same {
                return Ok(false);
            }
            let mut map = BTreeMap::new();
            for &n in &leaves {
                let Node::IsolatedPoint { index, .. } = store.node(n).clone() else {
                    unreachable!("checked above");
                };
                let s = store.symbol(&point_variable(index))?;
                map.insert(n, s);
            }
            (replace_subexpressions(store, id, &map)?, system)
        }
        _ => return Ok(false),
    };
    let h = distribute(store, replaced)?;
    if store.number_value(h).is_some_and(|v| v.num.is_zero()) {
        return Ok(true);
    }
    for f in defining {
        let df = distribute(store, f)?;
        if multiple_of(store, h, df)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The sign of a value proven by a certified enclosure at 64, then 256 bits; `None` when neither excludes 0
/// (`quickSign`).
pub fn quick_sign(store: &mut ExpressionStore, id: ExprId) -> Res<Option<i8>> {
    for bits in [64, 256] {
        if let Enclosed::Bounds(b) = enclose(store, id, bits)? {
            if b.lo.num.is_positive() {
                return Ok(Some(1));
            }
            if b.hi.num.is_negative() {
                return Ok(Some(-1));
            }
        }
    }
    Ok(None)
}
