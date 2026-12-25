// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent evidence for certified system solutions (port of `core/numeric/cover-box.ts`, W0C-1 PORT4):
//! 1. every isolated point in the answer re-proves its Krawczyk certificate;
//! 2. for a square system decided wholly by certified numerics (no exact elimination first), an exclusion cover of
//!    the search box (the range rows, then HC4, recomputed here): the claimed boxes are pairwise disjoint (an exact
//!    claimed point gets its own Krawczyk box), every claimed point satisfies the range rows, and every other part
//!    of the box is excluded (a kernel undefined throughout it, a certified range without 0, an empty HC4
//!    contraction, or a Krawczyk test with no solution). A part where the Krawczyk test proves a solution outside
//!    every claimed box is an unclaimed solution, unless that solution violates the range rows.
//!
//! Returns whether completeness was proven (otherwise the slice re-derives the answer). That each claimed point
//! solves the problem's own equations is checked separately, by identity (`holdsAt`).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, r_compare, rational};
use crate::core::execution::{Code, EqError, Res};
use crate::core::numeric::contract::{BoxMap, contract_system};
use crate::core::numeric::identity::distribute;
use crate::core::numeric::interval::{Iv, from_range};
use crate::core::numeric::krawczyk::{
    KrawczykResult, bits_for, box_map, certify_point, defined_on, krawczyk, point_key, square_system,
};
use crate::core::numeric::systems::{
    around, excluded, initial_range, inside, point_bounds, satisfies_range, split, system_ranges, tiny,
};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, PointBound, point_variable};
use crate::core::representation::relation::{Op, RelationProblem};
use crate::core::representation::solution_set::{Point, PointValue, SolutionSet, value_expression};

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

/// The isolated point behind a tuple whose coordinates are exactly its coordinates, in order (`bareSource`): its
/// system and box.
fn bare_source(store: &ExpressionStore, p: &Point) -> Option<(Vec<ExprId>, Vec<PointBound>)> {
    let mut first: Option<(Vec<ExprId>, Vec<PointBound>)> = None;
    let mut systems = Vec::with_capacity(p.len());
    for (i, v) in p.iter().enumerate() {
        let PointValue::Expression(id) = v else {
            return None;
        };
        let Node::IsolatedPoint { system, bounds, index } = store.node(*id) else {
            return None;
        };
        if *index != i {
            return None;
        }
        if first.is_none() {
            first = Some((system.clone(), bounds.clone()));
        }
        systems.push(system.clone());
    }
    let first = first?;
    systems.iter().all(|s| *s == first.0).then_some(first)
}

fn unique(store: &mut ExpressionStore, sys: &crate::core::numeric::krawczyk::SquareSystem, b: &[Iv]) -> Res<bool> {
    let bits = bits_for(b);
    Ok(matches!(krawczyk(store, sys, b, bits)?, KrawczykResult::Unique(_)))
}

/// The cover check of a certified system answer (`verifyCertifiedSystem`): whether completeness was proven.
pub fn verify_certified_system(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    claimed: &SolutionSet,
) -> Res<bool> {
    let vars = problem.targets.clone();
    let SolutionSet::Finite { points, .. } = claimed else {
        return Ok(false);
    };
    let mut leaves = Vec::new();
    for p in points {
        for v in p {
            if let PointValue::Expression(id) = v {
                for n in store.postorder(&[*id])? {
                    if matches!(store.node(n), Node::IsolatedPoint { .. }) {
                        leaves.push(n);
                    }
                }
            }
        }
    }
    if leaves.is_empty() {
        return Ok(false);
    }
    // 1. Certificates.
    let mut proven = BTreeSet::new();
    for n in leaves {
        let Node::IsolatedPoint { system, bounds, .. } = store.node(n).clone() else {
            unreachable!("an isolated point");
        };
        let key = point_key(&system, &bounds);
        if proven.contains(&key) {
            continue;
        }
        let bound: Vec<String> = (0..system.len()).map(point_variable).collect();
        certify_point(store, &system, &bound, &bounds)?;
        proven.insert(key);
    }
    // 2. The cover, when every point is exact or an isolated point of the problem's own equations.
    let mut fs = Vec::new();
    for r in problem.relations.iter().filter(|r| r.op == Op::Eq) {
        let d = store.sub(r.lhs, r.rhs)?;
        fs.push(distribute(store, d)?);
    }
    if fs.len() != vars.len() {
        return Ok(false);
    }
    let mut bound = BTreeMap::new();
    for (i, v) in vars.iter().enumerate() {
        let s = store.symbol(&point_variable(i))?;
        bound.insert(v.clone(), s);
    }
    let mut in_bound = Vec::with_capacity(fs.len());
    for &f in &fs {
        in_bound.push(store.substitute(f, &bound)?);
    }
    let Some(sys) = square_system(store, &fs, &vars)? else {
        return no_method("an expression of the system has no derivative here");
    };
    let mut boxes: Vec<Vec<Iv>> = Vec::new();
    for p in points {
        if let Some((system, bounds)) = bare_source(store, p) {
            if system != in_bound {
                return Ok(false);
            }
            boxes.push(
                bounds
                    .iter()
                    .map(|b| Iv {
                        lo: b.lo.clone(),
                        hi: b.hi.clone(),
                    })
                    .collect(),
            );
            continue;
        }
        let mut q: Vec<Rational> = Vec::with_capacity(p.len());
        for v in p {
            match v {
                PointValue::Rational(x) => q.push(x.clone()),
                _ => return Ok(false),
            }
        }
        let mut candidates = Vec::with_capacity(2);
        for e in [40u64, 60] {
            let r = rational(&mut store.ctx, BigInt::ONE, BigInt::ONE.shl(e))?;
            candidates.push(around(store, &q, &r)?);
        }
        let mut found = None;
        for b in candidates {
            if unique(store, &sys, &b)? {
                found = Some(b);
                break;
            }
        }
        match found {
            Some(b) => boxes.push(b),
            None => return no_method("a solution was not shown to be the only one near it"),
        }
    }
    let ranges = system_ranges(store, &problem.relations, &vars)?.ranges;
    for p in points {
        for (i, v) in p.iter().enumerate() {
            let c = value_expression(store, v)?;
            if satisfies_range(store, c, ranges.get(&vars[i]))? != Some(true) {
                return fail("a claimed solution is outside the range rows");
            }
        }
    }
    for i in 0..boxes.len() {
        for j in 0..i {
            let mut share = true;
            for k in 0..boxes[i].len() {
                let (a, b) = (&boxes[i][k], &boxes[j][k]);
                if r_compare(&mut store.ctx, &a.hi, &b.lo)? == Ordering::Less
                    || r_compare(&mut store.ctx, &b.hi, &a.lo)? == Ordering::Less
                {
                    share = false;
                    break;
                }
            }
            if share {
                return fail("two claimed solutions share a box");
            }
        }
    }
    let mut start: BoxMap = BTreeMap::new();
    for v in &vars {
        let r = initial_range(store, ranges.get(v))?;
        start.insert(v.clone(), r);
    }
    let Some(start) = contract_system(store, &fs, &start, &vars, 64)? else {
        if !points.is_empty() {
            return fail("solutions claimed where the search box holds none");
        }
        return Ok(true);
    };
    let mut x0 = Vec::with_capacity(vars.len());
    for v in &vars {
        match from_range(&start[v]) {
            Some(b) => x0.push(b),
            None => return no_method("the range is not bounded on both sides"),
        }
    }
    let mut work = vec![x0];
    while let Some(mut x) = work.pop() {
        store.ctx.tick(1)?;
        if covered(store, &x, &boxes)? {
            continue;
        }
        let bits = bits_for(&x);
        if defined_on(store, &sys, &x, bits)? == Some(false) || excluded(store, &sys, &x, bits)? {
            continue;
        }
        // Contractions keep every zero of the box, so the rest of the cover works on what they leave.
        let Some(c) = contract_system(store, &fs, &box_map(&vars, &x), &vars, bits)? else {
            continue;
        };
        let contracted: Vec<Iv> = vars
            .iter()
            .enumerate()
            .map(|(i, v)| from_range(&c[v]).unwrap_or_else(|| x[i].clone()))
            .collect();
        if all_proper(store, &contracted)? {
            x = contracted;
        }
        if covered(store, &x, &boxes)? {
            continue;
        }
        match krawczyk(store, &sys, &x, bits)? {
            KrawczykResult::None => continue,
            KrawczykResult::Unknown(k) => {
                if all_proper(store, &k)? {
                    x = k;
                }
            }
            KrawczykResult::Unique(_) => {
                let mut meets = false;
                for b in &boxes {
                    let mut all = true;
                    for (i, bi) in b.iter().enumerate() {
                        if r_compare(&mut store.ctx, &bi.hi, &x[i].lo)? == Ordering::Less
                            || r_compare(&mut store.ctx, &x[i].hi, &bi.lo)? == Ordering::Less
                        {
                            all = false;
                            break;
                        }
                    }
                    if all {
                        meets = true;
                        break;
                    }
                }
                if !meets {
                    let bounds = point_bounds(&x);
                    let mut coordinates = Vec::with_capacity(vars.len());
                    for i in 0..vars.len() {
                        coordinates.push(store.isolated_point(&fs, &vars, &bounds, i)?);
                    }
                    let mut in_range = Vec::with_capacity(vars.len());
                    for (i, &c) in coordinates.iter().enumerate() {
                        in_range.push(satisfies_range(store, c, ranges.get(&vars[i]))?);
                    }
                    if in_range.iter().all(|v| *v == Some(true)) {
                        return fail("an unclaimed solution");
                    }
                    if in_range.iter().any(Option::is_none) {
                        return no_method("a solution could lie exactly on an end of the range");
                    }
                    continue;
                }
            }
        }
        if tiny(store, &x)? {
            return no_method(
                "a part of the range could not be shown to hold no solution (two solutions may meet there)",
            );
        }
        let (a, b) = split(store, &x)?;
        work.push(a);
        work.push(b);
    }
    Ok(true)
}

fn covered(store: &mut ExpressionStore, x: &[Iv], boxes: &[Vec<Iv>]) -> Res<bool> {
    for b in boxes {
        if inside(store, x, b)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn all_proper(store: &mut ExpressionStore, x: &[Iv]) -> Res<bool> {
    for b in x {
        if r_compare(&mut store.ctx, &b.lo, &b.hi)? != Ordering::Less {
            return Ok(false);
        }
    }
    Ok(true)
}
