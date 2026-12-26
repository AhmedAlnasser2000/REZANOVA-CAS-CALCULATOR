// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A problem's constants as letters, and what is known of those letters (W3a task 4, `beside_constants.rs`).
//!
//! Each constant is one letter (`constant_form`), and constants that are powers of one base share a letter: with e and
//! e² the letter stands for e, with π and √π for √π. Otherwise two letters with a hidden equation between them would
//! be taken for independent ones, and nothing could be proven around the constants.

use std::collections::BTreeMap;

use crate::core::algebra::integer::{igcd, imul};
use crate::core::algebra::rational::{Rational, r_divide, rational};
use crate::core::algebraic::root_of::RootOf;
use crate::core::decision::radical_forms::form_matches;
use crate::core::execution::Res;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node, children_of};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Relation, RelationProblem, with_changes,
};
use crate::core::representation::solution_set::{
    Case, Endpoint, Interval, PeriodicSet, PointValue, RegionCell, RootValue, SolutionSet,
};

use super::constants::{constant_form, is_atom};

/// A problem with its constants as letters, and the constant each letter stands for.
pub(super) struct General {
    pub problem: RelationProblem,
    pub back: BTreeMap<String, ExprId>,
}

/// The problem with its constants as letters, when it is real, has an unknown and holds real constants beside letters.
pub(super) fn general(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<General>> {
    if problem.domain != Domain::Real
        || problem.targets.is_empty()
        || problem.parameters.is_empty()
        || !problem.formulas.is_empty()
        || !problem.generators.is_empty()
        || !problem.constraints.is_empty()
    {
        return Ok(None);
    }
    let form = constant_form(store, problem)?;
    if form.back.is_empty() {
        return Ok(None);
    }
    for &atom in form.back.values() {
        if !matches!(enclose(store, atom, 8)?, Enclosed::Bounds(_)) {
            return Ok(None);
        }
    }
    Ok(Some(one_letter_a_base(store, form.problem, form.back)?))
}

/// A number as a power of its base: e² is exp(1)², √π is π^(1/2), and any other constant is itself to the power 1.
/// `None` for what is not a constant.
fn power_of(store: &mut ExpressionStore, n: ExprId) -> Res<Option<(ExprId, Rational)>> {
    let read = match store.node(n) {
        Node::Apply { func: Func::Exp, arg } => store.number_value(*arg).cloned().map(|q| (None, q)),
        Node::Pow { base, exponent } => store.number_value(*exponent).cloned().map(|q| (Some(*base), q)),
        _ => None,
    };
    let one = store.integer(1)?;
    Ok(match read {
        Some((None, q)) if !q.num.is_zero() => Some((store.exp(one)?, q)),
        Some((Some(base), q)) if store.free_symbols(&[base])?.is_empty() => Some((base, q)),
        _ if is_atom(store, n)? => store.number_value(one).cloned().map(|q| (n, q)),
        _ => None,
    })
}

/// Transcendental constants that are powers of one base, as powers of one letter. An algebraic constant keeps its own:
/// it is pinned at its value, and with it every equation it is in.
fn one_letter_a_base(
    store: &mut ExpressionStore,
    problem: RelationProblem,
    mut back: BTreeMap<String, ExprId>,
) -> Res<General> {
    let mut bases: Vec<(ExprId, Vec<(String, Rational)>)> = Vec::new();
    for (name, &atom) in &back {
        if matches!(
            evaluate_exact(store, atom, EvaluationDomain::Real)?,
            Evaluation::Exact(_)
        ) {
            continue;
        }
        let Some((base, power)) = power_of(store, atom)? else {
            continue;
        };
        match bases.iter_mut().find(|(b, _)| *b == base) {
            Some((_, list)) => list.push((name.clone(), power)),
            None => bases.push((base, vec![(name.clone(), power)])),
        }
    }
    let mut by = BTreeMap::new();
    for (base, list) in bases.into_iter().filter(|(_, list)| list.len() > 1) {
        // The greatest power that divides them all.
        let mut unit = list[0].1.clone();
        for (_, q) in &list[1..] {
            let (l, r) = (
                imul(&mut store.ctx, &unit.num, &q.den)?,
                imul(&mut store.ctx, &q.num, &unit.den)?,
            );
            let (num, den) = (igcd(&mut store.ctx, &l, &r)?, imul(&mut store.ctx, &unit.den, &q.den)?);
            unit = rational(&mut store.ctx, num, den)?;
        }
        let name = list[0].0.clone();
        let letter = store.symbol(&name)?;
        for (other, q) in list {
            let times = r_divide(&mut store.ctx, &q, &unit)?;
            let times = store.number(times)?;
            back.remove(&other);
            by.insert(other, store.pow(letter, times)?);
        }
        let unit = store.number(unit)?;
        back.insert(name, store.pow(base, unit)?);
    }
    if by.is_empty() {
        return Ok(General { problem, back });
    }
    let mut relations = Vec::with_capacity(problem.relations.len());
    for r in &problem.relations {
        relations.push(Relation {
            op: r.op,
            lhs: store.substitute(r.lhs, &by)?,
            rhs: store.substitute(r.rhs, &by)?,
        });
    }
    let mut conditions = Vec::with_capacity(problem.conditions.len());
    for c in &problem.conditions {
        conditions.push(map_condition(store, c, &mut |s, e| s.substitute(e, &by))?);
    }
    let problem = with_changes(store, &problem, |input| {
        input.relations = relations;
        input.conditions = conditions;
    })?;
    Ok(General { problem, back })
}

/// The letters of the constants, for reading an answer back: a power of a constant's base is a power of its letter.
pub(super) struct Letters {
    /// Base, the power of it that the letter stands for, the letter.
    known: Vec<(ExprId, Rational, ExprId)>,
    /// Names already used.
    used: Vec<String>,
}

impl Letters {
    pub fn of(store: &mut ExpressionStore, g: &General) -> Res<Letters> {
        let mut out = Letters {
            known: Vec::with_capacity(g.back.len()),
            used: g.problem.targets.iter().chain(&g.problem.parameters).cloned().collect(),
        };
        for (name, &constant) in &g.back {
            out.used.push(name.clone());
            let letter = store.symbol(name)?;
            if let Some((base, unit)) = power_of(store, constant)? {
                out.known.push((base, unit, letter));
            }
        }
        Ok(out)
    }

    /// `e` with its constants as letters. An algebraic number that the problem does not hold (√6 in the answer to a
    /// problem with √2 and √3) becomes a letter of its own, kept in `back`.
    pub fn read(&mut self, store: &mut ExpressionStore, e: ExprId, back: &mut BTreeMap<String, ExprId>) -> Res<ExprId> {
        let mut by = BTreeMap::new();
        let mut open = vec![e];
        while let Some(n) = open.pop() {
            store.ctx.tick(1)?;
            if by.contains_key(&n) {
                continue;
            }
            match self.letter(store, n, back)? {
                Some(letter) => {
                    by.insert(n, letter);
                }
                None => open.extend(children_of(store.node(n))),
            }
        }
        store.replace(e, &by)
    }

    /// The letter's power that the number `n` is.
    fn letter(
        &mut self,
        store: &mut ExpressionStore,
        n: ExprId,
        back: &mut BTreeMap<String, ExprId>,
    ) -> Res<Option<ExprId>> {
        let Some((base, q)) = power_of(store, n)? else {
            return Ok(None);
        };
        if let Some((_, unit, letter)) = self.known.iter().find(|(b, _, _)| *b == base).cloned() {
            let times = r_divide(&mut store.ctx, &q, &unit)?;
            let times = store.number(times)?;
            return Ok(Some(store.pow(letter, times)?));
        }
        if !is_atom(store, n)?
            || !matches!(
                evaluate_exact(store, n, EvaluationDomain::Real)?,
                Evaluation::Exact(ExactValue::Algebraic(RootOf::Real(_)))
            )
        {
            return Ok(None);
        }
        let mut k = self.used.len() + 1;
        while self.used.contains(&format!("c{k}")) {
            k += 1;
        }
        let name = format!("c{k}");
        let letter = store.symbol(&name)?;
        self.used.push(name.clone());
        self.known.push((base, q, letter));
        back.insert(name, n);
        Ok(Some(letter))
    }
}

/// What holds for the constants' letters: an algebraic constant's minimal polynomial and isolating interval, a
/// rational one's value, rational ends `bits` bits apart around a transcendental one. `None` for a constant none of
/// these holds.
pub(super) fn pins(
    store: &mut ExpressionStore,
    back: &BTreeMap<String, ExprId>,
    bits: u64,
) -> Res<Option<Vec<Condition>>> {
    let mut extra = Vec::new();
    for (name, &atom) in back {
        let letter = store.symbol(name)?;
        let (lo, hi) = match evaluate_exact(store, atom, EvaluationDomain::Real)? {
            Evaluation::Exact(ExactValue::Rational(q)) => {
                let v = store.number(q)?;
                extra.push(Condition::binary(ConditionKind::Equal, letter, v));
                continue;
            }
            Evaluation::Exact(ExactValue::Algebraic(RootOf::Real(r))) => {
                let mut terms = Vec::with_capacity(r.poly.len());
                for (i, c) in r.poly.iter().enumerate() {
                    let coefficient = store.integer(c.clone())?;
                    // No letter⁰, which has no value where the letter is 0.
                    terms.push(match i {
                        0 => coefficient,
                        1 => store.mul(&[coefficient, letter])?,
                        _ => {
                            let degree = store.integer(i as i64)?;
                            let power = store.pow(letter, degree)?;
                            store.mul(&[coefficient, power])?
                        }
                    });
                }
                let minimal = store.add(&terms)?;
                let zero = store.integer(0)?;
                extra.push(Condition::binary(ConditionKind::Equal, minimal, zero));
                (r.lo, r.hi)
            }
            Evaluation::NotExact(NotExactReason::Transcendental, _) => match enclose(store, atom, bits)? {
                Enclosed::Bounds(b) => (b.lo, b.hi),
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let lo = store.number(lo)?;
        let hi = store.number(hi)?;
        let above = store.sub(letter, lo)?;
        let below = store.sub(hi, letter)?;
        extra.push(Condition::unary(ConditionKind::Positive, above));
        extra.push(Condition::unary(ConditionKind::Positive, below));
    }
    Ok(Some(extra))
}

/// A transform of every expression of a set.
pub(super) type MapExpr<'a> = dyn FnMut(&mut ExpressionStore, ExprId) -> Res<ExprId> + 'a;

pub(super) fn map_condition(store: &mut ExpressionStore, c: &Condition, f: &mut MapExpr) -> Res<Condition> {
    let expr = f(store, c.expr)?;
    let other = match c.other {
        Some(o) => Some(f(store, o)?),
        None => None,
    };
    Ok(Condition {
        kind: c.kind,
        expr,
        other,
    })
}

fn map_value(store: &mut ExpressionStore, v: &PointValue, f: &mut MapExpr) -> Res<PointValue> {
    Ok(match v {
        PointValue::Expression(e) => PointValue::Expression(f(store, *e)?),
        PointValue::Root(r) => PointValue::Root(Box::new(RootValue {
            poly: f(store, r.poly)?,
            ..(**r).clone()
        })),
        // An algebraic number by its closed form, once that is shown to be the number: a form beside another number
        // is not read, so a wrong number does not pass for its form.
        PointValue::Algebraic { root, form: Some(e) } if form_matches(store, *e, root)? => {
            PointValue::Expression(f(store, *e)?)
        }
        other => other.clone(),
    })
}

fn map_points(store: &mut ExpressionStore, points: &[Vec<PointValue>], f: &mut MapExpr) -> Res<Vec<Vec<PointValue>>> {
    let mut out = Vec::with_capacity(points.len());
    for p in points {
        let mut q = Vec::with_capacity(p.len());
        for v in p {
            q.push(map_value(store, v, f)?);
        }
        out.push(q);
    }
    Ok(out)
}

fn map_end(store: &mut ExpressionStore, e: &Endpoint, f: &mut MapExpr) -> Res<Endpoint> {
    Ok(match e {
        Endpoint::Value(v) => Endpoint::Value(map_value(store, v, f)?),
        other => other.clone(),
    })
}

fn map_interval(store: &mut ExpressionStore, i: &Interval, f: &mut MapExpr) -> Res<Interval> {
    Ok(Interval {
        lo: map_end(store, &i.lo, f)?,
        hi: map_end(store, &i.hi, f)?,
        ..i.clone()
    })
}

fn map_cells(store: &mut ExpressionStore, cells: &[RegionCell], f: &mut MapExpr) -> Res<Vec<RegionCell>> {
    let mut out = Vec::with_capacity(cells.len());
    for c in cells {
        out.push(RegionCell {
            lo: map_end(store, &c.lo, f)?,
            hi: map_end(store, &c.hi, f)?,
            children: match &c.children {
                Some(children) => Some(map_cells(store, children, f)?),
                None => None,
            },
            ..c.clone()
        });
    }
    Ok(out)
}

/// `set` with `f` applied to each of its expressions; `None` for a kind of set this does not carry.
pub(super) fn map_exprs(store: &mut ExpressionStore, set: &SolutionSet, f: &mut MapExpr) -> Res<Option<SolutionSet>> {
    Ok(Some(match set {
        SolutionSet::Finite { variables, points } => SolutionSet::Finite {
            variables: variables.clone(),
            points: map_points(store, points, f)?,
        },
        SolutionSet::Cofinite { variables, except } => SolutionSet::Cofinite {
            variables: variables.clone(),
            except: map_points(store, except, f)?,
        },
        SolutionSet::Intervals { variables, intervals } => {
            let mut out = Vec::with_capacity(intervals.len());
            for i in intervals {
                out.push(map_interval(store, i, f)?);
            }
            SolutionSet::Intervals {
                variables: variables.clone(),
                intervals: out,
            }
        }
        SolutionSet::Union(sets) => {
            let mut out = Vec::with_capacity(sets.len());
            for s in sets {
                let Some(m) = map_exprs(store, s, f)? else {
                    return Ok(None);
                };
                out.push(m);
            }
            SolutionSet::Union(out)
        }
        SolutionSet::CaseTree(cases) => {
            let mut out = Vec::with_capacity(cases.len());
            for case in cases {
                let mut conditions = Vec::with_capacity(case.conditions.len());
                for c in &case.conditions {
                    conditions.push(map_condition(store, c, f)?);
                }
                let Some(inner) = map_exprs(store, &case.set, f)? else {
                    return Ok(None);
                };
                out.push(Case { conditions, set: inner });
            }
            SolutionSet::CaseTree(out)
        }
        SolutionSet::RootSet { variables, poly } => SolutionSet::RootSet {
            variables: variables.clone(),
            poly: f(store, *poly)?,
        },
        SolutionSet::Parametric {
            variables,
            values,
            free_parameters,
            constraints,
        } => {
            let mut vs = Vec::with_capacity(values.len());
            for &v in values {
                vs.push(f(store, v)?);
            }
            let mut cs = Vec::with_capacity(constraints.len());
            for c in constraints {
                cs.push(map_condition(store, c, f)?);
            }
            SolutionSet::Parametric {
                variables: variables.clone(),
                values: vs,
                free_parameters: free_parameters.clone(),
                constraints: cs,
            }
        }
        SolutionSet::PeriodicSet(p) => {
            let mut components = Vec::with_capacity(p.components.len());
            for i in &p.components {
                components.push(map_interval(store, i, f)?);
            }
            SolutionSet::PeriodicSet(Box::new(PeriodicSet {
                variables: p.variables.clone(),
                period: map_value(store, &p.period, f)?,
                components,
                range: map_interval(store, &p.range, f)?,
            }))
        }
        SolutionSet::Cylindrical { variables, cells } => SolutionSet::Cylindrical {
            variables: variables.clone(),
            cells: map_cells(store, cells, f)?,
        },
        SolutionSet::Truth(t) => SolutionSet::Truth(*t),
        _ => return Ok(None),
    }))
}
