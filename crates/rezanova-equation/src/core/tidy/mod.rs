// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The answer in a shorter form, before it is shown (EQUATION-TIDY2, `docs/architecture/equation/tidy2-spec.md`). It runs
//! once, on the answer the solver gave and beside the assumptions. The checker checks that first answer, and
//! `parameters/same_cases.rs` proves that the shorter one says the same. Where that is not shown, or the work limit
//! here is reached, the first answer is shown.

pub mod condition;
pub mod length;
pub mod value;

use crate::core::execution::{Code, Res};
use crate::core::parameters::same_cases::says_the_same;
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::surd::Under;
use crate::core::parameters::verify::cases_of;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, Domain, RelationProblem};
use crate::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, Interval, PointValue, RegionCell, SolutionSet,
};
use crate::core::tidy::condition::{Tidied, shorter_condition};
use crate::core::tidy::value::shorter_value;

/// The work tidying one answer and proving it the same may take.
const TIDY_CAP: u64 = 200_000_000;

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
    let next = match (set, new.cases.as_slice()) {
        (SolutionSet::CaseTree(_), _) => SolutionSet::CaseTree(new.cases),
        (_, [only]) => only.set.clone(),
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

/// Each case with shorter conditions and values.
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
    'cases: for case in before {
        store.ctx.tick(1)?;
        let mut conditions = case.conditions.clone();
        let mut i = 0;
        while i < conditions.len() {
            let mut others = given.to_vec();
            for (_, c) in conditions.iter().enumerate().filter(|(j, _)| *j != i) {
                if polynomial(store, c)? {
                    others.push(*c);
                }
            }
            let c = conditions[i];
            match shorter_condition(store, &c, &Under::new(&others, domain, &[]))? {
                Tidied::Is(c) => {
                    conditions[i] = c;
                    i += 1;
                }
                Tidied::Always => {
                    conditions.remove(i);
                }
                Tidied::Never => {
                    out.leads_to.push(None);
                    continue 'cases;
                }
            }
        }
        let mut known = given.to_vec();
        known.extend(conditions.iter().copied());
        let set = shorter_set(store, &case.set, domain, &known)?;
        out.leads_to.push(Some(out.cases.len()));
        out.cases.push(Case { conditions, set });
    }
    Ok(out)
}

/// Whether a condition compares a polynomial in the letters with zero. Only such a condition makes another one needless:
/// a > 0 stays beside c = √(−3ab³)/a and b < 0, although the root has no value for another a.
fn polynomial(store: &mut ExpressionStore, c: &Condition) -> Res<bool> {
    let e = expression_of(store, c)?;
    for n in store.postorder(&[e])? {
        let ok = match store.node(n).clone() {
            Node::Number(_) | Node::Symbol(_) | Node::Algebraic { .. } | Node::Add(_) | Node::Mul(_) => true,
            Node::Pow { exponent, .. } => store
                .number_value(exponent)
                .is_some_and(|q| q.den.is_one() && q.num.is_positive()),
            _ => false,
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

/// A set with shorter values.
fn shorter_set(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    domain: Domain,
    known: &[Condition],
) -> Res<SolutionSet> {
    let case = Under::new(known, domain, &[]);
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
                *s = shorter_set(store, s, domain, known)?;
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
            *lo = shorter_value(store, *lo, &case)?;
            *hi = shorter_value(store, *hi, &case)?;
        }
        SolutionSet::Periodic {
            values, constraints, ..
        }
        | SolutionSet::Parametric {
            values, constraints, ..
        } => {
            let mut inside = known.to_vec();
            inside.extend(constraints.iter().copied());
            let case = Under::new(&inside, domain, &[]);
            for v in values {
                *v = shorter_value(store, *v, &case)?;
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

fn value(store: &mut ExpressionStore, v: &mut PointValue, case: &Under) -> Res<()> {
    let e: &mut ExprId = match v {
        PointValue::Expression(e) => e,
        PointValue::Algebraic { form: Some(f), .. } => f,
        _ => return Ok(()),
    };
    let new = shorter_value(store, *e, case)?;
    *e = new;
    if let (PointValue::Expression(_), Some(q)) = (&*v, store.number_value(new)) {
        *v = PointValue::Rational(q.clone());
    }
    Ok(())
}

fn end(store: &mut ExpressionStore, e: &mut Endpoint, case: &Under) -> Res<()> {
    match e {
        Endpoint::Value(v) => value(store, v, case),
        Endpoint::Infinity(_) => Ok(()),
    }
}

fn interval(store: &mut ExpressionStore, i: &mut Interval, case: &Under) -> Res<()> {
    end(store, &mut i.lo, case)?;
    end(store, &mut i.hi, case)
}

fn region(store: &mut ExpressionStore, cells: &mut [RegionCell], case: &Under) -> Res<()> {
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
