// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Rules of the complex families (slice 4, part B), equivalences over ℂ with principal values (port of
//! `periodic/complex-rules.ts`):
//! - `complex-kernel-normal-form` (EQUIVALENT): b^u → exp(u·Log b) for a nonzero constant b and a target-dependent u
//!   (the principal power, by user decision); sin u, cos u, tan u → rational expressions in exp(±i·u) (tan keeps its
//!   poles: its denominator becomes a natural-domain condition).
//! - `complex-log-domain` (EQUIVALENT_UNDER_CONDITIONS): log u needs u ≠ 0.
//!
//! The real log, power, radical and trig rules never apply over ℂ.

use std::collections::{BTreeMap, BTreeSet};

use crate::core::decision::rules::NaturalDomain;
use crate::core::execution::Res;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Relation, RelationProblem, condition_key, with_changes,
};
use crate::core::representation::transform::{
    EquivalenceKind, MoveToZero, TransformRecord, TransformRule, TransformStep,
};

use super::rectangular::{ZeroTest, complex_is_zero, principal_log};
use crate::core::generators::normal_form::{depends_on, expressions_of, replay, step};

fn rewrite_node(store: &mut ExpressionStore, id: ExprId, x: &str) -> Res<Option<ExprId>> {
    match store.node(id).clone() {
        Node::Pow { base, exponent } if depends_on(store, exponent, x)? && !depends_on(store, base, x)? => {
            if complex_is_zero(store, base)? != ZeroTest::Nonzero {
                return Ok(None);
            }
            match principal_log(store, base)? {
                None => Ok(None),
                Some(l) => {
                    let m = store.mul(&[exponent, l])?;
                    store.exp(m).map(Some)
                }
            }
        }
        Node::Apply { func, arg }
            if matches!(func, Func::Sin | Func::Cos | Func::Tan) && depends_on(store, arg, x)? =>
        {
            let i = store.constant("i")?;
            let iu = store.mul(&[i, arg])?;
            let w = store.exp(iu)?;
            let minus = store.neg(iu)?;
            let w_inv = store.exp(minus)?;
            let two = store.integer(2)?;
            let i = store.constant("i")?;
            let two_i = store.mul(&[two, i])?;
            let minus_one = store.integer(-1)?;
            let inv = store.pow(two_i, minus_one)?;
            let d = store.sub(w, w_inv)?;
            let sin = store.mul(&[inv, d])?;
            let half = store.fraction(1, 2)?;
            let s = store.add(&[w, w_inv])?;
            let cos = store.mul(&[half, s])?;
            Ok(Some(match func {
                Func::Sin => sin,
                Func::Cos => cos,
                _ => {
                    let d = store.sub(w, w_inv)?;
                    let i = store.constant("i")?;
                    let s = store.add(&[w, w_inv])?;
                    let den = store.mul(&[i, s])?;
                    store.div(d, den)?
                }
            }))
        }
        _ => Ok(None),
    }
}

fn normalize(store: &mut ExpressionStore, id: ExprId, x: &str) -> Res<(ExprId, usize)> {
    let mut mapped: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    let mut rewrites = 0;
    for n in store.postorder(&[id])? {
        let m = |c: &ExprId| mapped[c];
        let mut out = match store.node(n).clone() {
            Node::Add(args) => {
                let a: Vec<ExprId> = args.iter().map(m).collect();
                store.add(&a)?
            }
            Node::Mul(args) => {
                let a: Vec<ExprId> = args.iter().map(m).collect();
                store.mul(&a)?
            }
            Node::Pow { base, exponent } => store.pow(m(&base), m(&exponent))?,
            Node::Apply { func, arg } => store.apply(func, m(&arg))?,
            _ => n,
        };
        loop {
            store.ctx.tick(1)?;
            match rewrite_node(store, out, x)? {
                Some(r) if r != out => {
                    rewrites += 1;
                    out = r;
                }
                _ => break,
            }
        }
        mapped.insert(n, out);
    }
    Ok((mapped[&id], rewrites))
}

fn normalize_problem(
    s: &mut ExpressionStore,
    problem: &RelationProblem,
) -> Res<(Vec<Relation>, Vec<Condition>, usize)> {
    let x = problem.targets[0].clone();
    let mut rewrites = 0;
    let mut norm = |s: &mut ExpressionStore, id: ExprId| -> Res<ExprId> {
        let (out, r) = normalize(s, id, &x)?;
        rewrites += r;
        Ok(out)
    };
    let mut relations = Vec::new();
    for r in &problem.relations {
        let lhs = norm(s, r.lhs)?;
        let rhs = norm(s, r.rhs)?;
        relations.push(Relation { op: r.op, lhs, rhs });
    }
    let mut conditions = Vec::new();
    for c in &problem.conditions {
        let expr = norm(s, c.expr)?;
        let other = match c.other {
            Some(o) => Some(norm(s, o)?),
            None => None,
        };
        conditions.push(Condition {
            kind: c.kind,
            expr,
            other,
        });
    }
    Ok((relations, conditions, rewrites))
}

/// `complex-kernel-normal-form`.
pub struct ComplexKernelNormalForm;

impl TransformRule for ComplexKernelNormalForm {
    fn id(&self) -> &'static str {
        "complex-kernel-normal-form"
    }

    fn apply(&self, s: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        if problem.domain != Domain::Complex || problem.targets.len() != 1 {
            return Ok(None);
        }
        let (relations, conditions, rewrites) = normalize_problem(s, problem)?;
        if rewrites == 0 {
            return Ok(None);
        }
        let out = with_changes(s, problem, |i| {
            i.relations = relations;
            i.conditions = conditions;
        })?;
        let before: BTreeSet<String> = problem.conditions.iter().map(|c| condition_key(s, c)).collect();
        let after: BTreeSet<String> = out.conditions.iter().map(|c| condition_key(s, c)).collect();
        // Rewritten conditions (same meaning) are recorded as removed and added.
        let added: Vec<Condition> = out
            .conditions
            .iter()
            .filter(|c| !before.contains(&condition_key(s, c)))
            .copied()
            .collect();
        let removed: Vec<Condition> = problem
            .conditions
            .iter()
            .filter(|c| !after.contains(&condition_key(s, c)))
            .copied()
            .collect();
        let kind = if added.is_empty() {
            EquivalenceKind::Equivalent
        } else {
            EquivalenceKind::EquivalentUnderConditions
        };
        let after_rewrites = normalize_problem(s, &out)?.2;
        let mut record = step(
            "complex-kernel-normal-form",
            problem,
            out,
            kind,
            added,
            "non-normal-complex-kernels",
            rewrites,
            after_rewrites,
        );
        record.record.to[0].removed = removed;
        Ok(Some(record))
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

fn log_conditions(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let x = p.targets[0].clone();
    let mut have: BTreeSet<String> = p.conditions.iter().map(|c| condition_key(s, c)).collect();
    let mut out = Vec::new();
    for n in s.postorder(&expressions_of(p))? {
        let Node::Apply { func: Func::Log, arg } = s.node(n).clone() else {
            continue;
        };
        if !depends_on(s, arg, &x)? {
            continue;
        }
        let c = Condition::unary(ConditionKind::Nonzero, arg);
        if have.insert(condition_key(s, &c)) {
            out.push(c);
        }
    }
    Ok(out)
}

/// `complex-log-domain`.
pub struct ComplexLogDomain;

impl TransformRule for ComplexLogDomain {
    fn id(&self) -> &'static str {
        "complex-log-domain"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        if problem.domain != Domain::Complex || problem.targets.len() != 1 {
            return Ok(None);
        }
        let added = log_conditions(store, problem)?;
        if added.is_empty() {
            return Ok(None);
        }
        let mut conditions = problem.conditions.clone();
        conditions.extend(added.iter().copied());
        let out = with_changes(store, problem, |i| i.conditions = conditions)?;
        let after = log_conditions(store, &out)?.len();
        let before = added.len();
        Ok(Some(step(
            "complex-log-domain",
            problem,
            out,
            EquivalenceKind::EquivalentUnderConditions,
            added,
            "missing-complex-log-conditions",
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

/// Kernel normal form, log domain, denominators (tan poles included), zero form.
pub static COMPLEX_PIPELINE: [&dyn TransformRule; 4] =
    [&ComplexKernelNormalForm, &ComplexLogDomain, &NaturalDomain, &MoveToZero];
