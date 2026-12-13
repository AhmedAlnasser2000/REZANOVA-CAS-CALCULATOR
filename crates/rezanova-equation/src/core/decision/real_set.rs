// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One-dimensional sign decomposition (port of `decision/real-set.ts`). Sorted distinct critical points c₁ < … < cₖ
//! split ℝ into pieces (−∞, c₁), {c₁}, (c₁, c₂), …, {cₖ}, (cₖ, ∞). A predicate that can change truth only at critical
//! points is constant on each open piece, so it is decided at one exact rational sample per piece. The true pieces are
//! merged into a canonical interval union.

use std::cmp::Ordering;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_add, r_divide, r_subtract, rational};
use crate::core::algebraic::real_roots::compare_rational;
use crate::core::algebraic::root_of::{RootOf, bisect_real};
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::js_sort::js_sort_by;
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::solution_set::{Endpoint, Interval, PointValue, compare_values};

/// A piece of the decomposition.
#[derive(Clone, Debug)]
pub enum Piece {
    /// An open piece, with its rational sample.
    Open(Rational),
    /// A critical point.
    Point(ExactValue),
}

fn lower(v: &ExactValue) -> Rational {
    match v {
        ExactValue::Rational(r) => r.clone(),
        ExactValue::Algebraic(RootOf::Real(root)) => root.lo.clone(),
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("critical points are real"),
    }
}

fn upper(v: &ExactValue) -> Rational {
    match v {
        ExactValue::Rational(r) => r.clone(),
        ExactValue::Algebraic(RootOf::Real(root)) => root.hi.clone(),
        ExactValue::Algebraic(RootOf::Complex(_)) => unreachable!("critical points are real"),
    }
}

fn refined(ctx: &mut Ctx, v: &ExactValue) -> Res<ExactValue> {
    match v {
        ExactValue::Algebraic(RootOf::Real(root)) if root.poly.len() != 2 => {
            Ok(ExactValue::Algebraic(RootOf::Real(bisect_real(ctx, root)?)))
        }
        _ => Ok(v.clone()),
    }
}

/// A rational strictly between real values a < b (refining both until their regions separate).
pub fn rational_between(ctx: &mut Ctx, a: &ExactValue, b: &ExactValue) -> Res<Rational> {
    // Equal ends never separate, so they are refused at once (a caller's bug, never a long run; W1a).
    if let (ExactValue::Rational(p), ExactValue::Rational(q)) = (a, b)
        && p == q
    {
        return Err(EqError {
            code: Code::VerificationFailed,
            reason: "a sample between equal ends",
        });
    }
    let mut x = a.clone();
    let mut y = b.clone();
    while compare_rational(ctx, &upper(&x), &lower(&y))? != Ordering::Less {
        ctx.tick(1)?;
        x = refined(ctx, &x)?;
        y = refined(ctx, &y)?;
    }
    let s = r_add(ctx, &upper(&x), &lower(&y))?;
    let two = rational(ctx, BigInt::from(2), BigInt::ONE)?;
    r_divide(ctx, &s, &two)
}

/// Sort and deduplicate exact real values.
pub fn sorted_distinct(store: &mut ExpressionStore, values: &[ExactValue]) -> Res<Vec<ExactValue>> {
    let mut sorted: Vec<ExactValue> = values.to_vec();
    js_sort_by(&mut sorted, |a, b| {
        compare_values(store, &PointValue::from(a.clone()), &PointValue::from(b.clone()))
    })?;
    let mut out = Vec::with_capacity(sorted.len());
    for i in 0..sorted.len() {
        if i == 0
            || compare_values(
                store,
                &PointValue::from(sorted[i - 1].clone()),
                &PointValue::from(sorted[i].clone()),
            )? != Ordering::Equal
        {
            out.push(sorted[i].clone());
        }
    }
    Ok(out)
}

/// The pieces of ℝ cut at the critical points, with samples.
pub fn pieces(store: &mut ExpressionStore, critical: &[ExactValue]) -> Res<Vec<Piece>> {
    let ctx = &mut store.ctx;
    let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
    ctx.allocate(2 * critical.len() as u64 + 1)?;
    if critical.is_empty() {
        return Ok(vec![Piece::Open(rational(ctx, BigInt::ZERO, BigInt::ONE)?)]);
    }
    let mut out = vec![Piece::Open(r_subtract(ctx, &lower(&critical[0]), &one)?)];
    for (i, c) in critical.iter().enumerate() {
        out.push(Piece::Point(c.clone()));
        let sample = if i + 1 < critical.len() {
            rational_between(ctx, c, &critical[i + 1])?
        } else {
            r_add(ctx, &upper(c), &one)?
        };
        out.push(Piece::Open(sample));
    }
    Ok(out)
}

/// Merge true pieces into disjoint, non-touching intervals; each comes with whether it is a single critical point.
pub fn assemble(critical: &[ExactValue], truth: &[bool]) -> Vec<(Interval, bool)> {
    let values: Vec<PointValue> = critical.iter().cloned().map(PointValue::from).collect();
    assemble_values(&values, truth)
}

/// [`assemble`] over any critical values (TypeScript's generic `assemble`): closed forms as well as exact numbers.
pub fn assemble_values(critical: &[PointValue], truth: &[bool]) -> Vec<(Interval, bool)> {
    let end = |k: usize| Endpoint::Value(critical[k].clone());
    let mut intervals = Vec::new();
    // Piece 2i is the open piece before critical[i] (2i−1 is the point critical[i−1]).
    let mut p = 0;
    while p < truth.len() {
        if !truth[p] {
            p += 1;
            continue;
        }
        let start = p;
        while p + 1 < truth.len() && truth[p + 1] {
            p += 1;
        }
        let starts_at_point = start % 2 == 1;
        let ends_at_point = p % 2 == 1;
        let lo = if starts_at_point {
            end((start - 1) >> 1)
        } else if start == 0 {
            Endpoint::Infinity(-1)
        } else {
            end((start - 1) >> 1)
        };
        let hi = if ends_at_point {
            end((p - 1) >> 1)
        } else if p == truth.len() - 1 {
            Endpoint::Infinity(1)
        } else {
            end(p >> 1)
        };
        let single = starts_at_point && ends_at_point && start == p;
        intervals.push((
            Interval {
                lo,
                hi,
                lo_closed: starts_at_point,
                hi_closed: ends_at_point,
            },
            single,
        ));
        p += 1;
    }
    intervals
}
