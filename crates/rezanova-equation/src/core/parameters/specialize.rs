// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The parameters gate's view of a problem (port of `parameters/specialize.ts`): every relation, condition and
//! natural-domain base as a polynomial atom P(x, p…) op 0 over ℚ, and the specialization of a problem or a parametric
//! set at given parameter values. Specializing into several targets calls the systems solver, which is PORT4's: that
//! call is typed "not ported yet".

use std::collections::BTreeMap;

use crate::core::decision::rational_form::{ExactPoly, Recognition, Refusal, exact_polynomial, owners, rational_form};
use crate::core::decision::real_set::sorted_distinct;
use crate::core::decision::rules::domain_bases;
use crate::core::decision::solve::decide_polynomial_problem;
use crate::core::decision::univariate::zeros_of;
use crate::core::execution::{Code, EqError, Res};
use crate::core::representation::evaluate::{Evaluation, ExactValue, NotExactReason, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::compare_endpoints;
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PeriodicSet, Point, PointValue, SolutionSet, finite_set, normalize_set,
};
use crate::core::systems::solve::decide_system;

use super::constants::{decide_constant_problem, has_transcendental_constants};
use super::mpoly::{MPoly, fraction_of, multiply, positive_lead};
use crate::core::generators::closed_form_set::condition_operator;
use crate::core::generators::normal_form::expressions_of;
use crate::core::generators::solve::decide_generator_problem;

/// An atom P op 0.
#[derive(Clone, Debug)]
pub struct ParamAtom {
    /// P over [target, …parameters].
    pub poly: MPoly,
    /// The operator.
    pub op: Op,
}

/// The variables [target, …parameters] and the atoms over them.
pub type Atoms = (Vec<String>, Vec<ParamAtom>);

/// Atoms over the variables [target, …parameters]: e op 0 with e = n/d becomes n op 0 (= and ≠) or n·d op 0 (orders);
/// every base b of a non-positive power adds num(b) ≠ 0. Anything that is not a rational function of the target and
/// the parameters is refused (part B owns kernels and constants).
pub fn parametric_atoms(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Result<Atoms, Refusal>> {
    let mut vars = problem.targets.clone();
    vars.extend(problem.parameters.iter().cloned());
    let mut atoms = Vec::new();
    let refusal = || {
        Refusal::new(
            owners::PARAMETERS,
            "transcendental constants or functions of the parameters together with parameters (follow-up ledger)",
        )
    };
    let add = |store: &mut ExpressionStore, atoms: &mut Vec<ParamAtom>, e: ExprId, op: Op| -> Res<bool> {
        let Some(f) = fraction_of(store, e, &vars)? else {
            return Ok(false);
        };
        let poly = if op.is_equality() {
            positive_lead(&mut store.ctx, &f.num)?
        } else {
            multiply(&mut store.ctx, &f.num, &f.den)?
        };
        atoms.push(ParamAtom { poly, op });
        Ok(true)
    };
    for r in &problem.relations {
        let e = store.sub(r.lhs, r.rhs)?;
        if !add(store, &mut atoms, e, r.op)? {
            return Ok(Err(refusal()));
        }
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let e = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        if !add(store, &mut atoms, e, condition_operator(c.kind))? {
            return Ok(Err(refusal()));
        }
    }
    for b in domain_bases(store, &expressions_of(problem))? {
        let Some(f) = fraction_of(store, b, &vars)? else {
            return Ok(Err(refusal()));
        };
        atoms.push(ParamAtom {
            poly: positive_lead(&mut store.ctx, &f.num)?,
            op: Op::Ne,
        });
    }
    Ok(Ok((vars, atoms)))
}

/// The problem with the parameters replaced by values (expressions without free symbols).
pub fn specialized_problem(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    values: &BTreeMap<String, ExprId>,
) -> Res<RelationProblem> {
    let mut relations = Vec::with_capacity(problem.relations.len());
    for r in &problem.relations {
        let lhs = store.substitute(r.lhs, values)?;
        let rhs = store.substitute(r.rhs, values)?;
        relations.push(Relation { op: r.op, lhs, rhs });
    }
    let mut conditions = Vec::with_capacity(problem.conditions.len());
    for c in &problem.conditions {
        let expr = store.substitute(c.expr, values)?;
        let other = match c.other {
            Some(o) => Some(store.substitute(o, values)?),
            None => None,
        };
        conditions.push(Condition {
            kind: c.kind,
            expr,
            other,
        });
    }
    let mut input = ProblemInput::new(problem.domain, relations, problem.targets.clone());
    input.conditions = conditions;
    relation_problem(store, input)
}

/// A specialized problem's canonical set, or why there is none.
#[derive(Clone, Debug)]
pub enum Specialized {
    /// The set.
    Set(SolutionSet),
    /// The reason.
    Refused(String),
}

/// Whether the target occurs inside a function, a non-integer power, or an exponent.
pub fn target_in_kernel(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<bool> {
    let x = problem.targets[0].clone();
    for n in store.postorder(&expressions_of(problem))? {
        let found = match store.node(n).clone() {
            Node::Apply { arg, .. } => store.free_symbols(&[arg])?.contains(&x),
            Node::Pow { base, exponent } => {
                let e = store.number_value(exponent).cloned();
                store.free_symbols(&[exponent])?.contains(&x)
                    || (store.free_symbols(&[base])?.contains(&x) && e.is_none_or(|e| !e.den.is_one()))
            }
            _ => false,
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Decide the specialized problem with the slice that owns it: its canonical set (the empty set as finite {}).
pub fn decide_at(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    values: &BTreeMap<String, ExprId>,
) -> Res<Specialized> {
    let sp = specialized_problem(store, problem, values)?;
    if !sp.parameters.is_empty() {
        return Ok(Specialized::Refused("specialization left free symbols".to_string()));
    }
    // As the main route: transcendental constants (sin 1 = c at A = 0 in sin(A·z + B) = c) go to their own slice.
    let o = if sp.targets.len() > 1 {
        decide_system(store, &sp)?
    } else if target_in_kernel(store, &sp)? {
        decide_generator_problem(store, &sp)?
    } else if has_transcendental_constants(store, &sp)? {
        decide_constant_problem(store, &sp)?
    } else {
        decide_polynomial_problem(store, &sp)?
    };
    match o {
        // The context keeps its stop: raise it again unchanged.
        EquationOutcome::Resource(stop) => Err(EqError {
            code: Code::Resource(stop),
            reason: match stop {
                crate::core::execution::Stop::Work => "stopped: work",
                crate::core::execution::Stop::Allocation => "stopped: allocation",
            },
        }),
        EquationOutcome::Empty { .. } => Ok(Specialized::Set(finite_set(&problem.targets, Vec::new())?)),
        EquationOutcome::Solved { set, .. } => Ok(Specialized::Set(canonical(store, &set, problem.domain)?)),
        EquationOutcome::Undecided(r)
        | EquationOutcome::IncompleteImplementation(r)
        | EquationOutcome::Unsupported(r) => Ok(Specialized::Refused(r)),
    }
}

/// Normal form for comparisons: an empty or all-point interval union becomes a finite set.
pub fn canonical(store: &mut ExpressionStore, set: &SolutionSet, domain: Domain) -> Res<SolutionSet> {
    let mut n = normalize_set(store, set, domain)?;
    if domain == Domain::Real
        && let SolutionSet::Cofinite { variables, except } = &n
    {
        // ℝ minus sorted points: the open gaps between them.
        let mut ends = vec![Endpoint::Infinity(-1)];
        ends.extend(except.iter().map(|p| Endpoint::Value(p[0].clone())));
        ends.push(Endpoint::Infinity(1));
        let intervals = (1..ends.len())
            .map(|i| Interval {
                lo: ends[i - 1].clone(),
                hi: ends[i].clone(),
                lo_closed: false,
                hi_closed: false,
            })
            .collect();
        let s = SolutionSet::Intervals {
            variables: variables.clone(),
            intervals,
        };
        n = normalize_set(store, &s, domain)?;
    }
    if let SolutionSet::Intervals { variables, intervals } = &n {
        let mut all = true;
        for i in intervals {
            if !(i.lo_closed && i.hi_closed && compare_endpoints(store, &i.lo, &i.hi)?.is_eq()) {
                all = false;
                break;
            }
        }
        if all {
            let points: Vec<Point> = intervals
                .iter()
                .map(|i| match &i.lo {
                    Endpoint::Value(v) => vec![v.clone()],
                    Endpoint::Infinity(_) => unreachable!("a closed end"),
                })
                .collect();
            let f = finite_set(variables, points)?;
            return normalize_set(store, &f, domain);
        }
    }
    Ok(n)
}

enum Inst {
    Mismatch,
    Err(EqError),
}

impl From<EqError> for Inst {
    fn from(e: EqError) -> Inst {
        Inst::Err(e)
    }
}

/// Distinct zeros in x of a polynomial expression after substitution, sorted when real.
fn roots_at(
    store: &mut ExpressionStore,
    poly: ExprId,
    variable: &str,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
) -> Result<Vec<ExactValue>, Inst> {
    let s = store.substitute(poly, values)?;
    let Recognition::Form(f) = rational_form(store, s, variable)? else {
        return Err(Inst::Mismatch);
    };
    let ExactPoly::Ok(p) = exact_polynomial(store, &f.num, domain)? else {
        return Err(Inst::Mismatch);
    };
    if p.is_zero() {
        return Err(Inst::Mismatch);
    }
    let zs = zeros_of(store, &p, domain)?;
    Ok(if domain == Domain::Real {
        sorted_distinct(store, &zs)?
    } else {
        zs
    })
}

/// A parametric set at given parameter values, in canonical form; None when it is not defined there (a vanishing
/// denominator, a missing root index, a reversed interval). Root-sets become their finite sets of roots.
pub fn instantiate(
    store: &mut ExpressionStore,
    set: &SolutionSet,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
) -> Res<Option<SolutionSet>> {
    let mut zeros: BTreeMap<String, Vec<ExactValue>> = BTreeMap::new();
    let walked = walk(store, set, values, domain, &mut zeros).and_then(|s| Ok(canonical(store, &s, domain)?));
    match walked {
        Ok(s) => Ok(Some(s)),
        Err(Inst::Mismatch) => Ok(None),
        Err(Inst::Err(e)) if !matches!(e.code, Code::Resource(_)) => Ok(None),
        Err(Inst::Err(e)) => Err(e),
    }
}

fn value(
    store: &mut ExpressionStore,
    v: &PointValue,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
    zeros: &mut BTreeMap<String, Vec<ExactValue>>,
) -> Result<PointValue, Inst> {
    match v {
        PointValue::Root(r) => {
            // Every root value of one polynomial shares its zeros: computed once per instantiation.
            let key = format!("{}|{}", r.poly, r.variable);
            if !zeros.contains_key(&key) {
                let zs = roots_at(store, r.poly, &r.variable, values, Domain::Real)?;
                zeros.insert(key.clone(), zs);
            }
            let zs = &zeros[&key];
            if r.index > zs.len() {
                return Err(Inst::Mismatch);
            }
            Ok(PointValue::from(zs[r.index - 1].clone()))
        }
        PointValue::Expression(id) => {
            let s = store.substitute(*id, values)?;
            match evaluate_exact(store, s, domain)? {
                Evaluation::Exact(e) => Ok(PointValue::from(e)),
                // A closed form that is not algebraic (ln 2, asin(1/3)) stays an expression; it must still be defined.
                Evaluation::NotExact(NotExactReason::Transcendental, _) if store.free_symbols(&[s])?.is_empty() => {
                    Ok(PointValue::Expression(s))
                }
                _ => Err(Inst::Mismatch),
            }
        }
        other => Ok(other.clone()),
    }
}

fn end(
    store: &mut ExpressionStore,
    e: &Endpoint,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
    zeros: &mut BTreeMap<String, Vec<ExactValue>>,
) -> Result<Endpoint, Inst> {
    match e {
        Endpoint::Infinity(_) => Ok(e.clone()),
        Endpoint::Value(v) => Ok(Endpoint::Value(value(store, v, values, domain, zeros)?)),
    }
}

fn interval(
    store: &mut ExpressionStore,
    i: &Interval,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
    zeros: &mut BTreeMap<String, Vec<ExactValue>>,
) -> Result<Interval, Inst> {
    Ok(Interval {
        lo: end(store, &i.lo, values, domain, zeros)?,
        hi: end(store, &i.hi, values, domain, zeros)?,
        ..i.clone()
    })
}

fn walk(
    store: &mut ExpressionStore,
    s: &SolutionSet,
    values: &BTreeMap<String, ExprId>,
    domain: Domain,
    zeros: &mut BTreeMap<String, Vec<ExactValue>>,
) -> Result<SolutionSet, Inst> {
    let point = |store: &mut ExpressionStore,
                 p: &Point,
                 zeros: &mut BTreeMap<String, Vec<ExactValue>>|
     -> Result<Point, Inst> {
        let mut out = Vec::with_capacity(p.len());
        for v in p {
            out.push(value(store, v, values, domain, zeros)?);
        }
        Ok(out)
    };
    Ok(match s {
        SolutionSet::Finite { variables, points } => {
            let mut out = Vec::with_capacity(points.len());
            for p in points {
                out.push(point(store, p, zeros)?);
            }
            SolutionSet::Finite {
                variables: variables.clone(),
                points: out,
            }
        }
        SolutionSet::Cofinite { variables, except } => {
            let mut out = Vec::with_capacity(except.len());
            for p in except {
                out.push(point(store, p, zeros)?);
            }
            SolutionSet::Cofinite {
                variables: variables.clone(),
                except: out,
            }
        }
        SolutionSet::Intervals { variables, intervals } => {
            let mut out = Vec::with_capacity(intervals.len());
            for i in intervals {
                out.push(interval(store, i, values, domain, zeros)?);
            }
            SolutionSet::Intervals {
                variables: variables.clone(),
                intervals: out,
            }
        }
        SolutionSet::Union(sets) => {
            let mut out = Vec::with_capacity(sets.len());
            for x in sets {
                out.push(walk(store, x, values, domain, zeros)?);
            }
            SolutionSet::Union(out)
        }
        SolutionSet::RootSet { variables, poly } => {
            let rs = roots_at(store, *poly, &variables[0], values, domain)?;
            finite_set(variables, rs.into_iter().map(|v| vec![PointValue::from(v)]).collect())?
        }
        SolutionSet::Parametric {
            variables,
            values: vs,
            free_parameters,
            constraints,
        } => {
            // Values stay expressions in the free targets; only the parameters are replaced.
            let mut new_values = Vec::with_capacity(vs.len());
            for &v in vs {
                new_values.push(store.substitute(v, values)?);
            }
            let mut cs = Vec::with_capacity(constraints.len());
            for c in constraints {
                let expr = store.substitute(c.expr, values)?;
                let other = match c.other {
                    Some(o) => Some(store.substitute(o, values)?),
                    None => None,
                };
                cs.push(Condition {
                    kind: c.kind,
                    expr,
                    other,
                });
            }
            SolutionSet::Parametric {
                variables: variables.clone(),
                values: new_values,
                free_parameters: free_parameters.clone(),
                constraints: cs,
            }
        }
        SolutionSet::PeriodicSet(p) => {
            let period = value(store, &p.period, values, domain, zeros)?;
            let mut components = Vec::with_capacity(p.components.len());
            for i in &p.components {
                components.push(interval(store, i, values, domain, zeros)?);
            }
            let range = interval(store, &p.range, values, domain, zeros)?;
            SolutionSet::PeriodicSet(Box::new(PeriodicSet {
                variables: p.variables.clone(),
                period,
                components,
                range,
            }))
        }
        _ => return Err(Inst::Mismatch),
    })
}
