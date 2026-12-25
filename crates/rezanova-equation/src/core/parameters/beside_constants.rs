// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Constants beside letters (W3a task 4; design §5, Task 4; `literature/constants.md` and `constants-papers.md`).
//!
//! A real problem with constants such as π, e, ln 2 or √2 beside its letters, which today's routes refuse, is decided
//! with each constant as one more letter (`constant_letters.rs`), by the routes letters already take. That answer holds
//! for every value of those letters, so it holds at the constants. What is known of the constants makes some cases and
//! conditions needless (a ≠ 0 beside a = e²/4, the π in πA > 0), and the rest is put back at their values. A condition
//! on the constants alone is decided by its certified sign and leaves the answer, with its case where it is false
//! (Strzeboński 2011, step 8). With one constant proven transcendental a nonzero sign is always found (McCallum and
//! Weispfenning 2012, Proposition 15). With several, a polynomial that vanishes at them is never recognised: the sign
//! has a work limit, and the problem is refused with that reason. Schanuel's conjecture is never assumed.
//!
//! `verify_beside_constants.rs` checks the answer.

use std::collections::BTreeMap;

use crate::core::decide::decide_equation;
use crate::core::decision::radical_forms::attach_form;
use crate::core::decision::univariate::map_values;
use crate::core::execution::{Res, stopped};
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, RelationProblem};
use crate::core::representation::solution_set::{Case, EquationOutcome, PointValue, SolutionSet, normalize_set};
use crate::core::representation::transform::ProofLogBuilder;
use crate::core::tidy::cases_beside;

use super::constant_letters::{General, general, map_condition, map_exprs, pins};
use super::mpoly::{MPoly, coefficients_in, exps, fraction_of, to_expression};

/// The bits of the first box around the transcendental constants.
pub(super) const FIRST_BITS: u64 = 8;

/// The work the decision with the constants as letters may take. A problem past it was refused at once before this
/// route, and still is: the general quartic with e as Euler's number has five letters beside x.
const DECISION_CAP: u64 = 1_000_000_000;

/// The work one sign of an expression in the constants may take. Signs that are not zero took under a million.
const SIGN_CAP: u64 = 100_000_000;

/// The refusal where such a sign is not found within its limit.
pub const UNDECIDED_SIGN: &str = "whether an expression in the constants alone is zero";

/// An answer put back at the constants.
enum Put {
    At(SolutionSet),
    /// The sign of an expression in the constants alone was not found within its limit.
    Undecided,
    /// A kind of condition or set that is not put back here.
    NotCarried,
}

/// The problem decided with its constants as letters and put back at their values; `None` where it is not such a
/// problem or that decision gives no answer (the caller keeps today's refusal).
pub fn decide_beside_constants(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<EquationOutcome>> {
    let Some(General { problem: g, back }) = general(store, problem)? else {
        return Ok(None);
    };
    let mut proof = ProofLogBuilder::new(problem).build();
    proof.beside_constants = true;
    // The routes answer with a stop where the limit is reached, so the cap is read from what is left.
    let Some(decided) = store.capped(DECISION_CAP, |s| match decide_equation(s, &g)? {
        EquationOutcome::Resource(stop) => Err(stopped(stop)),
        other => Ok(other),
    })?
    else {
        return Ok(None);
    };
    let set = match decided {
        EquationOutcome::Solved {
            set: set @ SolutionSet::CaseTree(_),
            ..
        } => set,
        // One case without conditions, so that its values are shortened as any other's.
        EquationOutcome::Solved { set, .. } => SolutionSet::CaseTree(vec![Case {
            conditions: Vec::new(),
            set,
        }]),
        EquationOutcome::Empty { .. } => return Ok(Some(EquationOutcome::Empty { proof: Box::new(proof) })),
        _ => return Ok(None),
    };
    let known = pins(store, &back, FIRST_BITS)?.unwrap_or_default();
    Ok(match at_constants(store, &set, &back, &known)? {
        Put::At(set) => Some(EquationOutcome::Solved {
            set: normalize_set(store, &set, Domain::Real)?,
            proof: Box::new(proof),
        }),
        Put::Undecided => Some(EquationOutcome::IncompleteImplementation(UNDECIDED_SIGN.to_string())),
        Put::NotCarried => None,
    })
}

/// `set` (in the constants' letters) at the constants' values, without the cases and conditions that `known` (what
/// holds for those letters) makes needless.
fn at_constants(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    back: &BTreeMap<String, ExprId>,
    known: &[Condition],
) -> Res<Put> {
    let SolutionSet::CaseTree(cases) = set else {
        let set = map_values(store, set.clone(), &mut |s, v| root_of_a_power(s, v, back))?;
        let Some(set) = map_exprs(store, &set, &mut |s, e| s.substitute(e, back))? else {
            return Ok(Put::NotCarried);
        };
        return Ok(Put::At(map_values(store, set, &mut in_closed_form)?));
    };
    let mut out: Vec<Case> = Vec::new();
    'cases: for case in cases_beside(store, Domain::Real, known, cases.clone())? {
        let mut conditions = Vec::new();
        for c in &case.conditions {
            let c = match store.capped(SIGN_CAP, |s| for_a_letter(s, c, back))? {
                Some(Some(c)) => c,
                _ => map_condition(store, c, &mut |s, e| s.substitute(e, back))?,
            };
            if !store.free_symbols(&c.exprs())?.is_empty() {
                conditions.push(c);
                continue;
            }
            if c.kind == ConditionKind::InDomain {
                return Ok(Put::NotCarried);
            }
            match store.capped(SIGN_CAP, |s| holds(s, &c))? {
                Some(true) => {}
                Some(false) => continue 'cases,
                None => return Ok(Put::Undecided),
            }
        }
        match at_constants(store, &case.set, back, known)? {
            Put::At(set) => out.push(Case { conditions, set }),
            other => return Ok(other),
        }
    }
    Ok(match out.len() {
        0 => Put::NotCarried,
        1 if out[0].conditions.is_empty() => Put::At(out.remove(0).set),
        _ => Put::At(SolutionSet::CaseTree(out)),
    })
}

/// A value without letters that is an algebraic number, in its closed form.
fn in_closed_form(store: &mut ExpressionStore, v: &PointValue) -> Res<PointValue> {
    let PointValue::Expression(e) = v else {
        return Ok(v.clone());
    };
    if !store.free_symbols(&[*e])?.is_empty() {
        return Ok(v.clone());
    }
    let Evaluation::Exact(exact) = evaluate_exact(store, *e, EvaluationDomain::Real)? else {
        return Ok(v.clone());
    };
    Ok(match attach_form(store, &PointValue::from(exact))? {
        PointValue::Algebraic { root, form: None } => PointValue::Algebraic { root, form: Some(*e) },
        other => other,
    })
}

/// A numbered root of A·yⁿ + B, where A holds only constants and so is not zero, as an n-th root: the radius of a
/// sphere with volume V is ∛(3V/(4π)). With letters alone A may be zero, and the numbered root stays.
fn root_of_a_power(store: &mut ExpressionStore, v: &PointValue, back: &BTreeMap<String, ExprId>) -> Res<PointValue> {
    let PointValue::Root(r) = v else {
        return Ok(v.clone());
    };
    let mut names = store.free_symbols(&[r.poly])?;
    names.retain(|n| *n != r.variable);
    names.insert(0, r.variable.clone());
    let Some(f) = fraction_of(store, r.poly, &names)?.filter(|f| number(&f.den)) else {
        return Ok(v.clone());
    };
    let parts = coefficients_in(&f.num, 0);
    let n = parts.len().saturating_sub(1);
    if n < 2 || parts[1..n].iter().any(|p| !p.terms.is_empty()) {
        return Ok(v.clone());
    }
    let (b, a) = (to_expression(store, &parts[0])?, to_expression(store, &parts[n])?);
    if !store.free_symbols(&[a])?.iter().all(|l| back.contains_key(l)) {
        return Ok(v.clone());
    }
    let at = store.substitute(a, back)?;
    if !matches!(store.capped(SIGN_CAP, |s| real_sign(s, at))?, Some(sign) if sign != 0) {
        return Ok(v.clone());
    }
    let (minus, exponent) = (store.neg(b)?, store.fraction(1, n as i64)?);
    let power = store.div(minus, a)?;
    let root = store.pow(power, exponent)?;
    Ok(match (n % 2, r.index) {
        (1, 1) | (0, 2) => PointValue::Expression(root),
        (0, 1) => PointValue::Expression(store.neg(root)?),
        _ => v.clone(),
    })
}

/// Whether a polynomial is a number.
fn number(p: &MPoly) -> bool {
    p.terms.keys().all(|k| exps(k).iter().all(|x| *x == 0))
}

/// A condition k·y + r op 0 on a letter y, where k holds only constants, as y + r/k op 0 at the constants' values,
/// turned around where k is negative: 4πa < e² is a < e²/(4π). `None` where it has no such letter, or where the
/// coefficient is a number, which the page divides by itself.
fn for_a_letter(store: &mut ExpressionStore, c: &Condition, back: &BTreeMap<String, ExprId>) -> Res<Option<Condition>> {
    if c.kind == ConditionKind::InDomain {
        return Ok(None);
    }
    let e = match c.other {
        Some(o) => store.sub(c.expr, o)?,
        None => c.expr,
    };
    let names = store.free_symbols(&[e])?;
    let Some(f) = fraction_of(store, e, &names)?.filter(|f| number(&f.den)) else {
        return Ok(None);
    };
    let mut found = None;
    for (i, name) in names.iter().enumerate().rev() {
        let parts = coefficients_in(&f.num, i);
        if back.contains_key(name) || parts.len() != 2 {
            continue;
        }
        let k = to_expression(store, &parts[1])?;
        let held = store.free_symbols(&[k])?;
        if held.is_empty() {
            return Ok(None);
        }
        if found.is_none() && held.iter().all(|n| back.contains_key(n)) {
            found = Some((name, k, to_expression(store, &parts[0])?));
        }
    }
    let Some((name, k, rest)) = found else {
        return Ok(None);
    };
    let den = to_expression(store, &f.den)?;
    let k = store.div(k, den)?;
    let (k, rest) = (store.substitute(k, back)?, store.substitute(rest, back)?);
    let sign = real_sign(store, k)?;
    if sign == 0 {
        return Ok(None);
    }
    let rest = store.div(rest, den)?;
    let (letter, rest) = (store.symbol(name)?, store.div(rest, k)?);
    let mut e = store.add2(letter, rest)?;
    if sign < 0 && matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative) {
        e = store.neg(e)?;
    }
    Ok(Some(match c.other {
        Some(_) => Condition::binary(c.kind, e, store.integer(0)?),
        None => Condition::unary(c.kind, e),
    }))
}

/// The truth of a condition on the constants alone, by its certified sign.
fn holds(store: &mut ExpressionStore, c: &Condition) -> Res<bool> {
    let e = match c.other {
        Some(o) => store.sub(c.expr, o)?,
        None => c.expr,
    };
    let sign = real_sign(store, e)?;
    Ok(match c.kind {
        ConditionKind::Positive => sign > 0,
        ConditionKind::Nonnegative => sign >= 0,
        ConditionKind::Nonzero | ConditionKind::NotEqual => sign != 0,
        ConditionKind::Equal => sign == 0,
        ConditionKind::InDomain => false,
    })
}
