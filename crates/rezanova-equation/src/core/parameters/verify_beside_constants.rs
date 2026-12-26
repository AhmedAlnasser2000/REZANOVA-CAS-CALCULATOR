// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The checker of an answer decided with the problem's constants as letters (W3a task 4, `beside_constants.rs`).
//!
//! It reads the answer with the constants as letters again. An algebraic constant is pinned by its minimal polynomial
//! and an isolating interval; a transcendental one lies in a box with rational ends, narrowed until the proof holds on
//! the whole box. A right answer holds on an interval around a transcendental constant, since the places where it
//! changes are algebraic, so a narrow enough box is proven. A box with a wrong point in it is narrowed, and an answer
//! that no box proves is not claimed proven: it is then tested at values of the letters.

use std::collections::BTreeSet;

use crate::core::cad::prove_region::prove;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind, RelationProblem, with_changes};
use crate::core::representation::solution_set::{Case, EquationOutcome, SolutionSet, finite_set};
use crate::core::unfold::{Verdict, check_where, unknown_in_functions};

use super::beside_constants::{FIRST_BITS, decide_beside_constants};
use super::constant_letters::{General, Letters, general, map_exprs, pins};
use super::given::given_letters;
use super::prover::{Held, look_inside};
use super::verify::{Values, agrees_at_each, cases_of, same_again, tested_inside, verify_parametric_outcome_with};

/// The boxes tried: each wrong point found in one doubles the bits of the next.
const BOXES: usize = 4;

/// The work one test of an answer that is not proven may take: with four letters beside e, all the values together
/// would take 100 times this.
const TEST_CAP: u64 = 200_000_000;

/// The checker of an answer decided with the problem's constants as letters (see the module comment).
pub fn verify_beside_constants(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    let read = with_letters(store, problem, outcome)?;
    if let Some((g, cases)) = &read
        && proven(store, g, cases)?
    {
        return Ok(Evidence::Proven);
    }
    let mut again = |s: &mut ExpressionStore, p: &RelationProblem| {
        Ok(decide_beside_constants(s, p)?
            .unwrap_or_else(|| EquationOutcome::IncompleteImplementation("not decided again".to_string())))
    };
    // Rows without functions: inside each case at values with the constants near theirs, where the rows are decided
    // with numbers. A right answer holds there. A wrong value there says nothing about the constants themselves.
    if let Some((g, cases)) = &read
        && !unknown_in_functions(store, &g.problem)?
        && let Some(pins) = pins(store, &g.back, FIRST_BITS)?
    {
        let (inside, _) = within(store, cases, &pins, &problem.targets)?;
        match store.capped(TEST_CAP, |s| tested_inside(s, &g.problem, &inside)) {
            Ok(Some(())) => {
                same_again(store, problem, outcome, &mut again)?;
                return Ok(Evidence::Tested);
            }
            Ok(None) => {}
            Err(e) if matches!(e.code, Code::NotChecked | Code::VerificationFailed) => {}
            Err(e) => return Err(e),
        }
    }
    if problem.targets.len() > 1 {
        return not_checked("constants beside letters: no proof within the proof's limit");
    }
    // At many values of the letters, as every other list of cases; where that takes too much work, or a case has no
    // algebraic values, at one value inside each case, which may be a number such as a = 1/π.
    match store.capped(TEST_CAP, |s| {
        verify_parametric_outcome_with(s, problem, outcome, &mut again)
    }) {
        Ok(Some(found)) => return Ok(found),
        Ok(None) => {}
        Err(e) if e.code == Code::NotChecked => {}
        Err(e) => return Err(e),
    }
    let tested = store.capped(TEST_CAP, |s| {
        let cases = cases_of(outcome, &problem.targets)?;
        let Some(read) = &read else {
            return Ok(false);
        };
        let Some(samples) = samples(s, problem, &cases, read)? else {
            return Ok(false);
        };
        agrees_at_each(s, problem, &cases, samples)?;
        same_again(s, problem, outcome, &mut again)?;
        Ok(true)
    })?;
    match tested {
        Some(true) => Ok(Evidence::Tested),
        Some(false) => not_checked("no exact value of the letters was found inside a case"),
        None => not_checked("the check of a problem with constants beside letters reached its limit"),
    }
}

/// Values of the letters inside each case, `None` for a case that cannot hold: those found with the constants as
/// letters in the first box, then, for each equation of the case that gives a letter, what it gives beside them. Whether
/// they are in the case is for the test to say. `None` altogether where the constants are not pinned.
fn samples(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    cases: &[Case],
    (g, read): &(General, Vec<Case>),
) -> Res<Option<Vec<Option<Values>>>> {
    let Some(pins) = pins(store, &g.back, FIRST_BITS)? else {
        return Ok(None);
    };
    let mut out = Vec::with_capacity(cases.len());
    for (case, read) in cases.iter().zip(read) {
        let near: Vec<Condition> = pins.iter().chain(&read.conditions).copied().collect();
        let found = match look_inside(store, &near, problem.domain)? {
            Held::Never => {
                out.push(None);
                continue;
            }
            Held::At(found) => found,
            Held::Unknown => Values::new(),
        };
        let mut values = Values::new();
        for (k, p) in problem.parameters.iter().enumerate() {
            let v = match found.get(p) {
                Some(v) => *v,
                None => store.integer(k as i64 + 2)?,
            };
            values.insert(p.clone(), v);
        }
        let mut given = BTreeSet::new();
        for c in &case.conditions {
            for (letter, value) in given_letters(store, c)? {
                if given.contains(&letter) || !values.contains_key(&letter) {
                    continue;
                }
                let at = store.substitute(value, &values)?;
                values.insert(letter.clone(), at);
                given.insert(letter);
                break;
            }
        }
        out.push(Some(values));
    }
    Ok(Some(out))
}

/// The problem and the answer's cases with the constants as letters; `None` where they are not read here.
fn with_letters(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Option<(General, Vec<Case>)>> {
    let Some(mut g) = general(store, problem)? else {
        return Ok(None);
    };
    let mut letters = Letters::of(store, &g)?;
    let mut cases = Vec::new();
    for case in cases_of(outcome, &problem.targets)? {
        let one = SolutionSet::CaseTree(vec![case]);
        match map_exprs(store, &one, &mut |s, e| letters.read(s, e, &mut g.back))? {
            Some(SolutionSet::CaseTree(read)) => cases.extend(read),
            _ => return Ok(None),
        }
    }
    Ok(Some((g, cases)))
}

/// Whether the answer is proven on a box around the constants.
fn proven(store: &mut ExpressionStore, g: &General, cases: &[Case]) -> Res<bool> {
    let functions = unknown_in_functions(store, &g.problem)?;
    let mut bits = FIRST_BITS;
    for _ in 0..BOXES {
        let Some(pins) = pins(store, &g.back, bits)? else {
            return Ok(false);
        };
        let (inside, outside) = within(store, cases, &pins, &g.problem.targets)?;
        let tried = if functions {
            check_where(store, &g.problem, &inside, &outside)?
        } else {
            let boxed = with_changes(store, &g.problem, |input| input.conditions.extend(pins.iter().copied()))?;
            let claim = SolutionSet::CaseTree(outside.into_iter().chain(inside).collect());
            match prove(store, &boxed, &claim) {
                Ok(true) => Verdict::Proven,
                Ok(false) => Verdict::Open("the proof's limit"),
                Err(e) if e.code == Code::VerificationFailed => Verdict::Wrong(e.reason),
                Err(e) => return Err(e),
            }
        };
        match tried {
            Verdict::Proven => return Ok(true),
            Verdict::Open(_) => return Ok(false),
            // A point of the box where the answer is wrong: the box is narrowed (a right answer holds near the
            // constants, a wrong one is never proven).
            Verdict::Wrong(_) => bits *= 2,
        }
    }
    Ok(false)
}

/// The cases where the constants are pinned, and the rest of the letters' values, where a pin fails and the pinned
/// problem has no solution: together they are disjoint and cover every value, as the proof asks.
fn within(
    store: &mut ExpressionStore,
    cases: &[Case],
    pins: &[Condition],
    targets: &[String],
) -> Res<(Vec<Case>, Vec<Case>)> {
    let mut outside = Vec::with_capacity(pins.len());
    for (i, pin) in pins.iter().enumerate() {
        let failed = match pin.other {
            Some(o) => Condition::unary(ConditionKind::Nonzero, store.sub(pin.expr, o)?),
            None => Condition::unary(ConditionKind::Nonnegative, store.neg(pin.expr)?),
        };
        outside.push(Case {
            conditions: pins[..i].iter().copied().chain([failed]).collect(),
            set: finite_set(targets, Vec::new())?,
        });
    }
    let inside = cases
        .iter()
        .map(|c| Case {
            conditions: pins.iter().chain(&c.conditions).copied().collect(),
            set: c.set.clone(),
        })
        .collect();
    Ok((inside, outside))
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn not_checked<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}
