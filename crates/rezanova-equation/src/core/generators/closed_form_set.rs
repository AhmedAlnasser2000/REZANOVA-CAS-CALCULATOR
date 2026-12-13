// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact one-dimensional decision with closed-form critical points (port of `generators/closed-form-set.ts`).
//!
//! Every relation and condition is an atom F op 0 whose complete real zero set is known in closed form
//! (`zeros_of`): finitely many points and intervals. Sorted, those points and interval endpoints split ℝ into pieces
//! on which every atom has constant sign. Each atom is evaluated at one rational sample per open piece and at each
//! critical point: zero by membership in its own zero set, otherwise nonzero — which is what makes certified
//! refinement terminate (an identically zero piece is never refined). Conditions come first, innermost first, so an
//! atom is never evaluated outside its natural domain.

use std::collections::BTreeMap;

use crate::core::decision::radical_forms::attach_form;
use crate::core::decision::rational_form::Refusal;
use crate::core::decision::real_set::assemble_values;
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::js_sort::js_sort_by;
use crate::core::numeric::isolated::range_bound;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::{START_BITS, real_compare, real_sign};
use crate::core::representation::relation::{ConditionKind, Op, RelationProblem};
use crate::core::representation::solution_set::{PointValue, SolutionSet};

use super::inversion::{Fresh, ZeroInterval, ZeroResult, zeros_of};
use super::samples::sample_between;
use crate::core::composition::families::decide_interval_families;
use crate::core::composition::zeros::SearchBox;
use crate::core::periodic::decide::decide_periodic;
use crate::core::periodic::families::{FamilyZeros, PeriodicZeros, in_families};
use crate::core::periodic::inversion::COMPOSITION;

/// An atom F op 0 with its complete zero set.
#[derive(Clone, Debug)]
pub struct ClosedAtom {
    /// F.
    pub f: ExprId,
    /// The operator.
    pub op: Op,
    /// Zero points, closed interval endpoints included; None when F vanishes wherever defined.
    pub zeros: Option<InsertionMap<ExprId, ()>>,
    /// Zero intervals.
    pub intervals: Vec<ZeroInterval>,
    /// Affine zero families r + P·ℤ (slice 4).
    pub periodic: Vec<PeriodicZeros>,
    /// Zero families in integer parameters (slice 4).
    pub families: Vec<FamilyZeros>,
}

impl ClosedAtom {
    /// Whether p is one of the atom's zero points (or the atom vanishes everywhere).
    pub fn zero_at(&self, p: ExprId) -> bool {
        match &self.zeros {
            None => true,
            Some(z) => z.contains_key(&p),
        }
    }
}

/// The decision of a closed-form leaf.
#[derive(Clone, Debug)]
pub enum ClosedDecision {
    /// Its set.
    Set(SolutionSet),
    /// No solution.
    Empty,
    /// Not decided here.
    Refused(Refusal),
}

/// The operator of a condition as an atom.
pub fn condition_operator(kind: ConditionKind) -> Op {
    match kind {
        ConditionKind::Nonzero | ConditionKind::NotEqual => Op::Ne,
        ConditionKind::Positive => Op::Gt,
        ConditionKind::Nonnegative => Op::Ge,
        ConditionKind::Equal | ConditionKind::InDomain => Op::Eq,
    }
}

/// Whether `op` holds for a value of sign `sign`.
pub fn holds(op: Op, sign: i8) -> bool {
    match op {
        Op::Eq => sign == 0,
        Op::Ne => sign != 0,
        Op::Lt => sign < 0,
        Op::Le => sign <= 0,
        Op::Gt => sign > 0,
        Op::Ge => sign >= 0,
    }
}

/// Atoms of a leaf, conditions first (by height), each with its complete zero set; or a refusal.
pub fn closed_atoms(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Result<Vec<ClosedAtom>, Refusal>> {
    let x = problem.targets[0].clone();
    let mut conditions = Vec::new();
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let f = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        conditions.push((f, condition_operator(c.kind)));
    }
    js_sort_by(&mut conditions, |a, b| Ok(store.height(a.0).cmp(&store.height(b.0))))?;
    let mut raw = conditions;
    for r in &problem.relations {
        raw.push((store.sub(r.lhs, r.rhs)?, r.op));
    }
    // Range rows (x ≤ c, c < x with constant c) bound the search for roots without closed forms; the answer is
    // intersected with them anyway, so roots outside never matter.
    let mut search = SearchBox::default();
    for r in &problem.relations {
        let b = range_bound(store, r.lhs, r.rhs, r.op, &x)?;
        if let Some((1, at)) = b
            && match search.hi {
                None => true,
                Some(h) => real_compare(store, at, h)? < 0,
            }
        {
            search.hi = Some(at);
        }
        if let Some((-1, at)) = b
            && match search.lo {
                None => true,
                Some(l) => real_compare(store, at, l)? > 0,
            }
        {
            search.lo = Some(at);
        }
    }
    let mut atoms = Vec::with_capacity(raw.len());
    for (f, op) in raw {
        match zeros_of(store, f, &x, &mut Fresh::new(), &search)? {
            ZeroResult::Refused(r) => return Ok(Err(r)),
            ZeroResult::All => atoms.push(ClosedAtom {
                f,
                op,
                zeros: None,
                intervals: Vec::new(),
                periodic: Vec::new(),
                families: Vec::new(),
            }),
            ZeroResult::Zeros(z) => {
                let mut zeros: InsertionMap<ExprId, ()> = InsertionMap::new();
                for v in &z.values {
                    zeros.insert(*v, ());
                }
                for i in &z.intervals {
                    if i.lo_closed
                        && let Some(lo) = i.lo
                    {
                        zeros.insert(lo, ());
                    }
                    if i.hi_closed
                        && let Some(hi) = i.hi
                    {
                        zeros.insert(hi, ());
                    }
                }
                atoms.push(ClosedAtom {
                    f,
                    op,
                    zeros: Some(zeros),
                    intervals: z.intervals,
                    periodic: z.periodic,
                    families: z.families,
                });
            }
        }
    }
    Ok(Ok(atoms))
}

/// Whether a point lies in the open interior of a zero interval (its endpoints are compared exactly, never equal to
/// it).
fn in_interior(store: &mut ExpressionStore, i: &ZeroInterval, point: ExprId) -> Res<bool> {
    if Some(point) == i.lo || Some(point) == i.hi {
        return Ok(false);
    }
    if let Some(lo) = i.lo
        && real_compare(store, point, lo)? <= 0
    {
        return Ok(false);
    }
    match i.hi {
        None => Ok(true),
        Some(hi) => Ok(real_compare(store, point, hi)? < 0),
    }
}

fn at(store: &mut ExpressionStore, f: ExprId, x: &str, point: ExprId) -> Res<ExprId> {
    store.substitute(f, &BTreeMap::from([(x.to_string(), point)]))
}

/// Sign of an atom at a point (a closed form, or a rational sample that is no atom's isolated zero).
pub fn atom_sign(store: &mut ExpressionStore, atom: &ClosedAtom, x: &str, point: ExprId) -> Res<i8> {
    if atom.zero_at(point) {
        return Ok(0);
    }
    for i in &atom.intervals {
        if in_interior(store, i, point)? {
            return Ok(0);
        }
    }
    // Members of affine zero families (exact: (point − r)/P is an integer).
    if in_families(store, &atom.periodic, point)? {
        return Ok(0);
    }
    let e = at(store, atom.f, x, point)?;
    real_sign(store, e)
}

fn undefined_at(store: &mut ExpressionStore, e: ExprId) -> Res<bool> {
    if matches!(enclose(store, e, START_BITS * 2)?, Enclosed::Bounds(_)) {
        return Ok(false);
    }
    Ok(matches!(
        evaluate_exact(store, e, EvaluationDomain::Real)?,
        Evaluation::Undefined(_)
    ))
}

/// Whether every atom holds at a point.
pub fn all_hold(store: &mut ExpressionStore, atoms: &[ClosedAtom], x: &str, point: ExprId) -> Res<bool> {
    for a in atoms {
        // A point where an atom is exactly undefined (1/x² at 0) is outside the domain: the atom does not hold
        // there. The atom's own zeros are defined, and so is a value with a certified enclosure; only otherwise is
        // it evaluated.
        if !a.zero_at(point) {
            let e = at(store, a.f, x, point)?;
            if undefined_at(store, e)? {
                return Ok(false);
            }
        }
        if !holds(a.op, atom_sign(store, a, x, point)?) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Closed form as a solution value: exact numbers when exact (with proven radical forms), else the expression.
pub fn point_value(store: &mut ExpressionStore, id: ExprId) -> Res<PointValue> {
    match evaluate_exact(store, id, EvaluationDomain::Real)? {
        Evaluation::Exact(ExactValue::Rational(q)) => Ok(PointValue::Rational(q)),
        Evaluation::Exact(ExactValue::Algebraic(root)) => attach_form(
            store,
            &PointValue::Algebraic {
                root: Box::new(root),
                form: None,
            },
        ),
        _ => Ok(PointValue::Expression(id)),
    }
}

/// Distinct critical points in increasing order; numerically equal closed forms are merged into one representative.
fn sorted_critical(store: &mut ExpressionStore, atoms: &[ClosedAtom]) -> Res<(Vec<ExprId>, BTreeMap<ExprId, ExprId>)> {
    let mut distinct: InsertionMap<ExprId, ()> = InsertionMap::new();
    for a in atoms {
        if let Some(z) = &a.zeros {
            for p in z.keys() {
                distinct.insert(*p, ());
            }
        }
        for i in &a.intervals {
            if let Some(lo) = i.lo {
                distinct.insert(lo, ());
            }
            if let Some(hi) = i.hi {
                distinct.insert(hi, ());
            }
        }
    }
    let mut sorted: Vec<ExprId> = distinct.keys().copied().collect();
    js_sort_by(&mut sorted, |&a, &b| Ok(real_compare(store, a, b)?.cmp(&0)))?;
    let mut points: Vec<ExprId> = Vec::new();
    let mut representative = BTreeMap::new();
    for c in sorted {
        if let Some(&last) = points.last()
            && real_compare(store, last, c)? == 0
        {
            representative.insert(c, last);
            continue;
        }
        points.push(c);
        representative.insert(c, c);
    }
    Ok((points, representative))
}

/// The atom with its zero points and interval endpoints mapped to the merged representatives.
fn canonical_atom(atom: &ClosedAtom, representative: &BTreeMap<ExprId, ExprId>) -> ClosedAtom {
    let rep = |c: ExprId| representative.get(&c).copied().unwrap_or(c);
    let Some(zeros) = &atom.zeros else {
        return atom.clone();
    };
    let mut mapped = InsertionMap::new();
    for p in zeros.keys() {
        mapped.insert(rep(*p), ());
    }
    ClosedAtom {
        zeros: Some(mapped),
        intervals: atom
            .intervals
            .iter()
            .map(|i| ZeroInterval {
                lo: i.lo.map(rep),
                hi: i.hi.map(rep),
                ..*i
            })
            .collect(),
        ..atom.clone()
    }
}

/// Decides a leaf of the closed-form route.
pub fn decide_closed_form(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<ClosedDecision> {
    let x = problem.targets[0].clone();
    let atoms = match closed_atoms(store, problem)? {
        Err(refusal) => {
            // Families through a non-affine common argument the zero finder cannot invert (sin x³ ≥ 1/2), slice 5.
            if refusal.owner != COMPOSITION {
                return Ok(ClosedDecision::Refused(refusal));
            }
            return Ok(match decide_interval_families(store, problem)? {
                ClosedDecision::Refused(_) => ClosedDecision::Refused(refusal),
                families => families,
            });
        }
        Ok(atoms) => atoms,
    };
    if atoms.iter().any(|a| !a.periodic.is_empty() || !a.families.is_empty()) {
        let periodic = decide_periodic(store, problem, &atoms)?;
        // Inequalities with families that are not affine in k (slice 5): interval families through the common
        // argument.
        if !matches!(periodic, ClosedDecision::Refused(_)) || !atoms.iter().any(|a| !a.families.is_empty()) {
            return Ok(periodic);
        }
        return Ok(match decide_interval_families(store, problem)? {
            ClosedDecision::Refused(_) => periodic,
            families => families,
        });
    }
    let (critical, representative) = sorted_critical(store, &atoms)?;
    let atoms: Vec<ClosedAtom> = atoms.iter().map(|a| canonical_atom(a, &representative)).collect();
    // Pieces: open (before c₀), point c₀, open (c₀, c₁), …, point cₖ, open (after cₖ).
    let mut truth = Vec::with_capacity(2 * critical.len() + 1);
    let s = sample_between(store, None, critical.first().copied())?;
    truth.push(all_hold(store, &atoms, &x, s)?);
    for (i, &c) in critical.iter().enumerate() {
        truth.push(all_hold(store, &atoms, &x, c)?);
        let s = sample_between(store, Some(c), critical.get(i + 1).copied())?;
        truth.push(all_hold(store, &atoms, &x, s)?);
    }
    let mut values = Vec::with_capacity(critical.len());
    for &c in &critical {
        values.push(point_value(store, c)?);
    }
    let intervals = assemble_values(&values, &truth);
    if intervals.is_empty() {
        return Ok(ClosedDecision::Empty);
    }
    if intervals.iter().all(|(_, single)| *single) {
        return Ok(ClosedDecision::Set(SolutionSet::Finite {
            variables: vec![x],
            points: intervals
                .into_iter()
                .map(|(i, _)| match i.lo {
                    crate::core::representation::solution_set::Endpoint::Value(v) => vec![v],
                    _ => unreachable!("a single point"),
                })
                .collect(),
        }));
    }
    Ok(ClosedDecision::Set(SolutionSet::Intervals {
        variables: vec![x],
        intervals: intervals.into_iter().map(|(i, _)| i).collect(),
    }))
}
