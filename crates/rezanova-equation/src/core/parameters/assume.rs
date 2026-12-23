// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Assumptions (port of `core/parameters/assume.ts`; PORT2b ported the path without assumptions, W0C-1 PORT4 the
//! rest): relations on the parameters only, entered beside a problem (a > 0 beside x² = a).
//!
//! The problem is decided without them; then every case whose conditions cannot hold together with the assumptions is
//! dropped, and every case condition the assumptions imply is removed. Decisions are exact, by the prover the checker
//! uses too (`parameters/prover.rs`); a condition on several parameters whose expression is c·∏ pᵢ^eᵢ is decided here
//! from the signs each pᵢ can take.
//!
//! Anything else is kept as it is (still true, possibly vacuous), and the result is marked incomplete.

use rezanova_bigint::BigInt;

use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::insertion::InsertionMap;
use crate::core::parameters::prover::{Held, Implied, all_hold, can_hold, implies, written};
use crate::core::parameters::solve::simplify_cases;
use crate::core::parameters::specialize::instantiate;
use crate::core::parameters::tidy::tidy_conditions;
use crate::core::parameters::verify::{Values, cases_of, same_set};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, Relation, RelationProblem, condition_negation,
};
use crate::core::representation::solution_set::{Case, EquationOutcome, SolutionSet, normalize_set, set_key};

/// An outcome with assumptions applied, and whether every decision was exact.
pub struct AssumedOutcome {
    /// The outcome.
    pub outcome: EquationOutcome,
    /// Whether nothing was left undecided.
    pub complete: bool,
}

fn expr_of(store: &mut ExpressionStore, c: &Condition) -> Res<ExprId> {
    match c.other {
        Some(o) => store.sub(c.expr, o),
        None => Ok(c.expr),
    }
}

fn free(store: &mut ExpressionStore, c: &Condition) -> Res<Vec<String>> {
    let e = expr_of(store, c)?;
    store.free_symbols(&[e])
}

/// An assumption as a condition (canonical relations are eq, ne, lt and le) (`assumptionCondition`).
pub fn assumption_condition(store: &mut ExpressionStore, r: &Relation) -> Res<Condition> {
    Ok(match r.op {
        Op::Eq => Condition::binary(ConditionKind::Equal, r.lhs, r.rhs),
        Op::Ne => Condition::binary(ConditionKind::NotEqual, r.lhs, r.rhs),
        Op::Lt => Condition::unary(ConditionKind::Positive, store.sub(r.rhs, r.lhs)?),
        Op::Le => Condition::unary(ConditionKind::Nonnegative, store.sub(r.rhs, r.lhs)?),
        Op::Gt => Condition::unary(ConditionKind::Positive, store.sub(r.lhs, r.rhs)?),
        Op::Ge => Condition::unary(ConditionKind::Nonnegative, store.sub(r.lhs, r.rhs)?),
    })
}

/// Whether the conditions can hold together; `None` when the prover does not answer (`satisfiable`).
pub fn satisfiable(store: &mut ExpressionStore, conditions: &[Condition], domain: Domain) -> Res<Option<bool>> {
    Ok(match can_hold(store, conditions, domain)? {
        Held::Never => Some(false),
        Held::At(_) => Some(true),
        Held::Unknown => None,
    })
}

/// c·∏ pᵢ^eᵢ with integer eᵢ ≠ 0: the sign of c and the powers, or `None` (`monomial`).
fn monomial(store: &ExpressionStore, id: ExprId) -> Option<(i32, Vec<(String, BigInt)>)> {
    let factors = match store.node(id) {
        Node::Mul(args) => args.clone(),
        _ => vec![id],
    };
    let mut sign = 1;
    let mut powers = Vec::new();
    for f in factors {
        if let Some(q) = store.number_value(f) {
            if q.num.is_zero() {
                return None;
            }
            sign *= if q.num.is_negative() { -1 } else { 1 };
            continue;
        }
        match store.node(f) {
            Node::Symbol(name) => powers.push((name.clone(), BigInt::ONE)),
            Node::Pow { base, exponent } => {
                let Node::Symbol(name) = store.node(*base) else {
                    return None;
                };
                let e = store.number_value(*exponent)?;
                if !e.den.is_one() || e.num.is_zero() {
                    return None;
                }
                powers.push((name.clone(), e.num.clone()));
            }
            _ => return None,
        }
    }
    Some((sign, powers))
}

/// A value of the monomial: a sign, or undefined (a zero to a negative power).
#[derive(Clone, Copy, PartialEq, Eq)]
enum MonoValue {
    Sign(i32),
    Undefined,
}

/// Truth of a monomial condition over every combination of possible signs: `Some(true)`, `Some(false)` or `None`
/// (mixed) (`monomialTruth`).
fn monomial_truth(
    store: &mut ExpressionStore,
    c: &Condition,
    signs: &InsertionMap<String, Vec<i32>>,
) -> Res<Option<bool>> {
    if c.kind == ConditionKind::InDomain {
        return Ok(None);
    }
    let e = expr_of(store, c)?;
    let Some((sign, powers)) = monomial(store, e) else {
        return Ok(None);
    };
    if powers.iter().any(|(p, _)| !signs.contains_key(p)) {
        return Ok(None);
    }
    let mut values = vec![MonoValue::Sign(sign)];
    for (p, e) in &powers {
        store.ctx.tick(values.len() as u64)?;
        let mut next = Vec::new();
        for v in &values {
            for s in signs.get(p).expect("known") {
                let w = match v {
                    MonoValue::Undefined => MonoValue::Undefined,
                    _ if *s == 0 && e.is_negative() => MonoValue::Undefined,
                    MonoValue::Sign(v) => MonoValue::Sign(
                        v * if *s == 0 {
                            0
                        } else if *s < 0 && !e.is_even() {
                            -1
                        } else {
                            1
                        },
                    ),
                };
                if !next.contains(&w) {
                    next.push(w);
                }
            }
        }
        values = next;
    }
    let truth: Vec<bool> = values
        .iter()
        .map(|v| match v {
            MonoValue::Undefined => false,
            MonoValue::Sign(v) => match c.kind {
                ConditionKind::Positive => *v > 0,
                ConditionKind::Nonnegative => *v >= 0,
                ConditionKind::Nonzero | ConditionKind::NotEqual => *v != 0,
                ConditionKind::Equal => *v == 0,
                ConditionKind::InDomain => false,
            },
        })
        .collect();
    Ok(if truth.iter().all(|t| *t) {
        Some(true)
    } else if truth.iter().any(|t| *t) {
        None
    } else {
        Some(false)
    })
}

fn single(store: &mut ExpressionStore, c: &Condition) -> Res<bool> {
    Ok(free(store, c)?.len() <= 1)
}

/// The conditions of `cs` about the parameter of `c` alone (`group`).
fn group(store: &mut ExpressionStore, cs: &[Condition], c: &Condition) -> Res<Vec<Condition>> {
    let own = free(store, c)?;
    let mut out = Vec::new();
    for k in cs {
        if !single(store, k)? {
            continue;
        }
        if !free(store, k)?.iter().all(|s| own.contains(s)) {
            continue;
        }
        if own.len() == 1 || free(store, k)?.is_empty() {
            out.push(*k);
        }
    }
    Ok(out)
}

/// The kept conditions of one case and whether every decision was exact, or `None` when the case cannot hold under
/// the assumptions (`prune`).
fn prune(
    store: &mut ExpressionStore,
    conditions: &[Condition],
    assumptions: &[Condition],
    domain: Domain,
) -> Res<Option<(Vec<Condition>, bool)>> {
    let mut complete = true;
    let all: Vec<Condition> = conditions.iter().chain(assumptions).copied().collect();
    // One group per parameter: the case is dropped when a group cannot hold.
    let mut exprs = Vec::with_capacity(all.len());
    for c in &all {
        exprs.push(expr_of(store, c)?);
    }
    for p in store.free_symbols(&exprs)? {
        let mut own = Vec::new();
        for c in &all {
            if single(store, c)? && free(store, c)?.contains(&p) {
                own.push(*c);
            }
        }
        if own.is_empty() {
            continue;
        }
        match satisfiable(store, &own, domain)? {
            Some(false) => return Ok(None),
            None => complete = false,
            Some(true) => {}
        }
    }
    let mut closed = Vec::new();
    for c in &all {
        if free(store, c)?.is_empty() {
            closed.push(*c);
        }
    }
    if satisfiable(store, &closed, domain)? == Some(false) {
        return Ok(None);
    }
    let mut kept: Vec<usize> = (0..conditions.len()).collect();
    for (ci, c) in conditions.iter().enumerate() {
        store.ctx.tick(1)?;
        let mut rest: Vec<Condition> = kept.iter().filter(|&&k| k != ci).map(|&k| conditions[k]).collect();
        rest.extend(assumptions.iter().copied());
        if single(store, c)? {
            let not = condition_negation(store, c)?;
            let s = match not {
                Some(not) => {
                    let mut g = group(store, &rest, c)?;
                    g.push(not);
                    satisfiable(store, &g, domain)?
                }
                None => None,
            };
            match s {
                Some(false) => kept.retain(|&k| k != ci),
                None => complete = false,
                Some(true) => {}
            }
            continue;
        }
        // Several parameters: the signs each one can take under the single-parameter conditions.
        let mut signs: InsertionMap<String, Vec<i32>> = InsertionMap::new();
        for p in free(store, c)? {
            let mut own = Vec::new();
            for k in &rest {
                if single(store, k)? && free(store, k)?.contains(&p) {
                    own.push(*k);
                }
            }
            let x = store.symbol(&p)?;
            let zero = store.integer(BigInt::ZERO)?;
            let mut possible = Vec::new();
            for s in [-1, 0, 1] {
                let extra = if s == 0 {
                    Condition::binary(ConditionKind::Equal, x, zero)
                } else {
                    Condition::unary(ConditionKind::Positive, if s > 0 { x } else { store.neg(x)? })
                };
                let mut cs = own.clone();
                cs.push(extra);
                if satisfiable(store, &cs, domain)? != Some(false) {
                    possible.push(s);
                }
            }
            signs.insert(p, possible);
        }
        let mut t = if domain == Domain::Real {
            monomial_truth(store, c, &signs)?
        } else {
            None
        };
        if t.is_none() && domain == Domain::Real {
            // Coupled conditions: decided by the decomposition — implied when its negation cannot hold with the rest,
            // impossible when it cannot hold with them.
            let not = condition_negation(store, c)?;
            let mut relevant = Vec::new();
            for k in &rest {
                if !free(store, k)?.is_empty() {
                    relevant.push(*k);
                }
            }
            let with = |extra: Condition| {
                let mut cs = relevant.clone();
                cs.push(extra);
                cs
            };
            if let Some(n) = not
                && satisfiable(store, &with(n), domain)? == Some(false)
            {
                t = Some(true);
            } else if satisfiable(store, &with(*c), domain)? == Some(false) {
                t = Some(false);
            } else if let Some(n) = not
                && satisfiable(store, &with(n), domain)? == Some(true)
            {
                continue;
            }
        }
        match t {
            Some(false) => return Ok(None),
            Some(true) => kept.retain(|&k| k != ci),
            None => complete = false,
        }
    }
    Ok(Some((kept.into_iter().map(|k| conditions[k]).collect(), complete)))
}

fn is_empty(s: &SolutionSet) -> bool {
    matches!(s, SolutionSet::Finite { points, .. } if points.is_empty())
}

/// Apply assumptions to a decided outcome (see the module comment). Non-case answers are unchanged (`assumeOutcome`).
pub fn assume_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
    outcome: &EquationOutcome,
) -> Res<AssumedOutcome> {
    let (cases_in, proof) = match outcome {
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            proof,
        } if !assumptions.is_empty() => (cases, proof),
        _ => {
            return Ok(AssumedOutcome {
                outcome: outcome.clone(),
                complete: true,
            });
        }
    };
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    let mut cases = Vec::new();
    let mut complete = true;
    let domain = problem.domain;
    let mut decide = |s: &mut ExpressionStore, cs: &[Condition]| satisfiable(s, cs, domain);
    for c in cases_in {
        let Some((kept, done)) = prune(store, &c.conditions, &given, domain)? else {
            continue;
        };
        complete &= done;
        // TIDY1 step 2: factors whose sign the assumptions fix are dropped, each rewrite certified equivalent.
        let conditions = tidy_conditions(store, &kept, &given, &mut decide)?;
        cases.push(Case {
            conditions,
            set: c.set.clone(),
        });
    }
    let cases = simplify_cases(store, &cases)?;
    let proof = proof.clone();
    if cases.iter().all(|c| is_empty(&c.set)) {
        return Ok(AssumedOutcome {
            outcome: EquationOutcome::Empty { proof },
            complete,
        });
    }
    if cases.len() == 1 && cases[0].conditions.is_empty() {
        return Ok(AssumedOutcome {
            outcome: EquationOutcome::Solved {
                set: normalize_set(store, &cases[0].set, domain)?,
                proof,
            },
            complete,
        });
    }
    Ok(AssumedOutcome {
        outcome: EquationOutcome::Solved {
            set: normalize_set(store, &SolutionSet::CaseTree(cases), domain)?,
            proof,
        },
        complete,
    })
}

/// Whether the assumptions can hold together: false only when that is decided exactly (`assumptionsSatisfiable`).
pub fn assumptions_satisfiable(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
) -> Res<bool> {
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    let mut exprs = Vec::with_capacity(given.len());
    for c in &given {
        exprs.push(expr_of(store, c)?);
    }
    for p in store.free_symbols(&exprs)? {
        let mut own = Vec::new();
        for c in &given {
            let f = free(store, c)?;
            if f.len() == 1 && f[0] == p {
                own.push(*c);
            }
        }
        if satisfiable(store, &own, problem.domain)? == Some(false) {
            return Ok(false);
        }
    }
    let mut closed = Vec::new();
    for c in &given {
        if free(store, c)?.is_empty() {
            closed.push(*c);
        }
    }
    Ok(satisfiable(store, &closed, problem.domain)? != Some(false))
}

// ---- independent evidence ----

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

fn norm(store: &mut ExpressionStore, s: &SolutionSet, domain: Domain) -> Res<String> {
    let n = normalize_set(store, s, domain)?;
    set_key(store, &n)
}

/// Whether an assumed outcome changes nothing about a non-answer: TypeScript compares the two outcomes by identity,
/// and `assumeOutcome` returns a non-answer unchanged.
fn unchanged(full: &EquationOutcome, assumed: &EquationOutcome) -> bool {
    match (full, assumed) {
        (EquationOutcome::Undecided(a), EquationOutcome::Undecided(b))
        | (EquationOutcome::IncompleteImplementation(a), EquationOutcome::IncompleteImplementation(b))
        | (EquationOutcome::Unsupported(a), EquationOutcome::Unsupported(b)) => a == b,
        (EquationOutcome::Resource(a), EquationOutcome::Resource(b)) => a == b,
        _ => false,
    }
}

/// The full and the assumed answer as cases, with the assumptions, for the checker.
struct Assumed<'a> {
    domain: Domain,
    given: Vec<Condition>,
    full: &'a [Case],
    kept: &'a [Case],
    full_keys: Vec<String>,
    kept_keys: Vec<String>,
}

impl Assumed<'_> {
    /// The two answers compared at one point where the assumptions hold: exactly one kept case holds there, with the
    /// set of the full answer's case. A difference is a contradiction, written with the point's values. A point where
    /// the full answer itself has no single case, or a condition is not decided, says nothing.
    fn compare_at(&self, store: &mut ExpressionStore, at: &Values) -> Res<bool> {
        if all_hold(store, &self.given, at, self.domain)? != Some(true) {
            return Ok(false);
        }
        let mut holding = [Vec::new(), Vec::new()];
        for (which, cases) in [self.full, self.kept].into_iter().enumerate() {
            for (i, c) in cases.iter().enumerate() {
                match all_hold(store, &c.conditions, at, self.domain)? {
                    Some(true) => holding[which].push(i),
                    Some(false) => {}
                    None => return Ok(false),
                }
            }
        }
        let [&[f], kept] = [holding[0].as_slice(), holding[1].as_slice()] else {
            return Ok(false);
        };
        let reason = match kept {
            [k] if self.kept_keys[*k] == self.full_keys[f] => return Ok(true),
            [k] => {
                // Two written forms may still agree at the point.
                let a = instantiate(store, &self.kept[*k].set, at, self.domain)?;
                let b = instantiate(store, &self.full[f].set, at, self.domain)?;
                if let (Some(a), Some(b)) = (&a, &b)
                    && same_set(store, a, b)?
                {
                    return Ok(true);
                }
                "the answer under the assumptions differs from the full answer"
            }
            [] => "no case covers these values, which the assumptions allow",
            _ => "two cases with different answers hold for these values",
        };
        let values = written(store, at)?;
        store.ctx.refute(values);
        fail(reason)
    }

    /// Whether `given` and `from` imply every condition of `to`. A point where they do not is compared.
    fn implied(&self, store: &mut ExpressionStore, from: &[Condition], to: &[Condition]) -> Res<bool> {
        let mut known = self.given.clone();
        known.extend(from.iter().copied());
        for c in to {
            match implies(store, &known, c, self.domain)? {
                Implied::Yes => {}
                Implied::No(at) => {
                    self.compare_at(store, &at)?;
                    return Ok(false);
                }
                Implied::Unknown => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Whether the assumed answer equals the full one wherever the assumptions hold, given that the full answer's
    /// cases cover every value once:
    /// - every full case is impossible under the assumptions, or implies a kept case with the same set;
    /// - every kept case implies a full case with the same set, so it holds only there; otherwise no full case with
    ///   another set can hold with it.
    fn proven(&self, store: &mut ExpressionStore) -> Res<bool> {
        for (f, case) in self.full.iter().enumerate() {
            let mut with = self.given.clone();
            with.extend(case.conditions.iter().copied());
            match can_hold(store, &with, self.domain)? {
                Held::Never => continue,
                Held::At(at) => {
                    self.compare_at(store, &at)?;
                }
                Held::Unknown => {}
            }
            let mut found = false;
            for k in (0..self.kept.len()).filter(|&k| self.kept_keys[k] == self.full_keys[f]) {
                if self.implied(store, &case.conditions, &self.kept[k].conditions)? {
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(false);
            }
        }
        for (k, case) in self.kept.iter().enumerate() {
            let mut tied = false;
            for f in (0..self.full.len()).filter(|&f| self.full_keys[f] == self.kept_keys[k]) {
                if self.implied(store, &case.conditions, &self.full[f].conditions)? {
                    tied = true;
                    break;
                }
            }
            if tied {
                continue;
            }
            for f in (0..self.full.len()).filter(|&f| self.full_keys[f] != self.kept_keys[k]) {
                let mut both = self.given.clone();
                both.extend(case.conditions.iter().chain(&self.full[f].conditions).copied());
                match can_hold(store, &both, self.domain)? {
                    Held::Never => {}
                    Held::At(at) => {
                        self.compare_at(store, &at)?;
                        return Ok(false);
                    }
                    Held::Unknown => return Ok(false),
                }
            }
        }
        Ok(true)
    }

    /// One exact point inside each kept case, compared.
    fn tested(&self, store: &mut ExpressionStore) -> Res<()> {
        for case in self.kept {
            let mut with = self.given.clone();
            with.extend(case.conditions.iter().copied());
            let compared = match can_hold(store, &with, self.domain)? {
                Held::Never => true,
                Held::At(at) => self.compare_at(store, &at)?,
                Held::Unknown => false,
            };
            if !compared {
                return no_method("no exact value was found inside a case under the assumptions");
            }
        }
        Ok(())
    }
}

/// Evidence for an assumed outcome against the full (separately checked) outcome (`verifyAssumedOutcome`): proven when
/// the two agree wherever the assumptions hold (`Assumed::proven`), otherwise tested at one exact point inside each
/// kept case; re-deriving must give the same outcome in both.
pub fn verify_assumed_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    assumptions: &[Relation],
    full: &EquationOutcome,
    assumed: &EquationOutcome,
) -> Res<Evidence> {
    let domain = problem.domain;
    if !matches!(full, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        if !unchanged(full, assumed) {
            return fail("an assumed outcome changes a non-answer");
        }
        return Ok(Evidence::Proven);
    }
    if !matches!(assumed, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return fail("assumptions turned an answer into a non-answer");
    }
    let full_cases = cases_of(full, &problem.targets)?;
    let kept_cases = cases_of(assumed, &problem.targets)?;
    let mut given = Vec::with_capacity(assumptions.len());
    for r in assumptions {
        given.push(assumption_condition(store, r)?);
    }
    let keys = |store: &mut ExpressionStore, cases: &[Case]| -> Res<Vec<String>> {
        cases.iter().map(|c| norm(store, &c.set, domain)).collect()
    };
    let (full_keys, kept_keys) = (keys(store, &full_cases)?, keys(store, &kept_cases)?);
    let check = Assumed {
        domain,
        given,
        full: &full_cases,
        kept: &kept_cases,
        full_keys,
        kept_keys,
    };
    let evidence = Evidence::proven_if(check.proven(store)?);
    if evidence != Evidence::Proven {
        check.tested(store)?;
    }
    let again = assume_outcome(store, problem, assumptions, full)?.outcome;
    let differs = match (&again, assumed) {
        (EquationOutcome::Solved { set: x, .. }, EquationOutcome::Solved { set: y, .. }) => {
            norm(store, x, domain)? != norm(store, y, domain)?
        }
        _ => again.kind() != assumed.kind(),
    };
    if differs {
        return fail("re-deriving the assumed outcome differs");
    }
    Ok(evidence)
}
