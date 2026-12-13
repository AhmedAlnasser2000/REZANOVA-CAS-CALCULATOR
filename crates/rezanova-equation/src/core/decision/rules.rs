// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Transform rules of the polynomial decision slice, each with a checker that re-derives its step from the input
//! state (port of `decision/rules.ts`).
//!
//! - `natural-domain`: every base raised to a non-positive integer power must be nonzero; those conditions are added
//!   (EQUIVALENT_UNDER_CONDITIONS).
//! - `to-polynomial`: e op 0 with e = n/d becomes n op 0 for = and ≠, and n·d op 0 for < and ≤ (EQUIVALENT, given
//!   d ≠ 0 from recorded conditions).

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;

use crate::core::execution::Res;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Relation, RelationProblem, condition_key, with_changes,
};
use crate::core::representation::transform::{
    EquivalenceKind, MoveToZero, ProgressMeasure, TransformRecord, TransformRule, TransformStep, records_equal,
    single_step,
};

use super::rational_form::{Recognition, multiply_forms, polynomial_expression, rational_form};

/// Bases b of b^k with an integer k ≤ 0 anywhere in the expressions.
pub fn domain_bases(store: &mut ExpressionStore, roots: &[ExprId]) -> Res<Vec<ExprId>> {
    let mut out = Vec::new();
    for n in store.postorder(roots)? {
        if let Node::Pow { base, exponent } = store.node(n)
            && store
                .number_value(*exponent)
                .is_some_and(|e| e.den.is_one() && !e.num.is_positive())
        {
            out.push(*base);
        }
    }
    Ok(out)
}

fn problem_expressions(p: &RelationProblem) -> Vec<ExprId> {
    let mut out: Vec<ExprId> = p.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    out.extend(p.conditions.iter().flat_map(|c| c.exprs()));
    out
}

fn missing_domain_conditions(store: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let mut have: BTreeSet<String> = p.conditions.iter().map(|c| condition_key(store, c)).collect();
    let mut out = Vec::new();
    for base in domain_bases(store, &problem_expressions(p))? {
        let c = Condition::unary(ConditionKind::Nonzero, base);
        let key = condition_key(store, &c);
        if have.insert(key) {
            out.push(c);
        }
    }
    Ok(out)
}

fn check_again(
    rule: &dyn TransformRule,
    store: &mut ExpressionStore,
    from: &RelationProblem,
    outputs: &[RelationProblem],
    record: &TransformRecord,
) -> Res<bool> {
    let again = rule.apply(store, from)?;
    Ok(
        matches!(again, Some(a) if outputs.len() == 1 && a.outputs[0].hash == outputs[0].hash && records_equal(store, &a.record, record)),
    )
}

fn step(
    rule: &str,
    from: &RelationProblem,
    out: RelationProblem,
    kind: EquivalenceKind,
    added: Vec<Condition>,
    (measure, before, after): (&str, usize, usize),
) -> TransformStep {
    let measure = ProgressMeasure {
        name: measure.to_string(),
        before: vec![BigInt::from(before as u64)],
        after: vec![BigInt::from(after as u64)],
    };
    single_step(rule, from, out, added, kind, measure)
}

/// Adds the natural-domain conditions.
pub struct NaturalDomain;

impl TransformRule for NaturalDomain {
    fn id(&self) -> &'static str {
        "natural-domain"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        let added = missing_domain_conditions(store, problem)?;
        if added.is_empty() {
            return Ok(None);
        }
        let mut conditions = problem.conditions.clone();
        conditions.extend(added.iter().copied());
        let out = with_changes(store, problem, |input| input.conditions = conditions)?;
        let after = missing_domain_conditions(store, &out)?.len();
        let before = added.len();
        Ok(Some(step(
            "natural-domain",
            problem,
            out,
            EquivalenceKind::EquivalentUnderConditions,
            added,
            ("missing-domain-conditions", before, after),
        )))
    }

    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool> {
        check_again(self, store, from, outputs, record)
    }
}

fn is_zero(store: &ExpressionStore, id: ExprId) -> bool {
    store.number_value(id).is_some_and(|v| v.num.is_zero())
}

/// The polynomial relation for a zero-form relation, or None when the relation is not recognized.
fn polynomial_relation(store: &mut ExpressionStore, problem: &RelationProblem, r: &Relation) -> Res<Option<Relation>> {
    let x = problem.targets[0].clone();
    let e = if is_zero(store, r.rhs) {
        r.lhs
    } else if r.op.is_equality() && is_zero(store, r.lhs) {
        r.rhs
    } else {
        return Ok(None);
    };
    let Recognition::Form(f) = rational_form(store, e, &x)? else {
        return Ok(None);
    };
    let p = if r.op.is_equality() {
        f.num
    } else {
        multiply_forms(store, &f.num, &f.den)?
    };
    let lhs = polynomial_expression(store, &p, &x)?;
    let rhs = store.integer(0)?;
    Ok(Some(Relation { op: r.op, lhs, rhs }))
}

/// The conversion repeated to its fixed point: with expression coefficients the first pass can leave structural zeros
/// that the next pass collects, so a relation counts as converted only at the fixed point.
fn polynomial_fixed(store: &mut ExpressionStore, problem: &RelationProblem, r: &Relation) -> Res<Option<Relation>> {
    let Some(mut current) = polynomial_relation(store, problem, r)? else {
        return Ok(None);
    };
    let mut seen = BTreeSet::from([current.lhs]);
    loop {
        store.ctx.tick(1)?;
        let next = polynomial_relation(store, problem, &current)?;
        match next {
            Some(n) if n.lhs != current.lhs && !seen.contains(&n.lhs) => {
                seen.insert(n.lhs);
                current = n;
            }
            _ => return Ok(Some(current)),
        }
    }
}

fn pending_polynomial(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<usize> {
    let mut count = 0;
    for r in &problem.relations {
        if let Some(p) = polynomial_fixed(store, problem, r)?
            && p.lhs != r.lhs
            && p.lhs != r.rhs
        {
            count += 1;
        }
    }
    Ok(count)
}

/// Rewrites each relation into polynomial form.
pub struct ToPolynomial;

impl TransformRule for ToPolynomial {
    fn id(&self) -> &'static str {
        "to-polynomial"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        if problem.targets.len() != 1 || !missing_domain_conditions(store, problem)?.is_empty() {
            return Ok(None);
        }
        let mut converted = Vec::with_capacity(problem.relations.len());
        for r in &problem.relations {
            converted.push(polynomial_fixed(store, problem, r)?);
        }
        if converted.iter().any(Option::is_none) {
            return Ok(None);
        }
        let before = pending_polynomial(store, problem)?;
        if before == 0 {
            return Ok(None);
        }
        let relations: Vec<Relation> = converted.into_iter().map(|c| c.expect("converted")).collect();
        let out = with_changes(store, problem, |input| input.relations = relations)?;
        let after = pending_polynomial(store, &out)?;
        Ok(Some(step(
            "to-polynomial",
            problem,
            out,
            EquivalenceKind::Equivalent,
            Vec::new(),
            ("relations-not-polynomial", before, after),
        )))
    }

    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool> {
        check_again(self, store, from, outputs, record)
    }
}

/// The rules a polynomial proof log may use.
pub static POLYNOMIAL_RULES: [&dyn TransformRule; 3] = [&MoveToZero, &NaturalDomain, &ToPolynomial];
