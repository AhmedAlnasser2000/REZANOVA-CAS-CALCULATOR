// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `radical-domain`: the natural domain of real radicals of the target (port of `constraints/normal-form.ts`).
//! u^{p/q} (reduced, q ≥ 2) needs u ≥ 0 when q is even, and u ≠ 0 when p < 0 (EQUIVALENT_UNDER_CONDITIONS). Odd roots
//! of negative numbers are real.

use std::collections::BTreeSet;

use crate::core::execution::Res;
use crate::core::representation::expression::{ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, RelationProblem, condition_key, with_changes,
};
use crate::core::representation::transform::{EquivalenceKind, TransformRecord, TransformRule, TransformStep};

use crate::core::generators::normal_form::{depends_on, expressions_of, replay, step};

fn radical_conditions(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let x = p.targets[0].clone();
    let mut out = Vec::new();
    for n in s.postorder(&expressions_of(p))? {
        let Node::Pow { base, exponent } = s.node(n).clone() else {
            continue;
        };
        if !depends_on(s, base, &x)? {
            continue;
        }
        let Some(r) = s.number_value(exponent).cloned() else {
            continue;
        };
        if r.den.is_one() {
            continue;
        }
        if r.den.is_even() {
            out.push(Condition::unary(ConditionKind::Nonnegative, base));
        }
        if r.num.is_negative() {
            out.push(Condition::unary(ConditionKind::Nonzero, base));
        }
    }
    Ok(out)
}

fn missing(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let mut have: BTreeSet<String> = p.conditions.iter().map(|c| condition_key(s, c)).collect();
    let mut out = Vec::new();
    for c in radical_conditions(s, p)? {
        if have.insert(condition_key(s, &c)) {
            out.push(c);
        }
    }
    Ok(out)
}

/// `radical-domain`.
pub struct RadicalDomain;

impl TransformRule for RadicalDomain {
    fn id(&self) -> &'static str {
        "radical-domain"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        if problem.domain != Domain::Real || problem.targets.len() != 1 {
            return Ok(None);
        }
        let added = missing(store, problem)?;
        if added.is_empty() {
            return Ok(None);
        }
        let mut conditions = problem.conditions.clone();
        conditions.extend(added.iter().copied());
        let out = with_changes(store, problem, |i| i.conditions = conditions)?;
        let after = missing(store, &out)?.len();
        let before = added.len();
        Ok(Some(step(
            "radical-domain",
            problem,
            out,
            EquivalenceKind::EquivalentUnderConditions,
            added,
            "missing-radical-domain-conditions",
            before,
            after,
        )))
    }

    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool> {
        replay(self, store, from, outputs, record)
    }
}
