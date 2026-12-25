// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent evidence for answers with certified numeric roots (port of `core/numeric/cover.ts`, W0C-1 PORT3):
//! 1. every isolated zero in the answer re-proves its own certificate;
//! 2. for one equation f = 0 in one variable, optionally bounded by range rows (x ≥ a, x < b with constant bounds),
//!    an exclusion cover: each claimed root sits in an interval where f itself is proven to have exactly one zero
//!    (numeric roots: their isolating interval; exact roots: a small interval on which f′ keeps one sign), and
//!    everywhere else in the range the certified range of f excludes 0, or f is undefined. Pieces are bisected (tails
//!    extended outward) until proven, under the budget only; an exact zero found at a split point is an unclaimed
//!    solution.
//!
//! Other shapes (inequalities, several equations, an exact root where f′ = 0) keep the slice's own checks; only step
//! 1 applies there.

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_abs, r_add, r_compare, r_divide, r_subtract, rational};
use crate::core::composition::derivative::derivative;
use crate::core::composition::range::{XRange, excludes_zero, range_of};
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, Ctx, EqError, Res};
use crate::core::js_sort::js_sort_by;
use crate::core::numeric::isolated::{certify_isolated, domain_needs, range_bound};
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, ISOLATED_VARIABLE, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Op, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, SolutionSet, value_expression};

const BITS: u64 = 64;

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

fn int(ctx: &mut Ctx, n: i64) -> Res<Rational> {
    rational(ctx, BigInt::from(n), BigInt::ONE)
}

/// A gap's end: a rational, an exact constant, or ±∞ (the side is the position in the gap).
#[derive(Clone, Debug)]
enum End {
    Q(Rational),
    C(ExprId),
    Inf,
}

fn isolated_nodes(store: &mut ExpressionStore, ids: &[ExprId]) -> Res<Vec<ExprId>> {
    Ok(store
        .postorder(ids)?
        .into_iter()
        .filter(|&n| matches!(store.node(n), Node::Isolated { .. }))
        .collect())
}

fn set_values(store: &mut ExpressionStore, set: &SolutionSet) -> Res<Vec<ExprId>> {
    Ok(match set {
        SolutionSet::Finite { points, .. } => {
            let mut out = Vec::new();
            for v in points.iter().flatten() {
                out.push(value_expression(store, v)?);
            }
            out
        }
        SolutionSet::Intervals { intervals, .. } => {
            let mut out = Vec::new();
            for i in intervals {
                for e in [&i.lo, &i.hi] {
                    if let Endpoint::Value(v) = e {
                        out.push(value_expression(store, v)?);
                    }
                }
            }
            out
        }
        SolutionSet::Union(sets) => {
            let mut out = Vec::new();
            for s in sets {
                out.extend(set_values(store, s)?);
            }
            out
        }
        _ => Vec::new(),
    })
}

fn substitute_one(store: &mut ExpressionStore, f: ExprId, x: &str, v: ExprId) -> Res<ExprId> {
    let mut m = BTreeMap::new();
    m.insert(x.to_string(), v);
    store.substitute(f, &m)
}

fn at_rational(store: &mut ExpressionStore, f: ExprId, x: &str, q: &Rational) -> Res<ExprId> {
    let v = store.number(q.clone())?;
    substitute_one(store, f, x, v)
}

/// `verifyNumericAnswer`: the claimed set's isolated zeros re-proven, and for one equation the exclusion cover. Proven
/// when the cover shows that nothing is missing, or when no isolated zero is claimed.
pub fn verify_numeric_answer(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    claimed: &SolutionSet,
) -> Res<Evidence> {
    let values = set_values(store, claimed)?;
    let nodes = isolated_nodes(store, &values)?;
    if nodes.is_empty() {
        return Ok(Evidence::Proven);
    }
    for n in nodes {
        let Node::Isolated { expr, lo, hi, lo_sign } = store.node(n).clone() else {
            continue;
        };
        if certify_isolated(store, expr, ISOLATED_VARIABLE, &lo, &hi)? != lo_sign {
            return fail("an isolated zero has the wrong orientation");
        }
    }
    // 2. The exclusion cover, for one equation with optional constant range rows.
    let SolutionSet::Finite { points, .. } = claimed else {
        return Ok(Evidence::Tested);
    };
    if problem.targets.len() != 1 {
        return Ok(Evidence::Tested);
    }
    let x = problem.targets[0].as_str();
    let eqs: Vec<usize> = (0..problem.relations.len())
        .filter(|&i| problem.relations[i].op == Op::Eq)
        .collect();
    if eqs.len() != 1 {
        return Ok(Evidence::Tested);
    }
    let (mut lo, mut hi) = (End::Inf, End::Inf);
    for (i, r) in problem.relations.iter().enumerate() {
        if i == eqs[0] {
            continue;
        }
        let Some((side, at)) = range_bound(store, r.lhs, r.rhs, r.op, x)? else {
            return Ok(Evidence::Tested);
        };
        if side == 1 {
            hi = tighter(store, hi, at, 1)?;
        } else {
            lo = tighter(store, lo, at, -1)?;
        }
    }
    let eq = &problem.relations[eqs[0]];
    let f = store.sub(eq.lhs, eq.rhs)?;
    let Some(df) = derivative(store, f, x)? else {
        return Ok(Evidence::Tested);
    };
    // Claimed roots, each with an interval where f has exactly one zero.
    let mut intervals: Vec<(Rational, Rational)> = Vec::new();
    for p in points {
        let Some(v) = p.first() else { continue };
        let id = value_expression(store, v)?;
        if let Node::Isolated { lo, hi, .. } = store.node(id).clone() {
            certify_isolated(store, f, x, &lo, &hi)?;
            intervals.push((lo, hi));
            continue;
        }
        if !isolated_nodes(store, &[id])?.is_empty() {
            return Ok(Evidence::Tested);
        }
        let Some(around) = unique_around(store, f, df, x, id)? else {
            return Ok(Evidence::Tested);
        };
        intervals.push(around);
    }
    js_sort_by(&mut intervals, |a, b| r_compare(&mut store.ctx, &a.0, &b.0))?;
    for i in 0..intervals.len().saturating_sub(1) {
        if r_compare(&mut store.ctx, &intervals[i].1, &intervals[i + 1].0)? != Ordering::Less {
            return fail("two claimed roots share an interval");
        }
    }
    // The gaps between them (within the range) contain no zero of f.
    let mut ends = vec![lo];
    for (a, b) in intervals {
        ends.push(End::Q(a));
        ends.push(End::Q(b));
    }
    ends.push(hi);
    for pair in ends.chunks(2) {
        if let [a, b] = pair {
            exclude(store, f, x, a.clone(), b.clone())?;
        }
    }
    Ok(Evidence::Proven)
}

/// The tighter of two bounds on one side (side −1: lower bounds, the larger wins).
fn tighter(store: &mut ExpressionStore, current: End, next: ExprId, side: i8) -> Res<End> {
    let a = match &current {
        End::Inf => return Ok(End::C(next)),
        End::C(id) => *id,
        End::Q(q) => store.number(q.clone())?,
    };
    let d = store.sub(next, a)?;
    let c = real_sign(store, d)?;
    Ok(if (side == -1 && c > 0) || (side != -1 && c < 0) {
        End::C(next)
    } else {
        current
    })
}

/// A rational interval around the exact root c on which f′ keeps one sign (so c is f's only zero there).
fn unique_around(
    store: &mut ExpressionStore,
    f: ExprId,
    df: ExprId,
    x: &str,
    c: ExprId,
) -> Res<Option<(Rational, Rational)>> {
    let at = substitute_one(store, df, x, c)?;
    if real_sign(store, at)? == 0 {
        return Ok(None);
    }
    let needs = domain_needs(store, f, &[x])?;
    let mut bits = BITS;
    loop {
        store.ctx.tick(1)?;
        let Enclosed::Bounds(e) = enclose(store, c, bits)? else {
            return Ok(None);
        };
        let pad = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE.shl(bits / 2))?;
        let a = r_subtract(&mut store.ctx, &e.lo, &pad)?;
        let b = r_add(&mut store.ctx, &e.hi, &pad)?;
        let range = XRange {
            lo: Some(a.clone()),
            hi: Some(b.clone()),
            lo_open: false,
            hi_open: false,
        };
        let mut all = true;
        for n in &needs {
            let r = range_of(store, n.arg, x, &range, bits)?;
            if n.test(&mut store.ctx, &r)? != Some(true) {
                all = false;
                break;
            }
        }
        if all && excludes_zero(&range_of(store, df, x, &range, bits)?) {
            return Ok(Some((a, b)));
        }
        bits *= 2;
    }
}

/// f has no zero on the gap between `a` and `b` (open at rational ends, closed at the range's own ends).
fn exclude(store: &mut ExpressionStore, f: ExprId, x: &str, a: End, b: End) -> Res<()> {
    let needs = domain_needs(store, f, &[x])?;
    let mut work = vec![(a, b, 0u64)];
    let value_at = |store: &mut ExpressionStore, e: &End, bits: u64, side: i8| -> Res<Option<Rational>> {
        match e {
            End::Inf => Ok(None),
            End::Q(q) => Ok(Some(q.clone())),
            End::C(id) => match enclose(store, *id, bits)? {
                Enclosed::Bounds(b) => Ok(Some(if side < 0 { b.lo } else { b.hi })),
                _ => no_method("an end of the range is not a real number"),
            },
        }
    };
    while let Some((pa, pb, depth)) = work.pop() {
        store.ctx.tick(1)?;
        let bits = BITS + 16 * depth.min(64);
        let l = value_at(store, &pa, bits, -1)?;
        let h = value_at(store, &pb, bits, 1)?;
        if let (Some(l), Some(h)) = (&l, &h)
            && r_compare(&mut store.ctx, l, h)? == Ordering::Greater
        {
            continue;
        }
        let range = XRange {
            lo_open: l.is_none(),
            hi_open: h.is_none(),
            lo: l.clone(),
            hi: h.clone(),
        };
        let mut defined = Vec::with_capacity(needs.len());
        for n in &needs {
            let r = range_of(store, n.arg, x, &range, bits)?;
            defined.push(n.test(&mut store.ctx, &r)?);
        }
        if defined.contains(&Some(false)) {
            continue; // undefined throughout
        }
        if excludes_zero(&range_of(store, f, x, &range, bits)?) {
            continue;
        }
        // Continuous on the piece (every kernel inside its domain) with opposite exact signs at rational ends: a zero.
        if defined.iter().all(|t| *t == Some(true))
            && let (End::Q(qa), End::Q(qb)) = (&pa, &pb)
        {
            let va = at_rational(store, f, x, qa)?;
            let sa = real_sign(store, va)?;
            let vb = at_rational(store, f, x, qb)?;
            let sb = real_sign(store, vb)?;
            if sa != 0 && sb != 0 && sa != sb {
                return fail("an unclaimed zero");
            }
        }
        // Split: at the middle of a bounded piece, or outward on a tail.
        let ctx = &mut store.ctx;
        let one = int(ctx, 1)?;
        let m = match (&l, &h) {
            (Some(l), Some(h)) => {
                let s = r_add(ctx, l, h)?;
                let two = int(ctx, 2)?;
                r_divide(ctx, &s, &two)?
            }
            (Some(l), None) => {
                let a = r_abs(ctx, l)?;
                let s = r_add(ctx, &one, &a)?;
                r_add(ctx, l, &s)?
            }
            (None, Some(h)) => {
                let a = r_abs(ctx, h)?;
                let s = r_add(ctx, &one, &a)?;
                r_subtract(ctx, h, &s)?
            }
            (None, None) => int(ctx, 0)?,
        };
        let at = at_rational(store, f, x, &m)?;
        let mut holds = true;
        for n in &needs {
            let v = at_rational(store, n.arg, x, &m)?;
            let s = real_sign(store, v)?;
            if !n.at(store, s, v)? {
                holds = false;
                break;
            }
        }
        if holds && real_sign(store, at)? == 0 {
            return fail("an unclaimed zero");
        }
        work.push((pa, End::Q(m.clone()), depth + 1));
        work.push((End::Q(m), pb, depth + 1));
    }
    Ok(())
}
