// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answer in a shorter form, before it is shown (EQUATION-TIDY2, `docs/architecture/equation/tidy2-spec.md`). It runs
//! once, on the answer the solver gave and beside the assumptions. The checker checks that first answer, and
//! `parameters/same_cases.rs` proves that the shorter one says the same. Where that is not shown, or the work limit
//! here is reached, the first answer is shown.

pub mod cases;
pub mod condition;
pub mod length;
pub mod value;

use std::collections::BTreeMap;

use crate::core::execution::{Code, Res};
use crate::core::parameters::same_cases::says_the_same;
use crate::core::parameters::surd::Under;
use crate::core::parameters::verify::cases_of;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, Domain, RelationProblem};
use crate::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, Interval, PointValue, RegionCell, SolutionSet,
};
use crate::core::tidy::cases::{Beside, needed};
use crate::core::tidy::length::length;
use crate::core::tidy::value::shorter_value;

/// The work tidying one answer and proving it the same may take: 8 times the most that a recorded answer took (12 million).
const TIDY_CAP: u64 = 100_000_000;

/// A list of cases in a shorter form.
pub struct Shorter {
    /// The new cases.
    pub cases: Vec<Case>,
    /// For each old case the new one it became; `None` where it cannot hold.
    pub leads_to: Vec<Option<usize>>,
}

/// The answer to show for `outcome`: a shorter form proven to say the same beside `given`, or `outcome` itself.
pub fn shown(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    given: &[Condition],
    outcome: &EquationOutcome,
) -> Res<EquationOutcome> {
    if !matches!(outcome, EquationOutcome::Solved { .. }) {
        return Ok(outcome.clone());
    }
    let tried = store.capped(TIDY_CAP, |s| match shorter(s, problem, given, outcome) {
        // A rule that does not apply here is no failure of the answer.
        Err(e) if !matches!(e.code, Code::Resource(_)) => Ok(None),
        other => other,
    })?;
    Ok(tried.flatten().unwrap_or_else(|| outcome.clone()))
}

/// The conditions a problem needs to have a value, without those that the others and the assumptions `given` imply;
/// all of them where the work limit is reached.
pub fn conditions_used(
    store: &mut ExpressionStore,
    domain: Domain,
    given: &[Condition],
    conditions: Vec<Condition>,
) -> Res<Vec<Condition>> {
    let tried = store.capped(TIDY_CAP, |s| match needed(s, &conditions, given, domain) {
        Err(e) if !matches!(e.code, Code::Resource(_)) => Ok(None),
        other => other.map(Some),
    })?;
    Ok(tried.flatten().unwrap_or(conditions))
}

/// Cases in their shorter form beside `given`, as they are where the work limit is reached. For a route whose own
/// checker proves the answer it gives (W3a task 4).
pub fn cases_beside(
    store: &mut ExpressionStore,
    domain: Domain,
    given: &[Condition],
    cases: Vec<Case>,
) -> Res<Vec<Case>> {
    let tried = store.capped(TIDY_CAP, |s| match shorter_cases(s, domain, given, &cases) {
        Err(e) if !matches!(e.code, Code::Resource(_)) => Ok(None),
        other => other.map(|new| Some(new.cases)),
    })?;
    Ok(tried.flatten().unwrap_or(cases))
}

/// The shorter form with its proof; `None` where nothing gets shorter or the proof is not found.
fn shorter(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    given: &[Condition],
    outcome: &EquationOutcome,
) -> Res<Option<EquationOutcome>> {
    let EquationOutcome::Solved { set, proof } = outcome else {
        return Ok(None);
    };
    let domain = problem.domain;
    let before = cases_of(outcome, &problem.targets)?;
    let new = shorter_cases(store, domain, given, &before)?;
    if new.leads_to.iter().enumerate().all(|(i, k)| *k == Some(i)) && unchanged(&before, &new.cases) {
        return Ok(None);
    }
    if !says_the_same(store, domain, given, &before, &new.cases, &new.leads_to)? {
        return Ok(None);
    }
    let none = |c: &Case| matches!(&c.set, SolutionSet::Finite { points, .. } if points.is_empty());
    if new.cases.iter().all(none) {
        return Ok(Some(EquationOutcome::Empty { proof: proof.clone() }));
    }
    let next = match (set, new.cases.as_slice()) {
        // One case for all values is no list.
        (_, [only]) if only.conditions.is_empty() => only.set.clone(),
        (SolutionSet::CaseTree(_), _) => SolutionSet::CaseTree(new.cases),
        _ => return Ok(None),
    };
    // In the order the answer had: its values are the same.
    Ok(Some(EquationOutcome::Solved {
        set: next,
        proof: proof.clone(),
    }))
}

/// Whether the shorter cases are the old ones. Every expression is stored once, so equal ones have equal names.
fn unchanged(before: &[Case], after: &[Case]) -> bool {
    let written = |cases: &[Case]| format!("{cases:?}");
    written(before) == written(after)
}

/// Each case in its shorter form. Cases that become the same are one.
pub fn shorter_cases(
    store: &mut ExpressionStore,
    domain: Domain,
    given: &[Condition],
    before: &[Case],
) -> Res<Shorter> {
    let mut out = Shorter {
        cases: Vec::with_capacity(before.len()),
        leads_to: Vec::with_capacity(before.len()),
    };
    let beside = Beside { given, domain };
    for case in before {
        store.ctx.tick(1)?;
        out.leads_to.push(match beside.shorter(store, case)? {
            None => None,
            Some(new) => {
                let same = |c: &Case| unchanged(std::slice::from_ref(c), std::slice::from_ref(&new));
                Some(match out.cases.iter().position(same) {
                    Some(k) => k,
                    None => {
                        out.cases.push(new);
                        out.cases.len() - 1
                    }
                })
            }
        });
    }
    Ok(out)
}

/// A set with shorter values, `by` put into them where that is shorter.
fn shorter_set(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    domain: Domain,
    known: &[Condition],
    by: &BTreeMap<String, ExprId>,
) -> Res<SolutionSet> {
    let case = Values {
        under: Under::new(known, domain, &[]),
        by,
    };
    let mut out = set.clone();
    match &mut out {
        SolutionSet::Finite { points, .. } | SolutionSet::Cofinite { except: points, .. } => {
            for v in points.iter_mut().flatten() {
                value(store, v, &case)?;
            }
        }
        SolutionSet::Intervals { intervals, .. } => {
            for i in intervals {
                interval(store, i, &case)?;
            }
        }
        SolutionSet::Union(sets) => {
            for s in sets {
                *s = shorter_set(store, s, domain, known, by)?;
            }
        }
        SolutionSet::PeriodicSet(p) => {
            value(store, &mut p.period, &case)?;
            interval(store, &mut p.range, &case)?;
            for i in &mut p.components {
                interval(store, i, &case)?;
            }
        }
        SolutionSet::IntervalFamily { lo, hi, .. } => {
            *lo = case.shorter(store, *lo)?;
            *hi = case.shorter(store, *hi)?;
        }
        SolutionSet::Periodic {
            values, constraints, ..
        }
        | SolutionSet::Parametric {
            values, constraints, ..
        } => {
            let mut inside = known.to_vec();
            inside.extend(constraints.iter().copied());
            let case = Values {
                under: Under::new(&inside, domain, &[]),
                by,
            };
            for v in values {
                *v = case.shorter(store, *v)?;
            }
        }
        SolutionSet::Cylindrical { cells, .. } => region(store, cells, &case)?,
        SolutionSet::RootSet { .. }
        | SolutionSet::CaseTree(_)
        | SolutionSet::ReducedForm(_)
        | SolutionSet::Truth(_) => {}
    }
    Ok(out)
}

/// The values of one case.
struct Values<'a> {
    under: Under<'a>,
    /// What the case's own equation gives.
    by: &'a BTreeMap<String, ExprId>,
}

impl Values<'_> {
    fn shorter(&self, store: &mut ExpressionStore, e: ExprId) -> Res<ExprId> {
        let plain = shorter_value(store, e, &self.under)?;
        if self.by.is_empty() {
            return Ok(plain);
        }
        let put = store.substitute(plain, self.by)?;
        let put = shorter_value(store, put, &self.under)?;
        Ok(if length(store, put)? < length(store, plain)? {
            put
        } else {
            plain
        })
    }
}

fn value(store: &mut ExpressionStore, v: &mut PointValue, case: &Values) -> Res<()> {
    let e: &mut ExprId = match v {
        PointValue::Expression(e) => e,
        PointValue::Algebraic { form: Some(f), .. } => f,
        _ => return Ok(()),
    };
    let new = case.shorter(store, *e)?;
    *e = new;
    if let (PointValue::Expression(_), Some(q)) = (&*v, store.number_value(new)) {
        *v = PointValue::Rational(q.clone());
    }
    Ok(())
}

fn end(store: &mut ExpressionStore, e: &mut Endpoint, case: &Values) -> Res<()> {
    match e {
        Endpoint::Value(v) => value(store, v, case),
        Endpoint::Infinity(_) => Ok(()),
    }
}

fn interval(store: &mut ExpressionStore, i: &mut Interval, case: &Values) -> Res<()> {
    end(store, &mut i.lo, case)?;
    end(store, &mut i.hi, case)
}

fn region(store: &mut ExpressionStore, cells: &mut [RegionCell], case: &Values) -> Res<()> {
    for c in cells {
        end(store, &mut c.lo, case)?;
        end(store, &mut c.hi, case)?;
        if let Some(children) = &mut c.children {
            region(store, children, case)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
