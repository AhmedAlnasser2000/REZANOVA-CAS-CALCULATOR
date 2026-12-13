// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `trig-domain`: the natural domain of tan and of the inverse sine and cosine of the target (port of
//! `periodic/normal-form.ts`). tan u needs cos u ≠ 0; asin u and acos u need 1 − u ≥ 0 and 1 + u ≥ 0
//! (EQUIVALENT_UNDER_CONDITIONS). sin, cos and atan are total.

use std::collections::BTreeSet;

use crate::core::execution::Res;
use crate::core::representation::expression::{ExpressionStore, Func, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, RelationProblem, condition_key, with_changes,
};
use crate::core::representation::transform::{EquivalenceKind, TransformRecord, TransformRule, TransformStep};

use crate::core::generators::normal_form::{depends_on, expressions_of, replay, step};

fn trig_conditions(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let x = p.targets[0].clone();
    let mut out = Vec::new();
    for n in s.postorder(&expressions_of(p))? {
        let Node::Apply { func, arg } = s.node(n).clone() else {
            continue;
        };
        if !depends_on(s, arg, &x)? {
            continue;
        }
        if func == Func::Tan {
            out.push(Condition::unary(ConditionKind::Nonzero, s.cos(arg)?));
        }
        if matches!(func, Func::Asin | Func::Acos) {
            let one = s.integer(1)?;
            out.push(Condition::unary(ConditionKind::Nonnegative, s.sub(one, arg)?));
            let one = s.integer(1)?;
            out.push(Condition::unary(ConditionKind::Nonnegative, s.add(&[one, arg])?));
        }
    }
    Ok(out)
}

fn missing(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let mut have: BTreeSet<String> = p.conditions.iter().map(|c| condition_key(s, c)).collect();
    let mut out = Vec::new();
    for c in trig_conditions(s, p)? {
        if have.insert(condition_key(s, &c)) {
            out.push(c);
        }
    }
    Ok(out)
}

/// `trig-domain`.
pub struct TrigDomain;

impl TransformRule for TrigDomain {
    fn id(&self) -> &'static str {
        "trig-domain"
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
            "trig-domain",
            problem,
            out,
            EquivalenceKind::EquivalentUnderConditions,
            added,
            "missing-trig-domain-conditions",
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
