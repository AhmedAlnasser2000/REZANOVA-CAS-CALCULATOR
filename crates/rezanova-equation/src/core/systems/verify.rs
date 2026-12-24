// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Independent evidence for a system outcome (port of `core/systems/verify.ts`, W0C-1 PORT4):
//! - the proof is the problem itself;
//! - every claimed point satisfies every atom exactly (equations vanish, ≠ atoms and natural-domain bases do not);
//! - a parametric set satisfies every equation identically in its free targets;
//! - completeness of a linear system: an independent Bareiss solve over ℚ must agree (inconsistent ⇔ no point before
//!   ≠ atoms; full rank ⇔ the claimed point; rank r ⇔ n − r free targets);
//! - re-derivation gives the same set, unless the checks above already prove completeness (finite polynomial answers
//!   by the Hermite count; linear systems by the Bareiss rank, see EQUATION-PROOF-PERFORMANCE1).
//!
//! With parameters, each case is specialized at samples and compared with the parameter-free decision (the parameters
//! gate's verifier).

use std::cmp::Ordering;
use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::linear::{LinearSolution, solve_linear};
use crate::core::algebra::rational::{Rational, r_negate, rational};
use crate::core::cad::prove_region::prove;
use crate::core::cad::verify::verify_cad_outcome;
use crate::core::decide::decide_equation;
use crate::core::evidence::Evidence;
use crate::core::execution::{Code, EqError, Res};
use crate::core::numeric::cover_box::verify_certified_system;
use crate::core::parameters::mpoly::{exps, fraction_of, key, to_expression};
use crate::core::parameters::prover::refute_at;
use crate::core::parameters::specialize::{ParamAtom, parametric_atoms};
use crate::core::parameters::verify::verify_parametric_outcome_with;
use crate::core::representation::evaluate::{Evaluation, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Op, RelationProblem};
use crate::core::representation::solution_set::{
    EquationOutcome, Point, PointValue, SolutionSet, assert_outcome, compare_values, finite_set, normalize_set,
    set_key, value_expression,
};
use crate::core::representation::transform::verify_proof_log;
use crate::core::systems::linear::is_linear;
use crate::core::systems::solve::{decide_system, targets_in_kernel};
use crate::core::systems::verify_nonlinear::{
    holds_at, verify_elimination_samples, verify_infinite_samples, verify_polynomial_certificate,
};
use crate::core::systems::verify_split::verify_split;
use crate::core::systems::verify_unequal::unequal_rows_are;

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

fn same_point(store: &mut ExpressionStore, a: &Point, b: &Point) -> Res<bool> {
    for (j, v) in a.iter().enumerate() {
        if compare_values(store, v, &b[j])? != Ordering::Equal {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The systems verifier (`verifySystemOutcome`).
pub fn verify_system_outcome(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
) -> Res<Evidence> {
    assert_outcome(outcome)?;
    let proof = match outcome {
        EquationOutcome::Solved { proof, .. } | EquationOutcome::Empty { proof } => proof,
        _ => return Ok(Evidence::Proven),
    };
    // W3a task 1: a nonlinear system with parameters that the decomposition decided is checked by its verifier: a
    // proof cell by cell, then a second decomposition in another order.
    if proof.by_cad {
        return verify_cad_outcome(store, problem, outcome);
    }
    if !problem.parameters.is_empty() {
        let mut rederive = |s: &mut ExpressionStore, p: &RelationProblem| decide_system(s, p);
        return verify_parametric_outcome_with(store, problem, outcome, &mut rederive);
    }
    let n = problem.targets.len();
    let domain = problem.domain;
    if proof.root != problem.hash {
        return fail("proof does not start from the problem");
    }
    let report = verify_proof_log(store, proof, &[])?;
    if report.leaves.len() != 1 || report.leaves[0] != problem.hash {
        return fail("a systems proof is the problem itself");
    }
    let set = match outcome {
        EquationOutcome::Solved { set, .. } => Some(set),
        _ => None,
    };
    if targets_in_kernel(store, problem)? {
        if let Some(set) = set {
            verify_elimination_samples(store, problem, set)?;
            // Certified system solutions: certificates, and completeness by an independent cover where it applies.
            if verify_certified_system(store, problem, set)? {
                return Ok(Evidence::Proven);
            }
        }
        rederive(store, problem, outcome)?;
        return Ok(Evidence::Tested);
    }
    let atoms = match parametric_atoms(store, problem)? {
        Err(_) => return no_method("the rows are not polynomials"),
        Ok((_, atoms)) => atoms,
    };
    if let Some(s) = set
        && unequal_rows_are(store, &atoms, s, &problem.targets)?
    {
        return Ok(Evidence::Proven);
    }
    if !atoms.iter().filter(|a| a.op == Op::Eq).all(|a| is_linear(a, n)) {
        let s = match set {
            Some(s) => s.clone(),
            None => finite_set(&problem.targets, Vec::new())?,
        };
        // EQUATION-CHECK1 part 5: over ℝ, an answer with infinitely many solutions is proven cell by cell; a wrong one
        // fails there with its point. The split certificate stays, and is the evidence where that proof is not reached.
        let infinite = proof.split.is_some() || !matches!(s, SolutionSet::Finite { .. });
        let shown = infinite && prove(store, problem, &s)?;
        // W2e step 4d (decisions 88, 95): a decomposed answer is proven by its split certificate.
        if let Some(claim) = proof.split.as_deref() {
            let evidence = verify_split(store, problem, &atoms, &s, claim)?;
            return Ok(if shown { Evidence::Proven } else { evidence });
        }
        if shown {
            return Ok(Evidence::Proven);
        }
        if let SolutionSet::Finite { points, .. } = &s {
            for (i, p) in points.iter().enumerate() {
                for q in &points[..i] {
                    if same_point(store, p, q)? {
                        return fail("a point is claimed twice");
                    }
                }
            }
            // Complete without re-derivation: distinct claimed solutions, as many as the Hermite count of the
            // (certified) basis's solutions, are all of them.
            let certificate = verify_polynomial_certificate(
                store,
                problem,
                &atoms,
                &s,
                proof.rur.as_deref(),
                proof.recipe.as_deref(),
            );
            match certificate {
                Ok(true) => return Ok(Evidence::Proven),
                Ok(false) => {}
                // Finitely many real solutions, or none, beside infinitely many complex ones.
                Err(e) if e.code == Code::NotChecked => {
                    return if prove(store, problem, &s)? {
                        Ok(Evidence::Proven)
                    } else {
                        Err(e)
                    };
                }
                Err(e) => return Err(e),
            }
            for p in points {
                let mut ids = Vec::with_capacity(p.len());
                for v in p {
                    ids.push(value_expression(store, v)?);
                }
                if !holds_at(store, problem, &ids)? {
                    refute_at(store, &problem.targets, &ids)?;
                    return fail("a point of the answer does not satisfy the rows");
                }
            }
            // As many distinct solutions as the certified count, each put back exactly.
            return Ok(Evidence::Proven);
        }
        let mut decide = |st: &mut ExpressionStore, p: &RelationProblem| {
            if p.targets.len() > 1 {
                decide_system(st, p)
            } else {
                decide_equation(st, p)
            }
        };
        verify_infinite_samples(store, problem, &s, &mut decide)?;
        rederive(store, problem, outcome)?;
        return Ok(Evidence::Tested);
    }
    let at = |store: &mut ExpressionStore, atom: &ParamAtom, point: &Point| -> Res<bool> {
        let e = to_expression(store, &atom.poly)?;
        let mut env = BTreeMap::new();
        for (i, t) in problem.targets.iter().enumerate() {
            env.insert(t.clone(), value_expression(store, &point[i])?);
        }
        let id = store.substitute(e, &env)?;
        let Evaluation::Exact(v) = evaluate_exact(store, id, domain)? else {
            return no_method("a row could not be evaluated exactly at a solution");
        };
        let zero = matches!(v, ExactValue::Rational(q) if q.num.is_zero());
        Ok(if atom.op == Op::Eq { zero } else { !zero })
    };
    let all_at = |store: &mut ExpressionStore, point: &Point| -> Res<bool> {
        for a in &atoms {
            if !at(store, a, point)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    if let Some(SolutionSet::Finite { points, .. }) = set {
        for p in points {
            if !all_at(store, p)? {
                let mut at = Vec::with_capacity(p.len());
                for v in p {
                    at.push(value_expression(store, v)?);
                }
                refute_at(store, &problem.targets, &at)?;
                return fail("a point of the answer does not satisfy the rows");
            }
        }
    }
    if let Some(SolutionSet::Parametric {
        values,
        free_parameters,
        ..
    }) = set
    {
        for a in atoms.iter().filter(|a| a.op == Op::Eq) {
            let e = to_expression(store, &a.poly)?;
            let env: BTreeMap<String, ExprId> = problem.targets.iter().cloned().zip(values.iter().copied()).collect();
            let id = store.substitute(e, &env)?;
            let f = fraction_of(store, id, free_parameters)?;
            if f.is_none_or(|f| !f.num.terms.is_empty()) {
                return fail("a parametric set does not satisfy an equation identically");
            }
        }
    }
    if let Some(s) = set
        && !matches!(s, SolutionSet::Finite { .. } | SolutionSet::Parametric { .. })
    {
        return no_method("there is no check for this kind of answer to a system");
    }
    let equations: Vec<&ParamAtom> = atoms.iter().filter(|a| a.op == Op::Eq).collect();
    if equations.iter().all(|a| is_linear(a, n)) {
        // Independent Bareiss solve of A·x = b.
        let mut a_rows: Vec<Vec<Rational>> = Vec::with_capacity(equations.len());
        let mut b: Vec<Rational> = Vec::with_capacity(equations.len());
        for a in &equations {
            let width = a.poly.vars.len();
            let constant = match a.poly.terms.get(&key(&vec![0; width])) {
                Some(c) => c.clone(),
                None => rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?,
            };
            let mut coefficients = Vec::with_capacity(n);
            for i in 0..n {
                let e: Vec<i64> = (0..width).map(|j| i64::from(j == i)).collect();
                coefficients.push(match a.poly.terms.get(&key(&e)) {
                    Some(c) => c.clone(),
                    None => rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?,
                });
            }
            a_rows.push(coefficients);
            b.push(r_negate(&mut store.ctx, &constant)?);
        }
        let solution = solve_linear(&mut store.ctx, &a_rows, &b, Some(n))?;
        // Each branch that returns has proven the answer complete; the rest fall through to re-derivation.
        match solution {
            LinearSolution::Inconsistent { .. } => {
                if !matches!(outcome, EquationOutcome::Empty { .. }) {
                    return fail("an inconsistent system was claimed solvable");
                }
                return Ok(Evidence::Proven);
            }
            LinearSolution::Consistent { rank, particular, .. } if rank == n => {
                let point: Point = particular.into_iter().map(PointValue::Rational).collect();
                match set {
                    None => {
                        if all_at(store, &point)? {
                            return fail("claimed empty, but the unique point satisfies the system");
                        }
                    }
                    Some(SolutionSet::Finite { points, .. }) if points.len() == 1 => {
                        if !same_point(store, &points[0], &point)? {
                            return fail("the claimed point differs from the unique solution");
                        }
                    }
                    _ => return fail("the claimed point differs from the unique solution"),
                }
                return Ok(Evidence::Proven);
            }
            LinearSolution::Consistent { rank, .. } => {
                if let Some(s) = set {
                    let ok = matches!(s, SolutionSet::Parametric { free_parameters, .. } if free_parameters.len() == n - rank);
                    if !ok {
                        return fail("the claimed free targets differ from the nullity");
                    }
                }
            }
        }
        // Rank r < n without ≠ atoms: a parametric set inside the solution space, defined everywhere (polynomial
        // values) and with free targets mapping to themselves, projects onto all n − r of them, so it is the whole
        // (n − r)-dimensional space.
        if let Some(SolutionSet::Parametric {
            values,
            free_parameters,
            constraints,
            ..
        }) = set
            && constraints.is_empty()
            && atoms.iter().all(|a| a.op == Op::Eq)
        {
            let mut maps = true;
            for t in free_parameters {
                let at = problem.targets.iter().position(|x| x == t).expect("a target");
                if values[at] != store.symbol(t)? {
                    maps = false;
                    break;
                }
            }
            let mut polynomial = maps;
            if maps {
                for v in values {
                    let f = fraction_of(store, *v, free_parameters)?;
                    if !f.is_some_and(|f| f.den.terms.keys().all(|k| exps(k).iter().all(|e| *e == 0))) {
                        polynomial = false;
                        break;
                    }
                }
            }
            if polynomial {
                return Ok(Evidence::Proven);
            }
        }
    }
    if let Some(s) = set
        && prove(store, problem, s)?
    {
        return Ok(Evidence::Proven);
    }
    rederive(store, problem, outcome)?;
    Ok(Evidence::Tested)
}

fn rederive(store: &mut ExpressionStore, problem: &RelationProblem, outcome: &EquationOutcome) -> Res<()> {
    let domain = problem.domain;
    let again = decide_system(store, problem)?;
    if again.kind() != outcome.kind() {
        return fail("the exact method differs from the answer when it runs again");
    }
    if let (EquationOutcome::Solved { set: a, .. }, EquationOutcome::Solved { set: b, .. }) = (&again, outcome) {
        let na = normalize_set(store, a, domain)?;
        let ka = set_key(store, &na)?;
        let nb = normalize_set(store, b, domain)?;
        if ka != set_key(store, &nb)? {
            return fail("the answer differs from the one the exact method gives when it runs again");
        }
    }
    Ok(())
}
