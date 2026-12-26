// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker's own way through a problem in one unknown (EQUATION-TIDY2 part 3,
//! `docs/architecture/equation/tidy2-spec.md` §5): it reads what the problem needs to have a value, unfolds the problem
//! with a small table of exact steps, and compares what comes out with the answer. It shares nothing with the solver
//! but the arithmetic. Equal in every case means proven, and a difference shown at exact values means wrong. Anything
//! else means only that nothing is shown here.

pub mod complex;
pub mod conditions;
pub mod differs;
pub mod families;
pub mod intervals;
pub mod real;
pub mod shape;

use std::collections::BTreeMap;

use crate::core::execution::{Code, Res};
use crate::core::parameters::cover_cases::{Coverage, covers};
use crate::core::parameters::prover::{Held, Implied, can_hold, implies, refute_at};
use crate::core::parameters::same_cases::same_value;
use crate::core::parameters::verify::cases_of;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{Case, EquationOutcome, PointValue, RootValue, SolutionSet};
use crate::core::unfold::conditions::required;
use crate::core::unfold::differs::At;
use crate::core::unfold::families::{Compare, Family, K, Part, Read, parts_of, shown};
use crate::core::unfold::shape::{atoms, ratio};

/// The work one unfolding may take.
const UNFOLD_CAP: u64 = 20_000_000;

/// What the unfolding says about an answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// It has every solution and no other value.
    Proven,
    /// It is wrong, and how. The values that show it are kept in the context.
    Wrong(&'static str),
    /// Nothing is shown here, and why.
    Open(&'static str),
}

/// Whether the unknown of a problem in one unknown stands inside a function or a root.
pub fn unknown_in_functions(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    let ([r], [x]) = (problem.relations.as_slice(), problem.targets.as_slice()) else {
        return Ok(false);
    };
    for side in [r.lhs, r.rhs] {
        for a in atoms(store, side, x)? {
            if !matches!(store.node(a), Node::Symbol(_)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Unfolds the problem and compares.
pub fn check(store: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome) -> Res<Verdict> {
    match cases_of(outcome, &problem.targets) {
        Ok(cases) => check_where(store, problem, &cases, &[]),
        Err(e) => Ok(Verdict::Open(e.reason)),
    }
}

/// Unfolds the problem and compares it with `cases`. The other values of the letters are those of `elsewhere`, which
/// are not compared (W3a task 4: letters that stand for constants, away from them).
pub fn check_where(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: &[Case],
    elsewhere: &[Case],
) -> Res<Verdict> {
    let tried = store.capped(UNFOLD_CAP, |s| match compared(s, problem, cases, elsewhere) {
        Err(e) if !matches!(e.code, Code::Resource(_)) => Ok(Verdict::Open(e.reason)),
        other => other,
    })?;
    Ok(tried.unwrap_or(Verdict::Open("the work limit")))
}

fn compared(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: &[Case],
    elsewhere: &[Case],
) -> Res<Verdict> {
    let ([r], [x]) = (problem.relations.as_slice(), problem.targets.as_slice()) else {
        return Ok(Verdict::Open("more than one row or unknown"));
    };
    let plain = problem.conditions.is_empty()
        && problem.generators.is_empty()
        && problem.constraints.is_empty()
        && problem.formulas.is_empty();
    if !plain || problem.domain != Domain::Real && r.op != Op::Eq {
        return Ok(Verdict::Open("a kind of problem not unfolded here"));
    }
    let (Some(mut needs), Some(more)) = (
        required(store, r.lhs, problem.domain)?,
        required(store, r.rhs, problem.domain)?,
    ) else {
        return Ok(Verdict::Open("a function whose conditions are not known"));
    };
    needs.extend(more);
    let e = store.sub(r.lhs, r.rhs)?;
    if problem.domain != Domain::Real {
        return over_c(store, e, &needs, x, cases);
    }
    let mut parts = Vec::new();
    if r.op == Op::Eq {
        let Some(branches) = real::unfold(store, e, needs.clone(), x)? else {
            return Ok(Verdict::Open("a step that is not in the table"));
        };
        for b in branches {
            let Read::Parts(more) = parts_of(store, b)? else {
                return Ok(Verdict::Open("a condition on whole numbers"));
            };
            parts.extend(more);
        }
    } else {
        let Some(list) = intervals::unfold(store, r.lhs, r.op, r.rhs, x)? else {
            return Ok(Verdict::Open("an inequality that is not in the table"));
        };
        parts.extend(list.into_iter().map(|family| Part {
            family,
            letters: Vec::new(),
        }));
    }
    let all: Vec<Case> = elsewhere.iter().chain(cases).cloned().collect();
    if !everywhere(store, &all, problem.domain)? {
        return Ok(Verdict::Open("the cases are not shown to cover everything"));
    }
    let asked = Asked { e, op: r.op, x };
    for case in cases {
        match same_there(store, case, &parts, asked, problem.domain)? {
            Verdict::Proven => {}
            other => return Ok(other),
        }
    }
    Ok(if cases.is_empty() {
        Verdict::Open("no answer")
    } else {
        Verdict::Proven
    })
}

/// The same over ℂ, for one list of values without conditions.
fn over_c(store: &mut ExpressionStore, e: ExprId, needs: &[Condition], x: &str, cases: &[Case]) -> Res<Verdict> {
    let Some(branches) = complex::unfold(store, e, needs, x)? else {
        return Ok(Verdict::Open("a step that is not in the table over ℂ"));
    };
    let [case] = cases else {
        return Ok(Verdict::Open("cases over ℂ"));
    };
    if !case.conditions.is_empty() {
        return Ok(Verdict::Open("cases over ℂ"));
    }
    let Read::Parts(answer) = shown(store, &case.set)? else {
        return Ok(Verdict::Open("an answer over ℂ that is not a list of values"));
    };
    if complex::same(store, branches, &answer, x)? {
        return Ok(Verdict::Proven);
    }
    let (letters, domain) = (&BTreeMap::new(), Domain::Complex);
    let at = At { e, x, letters, domain };
    if let Some(v) = at.too_many(store, &answer)? {
        return wrong(store, &at, v, TOO_MANY);
    }
    Ok(Verdict::Open(NOT_COMPARED))
}

const TOO_MANY: &str = "a value of the answer does not solve the problem";
const MISSING: &str = "a solution is missing from the answer";
const NOT_COMPARED: &str = "a case differs or is not compared";

/// The answer is wrong at x = `v`, kept with the values of the letters.
fn wrong(store: &mut ExpressionStore, at: &At<'_>, v: ExprId, reason: &'static str) -> Res<Verdict> {
    let there = store.free_symbols(&[at.e])?;
    let mut values = at.letters.clone();
    values.retain(|name, _| there.contains(name));
    values.insert(at.x.to_string(), v);
    let names: Vec<String> = values.keys().cloned().collect();
    let list: Vec<ExprId> = values.values().copied().collect();
    refute_at(store, &names, &list)?;
    Ok(Verdict::Wrong(reason))
}

/// Whether the cases cover every value of the letters.
fn everywhere(store: &mut ExpressionStore, cases: &[Case], domain: Domain) -> Res<bool> {
    if cases.iter().any(|c| c.conditions.is_empty()) {
        return Ok(true);
    }
    let keys: Vec<String> = (0..cases.len()).map(|i| i.to_string()).collect();
    Ok(matches!(covers(store, cases, &keys, domain)?, Coverage::Proven))
}

/// The one root of a polynomial that is a whole set.
fn only_root(set: &SolutionSet) -> Option<&RootValue> {
    let SolutionSet::Finite { points, .. } = set else {
        return None;
    };
    match points.as_slice() {
        [p] => match p.as_slice() {
            [PointValue::Root(r)] => Some(r),
            _ => None,
        },
        _ => None,
    }
}

/// Whether the smallest real root of `root.poly` is the only solution of the problem `e` = 0: the two
/// polynomials are multiples of each other, by a factor that is not zero, so they have the same roots.
fn is_that_root(
    store: &mut ExpressionStore,
    root: &RootValue,
    asked: Asked<'_>,
    known: &[Condition],
    domain: Domain,
) -> Res<bool> {
    if root.index != 1 {
        return Ok(false);
    }
    let (Some(p), Some(q)) = (
        ratio(store, root.poly, &root.variable)?,
        ratio(store, asked.e, asked.x)?,
    ) else {
        return Ok(false);
    };
    let (Some(a), Some(b)) = (p.num.last().copied(), q.num.last().copied()) else {
        return Ok(false);
    };
    if holds_in(store, known, &[Condition::unary(ConditionKind::Nonzero, a)], domain)? != Some(true) {
        return Ok(false);
    }
    // A divisor that holds x could leave a root out.
    if p.num.len() != q.num.len() || p.den.len() != 1 || q.den.len() != 1 {
        return Ok(false);
    }
    for (c, d) in p.num.iter().zip(&q.num) {
        let (x, y) = (store.mul2(*c, b)?, store.mul2(*d, a)?);
        if !same_value(store, domain, known, x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The problem as it stands.
#[derive(Clone, Copy)]
struct Asked<'a> {
    e: ExprId,
    op: Op,
    x: &'a str,
}

/// Whether the parts of the unfolding that hold in `case` are its answer.
fn same_there(
    store: &mut ExpressionStore,
    case: &Case,
    parts: &[Part],
    asked: Asked<'_>,
    domain: Domain,
) -> Res<Verdict> {
    const OPEN: Verdict = Verdict::Open(NOT_COMPARED);
    let mut letters = match can_hold(store, &case.conditions, domain)? {
        Held::Never => return Ok(Verdict::Proven),
        Held::At(at) => at,
        Held::Unknown => return Ok(OPEN),
    };
    let mut values: Vec<Family> = Vec::new();
    for p in parts {
        match holds_in(store, &case.conditions, &p.letters, domain)? {
            Some(false) => {}
            None => return Ok(OPEN),
            Some(true) => values.push(p.family.clone()),
        }
    }
    if let ([Family { whole: None, .. }], Some(root)) = (values.as_slice(), only_root(&case.set))
        && values[0].value().is_some()
    {
        let same = is_that_root(store, root, asked, &case.conditions, domain)?;
        return Ok(if same { Verdict::Proven } else { OPEN });
    }
    let Read::Parts(answer) = shown(store, &case.set)? else {
        return Ok(OPEN);
    };
    // The case says nothing about the other letters: any value will do for an example.
    let ends = values.iter().chain(&answer).flat_map(|f| [f.lo, f.hi]);
    let ends: Vec<ExprId> = ends.flatten().chain([asked.e]).collect();
    for (i, name) in store.free_symbols(&ends)?.into_iter().enumerate() {
        if name != K && name != asked.x && !letters.contains_key(&name) {
            letters.insert(name, store.fraction(5 * i as i64 + 3, 7)?);
        }
    }
    let compare = Compare {
        known: &case.conditions,
        domain,
        at: &letters,
    };
    if compare.same(store, &values, &answer)? {
        return Ok(Verdict::Proven);
    }
    if asked.op != Op::Eq {
        return Ok(OPEN);
    }
    let at = At {
        e: asked.e,
        x: asked.x,
        letters: &letters,
        domain,
    };
    if let Some(v) = at.too_many(store, &answer)? {
        return wrong(store, &at, v, TOO_MANY);
    }
    if let Some(v) = at.missing(store, &values, &answer)? {
        return wrong(store, &at, v, MISSING);
    }
    Ok(OPEN)
}

/// Whether `list` holds wherever `known` does (`true`), nowhere there (`false`), or neither is shown.
fn holds_in(store: &mut ExpressionStore, known: &[Condition], list: &[Condition], domain: Domain) -> Res<Option<bool>> {
    let mut everywhere = true;
    for c in list {
        everywhere &= matches!(implies(store, known, c, domain)?, Implied::Yes);
    }
    if everywhere {
        return Ok(Some(true));
    }
    let mut both = known.to_vec();
    both.extend(list.iter().filter(|c| c.kind != ConditionKind::InDomain).copied());
    Ok(matches!(can_hold(store, &both, domain)?, Held::Never).then_some(false))
}

#[cfg(test)]
mod complex_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod value_tests;
