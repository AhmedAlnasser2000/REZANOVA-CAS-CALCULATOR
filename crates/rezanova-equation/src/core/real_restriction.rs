// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Equations with the constant i in Real mode (port of `core/real-restriction.ts`, W0C-1 PORT4; user decision,
//! 2026-10-15: Mathematica's semantics, where Real mode restricts the unknown and not the constants): the problem is
//! decided over ℂ and the answer intersected with ℝ. A point stays when its imaginary part is exactly 0, a family
//! a + P·k (one integer parameter) when Im P = Im a = 0 (it becomes a real periodic set), and drops when Im P = 0 and
//! Im a ≠ 0; with Im P ≠ 0 at most one member is real. Imaginary parts are decided by the exact complex zero test,
//! never by rounding. Orders (non-real values are not ordered), parameters, several targets and other set kinds are
//! typed stops. sin x = i → ∅; (1 + i)(1 − i)·x = 2 → x = 1; sin x + i = i → x = kπ.
//!
//! Owner: EQUATION-RECONSTRUCTION-CLOSEOUT1. The reasons are shown to users as written (PAGE-FIX): plain words, no gate
//! ID, and "the imaginary unit" rather than "i", which a user may have declared as a name of their own.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::Rational;
use crate::core::algebraic::root_of::RootOf;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::periodic::rectangular::{ZeroTest, complex_is_zero, rect};
use crate::core::representation::angles::expand_constant;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{
    ConditionKind, Domain, Op, ProblemInput, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    Endpoint, EquationOutcome, Interval, PeriodicSet, PointValue, SolutionSet, normalize_set, set_key, value_expression,
};
use crate::core::representation::transform::ProofLogBuilder;

/// A decision procedure for a relation problem.
pub type Decide<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem) -> Res<EquationOutcome> + 'a;
/// A verifier of an outcome.
pub type Verify<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem, &EquationOutcome) -> Res<Evidence> + 'a;

fn stop(detail: &str) -> EquationOutcome {
    EquationOutcome::Unsupported(format!("in Real mode, {detail}"))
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

/// The same problem over ℂ (`complexProblemOf`).
pub fn complex_problem_of(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<RelationProblem> {
    let mut input = ProblemInput::new(Domain::Complex, problem.relations.clone(), problem.targets.clone());
    input.conditions = problem.conditions.clone();
    relation_problem(store, input)
}

/// The problem decided over ℂ and intersected with ℝ (`decideRealRestriction`).
pub fn decide_real_restriction(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    decide: &mut Decide,
) -> Res<EquationOutcome> {
    if problem.targets.len() != 1
        || !problem.parameters.is_empty()
        || !problem.formulas.is_empty()
        || !problem.generators.is_empty()
        || !problem.constraints.is_empty()
    {
        return Ok(stop(
            "an equation with the imaginary unit is solved only for one unknown without parameters",
        ));
    }
    if problem.relations.iter().any(|r| r.op != Op::Eq && r.op != Op::Ne)
        || problem
            .conditions
            .iter()
            .any(|c| matches!(c.kind, ConditionKind::Positive | ConditionKind::Nonnegative))
    {
        return Ok(stop(
            "inequalities cannot hold the imaginary unit: non-real values are not ordered",
        ));
    }
    let complex = complex_problem_of(store, problem)?;
    let out = decide(store, &complex)?;
    let proof = Box::new(ProofLogBuilder::new(problem).build());
    let set = match out {
        EquationOutcome::Empty { .. } => return Ok(EquationOutcome::Empty { proof }),
        EquationOutcome::Solved { set, .. } => set,
        other => return Ok(other),
    };
    Ok(match real_part(store, &set)? {
        Real::Unknown => stop("the real members of this complex answer cannot be separated exactly"),
        Real::Empty => EquationOutcome::Empty { proof },
        Real::Set(real) => EquationOutcome::Solved {
            set: normalize_set(store, &real, Domain::Real)?,
            proof,
        },
    })
}

/// The complex outcome is verified in full; the intersection with ℝ is recomputed and must match
/// (`verifyRealRestriction`).
pub fn verify_real_restriction(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    decide: &mut Decide,
    verify: &mut Verify,
) -> Res<Evidence> {
    if !matches!(outcome, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return Ok(Evidence::Proven);
    }
    let complex = complex_problem_of(store, problem)?;
    let out = decide(store, &complex)?;
    if !matches!(out, EquationOutcome::Solved { .. } | EquationOutcome::Empty { .. }) {
        return no_method("the problem over the complex numbers could not be decided");
    }
    let evidence = verify(store, &complex, &out)?;
    let real = match &out {
        EquationOutcome::Solved { set, .. } => real_part(store, set)?,
        _ => Real::Empty,
    };
    if matches!(real, Real::Unknown) {
        return no_method("the real solutions could not be separated from the complex ones");
    }
    let claimed = match outcome {
        EquationOutcome::Solved { set, .. } => set,
        _ => {
            if !matches!(real, Real::Empty) {
                return fail("claimed empty, but real solutions exist");
            }
            return Ok(evidence);
        }
    };
    let Real::Set(real) = real else {
        return fail("the real solutions differ from the re-derived ones");
    };
    let a = normalize_set(store, &real, Domain::Real)?;
    let ka = set_key(store, &a)?;
    let b = normalize_set(store, claimed, Domain::Real)?;
    let kb = set_key(store, &b)?;
    if ka != kb {
        return fail("the real solutions differ from the re-derived ones");
    }
    Ok(evidence)
}

/// The real part of a complex answer: a set, ∅, or not separable exactly.
enum Real {
    Set(SolutionSet),
    Empty,
    Unknown,
}

struct Parts {
    re: ExprId,
    zero: bool,
}

fn imaginary_zero(store: &mut ExpressionStore, id: ExprId) -> Res<Option<Parts>> {
    let Some(r) = rect(store, id)? else {
        return Ok(None);
    };
    Ok(match complex_is_zero(store, r.im)? {
        ZeroTest::Zero => Some(Parts { re: r.re, zero: true }),
        ZeroTest::Nonzero => Some(Parts { re: r.re, zero: false }),
        _ => None,
    })
}

fn real_part(store: &mut ExpressionStore, set: &SolutionSet) -> Res<Real> {
    match set {
        SolutionSet::Finite { variables, points } => {
            let mut kept: Vec<Vec<PointValue>> = Vec::new();
            for p in points {
                let v = &p[0];
                match v {
                    PointValue::Rational(_) => {
                        kept.push(vec![v.clone()]);
                        continue;
                    }
                    PointValue::Algebraic { root, .. } => {
                        if matches!(**root, RootOf::Real(_)) {
                            kept.push(vec![v.clone()]);
                        }
                        continue;
                    }
                    PointValue::Root(_) => return Ok(Real::Unknown),
                    PointValue::Expression(_) => {}
                }
                let id = match v {
                    PointValue::Expression(id) => *id,
                    _ => value_expression(store, v)?,
                };
                let Some(parts) = imaginary_zero(store, id)? else {
                    return Ok(Real::Unknown);
                };
                if parts.zero {
                    kept.push(vec![PointValue::Expression(parts.re)]);
                }
            }
            Ok(if kept.is_empty() {
                Real::Empty
            } else {
                Real::Set(SolutionSet::Finite {
                    variables: variables.clone(),
                    points: kept,
                })
            })
        }
        SolutionSet::Union(sets) => {
            let mut parts = Vec::with_capacity(sets.len());
            for s in sets {
                parts.push(real_part(store, s)?);
            }
            if parts.iter().any(|p| matches!(p, Real::Unknown)) {
                return Ok(Real::Unknown);
            }
            let mut kept: Vec<SolutionSet> = parts
                .into_iter()
                .filter_map(|p| match p {
                    Real::Set(s) => Some(s),
                    _ => None,
                })
                .collect();
            Ok(match kept.len() {
                0 => Real::Empty,
                1 => Real::Set(kept.remove(0)),
                _ => Real::Set(SolutionSet::Union(kept)),
            })
        }
        SolutionSet::Periodic {
            variables,
            values,
            integer_parameters,
            constraints,
        } => real_family(store, variables, values, integer_parameters, constraints.is_empty()),
        _ => Ok(Real::Unknown),
    }
}

/// a + P·k (affine in one integer parameter, no constraints) as a real periodic set, ∅, or unknown (`realFamily`).
fn real_family(
    store: &mut ExpressionStore,
    variables: &[String],
    values: &[ExprId],
    integer_parameters: &[String],
    unconstrained: bool,
) -> Res<Real> {
    if integer_parameters.len() != 1 || !unconstrained || values.len() != 1 {
        return Ok(Real::Unknown);
    }
    let k = &integer_parameters[0];
    let at = |store: &mut ExpressionStore, n: i64| -> Res<ExprId> {
        let v = store.integer(BigInt::from(n))?;
        let mut env = BTreeMap::new();
        env.insert(k.clone(), v);
        store.substitute(values[0], &env)
    };
    let a = at(store, 0)?;
    let a1 = at(store, 1)?;
    let d = store.sub(a1, a)?;
    let p = expand_constant(store, d)?;
    let a2 = at(store, 2)?;
    let a1 = at(store, 1)?;
    let d2 = store.sub(a2, a1)?;
    let dd = store.sub(d2, p)?;
    let e = expand_constant(store, dd)?;
    if complex_is_zero(store, e)? != ZeroTest::Zero {
        return Ok(Real::Unknown);
    }
    let period = imaginary_zero(store, p)?;
    let anchor = imaginary_zero(store, a)?;
    let (Some(period), Some(anchor)) = (period, anchor) else {
        return Ok(Real::Unknown);
    };
    if !period.zero {
        return real_member(store, variables, a, p);
    }
    if !anchor.zero {
        return Ok(Real::Empty);
    }
    let p = if real_sign(store, period.re)? < 0 {
        store.neg(period.re)?
    } else {
        period.re
    };
    let point = PointValue::Expression(anchor.re);
    let all = Interval {
        lo: Endpoint::Infinity(-1),
        hi: Endpoint::Infinity(1),
        lo_closed: false,
        hi_closed: false,
    };
    Ok(Real::Set(SolutionSet::PeriodicSet(Box::new(PeriodicSet {
        variables: variables.to_vec(),
        period: PointValue::Expression(p),
        components: vec![Interval {
            lo: Endpoint::Value(point.clone()),
            hi: Endpoint::Value(point),
            lo_closed: true,
            hi_closed: true,
        }],
        range: all,
    }))))
}

/// A family a + P·k with Im P ≠ 0: Im(a + P·k) = Im a + k·Im P vanishes for at most one integer, near −Im a/Im P. Its
/// enclosure is refined until it holds at most two integers, and each is tested exactly (`realMember`).
fn real_member(store: &mut ExpressionStore, variables: &[String], a: ExprId, p: ExprId) -> Res<Real> {
    let ra = rect(store, a)?;
    let rp = rect(store, p)?;
    let (Some(ra), Some(rp)) = (ra, rp) else {
        return Ok(Real::Unknown);
    };
    let nim = store.neg(ra.im)?;
    let ratio = store.div(nim, rp.im)?;
    let mut bits: u64 = 32;
    loop {
        store.ctx.tick(1)?;
        let e = enclose(store, ratio, bits)?;
        bits *= 2;
        let Enclosed::Bounds(b) = e else {
            return Ok(Real::Unknown);
        };
        let lo = ceil_of(&b.lo);
        let hi = floor_of(&b.hi);
        if &hi - &lo > BigInt::ONE {
            continue;
        }
        let mut n = lo;
        while n <= hi {
            let k = store.integer(n.clone())?;
            let m = store.mul(&[k, rp.im])?;
            let s = store.add(&[ra.im, m])?;
            let im = expand_constant(store, s)?;
            match complex_is_zero(store, im)? {
                ZeroTest::Zero => {
                    let k = store.integer(n.clone())?;
                    let m = store.mul(&[k, rp.re])?;
                    let s = store.add(&[ra.re, m])?;
                    let re = expand_constant(store, s)?;
                    return Ok(Real::Set(SolutionSet::Finite {
                        variables: variables.to_vec(),
                        points: vec![vec![PointValue::Expression(re)]],
                    }));
                }
                ZeroTest::Nonzero => {}
                _ => return Ok(Real::Unknown),
            }
            n = &n + &BigInt::ONE;
        }
        return Ok(Real::Empty);
    }
}

fn floor_of(q: &Rational) -> BigInt {
    if !q.num.is_negative() {
        &q.num / &q.den
    } else {
        -(&(&(&(-&q.num) + &q.den) - &BigInt::ONE) / &q.den)
    }
}

fn ceil_of(q: &Rational) -> BigInt {
    let neg = Rational {
        num: -&q.num,
        den: q.den.clone(),
    };
    -&floor_of(&neg)
}
