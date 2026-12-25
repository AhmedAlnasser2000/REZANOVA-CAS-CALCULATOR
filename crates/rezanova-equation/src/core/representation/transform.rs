// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Transform records and the proof log (port of `representation/transform.ts`). Each solving step is recorded with
//! its equivalence kind, the conditions it adds or removes, and the progress measure that decreased (or the fact that
//! it reached a fresh state). A verifier, separate from whatever produced the log, replays it: structural checks
//! first, then each rule's own semantic checker.

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::Rational;
use crate::core::execution::{Code, EqError, Res, demand};
use crate::core::insertion::InsertionMap;
use crate::core::representation::expression::{ExpressionStore, js_compare};
use crate::core::representation::relation::{
    Condition, ConditionKind, Op, Relation, RelationProblem, condition_key, with_changes,
};

/// How a step relates its input and outputs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EquivalenceKind {
    /// Same solutions.
    Equivalent,
    /// Same solutions under the added conditions.
    EquivalentUnderConditions,
    /// Every solution survives; candidates need a substitution check.
    ForwardOnly,
    /// The input is the union of the outputs.
    BranchDecomposition,
}

impl EquivalenceKind {
    /// The kind's name in TypeScript.
    pub fn name(self) -> &'static str {
        match self {
            EquivalenceKind::Equivalent => "EQUIVALENT",
            EquivalenceKind::EquivalentUnderConditions => "EQUIVALENT_UNDER_CONDITIONS",
            EquivalenceKind::ForwardOnly => "FORWARD_ONLY",
            EquivalenceKind::BranchDecomposition => "BRANCH_DECOMPOSITION",
        }
    }
}

/// An obligation a step leaves to the verifier (only `substitution-check`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obligation {
    /// Candidates must be substituted back.
    SubstitutionCheck,
}

impl Obligation {
    /// The obligation's name in TypeScript.
    pub fn name(self) -> &'static str {
        "substitution-check"
    }
}

/// How a step shows progress.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// A lexicographic measure decreased.
    Measure,
    /// It reached a state not reached before.
    FreshState,
}

impl Progress {
    /// The justification's name in TypeScript.
    pub fn name(self) -> &'static str {
        match self {
            Progress::Measure => "measure",
            Progress::FreshState => "fresh-state",
        }
    }
}

/// A lexicographic measure over nonnegative integers: `after` must be smaller than `before`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProgressMeasure {
    /// Its name.
    pub name: String,
    /// Before the step.
    pub before: Vec<BigInt>,
    /// After the step.
    pub after: Vec<BigInt>,
}

/// One output of a step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformOutput {
    /// The output state's hash.
    pub state: String,
    /// Conditions added.
    pub added: Vec<Condition>,
    /// Conditions removed.
    pub removed: Vec<Condition>,
}

/// A recorded step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransformRecord {
    /// The rule's id.
    pub rule: String,
    /// The input state's hash.
    pub from: String,
    /// The outputs.
    pub to: Vec<TransformOutput>,
    /// The equivalence kind.
    pub kind: EquivalenceKind,
    /// The progress justification.
    pub progress: Progress,
    /// The measure.
    pub measure: ProgressMeasure,
    /// The obligations.
    pub obligations: Vec<Obligation>,
}

/// W2e step 2 (spec §8.6, decision 79): a zero-dimensional system's rational univariate representation, handed by
/// the solver to the verifier as a claim the verifier proves exactly (`systems::rur_check`). It stays in memory with
/// the outcome and never enters the answer document.
#[derive(Clone, Debug)]
pub struct RurClaim {
    /// f, monic and square-free, of degree D (ascending coefficients).
    pub f: Vec<Rational>,
    /// g₁ = f′, the coordinates' common denominator.
    pub g1: Vec<Rational>,
    /// gᵥ for every variable of the system (auxiliary ones included): xᵥ = gᵥ(τ)/g₁(τ) at each root τ of f.
    pub g: Vec<Vec<Rational>>,
    /// The separating element t = Σ cᵥ·xᵥ.
    pub cs: Vec<Rational>,
    /// Each target coordinate's eliminant: a monic square-free polynomial vanishing at that coordinate of every
    /// solution.
    pub eliminants: Vec<Vec<Rational>>,
}

/// A proof log: the root state, every state by hash (in insertion order) and the records.
#[derive(Clone, Debug)]
pub struct ProofLog {
    /// The root state's hash.
    pub root: String,
    /// Every state, by hash.
    pub states: InsertionMap<String, RelationProblem>,
    /// The records, in order.
    pub records: Vec<TransformRecord>,
    /// W2e step 2 (decision 79): a polynomial system's representation, claimed for the verifier; in memory only.
    pub rur: Option<std::sync::Arc<RurClaim>>,
    /// W2e step 3 (decisions 85, 86): the recipe of the signature run that certified the system's basis, which the
    /// verifier follows over ℚ; in memory only.
    pub recipe: Option<std::sync::Arc<Vec<crate::core::systems::signature::Step>>>,
    /// W2e step 4 (decisions 88, 95): a decomposed answer's split claim, which the verifier replays; in memory only.
    pub split: Option<std::sync::Arc<crate::core::systems::positive::SplitClaim>>,
    /// W3a task 1: a system with parameters that the decomposition decided, which the decomposition's own verifier
    /// checks (it proves any answer of such a problem, so the mark only picks the verifier); in memory only.
    pub by_cad: bool,
    /// W3a task 4: an answer decided with the problem's constants as letters and put back at their values, which the
    /// checker of constants beside letters proves; in memory only.
    pub beside_constants: bool,
}

/// A step: its record and its output problems.
#[derive(Clone, Debug)]
pub struct TransformStep {
    /// The record.
    pub record: TransformRecord,
    /// The outputs, in the record's order.
    pub outputs: Vec<RelationProblem>,
}

/// A transform rule: its step on a problem, and the semantic re-validation of a recorded step.
pub trait TransformRule: Sync {
    /// The rule's id.
    fn id(&self) -> &'static str;
    /// The step this rule takes on `problem`, or None when it does not apply.
    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>>;
    /// Semantic re-validation of a recorded step, independent of how it was produced.
    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool>;
}

/// Builds a proof log step by step.
#[derive(Clone, Debug)]
pub struct ProofLogBuilder {
    states: InsertionMap<String, RelationProblem>,
    records: Vec<TransformRecord>,
    /// The root state's hash.
    pub root: String,
}

impl ProofLogBuilder {
    /// A log starting at `root`.
    pub fn new(root: &RelationProblem) -> ProofLogBuilder {
        let mut states = InsertionMap::new();
        states.insert(root.hash.clone(), root.clone());
        ProofLogBuilder {
            states,
            records: Vec::new(),
            root: root.hash.clone(),
        }
    }

    /// Appends a step.
    pub fn append(&mut self, step: TransformStep) -> Res<()> {
        demand(
            step.outputs.len() == step.record.to.len(),
            Code::InvalidInput,
            "outputs do not match the record",
        )?;
        for (i, p) in step.outputs.into_iter().enumerate() {
            demand(
                p.hash == step.record.to[i].state,
                Code::InvalidInput,
                "output state hash",
            )?;
            self.states.insert(p.hash.clone(), p);
        }
        self.records.push(step.record);
        Ok(())
    }

    /// The finished log.
    pub fn build(&self) -> ProofLog {
        ProofLog {
            root: self.root.clone(),
            states: self.states.clone(),
            records: self.records.clone(),
            rur: None,
            recipe: None,
            split: None,
            by_cad: false,
            beside_constants: false,
        }
    }
}

fn lex_less(a: &[BigInt], b: &[BigInt]) -> bool {
    for (x, y) in a.iter().zip(b) {
        if x != y {
            return x < y;
        }
    }
    false
}

fn join_big(v: &[BigInt]) -> String {
    v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")
}

/// Whether two records are the same step.
pub fn records_equal(store: &ExpressionStore, a: &TransformRecord, b: &TransformRecord) -> bool {
    let conditions = |list: &[Condition]| {
        list.iter()
            .map(|c| condition_key(store, c))
            .collect::<Vec<_>>()
            .join(";")
    };
    a.rule == b.rule
        && a.from == b.from
        && a.kind == b.kind
        && a.progress == b.progress
        && a.measure.name == b.measure.name
        && join_big(&a.measure.before) == join_big(&b.measure.before)
        && join_big(&a.measure.after) == join_big(&b.measure.after)
        && a.obligations == b.obligations
        && a.to.len() == b.to.len()
        && a.to.iter().zip(&b.to).all(|(t, u)| {
            t.state == u.state
                && conditions(&t.added) == conditions(&u.added)
                && conditions(&t.removed) == conditions(&u.removed)
        })
}

/// What a replayed log establishes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerificationReport {
    /// The number of records.
    pub records: usize,
    /// States reached by a FORWARD_ONLY step: their candidates need a substitution check.
    pub substitution_checks: Vec<String>,
    /// The leaves.
    pub leaves: Vec<String>,
}

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// Replays a proof log. Any failure is `verification-failed` naming the broken property.
pub fn verify_proof_log(
    store: &mut ExpressionStore,
    log: &ProofLog,
    rules: &[&dyn TransformRule],
) -> Res<VerificationReport> {
    if log.states.get(&log.root).is_none() {
        return fail("root state missing");
    }
    for (hash, state) in log.states.iter() {
        store.ctx.tick(1)?;
        if with_changes(store, state, |_| {})?.hash != *hash || state.hash != *hash {
            return fail("state hash does not match its content");
        }
    }
    let mut reached: BTreeSet<String> = BTreeSet::from([log.root.clone()]);
    let mut expanded: BTreeSet<String> = BTreeSet::new();
    let mut checks: Vec<String> = Vec::new();
    for record in &log.records {
        store.ctx.tick(1)?;
        let Some(from) = log.states.get(&record.from) else {
            return fail("record starts from an unknown state");
        };
        if !reached.contains(&record.from) {
            return fail("chain discontinuity: record starts from an unreached state");
        }
        let count_ok = if record.kind == EquivalenceKind::BranchDecomposition {
            record.to.len() >= 2
        } else {
            record.to.len() == 1
        };
        if !count_ok {
            return fail("wrong number of outputs for the equivalence kind");
        }
        let mut outputs = Vec::new();
        for t in &record.to {
            match log.states.get(&t.state) {
                Some(s) => outputs.push(s.clone()),
                None => return fail("record reaches an unknown state"),
            }
        }
        let from_keys: BTreeSet<String> = from.conditions.iter().map(|c| condition_key(store, c)).collect();
        for (t, out) in record.to.iter().zip(&outputs) {
            if out.domain != from.domain || out.targets.join(",") != from.targets.join(",") {
                return fail("domain or targets changed");
            }
            let added: Vec<String> = t.added.iter().map(|c| condition_key(store, c)).collect();
            let removed: Vec<String> = t.removed.iter().map(|c| condition_key(store, c)).collect();
            if added.iter().any(|k| from_keys.contains(k)) || removed.iter().any(|k| !from_keys.contains(k)) {
                return fail("condition bookkeeping: added or removed condition inconsistent with the input");
            }
            let mut expected: BTreeSet<String> = from_keys.iter().filter(|k| !removed.contains(k)).cloned().collect();
            expected.extend(added.iter().cloned());
            let actual: Vec<String> = out.conditions.iter().map(|c| condition_key(store, c)).collect();
            if actual.len() != expected.len() || actual.iter().any(|k| !expected.contains(k)) {
                return fail("condition bookkeeping: output conditions differ");
            }
            if record.kind == EquivalenceKind::Equivalent && (!added.is_empty() || !removed.is_empty()) {
                return fail("an EQUIVALENT step changed conditions");
            }
        }
        if record.kind == EquivalenceKind::EquivalentUnderConditions && record.to.iter().all(|t| t.added.is_empty()) {
            return fail("EQUIVALENT_UNDER_CONDITIONS without added conditions");
        }
        if record.kind == EquivalenceKind::ForwardOnly && !record.obligations.contains(&Obligation::SubstitutionCheck) {
            return fail("FORWARD_ONLY step without a substitution obligation");
        }
        match record.progress {
            Progress::Measure => {
                let m = &record.measure;
                if m.name.is_empty()
                    || m.before.is_empty()
                    || m.before.len() != m.after.len()
                    || m.before.iter().chain(&m.after).any(|v| v.is_negative())
                {
                    return fail("malformed progress measure");
                }
                if !lex_less(&m.after, &m.before) {
                    return fail("progress measure did not decrease");
                }
            }
            Progress::FreshState => {
                if record.to.iter().any(|t| reached.contains(&t.state)) {
                    return fail("fresh-state step returned to a reached state");
                }
            }
        }
        let Some(rule) = rules.iter().find(|r| r.id() == record.rule) else {
            return fail("no checker for the rule");
        };
        let from = from.clone();
        if !rule.check(store, &from, &outputs, record)? {
            return fail("a rule rejected its step");
        }
        expanded.insert(record.from.clone());
        for t in &record.to {
            reached.insert(t.state.clone());
            if record.obligations.contains(&Obligation::SubstitutionCheck) {
                checks.push(t.state.clone());
            }
        }
    }
    let mut leaves: Vec<String> = reached.into_iter().filter(|h| !expanded.contains(h)).collect();
    leaves.sort_by(|a, b| js_compare(a, b));
    let mut substitution_checks: Vec<String> = checks.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
    substitution_checks.sort_by(|a, b| js_compare(a, b));
    Ok(VerificationReport {
        records: log.records.len(),
        substitution_checks,
        leaves,
    })
}

// ---- the two machinery-exercising rules of this gate ----

fn is_zero_expr(store: &ExpressionStore, id: crate::core::representation::expression::ExprId) -> bool {
    matches!(store.number_value(id), Some(v) if v.num.is_zero())
}

/// A relation is in zero form when it compares one expression with 0 (`e op 0`; either side for = and ≠).
fn in_zero_form(store: &ExpressionStore, r: &Relation) -> bool {
    is_zero_expr(store, r.rhs) || (r.op.is_equality() && is_zero_expr(store, r.lhs))
}

pub(crate) fn single_step(
    rule: &str,
    from: &RelationProblem,
    out: RelationProblem,
    added: Vec<Condition>,
    kind: EquivalenceKind,
    measure: ProgressMeasure,
) -> TransformStep {
    let record = TransformRecord {
        rule: rule.to_string(),
        from: from.hash.clone(),
        to: vec![TransformOutput {
            state: out.hash.clone(),
            added,
            removed: Vec::new(),
        }],
        kind,
        progress: Progress::Measure,
        measure,
        obligations: Vec::new(),
    };
    TransformStep {
        record,
        outputs: vec![out],
    }
}

/// lhs op rhs ⇔ lhs − rhs op 0 (same value set and natural domain).
pub struct MoveToZero;

impl TransformRule for MoveToZero {
    fn id(&self) -> &'static str {
        "move-to-zero"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        let pending = problem.relations.iter().filter(|r| !in_zero_form(store, r)).count();
        if pending == 0 {
            return Ok(None);
        }
        let zero = store.integer(0)?;
        let mut relations = Vec::new();
        for r in &problem.relations {
            relations.push(if in_zero_form(store, r) {
                *r
            } else {
                Relation {
                    op: r.op,
                    lhs: store.sub(r.lhs, r.rhs)?,
                    rhs: zero,
                }
            });
        }
        let out = with_changes(store, problem, |input| input.relations = relations)?;
        let remaining = out.relations.iter().filter(|r| !in_zero_form(store, r)).count();
        let measure = ProgressMeasure {
            name: "relations-not-in-zero-form".into(),
            before: vec![BigInt::from(pending as u64)],
            after: vec![BigInt::from(remaining as u64)],
        };
        Ok(Some(single_step(
            "move-to-zero",
            problem,
            out,
            Vec::new(),
            EquivalenceKind::Equivalent,
            measure,
        )))
    }

    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool> {
        let again = self.apply(store, from)?;
        Ok(
            matches!(again, Some(a) if outputs.len() == 1 && a.outputs[0].hash == outputs[0].hash && records_equal(store, &a.record, record)),
        )
    }
}

/// t = t and t ≤ t hold exactly where t is defined: drop them, keeping `in-domain(t)` as a condition unless t is
/// total.
pub struct DropIdenticalSides;

impl TransformRule for DropIdenticalSides {
    fn id(&self) -> &'static str {
        "drop-identical-sides"
    }

    fn apply(&self, store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<TransformStep>> {
        let dropped: Vec<Relation> = problem
            .relations
            .iter()
            .filter(|r| matches!(r.op, Op::Eq | Op::Le) && r.lhs == r.rhs)
            .copied()
            .collect();
        if dropped.is_empty() {
            return Ok(None);
        }
        let mut have: BTreeSet<String> = problem.conditions.iter().map(|c| condition_key(store, c)).collect();
        let mut added = Vec::new();
        for r in &dropped {
            if store.is_total(r.lhs) {
                continue;
            }
            let c = Condition::unary(ConditionKind::InDomain, r.lhs);
            if have.insert(condition_key(store, &c)) {
                added.push(c);
            }
        }
        let relations: Vec<Relation> = problem
            .relations
            .iter()
            .filter(|r| !dropped.contains(r))
            .copied()
            .collect();
        let mut conditions = problem.conditions.clone();
        conditions.extend(added.iter().copied());
        let out = with_changes(store, problem, |input| {
            input.relations = relations;
            input.conditions = conditions;
        })?;
        let measure = ProgressMeasure {
            name: "relation-count".into(),
            before: vec![BigInt::from(problem.relations.len() as u64)],
            after: vec![BigInt::from(out.relations.len() as u64)],
        };
        let kind = if added.is_empty() {
            EquivalenceKind::Equivalent
        } else {
            EquivalenceKind::EquivalentUnderConditions
        };
        Ok(Some(single_step(
            "drop-identical-sides",
            problem,
            out,
            added,
            kind,
            measure,
        )))
    }

    fn check(
        &self,
        store: &mut ExpressionStore,
        from: &RelationProblem,
        outputs: &[RelationProblem],
        record: &TransformRecord,
    ) -> Res<bool> {
        let again = self.apply(store, from)?;
        Ok(
            matches!(again, Some(a) if outputs.len() == 1 && a.outputs[0].hash == outputs[0].hash && records_equal(store, &a.record, record)),
        )
    }
}

/// The two rules of the representation gate.
pub static GATE_RULES: [&dyn TransformRule; 2] = [&MoveToZero, &DropIdenticalSides];
