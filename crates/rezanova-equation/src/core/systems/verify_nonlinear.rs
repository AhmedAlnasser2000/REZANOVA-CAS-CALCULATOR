// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Evidence for nonlinear systems and systems with kernels (port of `core/systems/verify-nonlinear.ts`, W0C-1 PORT4).
//!
//! - Finite polynomial answers: the Gröbner basis of the (Rabinowitsch-extended) system is recomputed with cofactors;
//!   every basis element must equal its cofactor combination of the inputs, every input must reduce to zero, and
//!   Buchberger's criterion must hold. Then the claimed points must number exactly the rank of the Hermite form (over
//!   ℝ, its signature), which counts the distinct solutions.
//! - Infinite polynomial answers: the free targets common to every piece are sampled; at each sample the claimed
//!   pieces, restricted there, must equal the system with those targets fixed, decided independently.
//! - Systems with kernels: points are substituted exactly (or signed by certified enclosure); family members at
//!   k ∈ {−1, 0, 1, 2} and free targets at small rationals likewise.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, EqError, Res, measured};
use crate::core::numeric::identity::{isolated_leaves, quick_sign, vanishes_by_identity};
use crate::core::parameters::product::Decide;
use crate::core::parameters::prover::refute_at;
use crate::core::parameters::specialize::{ParamAtom, canonical};
use crate::core::parameters::verify::{condition_holds, same_set};
use crate::core::periodic::rectangular::{ZeroTest, complex_is_zero};
use crate::core::representation::evaluate::{Evaluation, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::{
    EquationOutcome, Point, PointValue, SolutionSet, finite_set, normalize_set, value_expression,
};
use crate::core::representation::transform::RurClaim;
use crate::core::systems::cover::{rebuild, reduced_over_q};
use crate::core::systems::groebner::{Order, Poly, check_cofactors, groebner_tracked, is_groebner, reduce};
use crate::core::systems::modular_rur::normal_columns;
use crate::core::systems::monomial::Packing;
use crate::core::systems::polynomial::system_polys;
use crate::core::systems::signature::Step;
use crate::core::systems::verify_zero_dim::{verify_points_in_number_field, verify_points_with_claim};
use crate::core::systems::zero_dim::{hermite, multiplication, quotient, rank_signature};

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

/// Completeness of a finite answer; whether the claimed points were also proven solutions (in one number field)
/// (`verifyPolynomialCertificate`).
/// W2d profile section (feature `profile` only): the work of `verify_polynomial_certificate`.
/// W2e step 2 (decision 79): with the solver's `claim`, the representation is checked, not recomputed.
/// W2e step 3 (decisions 85, 86): with the solver's `recipe`, the basis is rebuilt over ℚ from it and certified by the
/// cover criterion, in place of the tracked cofactors and Buchberger's criterion.
pub fn verify_polynomial_certificate(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
    set: &SolutionSet,
    claim: Option<&RurClaim>,
    recipe: Option<&Vec<Step>>,
) -> Res<bool> {
    #[cfg(feature = "profile")]
    crate::core::profile::open();
    let start = store.ctx.usage().0;
    let r = verify_polynomial_certificate_profiled(store, problem, atoms, set, claim, recipe);
    #[cfg(feature = "profile")]
    crate::core::profile::close("systems_verify", store.ctx.usage().0 - start);
    let _ = start;
    r
}

fn verify_polynomial_certificate_profiled(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
    set: &SolutionSet,
    claim: Option<&RurClaim>,
    recipe: Option<&Vec<Step>>,
) -> Res<bool> {
    let n = problem.targets.len();
    let (_, extended, width) = system_polys(store, n, atoms, Order::Grevlex)?;
    let polys = match recipe {
        Some(steps) => {
            let Some(k) = Packing::new(width) else {
                return no_method("the system has too many unknowns for this check");
            };
            // W2e step 3 sections (feature `profile` only).
            let certified = match measured!("v_rebuild", store.ctx, rebuild(&mut store.ctx, k, &extended, steps))? {
                Ok(c) => c,
                Err(reason) => return fail(reason),
            };
            match measured!(
                "v_reduce_q",
                store.ctx,
                reduced_over_q(&mut store.ctx, &k, &certified.minimal)
            )? {
                Some(b) => b,
                None => return no_method("an exponent is too large for this check"),
            }
        }
        None => {
            let Some(b) = tracked_basis(store, &extended)? else {
                return Ok(false);
            };
            b
        }
    };
    finish(store, problem, set, claim, &extended, width, n, polys)
}

/// The basis with tracked cofactors, checked: each element is its cofactors' combination, each input reduces to zero,
/// and Buchberger's criterion holds. `None` when an input does not reduce to zero.
fn tracked_basis(store: &mut ExpressionStore, extended: &[Poly]) -> Res<Option<Vec<Poly>>> {
    // W2e Gate 0 sections (feature `profile` only): each step of the verifier, apart from the solver's own.
    let g = groebner_tracked(&mut store.ctx, Order::Grevlex, extended, true)?;
    measured!("v_cofactors", store.ctx, {
        (|| -> Res<()> {
            for t in &g {
                check_cofactors(&mut store.ctx, Order::Grevlex, extended, t)?;
            }
            Ok(())
        })()
    })?;
    let polys: Vec<_> = g.iter().map(|t| t.p.clone()).collect();
    let reduced = measured!("v_reduce", store.ctx, {
        (|| -> Res<bool> {
            for f in extended {
                if !reduce(&mut store.ctx, Order::Grevlex, f, &polys)?.is_empty() {
                    return Ok(false);
                }
            }
            Ok(true)
        })()
    })?;
    if !reduced {
        return fail("an equation does not reduce to zero by the basis");
    }
    if !measured!(
        "v_buchberger",
        store.ctx,
        is_groebner(&mut store.ctx, Order::Grevlex, &polys)
    )? {
        return fail("the basis fails Buchberger’s criterion");
    }
    Ok(Some(polys))
}

/// The rest of the certificate, over a certified basis `polys` of `extended`.
#[allow(clippy::too_many_arguments)]
fn finish(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
    claim: Option<&RurClaim>,
    extended: &[Poly],
    width: usize,
    n: usize,
    polys: Vec<Poly>,
) -> Res<bool> {
    let SolutionSet::Finite { points, .. } = set else {
        return no_method("there is no check for this kind of answer to this system");
    };
    let claimed = points.len();
    if polys.len() == 1 && polys[0].len() == 1 && polys[0][0].e.iter().all(|v| *v == 0) {
        if claimed != 0 {
            return fail("points claimed for an inconsistent system");
        }
        return Ok(true);
    }
    let Some(q) = quotient(&mut store.ctx, Order::Grevlex, &polys, width)? else {
        // Over ℝ that can be right: x² + y² = −1 has no real solution, and x² + y² = 0 has one.
        return if problem.domain == Domain::Real {
            no_method("counting the solutions does not apply, because the system has infinitely many complex ones")
        } else {
            fail("the answer has finitely many solutions, and the system has infinitely many")
        };
    };
    #[cfg(feature = "profile")]
    crate::core::systems::zero_dim::note_quotient("verifier", &q);
    if let Some(claim) = claim {
        // W2e step 2: the solver's representation, proven here against this basis's quotient.
        let nc = measured!("v_columns", store.ctx, normal_columns(&mut store.ctx, &q))?;
        let d = q.basis.len();
        return measured!(
            "v_points",
            store.ctx,
            verify_points_with_claim(store, problem.domain, claim, d, &nc, extended, points, n)
        );
    }
    let vars = measured!("v_multiplication", store.ctx, {
        (|| -> Res<Vec<_>> {
            let mut vars = Vec::with_capacity(width);
            for v in 0..width {
                let unit: Vec<u64> = (0..width).map(|i| u64::from(i == v)).collect();
                vars.push(multiplication(&mut store.ctx, &q, &unit)?);
            }
            Ok(vars)
        })()
    })?;
    let h = measured!("v_hermite", store.ctx, hermite(&mut store.ctx, &q, &vars))?;
    let (rank, positive, negative) = measured!("v_signature", store.ctx, rank_signature(&mut store.ctx, &h))?;
    #[cfg(feature = "profile")]
    crate::core::systems::zero_dim::note_forms(&vars, &h, rank, positive as i64 - negative as i64);
    let count = if problem.domain == Domain::Real {
        positive as i64 - negative as i64
    } else {
        rank as i64
    };
    if claimed as i64 != count {
        return fail("the number of points differs from the number of solutions");
    }
    measured!(
        "v_points",
        store.ctx,
        verify_points_in_number_field(store, problem.domain, &vars, rank, extended, points, n)
    )
}

/// The sign of a value at a point: exact where possible; a value built from certified numerics is 0 only by identity.
fn sign_at(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    env: &BTreeMap<String, ExprId>,
    e: ExprId,
) -> Res<Option<i32>> {
    let id = store.substitute(e, env)?;
    match evaluate_exact(store, id, problem.domain)? {
        Evaluation::Exact(ExactValue::Rational(q)) => return Ok(Some(q.num.signum())),
        Evaluation::Exact(_) => {
            return Ok(Some(if problem.domain == Domain::Real {
                i32::from(real_sign(store, id)?)
            } else if complex_is_zero(store, id)? == ZeroTest::Nonzero {
                1
            } else {
                0
            }));
        }
        Evaluation::Undefined(_) => return Ok(None),
        Evaluation::NotExact(..) => {}
    }
    if !isolated_leaves(store, id)?.is_empty() {
        if vanishes_by_identity(store, id)? {
            return Ok(Some(0));
        }
        return match quick_sign(store, id)? {
            Some(s) => Ok(Some(i32::from(s))),
            None => no_method("a value given by certified digits could not be decided exactly"),
        };
    }
    if problem.domain == Domain::Real {
        return Ok(Some(i32::from(real_sign(store, id)?)));
    }
    match complex_is_zero(store, id)? {
        ZeroTest::Zero => Ok(Some(0)),
        ZeroTest::Nonzero => Ok(Some(1)),
        _ => no_method("the engine cannot decide exactly whether a value is zero"),
    }
}

/// Whether the system's relations and conditions all hold at a point (exactly, or by certified sign) (`holdsAt`).
pub fn holds_at(store: &mut ExpressionStore, problem: &RelationProblem, point: &[ExprId]) -> Res<bool> {
    let env: BTreeMap<String, ExprId> = problem.targets.iter().cloned().zip(point.iter().copied()).collect();
    for r in &problem.relations {
        let d = store.sub(r.lhs, r.rhs)?;
        let s = sign_at(store, problem, &env, d)?;
        let ok = s.is_some_and(|s| match r.op {
            Op::Eq => s == 0,
            Op::Ne => s != 0,
            Op::Lt => s < 0,
            _ => s <= 0,
        });
        if !ok {
            return Ok(false);
        }
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let ok = match c.other {
            Some(o) => {
                let d = store.sub(c.expr, o)?;
                let first = sign_at(store, problem, &env, d)?;
                if first == Some(0) {
                    false
                } else {
                    let d = store.sub(c.expr, o)?;
                    sign_at(store, problem, &env, d)?.is_some()
                }
            }
            None => sign_at(store, problem, &env, c.expr)?.is_some_and(|s| s != 0),
        };
        if !ok {
            return Ok(false);
        }
    }
    Ok(true)
}

const GRID: [(i64, i64); 8] = [(0, 1), (1, 1), (-1, 1), (2, 1), (-2, 1), (1, 2), (-1, 2), (3, 1)];

/// Every claimed solution of a system with kernels holds, at samples of its families (`verifyEliminationSamples`).
pub fn verify_elimination_samples(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
) -> Res<()> {
    let check = |store: &mut ExpressionStore, ids: &[ExprId]| -> Res<()> {
        if !holds_at(store, problem, ids)? {
            refute_at(store, &problem.targets, ids)?;
            return fail("a point of the answer does not satisfy the rows");
        }
        Ok(())
    };
    match set {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                let mut ids = Vec::with_capacity(p.len());
                for v in p {
                    ids.push(value_expression(store, v)?);
                }
                check(store, &ids)?;
            }
        }
        SolutionSet::Periodic {
            values,
            integer_parameters,
            ..
        } => {
            for k in [-1i64, 0, 1, 2] {
                let mut ids = Vec::with_capacity(values.len());
                for v in values {
                    let mut env = BTreeMap::new();
                    for name in integer_parameters {
                        env.insert(name.clone(), store.integer(BigInt::from(k))?);
                    }
                    ids.push(store.substitute(*v, &env)?);
                }
                check(store, &ids)?;
            }
        }
        SolutionSet::Parametric {
            values,
            free_parameters,
            ..
        } => {
            for (a, b) in GRID {
                let mut ids = Vec::with_capacity(values.len());
                for v in values {
                    let mut env = BTreeMap::new();
                    for name in free_parameters {
                        let q = rational(&mut store.ctx, BigInt::from(a), BigInt::from(b))?;
                        env.insert(name.clone(), store.number(q)?);
                    }
                    ids.push(store.substitute(*v, &env)?);
                }
                check(store, &ids)?;
            }
        }
        SolutionSet::Union(sets) => {
            for s in sets {
                verify_elimination_samples(store, problem, s)?;
            }
        }
        _ => return no_method("there is no check for this kind of answer to a system with functions such as e^x"),
    }
    Ok(())
}

struct Piece {
    variables: Vec<String>,
    values: Vec<ExprId>,
    free_parameters: Vec<String>,
    constraints: Vec<Condition>,
}

/// Infinite polynomial answers: compare with the system decided at samples of the common free targets
/// (`verifyInfiniteSamples`).
pub fn verify_infinite_samples(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    set: &SolutionSet,
    decide: &mut Decide,
) -> Res<()> {
    let list: Vec<&SolutionSet> = match set {
        SolutionSet::Union(sets) => sets.iter().collect(),
        other => vec![other],
    };
    let mut pieces = Vec::with_capacity(list.len());
    for s in list {
        let SolutionSet::Parametric {
            variables,
            values,
            free_parameters,
            constraints,
        } = s
        else {
            return no_method("there is no check for a piece of this kind");
        };
        pieces.push(Piece {
            variables: variables.clone(),
            values: values.clone(),
            free_parameters: free_parameters.clone(),
            constraints: constraints.clone(),
        });
    }
    let targets = &problem.targets;
    let free: Vec<String> = targets
        .iter()
        .filter(|t| pieces.iter().all(|p| p.free_parameters.contains(t)))
        .cloned()
        .collect();
    if free.is_empty() {
        return no_method("the pieces of the answer have no free unknown in common");
    }
    let dependents: Vec<String> = targets.iter().filter(|t| !free.contains(t)).cloned().collect();
    // Samples: small rationals.
    let mut values: Vec<Rational> = Vec::with_capacity(GRID.len());
    for (a, b) in GRID {
        values.push(rational(&mut store.ctx, BigInt::from(a), BigInt::from(b))?);
    }
    for sample in tuples(&values, free.len()) {
        store.ctx.tick(1)?;
        let mut env = BTreeMap::new();
        for (i, t) in free.iter().enumerate() {
            env.insert(t.clone(), store.number(sample[i].clone())?);
        }
        let mut relations = Vec::with_capacity(problem.relations.len());
        for r in &problem.relations {
            let lhs = store.substitute(r.lhs, &env)?;
            let rhs = store.substitute(r.rhs, &env)?;
            relations.push(Relation { op: r.op, lhs, rhs });
        }
        let mut conditions = Vec::with_capacity(problem.conditions.len());
        for c in &problem.conditions {
            let expr = store.substitute(c.expr, &env)?;
            let other = match c.other {
                Some(o) => Some(store.substitute(o, &env)?),
                None => None,
            };
            conditions.push(Condition {
                kind: c.kind,
                expr,
                other,
            });
        }
        let mut input = ProblemInput::new(problem.domain, relations, dependents.clone());
        input.conditions = conditions;
        let fixed = relation_problem(store, input)?;
        let decided = match decide(store, &fixed)? {
            EquationOutcome::Empty { .. } => finite_set(&dependents, Vec::new())?,
            EquationOutcome::Solved { set, .. } => canonical(store, &set, problem.domain)?,
            _ => return no_method("the problem could not be decided at a test value"),
        };
        let claimed = restrict(store, &pieces, &free, &env, &dependents, problem.domain)?;
        let ok = match claimed {
            Some(c) => same_set(store, &c, &decided)?,
            None => false,
        };
        if !ok {
            return fail("the claimed pieces differ from the system at a sample");
        }
    }
    Ok(())
}

fn tuples(values: &[Rational], k: usize) -> Vec<Vec<Rational>> {
    let mut out: Vec<Vec<Rational>> = vec![Vec::new()];
    for _ in 0..k {
        out = out
            .iter()
            .flat_map(|t| {
                values.iter().map(move |v| {
                    let mut u = t.clone();
                    u.push(v.clone());
                    u
                })
            })
            .collect();
    }
    out.truncate(64);
    out
}

fn restrict(
    store: &mut ExpressionStore,
    pieces: &[Piece],
    free: &[String],
    env: &BTreeMap<String, ExprId>,
    dependents: &[String],
    domain: Domain,
) -> Res<Option<SolutionSet>> {
    let mut points: Vec<Point> = Vec::new();
    let mut whole: Option<Vec<ExactValue>> = None;
    for p in pieces {
        let mut own = Vec::new();
        for (i, c) in p.constraints.iter().enumerate() {
            if store.free_symbols(&c.exprs())?.iter().all(|s| free.contains(s)) {
                own.push(i);
            }
        }
        let mut holds = true;
        for &i in &own {
            if !condition_holds(store, &p.constraints[i], env, domain)? {
                holds = false;
                break;
            }
        }
        if !holds {
            continue;
        }
        if p.free_parameters.iter().any(|t| !free.contains(t)) {
            // A dependent left free here: the whole line (or plane) of it, minus excluded values.
            if dependents.len() != 1 {
                return Ok(None);
            }
            let except = whole.get_or_insert_with(Vec::new);
            for (i, c) in p.constraints.iter().enumerate() {
                if own.contains(&i) {
                    continue;
                }
                if c.kind != ConditionKind::NotEqual {
                    return Ok(None);
                }
                let o = store.substitute(c.other.expect("a comparison"), env)?;
                let Evaluation::Exact(v) = evaluate_exact(store, o, domain)? else {
                    return Ok(None);
                };
                except.push(v);
            }
            continue;
        }
        let mut point = Vec::with_capacity(dependents.len());
        for t in dependents {
            let at = p.variables.iter().position(|v| v == t).expect("a dependent");
            let id = store.substitute(p.values[at], env)?;
            match evaluate_exact(store, id, domain)? {
                Evaluation::Undefined(_) => return Ok(None),
                Evaluation::Exact(v) => point.push(PointValue::from(v)),
                Evaluation::NotExact(..) => point.push(PointValue::Expression(id)),
            }
        }
        points.push(point);
    }
    if let Some(except) = whole {
        let set = SolutionSet::Cofinite {
            variables: dependents.to_vec(),
            except: except.into_iter().map(|v| vec![PointValue::from(v)]).collect(),
        };
        return Ok(Some(canonical(store, &set, domain)?));
    }
    let f = finite_set(dependents, points)?;
    let n = normalize_set(store, &f, domain)?;
    Ok(Some(canonical(store, &n, domain)?))
}
