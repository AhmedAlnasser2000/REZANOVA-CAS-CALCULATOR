// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2e step 4c (`docs/architecture/equation/w2-spec.md` §8.10 item 4; decisions 91, 92): the gated triangular route.
//! It writes one closed piece V(J) from J's certified lex basis, in a split's variable order: the dependent targets
//! x₀…x_{d−1}, then the free targets U.
//!
//! - **Groups.** Each basis element belongs to its main variable, the first variable it involves (the largest in lex).
//!   An element whose main variable is xᵥ involves only xᵥ and later variables. So a point lies in V(J) exactly when,
//!   for every v, its xᵥ solves xᵥ's group at its later coordinates.
//! - **The gate.** Each group is solved for its target by the parameters gate (`decide_parametric_problem`), with the
//!   later variables as parameters: one call per group, symbolic in the later variables.
//! - **Composition.** From the last dependent back, every case of every group is combined with every branch of the
//!   later targets. The later values are substituted into the case's values and conditions. A case where every value
//!   works makes the target a free parameter of that branch (decision 92). So degenerate fibres are kept, and the
//!   piece is all of V(J), with no exclusion at h = 0.
//! - **Several equations** in one target are replaced by one, with its leading coefficient h ≠ 0 kept
//!   (`comprehensive.rs`; §8.13, decisions 94, 96). The part where h = 0 is a new system of the walk.
//! - **Refusals:** a value given by a root of degree ≥ 3, and a gate that does not decide.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::r_sign;
use crate::core::decide::decide_equation;
use crate::core::decision::rational_form::owners;
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::solve::decide_parametric_problem;
use crate::core::representation::evaluate::{Evaluation, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, relation_problem,
};
use crate::core::representation::solution_set::{Endpoint, EquationOutcome, PointValue, SolutionSet, value_expression};
use crate::core::systems::comprehensive::Reduction;
use crate::core::systems::groebner::{Poly, Term};
use crate::core::systems::polynomial::poly_expression;

/// The pieces of a closed piece V(J), or why it cannot be written.
#[derive(Clone, Debug)]
pub enum Gated {
    /// Parametric sets in target order, whose union is V(J) with the exclusions applied.
    Pieces(Vec<SolutionSet>),
    /// The refusal's reason.
    Refused(String),
}

fn refused(detail: &str) -> Gated {
    Gated::Refused(format!("{}: {detail} (follow-up ledger)", owners::SYSTEMS))
}

/// The main variable of `p`: the first one it involves (`n` for a constant).
pub fn main_variable(p: &[Term], n: usize) -> usize {
    p.iter()
        .map(|t| t.e.iter().position(|v| *v > 0).unwrap_or(n))
        .fold(n, usize::min)
}

fn whole_line(s: &SolutionSet) -> bool {
    matches!(s, SolutionSet::Intervals { intervals, .. }
        if intervals.len() == 1
            && matches!(intervals[0].lo, Endpoint::Infinity(_))
            && matches!(intervals[0].hi, Endpoint::Infinity(_)))
}

/// One branch of the composition: each variable's value (a dependent not yet reached keeps its symbol), the free
/// variables, and the conditions so far.
#[derive(Clone)]
struct Branch {
    values: Vec<ExprId>,
    free: Vec<usize>,
    conditions: Vec<Condition>,
}

fn substituted(store: &mut ExpressionStore, c: &Condition, env: &BTreeMap<String, ExprId>) -> Res<Condition> {
    let mut c = *c;
    c.expr = store.substitute(c.expr, env)?;
    if let Some(o) = c.other {
        c.other = Some(store.substitute(o, env)?);
    }
    Ok(c)
}

/// A condition with no free symbol, decided: `Some(true)` holds, `Some(false)` fails, `None` when it involves a symbol
/// or is not exactly a rational number.
fn decided(store: &mut ExpressionStore, c: &Condition, domain: Domain) -> Res<Option<bool>> {
    let mut roots = vec![c.expr];
    roots.extend(c.other);
    if !store.free_symbols(&roots)?.is_empty() {
        return Ok(None);
    }
    let id = match c.other {
        Some(o) => {
            let minus = store.neg(o)?;
            store.add(&[c.expr, minus])?
        }
        None => c.expr,
    };
    let Evaluation::Exact(ExactValue::Rational(q)) = evaluate_exact(store, id, domain)? else {
        return Ok(None);
    };
    let sign = r_sign(&mut store.ctx, &q)?;
    Ok(Some(match c.kind {
        ConditionKind::Nonzero | ConditionKind::NotEqual => sign != 0,
        ConditionKind::Equal => sign == 0,
        ConditionKind::Positive => sign > 0,
        ConditionKind::Nonnegative => sign >= 0,
        ConditionKind::InDomain => return Ok(None),
    }))
}

/// The gate's cases for one group: `Ok(None)` for an empty group (the target is free), `Err` with a refusal.
fn group_cases(
    store: &mut ExpressionStore,
    domain: Domain,
    group: &[&Poly],
    names: &[String],
    v: usize,
    reductions: &[Reduction],
) -> Res<Result<Option<Vec<ParamCase>>, Gated>> {
    if group.is_empty() {
        return Ok(Ok(None));
    }
    // Several equations: the comprehensive system's one equation, with its leading coefficient h ≠ 0 (§8.13).
    let mut conditions = Vec::new();
    let equations: Vec<&Poly> = if group.len() > 1 {
        let Some(r) = reductions.iter().find(|r| r.v == v) else {
            return Ok(Err(refused(
                "a target with several equations in a positive-dimensional piece (decision 94)",
            )));
        };
        if let Some(h) = &r.h {
            conditions.push(Condition::unary(
                ConditionKind::Nonzero,
                poly_expression(store, h, names)?,
            ));
        }
        vec![&r.g]
    } else {
        group.to_vec()
    };
    let mut relations = Vec::with_capacity(equations.len());
    for p in equations {
        let lhs = poly_expression(store, p, names)?;
        let rhs = store.integer(BigInt::ZERO)?;
        relations.push(Relation { op: Op::Eq, lhs, rhs });
    }
    let mut input = ProblemInput::new(domain, relations, vec![names[v].clone()]);
    input.conditions = conditions;
    let sub = relation_problem(store, input)?;
    // A group in its target alone (no later variable) is an ordinary equation.
    let outcome = if sub.parameters.is_empty() {
        decide_equation(store, &sub)?
    } else {
        decide_parametric_problem(store, &sub)?
    };
    Ok(match outcome {
        EquationOutcome::Empty { .. } => Ok(Some(Vec::new())),
        EquationOutcome::Solved {
            set: SolutionSet::CaseTree(cases),
            ..
        } => Ok(Some(cases)),
        EquationOutcome::Solved { set, .. } => Ok(Some(vec![ParamCase {
            conditions: Vec::new(),
            set,
        }])),
        EquationOutcome::Undecided(r)
        | EquationOutcome::IncompleteImplementation(r)
        | EquationOutcome::Unsupported(r) => Err(Gated::Refused(r)),
        EquationOutcome::Resource(_) => Err(Gated::Refused(format!("{}: a resource stop", owners::SYSTEMS))),
    })
}

/// Step 4c: the closed piece V(J) from J's certified lex basis `lex`, in the split's `order` (target indices; the
/// first `d` are dependent). `exclusions` are the problem's ≠ conditions over the target names, applied to every
/// piece.
#[allow(clippy::too_many_arguments)]
pub fn gated_pieces(
    store: &mut ExpressionStore,
    targets: &[String],
    domain: Domain,
    lex: &[Poly],
    order: &[usize],
    d: usize,
    exclusions: &[Condition],
    reductions: &[Reduction],
) -> Res<Gated> {
    let n = order.len();
    let names: Vec<String> = order.iter().map(|&j| targets[j].clone()).collect();
    let mut groups: Vec<Vec<&Poly>> = vec![Vec::new(); d];
    for g in lex {
        let v = main_variable(g, n);
        if v >= d {
            return Ok(refused("a piece whose free targets are not independent"));
        }
        groups[v].push(g);
    }
    let mut cases = Vec::with_capacity(d);
    for (v, group) in groups.iter().enumerate() {
        match group_cases(store, domain, group, &names, v, reductions)? {
            Ok(c) => cases.push(c),
            Err(refusal) => return Ok(refusal),
        }
    }
    let mut symbols = Vec::with_capacity(n);
    for name in &names {
        symbols.push(store.symbol(name)?);
    }
    let mut branches = vec![Branch {
        values: symbols.clone(),
        free: (d..n).collect(),
        conditions: Vec::new(),
    }];
    for v in (0..d).rev() {
        let mut next = Vec::new();
        for br in branches {
            let Some(list) = &cases[v] else {
                let mut b = br;
                b.free.push(v);
                next.push(b);
                continue;
            };
            let env: BTreeMap<String, ExprId> = (v + 1..d).map(|w| (names[w].clone(), br.values[w])).collect();
            for case in list {
                let mut conditions = br.conditions.clone();
                for c in &case.conditions {
                    conditions.push(substituted(store, c, &env)?);
                }
                let set = &case.set;
                if whole_line(set) || matches!(set, SolutionSet::Cofinite { .. }) {
                    let mut b = br.clone();
                    b.free.push(v);
                    b.conditions = conditions;
                    if let SolutionSet::Cofinite { except, .. } = set {
                        for p in except {
                            let e = value_expression(store, &p[0])?;
                            let e = store.substitute(e, &env)?;
                            b.conditions
                                .push(Condition::binary(ConditionKind::NotEqual, symbols[v], e));
                        }
                    }
                    next.push(b);
                    continue;
                }
                let SolutionSet::Finite { points, .. } = set else {
                    return Ok(refused(&format!("a {} set for a dependent target", set.kind())));
                };
                for p in points {
                    if matches!(p[0], PointValue::Root(_)) {
                        return Ok(refused("a dependent target given by a root of degree ≥ 3"));
                    }
                    let e = value_expression(store, &p[0])?;
                    let mut b = br.clone();
                    b.values[v] = store.substitute(e, &env)?;
                    b.conditions = conditions.clone();
                    next.push(b);
                }
            }
        }
        branches = next;
    }
    let mut pieces = Vec::with_capacity(branches.len());
    for br in branches {
        let mut values = vec![symbols[0]; n];
        for (i, &j) in order.iter().enumerate() {
            values[j] = br.values[i];
        }
        let env: BTreeMap<String, ExprId> = targets.iter().cloned().zip(values.iter().copied()).collect();
        let mut all = br.conditions;
        for c in exclusions {
            all.push(substituted(store, c, &env)?);
        }
        // Constant conditions are decided: a true one is dropped, and a false one removes the branch.
        let mut constraints = Vec::with_capacity(all.len());
        let mut empty = false;
        for c in all {
            match decided(store, &c, domain)? {
                Some(true) => {}
                Some(false) => empty = true,
                None => constraints.push(c),
            }
        }
        if empty {
            continue;
        }
        let mut free: Vec<usize> = br.free.iter().map(|&i| order[i]).collect();
        free.sort_unstable();
        pieces.push(SolutionSet::Parametric {
            variables: targets.to_vec(),
            values,
            free_parameters: free.into_iter().map(|j| targets[j].clone()).collect(),
            constraints,
        });
    }
    Ok(Gated::Pieces(pieces))
}
