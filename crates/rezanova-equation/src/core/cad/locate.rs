// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The cell of a decomposition that contains a point, and the formula's truth there (port of `core/cad/locate.ts`,
//! W0C-1 PORT4). At each level the point's coordinate is placed among the stack's sections, each recomputed at the
//! point itself: the index-th real root of the section's polynomial over (p₁ … p_{k−1}) — the defining polynomials are
//! delineable over the parent cell, so the root with that index is the same section.

use std::cmp::Ordering;

use crate::core::cad::decompose::{CadCell, Decomposition, compare_exact};
use crate::core::cad::fiber::fiber_roots;
use crate::core::execution::{Code, Res, demand};
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;

/// The leaf cell holding `point` (one coordinate per free level) and its truth (`locate`).
pub fn locate<'a>(store: &mut ExpressionStore, d: &'a Decomposition, point: &[ExactValue]) -> Res<(&'a CadCell, bool)> {
    demand(
        point.len() == d.free,
        Code::InvalidInput,
        "a point of the wrong dimension",
    )?;
    let mut cell = &d.root;
    loop {
        store.ctx.tick(1)?;
        if let Some(t) = cell.truth {
            return Ok((cell, t));
        }
        let k = cell.level + 1;
        let stack = cell.children.as_deref().unwrap_or(&[]);
        let p = &point[k - 1];
        let mut next = None;
        let mut i = 1;
        while i < stack.len() {
            let s = &stack[i].sections[0];
            let roots = fiber_roots(store, &s.poly, k, &point[..k - 1])?;
            demand(
                roots.as_ref().is_some_and(|r| r.len() == s.count),
                Code::VerificationFailed,
                "a section polynomial is not delineable at the point",
            )?;
            let roots = roots.unwrap_or_default();
            match compare_exact(&mut store.ctx, p, &roots[s.index - 1])? {
                Ordering::Less => {
                    next = Some(&stack[i - 1]);
                    break;
                }
                Ordering::Equal => {
                    next = Some(&stack[i]);
                    break;
                }
                Ordering::Greater => {}
            }
            i += 2;
        }
        cell = next.unwrap_or_else(|| stack.last().expect("a stack"));
    }
}
