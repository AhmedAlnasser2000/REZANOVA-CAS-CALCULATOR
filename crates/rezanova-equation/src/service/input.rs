// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! New Equation lowering (port of `service/input.ts`): the solver rows become one relation problem in the core's
//! store, plus assumptions (rows naming parameters only). Every refusal names its row; nothing is guessed or
//! partially solved.

use std::collections::BTreeSet;

use rezanova_contract::json::utf16_len;

use crate::core::execution::{EqError, Res};
use crate::core::parameters::assume::assumptions_satisfiable;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::formula::{FormulaInput, canonical_formula, formula_relations, has_quantifier};
use crate::core::representation::mathjson::{ReadFailure, read_formula, read_relations};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, ProblemInput, Relation, RelationProblem, canonical_relation, relation_problem,
};
use crate::new_equation::rows::{RowNote, check_rows, is_assumption};
use crate::new_equation::types::EquationRequest;

/// Why the rows were not solved: a refusal naming its rows (`EquationInputError`), or a core failure.
#[derive(Debug)]
pub enum LowerError {
    /// The rows were refused: the message and one note per row.
    Input {
        /// The message.
        message: String,
        /// One note per row.
        notes: Vec<RowNote>,
    },
    /// A typed failure of the core (a stop, invalid input, a route not ported yet).
    Core(EqError),
}

impl From<EqError> for LowerError {
    fn from(e: EqError) -> Self {
        LowerError::Core(e)
    }
}

/// The lowered rows.
#[derive(Debug)]
pub struct LoweredEquation {
    /// The problem.
    pub problem: RelationProblem,
    /// The assumptions, canonical.
    pub assumptions: Vec<Relation>,
    /// One note per row.
    pub notes: Vec<RowNote>,
}

fn failure_note(failure: &ReadFailure) -> RowNote {
    match failure {
        ReadFailure::Unsupported { head, .. } => RowNote::Error(format!("{head} is not supported here.")),
        ReadFailure::Invalid(reason) => RowNote::Error(format!("This row could not be read ({reason}).")),
    }
}

/// `lowerEquation`.
pub fn lower_equation(store: &mut ExpressionStore, request: &EquationRequest) -> Result<LoweredEquation, LowerError> {
    for row in &request.rows {
        let size = utf16_len(&row.json.to_text()) as u64;
        store.ctx.allocate(size)?;
        store.ctx.tick(size)?;
    }
    let checked = check_rows(&request.rows, &request.targets, request.domain);
    let mut notes = checked.rows;
    let (mut relations, mut assumptions, mut formulas) = (Vec::new(), Vec::new(), Vec::new());
    for (i, row) in request.rows.iter().enumerate() {
        if matches!(notes[i], RowNote::Error(_)) {
            continue;
        }
        if row.logic {
            // ∧, ∨, ¬, ∀, ∃ (EQUATION-SEMIALGEBRAIC1): a formula in negation normal form; never an assumption.
            match read_formula(store, &row.json)? {
                Ok(f) => {
                    let f: FormulaInput = f;
                    formulas.push(canonical_formula(store, &f, false)?);
                }
                Err(failure) => notes[i] = failure_note(&failure),
            }
            continue;
        }
        match read_relations(store, &row.json)? {
            Ok(read) => {
                if is_assumption(row, &request.targets) {
                    assumptions.extend(read);
                } else {
                    relations.extend(read);
                }
            }
            Err(failure) => notes[i] = failure_note(&failure),
        }
    }
    let input_error = |message: String, notes: &Vec<RowNote>| LowerError::Input {
        message,
        notes: notes.clone(),
    };
    if let Some(RowNote::Error(message)) = notes.iter().find(|n| matches!(n, RowNote::Error(_))) {
        return Err(input_error(message.clone(), &notes));
    }
    if !checked.missing_targets.is_empty() {
        let verb = if checked.missing_targets.len() > 1 {
            "do"
        } else {
            "does"
        };
        let message = format!(
            "{} {verb} not appear in an equation row.",
            checked.missing_targets.join(", ")
        );
        return Err(input_error(message, &notes));
    }
    if relations.is_empty() && formulas.is_empty() {
        return Err(input_error(
            "Enter an equation or inequality with an unknown.".to_string(),
            &notes,
        ));
    }
    let mut input = ProblemInput::new(request.domain, relations, request.targets.clone());
    input.formulas = formulas;
    let problem = relation_problem(store, input)?;
    let assumed: Vec<Relation> = assumptions.iter().map(|r| canonical_relation(store, r)).collect();
    if !assumptions_satisfiable(store, &problem, &assumed)? {
        let message = "These assumptions cannot all hold.";
        let marked = notes
            .iter()
            .map(|n| {
                if *n == RowNote::Assumption {
                    RowNote::Error(message.to_string())
                } else {
                    n.clone()
                }
            })
            .collect();
        return Err(LowerError::Input {
            message: message.to_string(),
            notes: marked,
        });
    }
    Ok(LoweredEquation {
        problem,
        assumptions: assumed,
        notes,
    })
}

/// Where the problem's expressions are defined, read from their structure: ln u needs u > 0 (ℝ) or u ≠ 0 (ℂ), an
/// even root of u needs u ≥ 0 (ℝ), a negative power of u needs u ≠ 0, tan u needs cos u ≠ 0, and arcsin u, arccos u
/// need −1 ≤ u ≤ 1 (ℝ). Only subexpressions with names are listed.
pub fn domain_conditions(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Vec<Condition>> {
    let real = problem.domain == Domain::Real;
    // Rows with quantifiers name bound variables, which no condition on the answer can mention.
    let open: Vec<Relation> = problem
        .formulas
        .iter()
        .filter(|f| !has_quantifier(f))
        .flat_map(formula_relations)
        .collect();
    let roots: Vec<ExprId> = problem
        .relations
        .iter()
        .chain(&open)
        .flat_map(|r| [r.lhs, r.rhs])
        .collect();
    let mut out: Vec<Condition> = Vec::new();
    for n in store.postorder(&roots)? {
        store.ctx.tick(1)?;
        match store.node(n).clone() {
            Node::Pow { base, exponent } => {
                if store.free_symbols(&[base])?.is_empty() {
                    continue;
                }
                if let Some(e) = store.number_value(exponent).cloned() {
                    if e.num.is_negative() {
                        out.push(Condition::unary(ConditionKind::Nonzero, base));
                    }
                    if real && (&e.den % &rezanova_bigint::BigInt::from(2i64)).is_zero() {
                        let kind = if e.num.is_negative() {
                            ConditionKind::Positive
                        } else {
                            ConditionKind::Nonnegative
                        };
                        out.push(Condition::unary(kind, base));
                    }
                }
            }
            Node::Apply { func, arg } => {
                if store.free_symbols(&[arg])?.is_empty() {
                    continue;
                }
                if func == Func::Log {
                    let kind = if real {
                        ConditionKind::Positive
                    } else {
                        ConditionKind::Nonzero
                    };
                    out.push(Condition::unary(kind, arg));
                }
                if func == Func::Tan {
                    let cos = store.apply(Func::Cos, arg)?;
                    out.push(Condition::unary(ConditionKind::Nonzero, cos));
                }
                if real && matches!(func, Func::Asin | Func::Acos) {
                    let one = store.integer(1)?;
                    let below = store.sub(one, arg)?;
                    let one = store.integer(1)?;
                    let above = store.add(&[arg, one])?;
                    out.push(Condition::unary(ConditionKind::Nonnegative, below));
                    out.push(Condition::unary(ConditionKind::Nonnegative, above));
                }
            }
            _ => {}
        }
    }
    // A base with u > 0 needs no separate u ≠ 0.
    let positive: BTreeSet<ExprId> = out
        .iter()
        .filter(|c| c.kind == ConditionKind::Positive)
        .map(|c| c.expr)
        .collect();
    let mut seen = BTreeSet::new();
    Ok(out
        .into_iter()
        .filter(|c| !(c.kind == ConditionKind::Nonzero && positive.contains(&c.expr)))
        .filter(|c| seen.insert(format!("{}|{}", c.kind.name(), store.digest(c.expr))))
        .collect())
}

#[cfg(test)]
#[path = "input_tests.rs"]
mod tests;
