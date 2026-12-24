// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! How long an expression is, to choose the shorter of two forms (the owner's rule, 2026-12-24): every letter counts
//! twice, and every number and every sign (+, ·, /, a power, a root, a function, a minus) once. A name such as N₀ is one
//! letter, so the choice does not depend on what the letters are called.

use std::collections::BTreeMap;

use crate::core::execution::Res;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, children_of};

/// The length of `e`. A part that occurs twice counts twice.
pub fn length(store: &mut ExpressionStore, e: ExprId) -> Res<u64> {
    let mut of: BTreeMap<ExprId, u64> = BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let minus_one = |s: &ExpressionStore, id: &ExprId| {
            s.number_value(*id)
                .is_some_and(|q| q.den.is_one() && q.num.is_negative() && (-&q.num).is_one())
        };
        let node = store.node(n).clone();
        let size = match &node {
            Node::Symbol(_) => 2,
            // A sum of negative terms begins with a minus.
            Node::Add(args) => {
                let mut minus = 1;
                for a in args {
                    let (c, _) = match store.number_value(*a).cloned() {
                        Some(c) => (c, *a),
                        None => store.split_coefficient(*a)?,
                    };
                    minus &= u64::from(c.num.is_negative());
                }
                sum(&of, args) + args.len() as u64 - 1 + minus
            }
            // −a is one sign beside a.
            Node::Mul(args) if minus_one(store, &args[0]) => sum(&of, args) + args.len() as u64 - 2,
            Node::Mul(args) => sum(&of, args) + args.len() as u64 - 1,
            Node::Pow { base, exponent } => {
                let inner = of[base];
                match store.number_value(*exponent) {
                    // 1/b, and √b.
                    Some(q) if q.den.is_one() && (-&q.num).is_one() => inner.saturating_add(1),
                    Some(q) if q.num.is_one() && q.den == rezanova_bigint::BigInt::from(2u64) => {
                        inner.saturating_add(1)
                    }
                    _ => inner.saturating_add(of[exponent]).saturating_add(1),
                }
            }
            Node::Apply { arg, .. } => of[arg].saturating_add(1),
            _ if children_of(&node).is_empty() => 1,
            _ => sum(&of, &children_of(&node)).saturating_add(1),
        };
        of.insert(n, size);
    }
    Ok(of[&e])
}

fn sum(of: &BTreeMap<ExprId, u64>, args: &[ExprId]) -> u64 {
    args.iter().fold(0, |n, a| of[a].saturating_add(n))
}
