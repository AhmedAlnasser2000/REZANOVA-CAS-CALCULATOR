// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Outer-power decomposition (port of `core/parameters/outer-power.ts`, W0C-1 PORT4; polynomial decomposition with the
//! outer component tⁿ): u(x)ⁿ = b over ℝ, with u rational in the target and b free of it, is decided through u = w for
//! a fresh parameter w instead of the expanded equation of degree n·deg u:
//! - n odd: w ↦ wⁿ is a bijection of ℝ, so u = b^{1/n} (the real odd root): the cases and values of u = w with w
//!   replaced by b^{1/n};
//! - n even: b < 0 has no solutions; b = 0 is u = 0; b > 0 is u = w or u = −w with w = b^{1/n} > 0, the two case
//!   lists combined (conditions together, finite sets united).
//!
//! `None` when the problem is not of this shape. An inner refusal is returned as it is.

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::execution::Res;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{degree_in, exps, fraction_of};
use crate::core::parameters::product::Decide;
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Point, PointValue, SolutionSet, finite_set,
};

/// u(x)ⁿ = b.
pub struct PowerPlan {
    /// u.
    pub u: ExprId,
    /// n ≥ 2.
    pub n: BigInt,
    /// b.
    pub b: ExprId,
}

/// The plan when the problem is u(x)ⁿ = b over ℝ with several parameters (`outerPowerPlan`).
pub fn outer_power_plan(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<PowerPlan>> {
    if problem.domain != Domain::Real || problem.targets.len() != 1 || problem.relations.len() != 1 {
        return Ok(None);
    }
    if problem.relations[0].op != Op::Eq {
        return Ok(None);
    }
    let x = &problem.targets[0];
    for c in &problem.conditions {
        if c.kind != ConditionKind::InDomain {
            let e = c.other.unwrap_or(c.expr);
            if store.free_symbols(&[e])?.contains(x) {
                return Ok(None);
            }
        }
    }
    if !problem.formulas.is_empty() {
        return Ok(None);
    }
    let Relation { lhs, rhs, .. } = problem.relations[0];
    for (side, other) in [(lhs, rhs), (rhs, lhs)] {
        let Node::Pow { base, exponent } = store.node(side).clone() else {
            continue;
        };
        let Some(n) = store.number_value(exponent).cloned() else {
            continue;
        };
        if !n.den.is_one() || n.num < BigInt::from(2u64) {
            continue;
        }
        if !store.free_symbols(&[base])?.contains(x) || store.free_symbols(&[other])?.contains(x) {
            continue;
        }
        // Only where it helps: several parameters, and u not a polynomial of degree ≤ 1 in x.
        let mut vars = vec![x.clone()];
        vars.extend(problem.parameters.iter().cloned());
        if problem.parameters.len() < 2 || affine(store, base, &vars)? {
            return Ok(None);
        }
        return Ok(Some(PowerPlan {
            u: base,
            n: n.num,
            b: other,
        }));
    }
    Ok(None)
}

type Inner = Vec<(Vec<Condition>, SolutionSet)>;

fn whole_line(set: &SolutionSet) -> bool {
    matches!(set, SolutionSet::Intervals { intervals, .. }
        if intervals.len() == 1
            && matches!(intervals[0].lo, Endpoint::Infinity(_))
            && matches!(intervals[0].hi, Endpoint::Infinity(_)))
}

/// The inner answer as cases whose sets are finite, cofinite or the whole line (`innerCases`).
fn inner_cases(out: &EquationOutcome, targets: &[String]) -> Res<Option<Inner>> {
    let list: Inner = match out {
        EquationOutcome::Empty { .. } => return Ok(Some(vec![(Vec::new(), finite_set(targets, Vec::new())?)])),
        EquationOutcome::Solved { set, .. } => match set {
            SolutionSet::CaseTree(cases) => cases.iter().map(|c| (c.conditions.clone(), c.set.clone())).collect(),
            other => vec![(Vec::new(), other.clone())],
        },
        _ => return Ok(None),
    };
    Ok(list
        .iter()
        .all(|(_, s)| matches!(s, SolutionSet::Finite { .. } | SolutionSet::Cofinite { .. }) || whole_line(s))
        .then_some(list))
}

/// A ∪ B for the inner shapes, when exact without deciding parametric equalities (`unite`).
fn unite(a: &SolutionSet, b: &SolutionSet, targets: &[String]) -> Res<Option<SolutionSet>> {
    if whole_line(a) {
        return Ok(Some(a.clone()));
    }
    if whole_line(b) {
        return Ok(Some(b.clone()));
    }
    if let (SolutionSet::Finite { points: pa, .. }, SolutionSet::Finite { points: pb, .. }) = (a, b) {
        let mut points = pa.clone();
        points.extend(pb.iter().cloned());
        return Ok(Some(finite_set(targets, points)?));
    }
    Ok(None)
}

/// Decided cases, the inner refusal, or a fallback to the route taken without the decomposition (`PowerResult`).
pub enum PowerResult {
    /// The cases.
    Cases(Vec<ParamCase>),
    /// The inner typed refusal.
    Refused(EquationOutcome),
    /// The decomposition cannot express the answer.
    Fallback,
}

struct Back {
    name: String,
    root: ExprId,
}

impl Back {
    fn at(&self, store: &mut ExpressionStore, e: ExprId) -> Res<ExprId> {
        store.substitute(e, &BTreeMap::from([(self.name.clone(), self.root)]))
    }

    fn condition(&self, store: &mut ExpressionStore, c: &Condition) -> Res<Condition> {
        let expr = self.at(store, c.expr)?;
        let other = match c.other {
            Some(o) => Some(self.at(store, o)?),
            None => None,
        };
        Ok(Condition {
            kind: c.kind,
            expr,
            other,
        })
    }

    fn value(&self, store: &mut ExpressionStore, v: &PointValue) -> Res<PointValue> {
        Ok(match v {
            PointValue::Expression(id) => PointValue::Expression(self.at(store, *id)?),
            PointValue::Root(r) => {
                let mut r = (**r).clone();
                r.poly = self.at(store, r.poly)?;
                PointValue::Root(Box::new(r))
            }
            other => other.clone(),
        })
    }

    fn point(&self, store: &mut ExpressionStore, p: &Point) -> Res<Point> {
        p.iter().map(|v| self.value(store, v)).collect()
    }

    fn set(&self, store: &mut ExpressionStore, set: &SolutionSet) -> Res<SolutionSet> {
        Ok(match set {
            SolutionSet::Cofinite { variables, except } => SolutionSet::Cofinite {
                variables: variables.clone(),
                except: except.iter().map(|p| self.point(store, p)).collect::<Res<_>>()?,
            },
            SolutionSet::Finite { variables, points } => SolutionSet::Finite {
                variables: variables.clone(),
                points: points.iter().map(|p| self.point(store, p)).collect::<Res<_>>()?,
            },
            other => other.clone(),
        })
    }

    fn cases(&self, store: &mut ExpressionStore, cs: &Inner, extra: &[Condition]) -> Res<Vec<ParamCase>> {
        let mut out = Vec::with_capacity(cs.len());
        for (conditions, set) in cs {
            let mut all = extra.to_vec();
            for k in conditions {
                all.push(self.condition(store, k)?);
            }
            out.push(ParamCase {
                conditions: all,
                set: self.set(store, set)?,
            });
        }
        Ok(out)
    }
}

fn settle(out: EquationOutcome) -> PowerResult {
    match out {
        EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. } => PowerResult::Fallback,
        other => PowerResult::Refused(other),
    }
}

/// The problem decided through u = w (`decideOuterPower`).
pub fn decide_outer_power(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide: &mut Decide,
) -> Res<Option<PowerResult>> {
    let Some(plan) = outer_power_plan(store, problem)? else {
        return Ok(None);
    };
    let used: BTreeSet<&String> = problem.targets.iter().chain(&problem.parameters).collect();
    let mut name = "ϖ".to_string();
    let mut i = 1;
    while used.contains(&name) {
        name = format!("ϖ{i}");
        i += 1;
    }
    let w = store.symbol(&name)?;
    let e = rational(&mut store.ctx, BigInt::ONE, plan.n.clone())?;
    let en = store.number(e)?;
    let root = store.pow(plan.b, en)?;
    let back = Back { name, root };
    let targets = &problem.targets;
    let mut inner = |store: &mut ExpressionStore, level: ExprId, conditions: Vec<Condition>| -> Res<EquationOutcome> {
        let mut input = ProblemInput::new(
            Domain::Real,
            vec![Relation {
                op: Op::Eq,
                lhs: plan.u,
                rhs: level,
            }],
            targets.clone(),
        );
        input.conditions = conditions;
        let p = relation_problem(store, input)?;
        // The case lists of u = w and u = −w are paired without removing pairs that contradict each other, so the
        // inner problems keep today's bounds (owner's decision of 2026-12-25): with sign conditions on two letters the
        // pairs grow past what the checker finishes.
        store.bounds_only += 1;
        let out = decide(store, &p);
        store.bounds_only -= 1;
        out
    };
    if !plan.n.is_even() {
        let out = inner(store, w, Vec::new())?;
        return Ok(Some(match inner_cases(&out, targets)? {
            Some(cs) => PowerResult::Cases(back.cases(store, &cs, &[])?),
            None => settle(out),
        }));
    }
    let positive = Condition::unary(ConditionKind::Positive, w);
    let plus = inner(store, w, vec![positive])?;
    let nw = store.neg(w)?;
    let minus = inner(store, nw, vec![positive])?;
    let zero = store.integer(BigInt::ZERO)?;
    let zero_out = inner(store, zero, Vec::new())?;
    let p = inner_cases(&plus, targets)?;
    let m = inner_cases(&minus, targets)?;
    let z = inner_cases(&zero_out, targets)?;
    let Some(p) = p else {
        return Ok(Some(settle(plus)));
    };
    let Some(m) = m else {
        return Ok(Some(settle(minus)));
    };
    let Some(z) = z else {
        return Ok(Some(settle(zero_out)));
    };
    // u = w or u = −w, case by case.
    let mut both: Inner = Vec::new();
    for (ac, aset) in &p {
        for (cc, cset) in &m {
            let Some(set) = unite(aset, cset, targets)? else {
                return Ok(Some(PowerResult::Fallback));
            };
            let mut conditions = ac.clone();
            conditions.extend(cc.iter().copied());
            both.push((conditions, set));
        }
    }
    let nb = store.neg(plan.b)?;
    let mut cases = vec![ParamCase {
        conditions: vec![Condition::unary(ConditionKind::Positive, nb)],
        set: finite_set(targets, Vec::new())?,
    }];
    let zero = store.integer(BigInt::ZERO)?;
    cases.extend(back.cases(store, &z, &[Condition::binary(ConditionKind::Equal, plan.b, zero)])?);
    cases.extend(back.cases(store, &both, &[Condition::unary(ConditionKind::Positive, plan.b)])?);
    Ok(Some(PowerResult::Cases(cases)))
}

fn affine(store: &mut ExpressionStore, u: ExprId, vars: &[String]) -> Res<bool> {
    Ok(fraction_of(store, u, vars)?
        .is_some_and(|f| f.den.terms.keys().all(|k| exps(k).iter().all(|e| *e == 0)) && degree_in(&f.num, 0) <= 1))
}
