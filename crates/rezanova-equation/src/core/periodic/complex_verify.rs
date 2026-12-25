// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent check of a complex outcome of slice 4 (port of `periodic/complex-verify.ts`):
//! - the proof log replays with the complex rules; one leaf, in final form;
//! - evidence against the original relations and conditions before anything is re-derived: every point, and the
//!   members of every family at several parameter values allowed by its constraints, satisfy them (exactly when the
//!   residual is decidable, otherwise its enclosure contains 0 at high precision); members excluded by a constraint
//!   violate them;
//! - re-deciding the leaf gives the same canonical set (or empty).

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::prover::refute_at;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{
    EquationOutcome, SolutionSet, assert_outcome, normalize_set, set_key, value_expression,
};
use crate::core::representation::transform::verify_proof_log;

use super::complex::{ComplexDecision, decide_complex_leaf};
use super::complex_rules::COMPLEX_PIPELINE;
use super::rectangular::{ZeroTest, complex_bounds, complex_is_zero};
use super::repeats::{slope_of, steps_to_repeat};

const RESIDUAL_BITS: u64 = 192;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    Holds,
    Fails,
    Unknown,
}

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

/// The checker has no method here: neither proven, tested nor refuted (EQUATION-CHECK1).
fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

/// e = 0 (eq) or e ≠ 0 (ne) at a point: exact when decidable, else from a residual enclosure.
fn atom(store: &mut ExpressionStore, e: ExprId, op: Op) -> Res<Check> {
    match complex_is_zero(store, e)? {
        ZeroTest::Undefined => return Ok(Check::Fails),
        ZeroTest::Unknown => {}
        z => {
            return Ok(if (z == ZeroTest::Zero) == (op == Op::Eq) {
                Check::Holds
            } else {
                Check::Fails
            });
        }
    }
    let Some((re, im)) = complex_bounds(store, e, RESIDUAL_BITS)? else {
        return Ok(Check::Unknown);
    };
    let contains_zero =
        !re.lo.num.is_positive() && !re.hi.num.is_negative() && !im.lo.num.is_positive() && !im.hi.num.is_negative();
    Ok(match (op == Op::Eq, contains_zero) {
        (_, true) => Check::Unknown,
        (true, false) => Check::Fails,
        (false, false) => Check::Holds,
    })
}

fn problem_atoms(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Vec<(ExprId, Op)>> {
    let mut out = Vec::new();
    for r in &problem.relations {
        if matches!(r.op, Op::Eq | Op::Ne) {
            out.push((store.sub(r.lhs, r.rhs)?, r.op));
        }
    }
    for c in &problem.conditions {
        match c.kind {
            ConditionKind::Nonzero => out.push((c.expr, Op::Ne)),
            ConditionKind::NotEqual => out.push((store.sub(c.expr, c.other.expect("binary"))?, Op::Ne)),
            ConditionKind::Equal => out.push((store.sub(c.expr, c.other.expect("binary"))?, Op::Eq)),
            _ => {}
        }
    }
    Ok(out)
}

/// Integer assignments of the parameters: every combination of −2 … 2 (one parameter) or −1 … 1 (several).
fn assignments(count: usize) -> Vec<Vec<i64>> {
    let range: Vec<i64> = if count == 1 {
        vec![-2, -1, 0, 1, 2]
    } else {
        vec![-1, 0, 1]
    };
    let mut out: Vec<Vec<i64>> = vec![Vec::new()];
    for _ in 0..count {
        out = out
            .into_iter()
            .flat_map(|a| {
                range.iter().map(move |&v| {
                    let mut b = a.clone();
                    b.push(v);
                    b
                })
            })
            .collect();
    }
    out
}

/// Whether exact parameter constraints hold at an integer assignment.
fn constraints_hold(
    store: &mut ExpressionStore,
    constraints: &[Condition],
    at: &BTreeMap<String, ExprId>,
) -> Res<bool> {
    for c in constraints {
        let e = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        let s = store.substitute(e, at)?;
        let Some(v) = store.number_value(s) else {
            continue;
        };
        let ok = match c.kind {
            ConditionKind::Nonzero | ConditionKind::NotEqual => !v.num.is_zero(),
            ConditionKind::Equal => v.num.is_zero(),
            ConditionKind::Positive => v.num.is_positive(),
            ConditionKind::Nonnegative => !v.num.is_negative(),
            ConditionKind::InDomain => true,
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

struct Members {
    atoms: Vec<(ExprId, Op)>,
    x: String,
}

impl Members {
    fn at(&self, store: &mut ExpressionStore, p: ExprId) -> Res<Vec<Check>> {
        let mut out = Vec::with_capacity(self.atoms.len());
        for &(e, op) in &self.atoms {
            let s = store.substitute(e, &BTreeMap::from([(self.x.clone(), p)]))?;
            out.push(atom(store, s, op)?);
        }
        Ok(out)
    }

    /// A contradiction at the value p.
    fn refuted<T>(&self, store: &mut ExpressionStore, p: ExprId, reason: &'static str) -> Res<T> {
        refute_at(store, std::slice::from_ref(&self.x), &[p])?;
        fail(reason)
    }

    /// The members put back into the problem: proven when every point is decided exactly; a family with infinitely many
    /// members is tested at a few of them.
    fn visit(&self, store: &mut ExpressionStore, set: &SolutionSet) -> Res<Evidence> {
        let mut found = Evidence::Proven;
        match set {
            SolutionSet::Finite { points, .. } => {
                for p in points {
                    let id = value_expression(store, &p[0])?;
                    let checks = self.at(store, id)?;
                    if checks.contains(&Check::Fails) {
                        return self.refuted(store, id, "a point of the answer does not satisfy the rows");
                    }
                    found = found.and(Evidence::proven_if(!checks.contains(&Check::Unknown)));
                }
                Ok(found)
            }
            SolutionSet::Cofinite { except, .. } => {
                for p in except {
                    let id = value_expression(store, &p[0])?;
                    if !self.at(store, id)?.contains(&Check::Fails) {
                        return self.refuted(store, id, "a value the answer leaves out satisfies the rows");
                    }
                }
                Ok(found)
            }
            SolutionSet::Union(sets) => {
                for s in sets {
                    found = found.and(self.visit(store, s)?);
                }
                Ok(found)
            }
            SolutionSet::Periodic {
                values,
                integer_parameters,
                constraints,
                ..
            } => {
                // One integer k, c + k·T, and every row repeats after m steps: k = 0, …, m − 1 are all of them.
                if let [k] = integer_parameters.as_slice()
                    && constraints.is_empty()
                    && let Some(step) = slope_of(store, values[0], k)?
                {
                    let rows: Vec<ExprId> = self.atoms.iter().map(|a| a.0).collect();
                    if let Some(m) = steps_to_repeat(store, &rows, &self.x, step)? {
                        for j in 0..m {
                            let at = BTreeMap::from([(k.clone(), store.integer(j)?)]);
                            let member = store.substitute(values[0], &at)?;
                            let checks = self.at(store, member)?;
                            if checks.contains(&Check::Fails) {
                                return self.refuted(
                                    store,
                                    member,
                                    "a member of the answer's family does not satisfy the rows",
                                );
                            }
                            found = found.and(Evidence::proven_if(!checks.contains(&Check::Unknown)));
                        }
                        return Ok(found);
                    }
                }
                for assignment in assignments(integer_parameters.len()) {
                    let mut map = BTreeMap::new();
                    for (i, n) in integer_parameters.iter().enumerate() {
                        map.insert(n.clone(), store.integer(BigInt::from(assignment[i]))?);
                    }
                    let member = store.substitute(values[0], &map)?;
                    if constraints_hold(store, constraints, &map)? {
                        if self.at(store, member)?.contains(&Check::Fails) {
                            return self.refuted(
                                store,
                                member,
                                "a member of the answer's family does not satisfy the rows",
                            );
                        }
                    } else if !self.at(store, member)?.contains(&Check::Fails) {
                        return self.refuted(store, member, "a value the answer leaves out satisfies the rows");
                    }
                }
                Ok(Evidence::Tested)
            }
            _ => no_method("there is no check for this kind of answer over the complex numbers"),
        }
    }
}

/// The points of an answer over ℂ put back into the problem: proven when each is decided exactly.
pub fn put_back(store: &mut ExpressionStore, problem: &RelationProblem, set: &SolutionSet) -> Res<Evidence> {
    let atoms = problem_atoms(store, problem)?;
    let x = problem.targets[0].clone();
    Members { atoms, x }.visit(store, set)
}

/// Checks a complex closed-form outcome; a failure is `verification-failed` naming the broken property.
pub fn verify_complex_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let (proof, set) = match outcome {
        EquationOutcome::Solved { set, proof } => (proof, Some(set)),
        EquationOutcome::Empty { proof } => (proof, None),
        _ => return Ok(Evidence::Proven),
    };
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    let report = verify_proof_log(store, proof, &COMPLEX_PIPELINE)?;
    if report.leaves.len() != 1 {
        return fail("expected exactly one leaf");
    }
    let Some(leaf) = proof.states.get(&report.leaves[0]).cloned() else {
        return fail("leaf state missing");
    };
    for rule in COMPLEX_PIPELINE {
        if rule.apply(store, &leaf)?.is_some() {
            return fail("leaf is not in final form");
        }
    }
    let Some(set) = set else {
        if !matches!(decide_complex_leaf(store, &leaf)?, ComplexDecision::Empty) {
            return fail("claimed empty, but the leaf has solutions");
        }
        return Ok(Evidence::Proven);
    };
    let claimed = normalize_set(store, set, Domain::Complex)?;
    let evidence = put_back(store, problem, &claimed)?;
    let decided = match decide_complex_leaf(store, &leaf)? {
        ComplexDecision::Refused { .. } => return no_method("a row could not be decided a second time"),
        ComplexDecision::Empty => return fail("the answer has solutions where the exact method finds none"),
        ComplexDecision::Set(s) => s,
    };
    let again = normalize_set(store, &decided, Domain::Complex)?;
    if set_key(store, &claimed)? != set_key(store, &again)? {
        return fail("the answer differs from the one the exact method gives when it runs again");
    }
    Ok(evidence)
}
