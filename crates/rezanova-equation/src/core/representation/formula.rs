// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Formulas (port of `representation/formula.ts`, EQUATION-SEMIALGEBRAIC1): a row may combine relations with ∧, ∨
//! and ¬ and quantify variables with ∀ and ∃. Negation never survives reading: it is pushed onto the relations
//! (¬(a < b) is b ≤ a, ¬(a = b) is a ≠ b, De Morgan for ∧ and ∨, ∀ and ∃ exchanged), so a formula is a tree of
//! relations under ∧, ∨, ∀ and ∃ in negation normal form. Formulas are canonical: relations canonical, ∧ and ∨
//! flattened, their arguments deduplicated and sorted by key, so the problem hash does not depend on how a row was
//! typed.

use std::collections::BTreeSet;

use crate::core::execution::{Code, Res, demand};
use crate::core::representation::expression::{ExprId, ExpressionStore, is_symbol_name};
use crate::core::representation::relation::{Formula, Op, Relation, canonical_relation, formula_key};

/// Input before canonicalization: relations in any operator, and ¬.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FormulaInput {
    /// A relation.
    Rel(Relation),
    /// ∧.
    And(Vec<FormulaInput>),
    /// ∨.
    Or(Vec<FormulaInput>),
    /// ¬.
    Not(Box<FormulaInput>),
    /// ∀ variable.
    Forall(String, Box<FormulaInput>),
    /// ∃ variable.
    Exists(String, Box<FormulaInput>),
}

/// The negation of a canonical relation, canonical.
pub fn negate_relation(store: &ExpressionStore, r: &Relation) -> Relation {
    let flipped = |op, lhs, rhs| canonical_relation(store, &Relation { op, lhs, rhs });
    match r.op {
        Op::Eq => flipped(Op::Ne, r.lhs, r.rhs),
        Op::Ne => flipped(Op::Eq, r.lhs, r.rhs),
        Op::Lt => flipped(Op::Le, r.rhs, r.lhs),
        Op::Le => flipped(Op::Lt, r.rhs, r.lhs),
        // A canonical relation is never > or ≥; negate its canonical form.
        Op::Gt | Op::Ge => negate_relation(store, &canonical_relation(store, r)),
    }
}

/// Canonical negation normal form of a row's formula (recursion depth is the row's nesting of connectives).
pub fn canonical_formula(store: &mut ExpressionStore, input: &FormulaInput, negated: bool) -> Res<Formula> {
    store.ctx.tick(1)?;
    match input {
        FormulaInput::Rel(rel) => {
            let r = canonical_relation(store, rel);
            Ok(Formula::Rel(if negated { negate_relation(store, &r) } else { r }))
        }
        FormulaInput::Not(arg) => canonical_formula(store, arg, !negated),
        FormulaInput::And(args) | FormulaInput::Or(args) => {
            let and = matches!(input, FormulaInput::And(_)) != negated;
            demand(!args.is_empty(), Code::InvalidInput, "an empty connective")?;
            let mut out = Vec::with_capacity(args.len());
            for a in args {
                out.push(canonical_formula(store, a, negated)?);
            }
            Ok(junction(store, and, out))
        }
        FormulaInput::Forall(variable, body) | FormulaInput::Exists(variable, body) => {
            demand(is_symbol_name(variable), Code::InvalidInput, "a quantified variable")?;
            let forall = matches!(input, FormulaInput::Forall(..)) != negated;
            let body = Box::new(canonical_formula(store, body, negated)?);
            Ok(if forall {
                Formula::Forall(variable.clone(), body)
            } else {
                Formula::Exists(variable.clone(), body)
            })
        }
    }
}

/// ∧ (`and`) or ∨ of canonical formulas: flattened, deduplicated, sorted; a single argument stands alone.
pub fn junction(store: &ExpressionStore, and: bool, args: Vec<Formula>) -> Formula {
    let mut flat = Vec::new();
    for a in args {
        match a {
            Formula::And(inner) if and => flat.extend(inner),
            Formula::Or(inner) if !and => flat.extend(inner),
            other => flat.push(other),
        }
    }
    // A Map keyed by formula key keeps the last formula for a key; the keys are then sorted (UTF-16 order, which is
    // byte order for these ASCII keys).
    let mut by_key: Vec<(String, Formula)> = Vec::new();
    for a in flat {
        let k = formula_key(store, &a);
        match by_key.iter_mut().find(|(key, _)| *key == k) {
            Some(slot) => slot.1 = a,
            None => by_key.push((k, a)),
        }
    }
    by_key.sort_by(|a, b| a.0.cmp(&b.0));
    let mut sorted: Vec<Formula> = by_key.into_iter().map(|(_, f)| f).collect();
    if sorted.len() == 1 {
        return sorted.remove(0);
    }
    if and { Formula::And(sorted) } else { Formula::Or(sorted) }
}

/// Every relation in a formula.
pub fn formula_relations(f: &Formula) -> Vec<Relation> {
    let mut out = Vec::new();
    let mut pending = vec![f];
    while let Some(g) = pending.pop() {
        match g {
            Formula::Rel(r) => out.push(*r),
            Formula::And(args) | Formula::Or(args) => pending.extend(args.iter()),
            Formula::Forall(_, body) | Formula::Exists(_, body) => pending.push(body),
        }
    }
    out
}

/// Both sides of every relation in a formula.
pub fn formula_roots(f: &Formula) -> Vec<ExprId> {
    formula_relations(f).iter().flat_map(|r| [r.lhs, r.rhs]).collect()
}

/// The variables bound by ∀ and ∃ anywhere in the formula, sorted.
pub fn bound_variables(f: &Formula) -> Vec<String> {
    let mut out = BTreeSet::new();
    let mut pending = vec![f];
    while let Some(g) = pending.pop() {
        match g {
            Formula::Forall(v, body) | Formula::Exists(v, body) => {
                out.insert(v.clone());
                pending.push(body);
            }
            Formula::And(args) | Formula::Or(args) => pending.extend(args.iter()),
            Formula::Rel(_) => {}
        }
    }
    out.into_iter().collect()
}

/// Whether the formula quantifies a variable.
pub fn has_quantifier(f: &Formula) -> bool {
    !bound_variables(f).is_empty()
}

/// The free symbols of a formula (bound variables excluded within their scope), sorted.
pub fn formula_free_symbols(store: &mut ExpressionStore, f: &Formula) -> Res<Vec<String>> {
    fn walk(store: &mut ExpressionStore, g: &Formula, bound: &BTreeSet<String>, out: &mut BTreeSet<String>) -> Res<()> {
        store.ctx.tick(1)?;
        match g {
            Formula::Rel(r) => {
                for s in store.free_symbols(&[r.lhs, r.rhs])? {
                    if !bound.contains(&s) {
                        out.insert(s);
                    }
                }
            }
            Formula::And(args) | Formula::Or(args) => {
                for a in args {
                    walk(store, a, bound, out)?;
                }
            }
            Formula::Forall(v, body) | Formula::Exists(v, body) => {
                let mut inner = bound.clone();
                inner.insert(v.clone());
                walk(store, body, &inner, out)?;
            }
        }
        Ok(())
    }
    let mut out = BTreeSet::new();
    walk(store, f, &BTreeSet::new(), &mut out)?;
    Ok(out.into_iter().collect())
}

/// Disjunctive normal form of a conjunction of quantifier-free formulas: the list of conjunctions whose union is the
/// formula. It is built under the budget only (every conjunction is charged), never truncated.
pub fn disjunctive_form(store: &mut ExpressionStore, formulas: &[Formula]) -> Res<Vec<Vec<Relation>>> {
    fn product(store: &mut ExpressionStore, a: &[Vec<Relation>], b: &[Vec<Relation>]) -> Res<Vec<Vec<Relation>>> {
        let mut out = Vec::new();
        for x in a {
            for y in b {
                store.ctx.tick(1)?;
                store.ctx.allocate((x.len() + y.len()) as u64)?;
                out.push(x.iter().chain(y).copied().collect());
            }
        }
        Ok(out)
    }
    fn of(store: &mut ExpressionStore, f: &Formula) -> Res<Vec<Vec<Relation>>> {
        store.ctx.tick(1)?;
        match f {
            Formula::Rel(r) => Ok(vec![vec![*r]]),
            Formula::Or(args) => {
                let mut out = Vec::new();
                for a in args {
                    out.extend(of(store, a)?);
                }
                Ok(out)
            }
            Formula::And(args) => {
                let mut parts = Vec::with_capacity(args.len());
                for a in args {
                    parts.push(of(store, a)?);
                }
                let mut acc = vec![Vec::new()];
                for next in parts {
                    acc = product(store, &acc, &next)?;
                }
                Ok(acc)
            }
            _ => Err(crate::core::execution::EqError {
                code: Code::InvalidInput,
                reason: "a quantifier in a quantifier-free form",
            }),
        }
    }
    let mut parts = Vec::with_capacity(formulas.len());
    for f in formulas {
        parts.push(of(store, f)?);
    }
    let mut acc = vec![Vec::new()];
    for next in parts {
        acc = product(store, &acc, &next)?;
    }
    Ok(acc)
}
