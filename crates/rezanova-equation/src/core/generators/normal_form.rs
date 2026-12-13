// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Real-domain rules of the generators slice (port of `generators/normal-form.ts`).
//!
//! Convention (recorded in the spec): over ℝ, a power whose exponent depends on the target is defined only where its
//! base is positive, as in real analysis.
//!
//! - `log-domain` adds the natural domain of transcendental kernels: log v needs v > 0; f^g with the target in g needs
//!   f > 0; W₀(v) needs v ≥ −1/e; W₋₁(v) needs v ≥ −1/e and v < 0 (EQUIVALENT_UNDER_CONDITIONS).
//! - `real-power-normal-form` rewrites, with the same value on that domain: a^u → exp(u·log a) for a positive constant
//!   a or a target-dependent a; exp(u)^w → exp(u·w) (also for rational w); log(exp u) → u; exp(log v) → v when v > 0
//!   is recorded; (uⁿ)^{1/n} → |u| (n even) or u (n odd); |u|^{2k} → u^{2k} (EQUIVALENT over ℝ).

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::execution::{Code, Res};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Relation, RelationProblem, condition_key, with_changes,
};
use crate::core::representation::transform::{
    EquivalenceKind, ProgressMeasure, TransformRecord, TransformRule, TransformStep, records_equal, single_step,
};

/// Whether `id` mentions `variable`.
pub fn depends_on(store: &mut ExpressionStore, id: ExprId, variable: &str) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.iter().any(|s| s == variable))
}

/// Both sides of every relation, then every condition's expressions.
pub fn expressions_of(p: &RelationProblem) -> Vec<ExprId> {
    let mut out: Vec<ExprId> = p.relations.iter().flat_map(|r| [r.lhs, r.rhs]).collect();
    out.extend(p.conditions.iter().flat_map(|c| c.exprs()));
    out
}

fn positive_constant(store: &mut ExpressionStore, id: ExprId) -> Res<bool> {
    if !store.free_symbols(&[id])?.is_empty() {
        return Ok(false);
    }
    match real_sign(store, id) {
        Ok(s) => Ok(s == 1),
        Err(e) if e.code == Code::InvalidInput => Ok(false),
        Err(e) => Err(e),
    }
}

/// Domain conditions of the transcendental kernels (target-dependent ones only).
fn kernel_conditions(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let x = p.targets[0].clone();
    let mut out = Vec::new();
    for n in s.postorder(&expressions_of(p))? {
        match s.node(n).clone() {
            Node::Apply { func, arg } if depends_on(s, arg, &x)? => {
                let v = arg;
                let minus_one = s.integer(-1)?;
                let e = s.exp(minus_one)?;
                let threshold = s.add(&[v, e])?;
                if func == Func::Log {
                    out.push(Condition::unary(ConditionKind::Positive, v));
                }
                if func == Func::Lambertw {
                    out.push(Condition::unary(ConditionKind::Nonnegative, threshold));
                }
                if func == Func::Lambertwm1 {
                    out.push(Condition::unary(ConditionKind::Nonnegative, threshold));
                    let minus = s.neg(v)?;
                    out.push(Condition::unary(ConditionKind::Positive, minus));
                }
            }
            Node::Pow { base, exponent } if depends_on(s, exponent, &x)? && depends_on(s, base, &x)? => {
                out.push(Condition::unary(ConditionKind::Positive, base));
            }
            _ => {}
        }
    }
    Ok(out)
}

fn missing(s: &mut ExpressionStore, p: &RelationProblem) -> Res<Vec<Condition>> {
    let mut have: BTreeSet<String> = p.conditions.iter().map(|c| condition_key(s, c)).collect();
    let mut out = Vec::new();
    for c in kernel_conditions(s, p)? {
        if have.insert(condition_key(s, &c)) {
            out.push(c);
        }
    }
    Ok(out)
}

/// A one-output step with a single-number measure.
#[allow(clippy::too_many_arguments)]
pub fn step(
    rule: &str,
    from: &RelationProblem,
    out: RelationProblem,
    kind: EquivalenceKind,
    added: Vec<Condition>,
    measure: &str,
    before: usize,
    after: usize,
) -> TransformStep {
    let measure = ProgressMeasure {
        name: measure.to_string(),
        before: vec![BigInt::from(before as u64)],
        after: vec![BigInt::from(after as u64)],
    };
    single_step(rule, from, out, added, kind, measure)
}

/// The check of a deterministic one-output rule: apply it again and compare.
pub fn replay(
    rule: &dyn TransformRule,
    store: &mut ExpressionStore,
    from: &RelationProblem,
    outputs: &[RelationProblem],
    record: &TransformRecord,
) -> Res<bool> {
    let again = rule.apply(store, from)?;
    Ok(matches!(again, Some(a) if outputs.len() == 1
        && a.outputs[0].hash == outputs[0].hash
        && records_equal(store, &a.record, record)))
}

/// `log-domain`.
pub struct LogDomain;

impl TransformRule for LogDomain {
    fn id(&self) -> &'static str {
        "log-domain"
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
            "log-domain",
            problem,
            out,
            EquivalenceKind::EquivalentUnderConditions,
            added,
            "missing-kernel-domain-conditions",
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

/// One normal-form rewrite at a node, or None. Children are already normal.
fn rewrite_node(store: &mut ExpressionStore, id: ExprId, x: &str, positives: &BTreeSet<ExprId>) -> Res<Option<ExprId>> {
    match store.node(id).clone() {
        Node::Pow { base, exponent } if depends_on(store, exponent, x)? => {
            if let Node::Apply { func: Func::Exp, arg } = store.node(base).clone() {
                let m = store.mul(&[arg, exponent])?;
                return store.exp(m).map(Some);
            }
            if depends_on(store, base, x)? || positive_constant(store, base)? {
                let l = store.log(base)?;
                let m = store.mul(&[exponent, l])?;
                return store.exp(m).map(Some);
            }
            Ok(None)
        }
        Node::Pow { base, exponent } if depends_on(store, base, x)? => {
            let Some(r) = store.number_value(exponent).cloned() else {
                return Ok(None);
            };
            let b = store.node(base).clone();
            // (eᵘ)^r = e^{r·u} over ℝ (eᵘ > 0).
            if let Node::Apply { func: Func::Exp, arg } = b {
                let m = store.mul(&[exponent, arg])?;
                return store.exp(m).map(Some);
            }
            // (uⁿ)^{1/n} = |u| for even n and u for odd n, over ℝ.
            if r.num.is_one()
                && r.den > BigInt::ONE
                && let Node::Pow {
                    base: inner,
                    exponent: n,
                } = b
                && store.number_value(n).is_some_and(|v| v.num == r.den && v.den.is_one())
            {
                return if r.den.is_even() {
                    store.abs(inner).map(Some)
                } else {
                    Ok(Some(inner))
                };
            }
            // |u|^{2k} = u^{2k}.
            if r.den.is_one()
                && r.num.is_even()
                && !r.num.is_zero()
                && let Node::Apply { func: Func::Abs, arg } = b
            {
                return store.pow(arg, exponent).map(Some);
            }
            Ok(None)
        }
        Node::Apply { func, arg } if depends_on(store, arg, x)? => {
            let a = store.node(arg).clone();
            match (func, a) {
                (
                    Func::Log,
                    Node::Apply {
                        func: Func::Exp,
                        arg: inner,
                    },
                ) => Ok(Some(inner)),
                (
                    Func::Exp,
                    Node::Apply {
                        func: Func::Log,
                        arg: inner,
                    },
                ) if positives.contains(&inner) => Ok(Some(inner)),
                _ => Ok(None),
            }
        }
        _ => Ok(None),
    }
}

/// Normalize an expression bottom-up (explicit stack); counts the rewrites made.
pub fn normalize_real(
    store: &mut ExpressionStore,
    id: ExprId,
    x: &str,
    positives: &BTreeSet<ExprId>,
) -> Res<(ExprId, usize)> {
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
            match rewrite_node(store, out, x, positives)? {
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
    let positives: BTreeSet<ExprId> = problem
        .conditions
        .iter()
        .filter(|c| c.kind == ConditionKind::Positive)
        .map(|c| c.expr)
        .collect();
    let mut rewrites = 0;
    let mut norm = |s: &mut ExpressionStore, id: ExprId| -> Res<ExprId> {
        let (out, r) = normalize_real(s, id, &x, &positives)?;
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

/// `real-power-normal-form`.
pub struct RealPowerNormalForm;

impl TransformRule for RealPowerNormalForm {
    fn id(&self) -> &'static str {
        "real-power-normal-form"
    }

    fn apply(&self, s: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        if problem.domain != Domain::Real || problem.targets.len() != 1 {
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
        // Rewritten conditions are recorded as removed (old form) and added (normal form).
        let before: BTreeSet<String> = problem.conditions.iter().map(|c| condition_key(s, c)).collect();
        let after: BTreeSet<String> = out.conditions.iter().map(|c| condition_key(s, c)).collect();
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
        if !removed.is_empty() && added.is_empty() {
            return Ok(None);
        }
        let kind = if added.is_empty() {
            EquivalenceKind::Equivalent
        } else {
            EquivalenceKind::EquivalentUnderConditions
        };
        let after_rewrites = normalize_problem(s, &out)?.2;
        let mut record = step(
            "real-power-normal-form",
            problem,
            out,
            kind,
            added,
            "non-normal-real-powers",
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
