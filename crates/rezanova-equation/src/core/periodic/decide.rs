// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact decision of a one-variable real problem whose atoms have periodic zero families (slice 4; port of
//! `periodic/decide.ts`).
//!
//! Every inequality atom is periodic (invariant under x → x + P, checked structurally), trig-free (finitely many
//! critical points), or a product of such factors; = and ≠ atoms depend only on their (periodic) zero sets. With P the
//! common period and F the finite critical points:
//! - F empty: the truth pattern of one period window gives a periodic set;
//! - otherwise the region [min F − 2P, max F + 2P] is decided piece by piece (every lifted family member is a critical
//!   point), and beyond F the truth is periodic: each tail is the pattern on a half-line starting at the first whole
//!   pattern component from which the set agrees with the pattern. The bounded rest is enumerated exactly.
//!
//! Families in integer parameters (non-affine) are equations: their members are restricted piece by piece with exact
//! parameter ranges.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::decision::rational_form::{Refusal, owners};
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::real_order::{real_compare, real_sign};
use crate::core::representation::relation::{Condition, ConditionKind, Op, RelationProblem};
use crate::core::representation::solution_set::floor_exact;
use crate::core::representation::solution_set::{Endpoint, Interval, PeriodicSet, PointValue, SolutionSet};

use super::families::{
    FamilyZeros, Param, PeriodicZeros, common_period, full_line, has_trig, in_families, kernel_periods, lifted,
    periodic_in, restrict_param, sorted_distinct,
};
use super::inversion::COMPOSITION;
use crate::core::generators::closed_form_set::{ClosedAtom, ClosedDecision, holds, point_value};
use crate::core::generators::lattice::CERTIFIED_NUMERICS;
use crate::core::generators::samples::sample_between;

#[derive(Clone, Copy, Debug)]
enum Piece {
    Point(ExprId),
    Open { lo: ExprId, hi: ExprId, sample: ExprId },
}

fn fail(owner: &str, detail: &str) -> Res<ClosedDecision> {
    Ok(ClosedDecision::Refused(Refusal::new(owner, detail)))
}

fn in_zero_interval(store: &mut ExpressionStore, atom: &ClosedAtom, point: ExprId) -> Res<bool> {
    for i in &atom.intervals {
        let above = match i.lo {
            None => true,
            Some(lo) => real_compare(store, point, lo)? > if i.lo_closed { -1 } else { 0 },
        };
        if above
            && match i.hi {
                None => true,
                Some(hi) => real_compare(store, point, hi)? < if i.hi_closed { 1 } else { 0 },
            }
        {
            return Ok(true);
        }
    }
    Ok(false)
}

fn sign(store: &mut ExpressionStore, atom: &ClosedAtom, x: &str, point: ExprId, extra_zero: bool) -> Res<i8> {
    if extra_zero || atom.zero_at(point) || in_zero_interval(store, atom, point)? {
        return Ok(0);
    }
    if in_families(store, &atom.periodic, point)? {
        return Ok(0);
    }
    let e = store.substitute(atom.f, &BTreeMap::from([(x.to_string(), point)]))?;
    real_sign(store, e)
}

fn truth_at(
    store: &mut ExpressionStore,
    atoms: &[ClosedAtom],
    indices: &[usize],
    x: &str,
    point: ExprId,
    zero_of: Option<usize>,
) -> Res<bool> {
    for &i in indices {
        let s = sign(store, &atoms[i], x, point, zero_of == Some(i))?;
        if !holds(atoms[i].op, s) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Family members and zero-interval ends of one period.
fn residues_of(f: &PeriodicZeros) -> Vec<ExprId> {
    let mut out = f.points.clone();
    for i in &f.intervals {
        out.push(i.lo.expect("a finite end"));
        out.push(i.hi.expect("a finite end"));
    }
    out
}

fn pieces_of(store: &mut ExpressionStore, points: &[ExprId]) -> Res<Vec<Piece>> {
    let mut out = Vec::new();
    for (i, &c) in points.iter().enumerate() {
        out.push(Piece::Point(c));
        if i + 1 < points.len() {
            let sample = sample_between(store, Some(c), Some(points[i + 1]))?;
            out.push(Piece::Open {
                lo: c,
                hi: points[i + 1],
                sample,
            });
        }
    }
    Ok(out)
}

fn position_of(p: &Piece) -> ExprId {
    match p {
        Piece::Point(at) => *at,
        Piece::Open { sample, .. } => *sample,
    }
}

fn start_of(p: &Piece) -> ExprId {
    match p {
        Piece::Point(at) => *at,
        Piece::Open { lo, .. } => *lo,
    }
}

fn end_of(p: &Piece) -> ExprId {
    match p {
        Piece::Point(at) => *at,
        Piece::Open { hi, .. } => *hi,
    }
}

fn endpoint(store: &mut ExpressionStore, id: ExprId) -> Res<Endpoint> {
    Ok(Endpoint::Value(point_value(store, id)?))
}

/// Runs of true pieces as intervals (pieces outside [from, to] count as false), each with whether it is one point.
fn runs(
    store: &mut ExpressionStore,
    pieces: &[Piece],
    truth: &[bool],
    from: isize,
    to: isize,
) -> Res<Vec<(Interval, bool)>> {
    let mut out = Vec::new();
    let mut p = from;
    while p <= to {
        if p < 0 || !truth[p as usize] {
            p += 1;
            continue;
        }
        let start = p;
        while p < to && truth[(p + 1) as usize] {
            p += 1;
        }
        let (a, b) = (pieces[start as usize], pieces[p as usize]);
        let lo = endpoint(store, start_of(&a))?;
        let a_point = matches!(a, Piece::Point(_));
        let single = start == p && a_point;
        let hi = if single {
            lo.clone()
        } else {
            endpoint(store, end_of(&b))?
        };
        out.push((
            Interval {
                lo,
                hi,
                lo_closed: a_point,
                hi_closed: matches!(b, Piece::Point(_)),
            },
            single,
        ));
        p += 1;
    }
    Ok(out)
}

/// The pattern components of one period [start, start + P) as intervals.
fn pattern_components(
    store: &mut ExpressionStore,
    pieces: &[Piece],
    truth: &[bool],
    start_index: usize,
    period: ExprId,
) -> Res<Vec<Interval>> {
    let end = store.add(&[start_of(&pieces[start_index]), period])?;
    let mut last = start_index;
    while last + 1 < pieces.len() && real_compare(store, position_of(&pieces[last + 1]), end)? < 0 {
        last += 1;
    }
    Ok(runs(store, pieces, truth, start_index as isize, last as isize)?
        .into_iter()
        .map(|(i, _)| i)
        .collect())
}

fn periodic_set(x: &str, period: &PointValue, components: Vec<Interval>, range: Interval) -> SolutionSet {
    SolutionSet::PeriodicSet(Box::new(PeriodicSet {
        variables: vec![x.to_string()],
        period: period.clone(),
        components,
        range,
    }))
}

fn finite_or_intervals(x: &str, runs: Vec<(Interval, bool)>) -> Option<SolutionSet> {
    if runs.is_empty() {
        return None;
    }
    if runs.iter().all(|(_, single)| *single) {
        return Some(SolutionSet::Finite {
            variables: vec![x.to_string()],
            points: runs
                .into_iter()
                .map(|(i, _)| match i.lo {
                    Endpoint::Value(v) => vec![v],
                    Endpoint::Infinity(_) => unreachable!("a point"),
                })
                .collect(),
        });
    }
    Some(SolutionSet::Intervals {
        variables: vec![x.to_string()],
        intervals: runs.into_iter().map(|(i, _)| i).collect(),
    })
}

fn one_or_union(mut parts: Vec<SolutionSet>) -> SolutionSet {
    if parts.len() == 1 {
        parts.remove(0)
    } else {
        SolutionSet::Union(parts)
    }
}

/// Decides a leaf whose atoms have periodic zero families.
pub fn decide_periodic(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ClosedAtom],
) -> Res<ClosedDecision> {
    let x = problem.targets[0].clone();
    if atoms.iter().any(|a| !a.families.is_empty()) {
        return decide_families(store, problem, atoms);
    }
    let mut periods: Vec<ExprId> = atoms.iter().flat_map(|a| a.periodic.iter().map(|f| f.period)).collect();
    for a in atoms {
        periods.extend(kernel_periods(store, a.f, &x)?);
    }
    let Some(period) = common_period(store, &periods)? else {
        return fail(CERTIFIED_NUMERICS, "incommensurable periods");
    };
    // Each atom: trig-free, periodic, or a product of such factors.
    for a in atoms {
        // = and ≠ depend on the zero set only (periodic by construction); inequalities need a periodic sign.
        if a.op == Op::Eq || a.op == Op::Ne || !has_trig(store, a.f, &x)? || periodic_in(store, a.f, &x, period)? {
            continue;
        }
        let factors = match store.node(a.f) {
            Node::Mul(args) => args.clone(),
            _ => vec![a.f],
        };
        for f in factors {
            if has_trig(store, f, &x)? && !periodic_in(store, f, &x, period)? {
                return fail(
                    COMPOSITION,
                    "an atom mixing periodic and non-periodic parts other than as factors",
                );
            }
        }
    }
    let mut finite: InsertionMap<ExprId, ()> = InsertionMap::new();
    for a in atoms {
        if let Some(z) = &a.zeros {
            for p in z.keys() {
                finite.insert(*p, ());
            }
        }
        for i in &a.intervals {
            if let Some(lo) = i.lo {
                finite.insert(lo, ());
            }
            if let Some(hi) = i.hi {
                finite.insert(hi, ());
            }
        }
    }
    let finite: Vec<ExprId> = finite.keys().copied().collect();
    let big_f = sorted_distinct(store, &finite)?;
    let two = store.integer(2)?;
    let pv = point_value(store, period)?;
    let all: Vec<usize> = (0..atoms.len()).collect();
    if big_f.is_empty() {
        // One window [−P/2, P/2] of the pattern.
        let half_p = store.div(period, two)?;
        let lo = store.neg(half_p)?;
        let mut pts = vec![lo, half_p];
        for a in atoms {
            for f in &a.periodic {
                for r in residues_of(f) {
                    pts.extend(lifted(store, r, f.period, lo, half_p)?);
                }
            }
        }
        let points = sorted_distinct(store, &pts)?;
        let pieces = pieces_of(store, &points)?;
        let mut truth = Vec::with_capacity(pieces.len());
        for p in &pieces {
            truth.push(truth_at(store, atoms, &all, &x, position_of(p), None)?);
        }
        if truth.iter().all(|t| *t) {
            return Ok(ClosedDecision::Set(SolutionSet::Intervals {
                variables: vec![x],
                intervals: vec![full_line()],
            }));
        }
        // The last piece (the point P/2) repeats the first (−P/2).
        let components: Vec<Interval> = runs(store, &pieces, &truth, 0, pieces.len() as isize - 2)?
            .into_iter()
            .map(|(i, _)| i)
            .collect();
        if components.is_empty() {
            return Ok(ClosedDecision::Empty);
        }
        return Ok(ClosedDecision::Set(periodic_set(&x, &pv, components, full_line())));
    }
    let two_p = store.mul(&[two, period])?;
    let big_l = store.sub(big_f[0], two_p)?;
    let two_p = store.mul(&[two, period])?;
    let big_u = store.add(&[*big_f.last().expect("nonempty"), two_p])?;
    let mut pts = vec![big_l, big_u];
    pts.extend(big_f.iter().copied());
    for a in atoms {
        for f in &a.periodic {
            for r in residues_of(f) {
                pts.extend(lifted(store, r, f.period, big_l, big_u)?);
            }
        }
    }
    let points = sorted_distinct(store, &pts)?;
    let pieces = pieces_of(store, &points)?;
    let mut truth = Vec::with_capacity(pieces.len());
    for p in &pieces {
        truth.push(truth_at(store, atoms, &all, &x, position_of(p), None)?);
    }
    // Pattern truth: the same position translated by whole periods beyond F (right) or before it (left).
    let translated = |store: &mut ExpressionStore, p: &Piece, side: i8| -> Res<ExprId> {
        let pos = position_of(p);
        let edge = if side > 0 {
            *big_f.last().expect("nonempty")
        } else {
            big_f[0]
        };
        let d = store.sub(edge, pos)?;
        let q = store.div(d, period)?;
        let (n, integer) = floor_exact(store, q)?;
        let k = if side > 0 {
            n + BigInt::ONE
        } else {
            n - if integer { BigInt::ONE } else { BigInt::ZERO }
        };
        if (side > 0 && !k.is_positive()) || (side < 0 && !k.is_negative()) {
            return Ok(pos);
        }
        let ki = store.integer(k)?;
        let m = store.mul(&[ki, period])?;
        store.add(&[pos, m])
    };
    let mut right = Vec::with_capacity(pieces.len());
    for p in &pieces {
        let t = translated(store, p, 1)?;
        right.push(truth_at(store, atoms, &all, &x, t, None)?);
    }
    let mut left = Vec::with_capacity(pieces.len());
    for p in &pieces {
        let t = translated(store, p, -1)?;
        left.push(truth_at(store, atoms, &all, &x, t, None)?);
    }
    let n = pieces.len();
    let mut j_r = n;
    while j_r > 0 && truth[j_r - 1] == right[j_r - 1] {
        j_r -= 1;
    }
    let mut j_l: isize = -1;
    while j_l + 1 < n as isize && truth[(j_l + 1) as usize] == left[(j_l + 1) as usize] {
        j_l += 1;
    }
    let mut parts: Vec<SolutionSet> = Vec::new();
    // Both tails follow one pattern and the set contains all of it: the periodic set plus bounded extras.
    if right.iter().any(|t| *t) && (0..n).all(|i| right[i] == left[i] && (!right[i] || truth[i])) {
        if right.iter().all(|t| *t) {
            return Ok(ClosedDecision::Set(SolutionSet::Intervals {
                variables: vec![x],
                intervals: vec![full_line()],
            }));
        }
        let mut start = 1;
        while !(right[start] && !right[start - 1]) {
            start += 1;
        }
        let components = pattern_components(store, &pieces, &right, start, period)?;
        parts.push(periodic_set(&x, &pv, components, full_line()));
        let extra: Vec<bool> = (0..n).map(|i| truth[i] && !right[i]).collect();
        let extras = runs(store, &pieces, &extra, 0, n as isize - 1)?;
        if let Some(s) = finite_or_intervals(&x, extras) {
            parts.push(s);
        }
        return Ok(ClosedDecision::Set(one_or_union(parts)));
    }
    let (mut middle_from, mut middle_to): (isize, isize) = (0, n as isize - 1);
    // Right tail: the first whole pattern component starting at or after jR.
    if right.iter().any(|t| *t) {
        if right.iter().all(|t| *t) {
            let mut start = n - 1;
            while start > 0 && truth[start - 1] {
                start -= 1;
            }
            let a = pieces[start];
            let lo = endpoint(store, start_of(&a))?;
            parts.push(SolutionSet::Intervals {
                variables: vec![x.clone()],
                intervals: vec![Interval {
                    lo,
                    lo_closed: matches!(a, Piece::Point(_)),
                    hi: Endpoint::Infinity(1),
                    hi_closed: false,
                }],
            });
            middle_to = start as isize - 1;
        } else {
            let mut i = j_r.max(1);
            while i < n && !(truth[i] && !truth[i - 1] && !right[i - 1]) {
                i += 1;
            }
            if i >= n {
                return fail(owners::PERIODIC, "no whole pattern component in the decided region");
            }
            let a = pieces[i];
            let components = pattern_components(store, &pieces, &truth, i, period)?;
            let lo = endpoint(store, start_of(&a))?;
            parts.push(periodic_set(
                &x,
                &pv,
                components,
                Interval {
                    lo,
                    lo_closed: matches!(a, Piece::Point(_)),
                    hi: Endpoint::Infinity(1),
                    hi_closed: false,
                },
            ));
            middle_to = i as isize - 1;
        }
    }
    if left.iter().any(|t| *t) {
        if left.iter().all(|t| *t) {
            let mut end = 0;
            while end + 1 < n && truth[end + 1] {
                end += 1;
            }
            let b = pieces[end];
            let hi = endpoint(store, end_of(&b))?;
            parts.push(SolutionSet::Intervals {
                variables: vec![x.clone()],
                intervals: vec![Interval {
                    lo: Endpoint::Infinity(-1),
                    lo_closed: false,
                    hi,
                    hi_closed: matches!(b, Piece::Point(_)),
                }],
            });
            middle_from = end as isize + 1;
        } else {
            let mut i = j_l.min(middle_to - 1).min(n as isize - 2);
            while i >= 0 && !(truth[i as usize] && !truth[(i + 1) as usize] && !left[(i + 1) as usize]) {
                i -= 1;
            }
            if i < 0 {
                return fail(owners::PERIODIC, "no whole pattern component in the decided region");
            }
            let b = pieces[i as usize];
            let end_at = end_of(&b);
            // The component ending at piece i, and the pattern period before it.
            let mut start = i as usize;
            while start > 0 && truth[start - 1] {
                start -= 1;
            }
            let start_at = start_of(&pieces[start]);
            let before = store.sub(start_at, period)?;
            let mut first_period: isize = -1;
            for (j, p) in pieces.iter().enumerate() {
                if real_compare(store, position_of(p), before)? >= 0 {
                    first_period = j as isize;
                    break;
                }
            }
            let components = pattern_components(store, &pieces, &left, first_period.max(0) as usize, period)?;
            let hi = endpoint(store, end_at)?;
            parts.push(periodic_set(
                &x,
                &pv,
                components,
                Interval {
                    lo: Endpoint::Infinity(-1),
                    lo_closed: false,
                    hi,
                    hi_closed: matches!(b, Piece::Point(_)),
                },
            ));
            middle_from = i + 1;
        }
    }
    let middle = runs(store, &pieces, &truth, middle_from, middle_to)?;
    if let Some(s) = finite_or_intervals(&x, middle) {
        parts.push(s);
    }
    if parts.is_empty() {
        return Ok(ClosedDecision::Empty);
    }
    Ok(ClosedDecision::Set(one_or_union(parts)))
}

// ---- families in integer parameters ----

fn renamed(store: &mut ExpressionStore, fam: &FamilyZeros) -> Res<(ExprId, Vec<String>, Vec<Condition>)> {
    let names: Vec<String> = (0..fam.params.len())
        .map(|i| {
            if fam.params.len() == 1 {
                "k".to_string()
            } else {
                format!("k{}", i + 1)
            }
        })
        .collect();
    let mut map = BTreeMap::new();
    for (i, p) in fam.params.iter().enumerate() {
        map.insert(p.name.clone(), store.symbol(&names[i])?);
    }
    let mut constraints = Vec::new();
    for (i, p) in fam.params.iter().enumerate() {
        let k = store.symbol(&names[i])?;
        if let Some(from) = &p.from {
            let f = store.integer(from.clone())?;
            constraints.push(Condition::unary(ConditionKind::Nonnegative, store.sub(k, f)?));
        }
        if let Some(to) = &p.to {
            let t = store.integer(to.clone())?;
            constraints.push(Condition::unary(ConditionKind::Nonnegative, store.sub(t, k)?));
        }
    }
    Ok((store.substitute(fam.value, &map)?, names, constraints))
}

fn decide_families(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ClosedAtom],
) -> Res<ClosedDecision> {
    let x = problem.targets[0].clone();
    if atoms.iter().any(|a| !a.periodic.is_empty()) {
        return fail(
            COMPOSITION,
            "families in integer parameters together with periodic families",
        );
    }
    let family_atoms: Vec<usize> = (0..atoms.len()).filter(|&i| !atoms[i].families.is_empty()).collect();
    if family_atoms.len() > 1 || atoms[family_atoms[0]].op != Op::Eq {
        return fail(COMPOSITION, "families in integer parameters outside a single equation");
    }
    let fam_atom = family_atoms[0];
    let all: Vec<usize> = (0..atoms.len()).collect();
    let others: Vec<usize> = (0..atoms.len()).filter(|&i| i != fam_atom).collect();
    let mut finite: InsertionMap<ExprId, ()> = InsertionMap::new();
    for a in atoms {
        if let Some(z) = &a.zeros {
            for p in z.keys() {
                finite.insert(*p, ());
            }
        }
        for i in &a.intervals {
            if let Some(lo) = i.lo {
                finite.insert(lo, ());
            }
            if let Some(hi) = i.hi {
                finite.insert(hi, ());
            }
        }
    }
    let finite: Vec<ExprId> = finite.keys().copied().collect();
    let big_f = sorted_distinct(store, &finite)?;
    let mut points_out: Vec<ExprId> = Vec::new();
    let mut sets: Vec<SolutionSet> = Vec::new();
    // Pieces of the real line by F: (−∞, F₀), F₀, (F₀, F₁), …, (Fₙ, ∞).
    struct Bound {
        lo: Option<ExprId>,
        hi: Option<ExprId>,
        at: Option<ExprId>,
    }
    let mut bounds = Vec::new();
    if big_f.is_empty() {
        bounds.push(Bound {
            lo: None,
            hi: None,
            at: None,
        });
    }
    for (i, &c) in big_f.iter().enumerate() {
        if i == 0 {
            bounds.push(Bound {
                lo: None,
                hi: Some(c),
                at: None,
            });
        }
        bounds.push(Bound {
            lo: None,
            hi: None,
            at: Some(c),
        });
        bounds.push(Bound {
            lo: Some(c),
            hi: big_f.get(i + 1).copied(),
            at: None,
        });
    }
    let fam = &atoms[fam_atom];
    for b in &bounds {
        store.ctx.tick(1)?;
        if let Some(at) = b.at {
            // A critical point may itself be a family member: then the family equation holds there.
            let mut member = false;
            for f in &fam.families {
                if f.params.len() != 1 {
                    return fail(
                        COMPOSITION,
                        "a family in several integer parameters under further conditions",
                    );
                }
                match restrict_param(store, f.value, &f.params[0], &[(Op::Eq, at)])? {
                    Err(r) => return Ok(ClosedDecision::Refused(r)),
                    Ok(r) => {
                        if !r.is_empty() {
                            member = true;
                        }
                    }
                }
            }
            if truth_at(store, atoms, &all, &x, at, member.then_some(fam_atom))? {
                points_out.push(at);
            }
            continue;
        }
        let sample = sample_between(store, b.lo, b.hi)?;
        if !truth_at(store, atoms, &others, &x, sample, None)? {
            continue;
        }
        for f in &fam.families {
            if f.params.len() != 1 {
                if big_f.is_empty() {
                    let (value, names, constraints) = renamed(store, f)?;
                    sets.push(SolutionSet::Periodic {
                        variables: vec![x.clone()],
                        values: vec![value],
                        integer_parameters: names,
                        constraints,
                    });
                    continue;
                }
                return fail(
                    COMPOSITION,
                    "a family in several integer parameters under further conditions",
                );
            }
            let mut conditions = Vec::new();
            if let Some(lo) = b.lo {
                conditions.push((Op::Gt, lo));
            }
            if let Some(hi) = b.hi {
                conditions.push((Op::Lt, hi));
            }
            let ranges = if conditions.is_empty() {
                vec![super::families::IntegerRange {
                    from: f.params[0].from.clone(),
                    to: f.params[0].to.clone(),
                }]
            } else {
                match restrict_param(store, f.value, &f.params[0], &conditions)? {
                    Err(r) => return Ok(ClosedDecision::Refused(r)),
                    Ok(r) => r,
                }
            };
            for r in ranges {
                if let (Some(from), Some(to)) = (&r.from, &r.to) {
                    let mut k = from.clone();
                    while &k <= to {
                        store.ctx.tick(1)?;
                        let ki = store.integer(k.clone())?;
                        points_out.push(store.substitute(f.value, &BTreeMap::from([(f.params[0].name.clone(), ki)]))?);
                        k = &k + &BigInt::ONE;
                    }
                    continue;
                }
                let named = renamed(
                    store,
                    &FamilyZeros {
                        value: f.value,
                        params: vec![Param {
                            name: f.params[0].name.clone(),
                            from: r.from.clone(),
                            to: r.to.clone(),
                        }],
                    },
                )?;
                sets.push(SolutionSet::Periodic {
                    variables: vec![x.clone()],
                    values: vec![named.0],
                    integer_parameters: named.1,
                    constraints: named.2,
                });
            }
        }
    }
    if !points_out.is_empty() {
        let sorted = sorted_distinct(store, &points_out)?;
        let mut points = Vec::with_capacity(sorted.len());
        for p in sorted {
            points.push(vec![point_value(store, p)?]);
        }
        sets.push(SolutionSet::Finite {
            variables: vec![x],
            points,
        });
    }
    if sets.is_empty() {
        return Ok(ClosedDecision::Empty);
    }
    Ok(ClosedDecision::Set(one_or_union(sets)))
}
