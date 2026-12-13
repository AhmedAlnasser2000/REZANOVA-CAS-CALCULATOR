// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G2a): limited integration over Q(x) (port of `core/rational-limited-integration.ts`): the constants
//! c_j for which f + Σ c_j·w_j has an antiderivative in Q(x), with that antiderivative.
//!
//! Hermite reduction splits each of f, w_1, …, w_k into the derivative of a rational part and a residual with a
//! square-free denominator. f + Σ c_j·w_j is a derivative in Q(x) exactly when the combination of residuals vanishes,
//! a linear system over Q in the c_j (one equation per coefficient of the residuals over their common denominator).
//! Its solutions form an affine family: a particular solution (free coordinates zero) and a nullspace basis, both
//! unique for the solution set, so they are TypeScript's; each comes with its antiderivative, the matching
//! combination of rational parts (an arbitrary rational constant may be added).
//!
//! Since PORT3 G5a the result keeps its evidence: each value's Hermite split with Bezout cofactors proving the
//! residual's denominator square-free, the residuals' common denominator and the system's elimination.
//! [`verify_limited`] checks them without reducing or solving: a proper fraction with a square-free denominator is a
//! derivative in Q(x) only when it is zero, so the constants are exactly the system's solutions.

use alloc::vec::Vec;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::hermite::hermite_reduce;
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Bezout, Poly, exact_divide, extended_gcd, gcd};
use crate::quotient::verify_bezout;
use crate::rational::Rational;

/// One member of the family: the constants and the antiderivative of f + Σ c_j·w_j (of Σ c_j·w_j for a direction).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LimitedPair {
    /// The constants c_j.
    pub coefficients: Vec<Rational>,
    /// The antiderivative in Q(x).
    pub primitive: QxElement,
}

/// The solutions of a limited integration problem.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Limited {
    /// Each of f, w_1, …: its Hermite split (rational part, residual) and gcd(D, D′) = 1 for the residual's
    /// denominator D.
    pub reductions: Vec<(QxElement, QxElement, Bezout<Rational>)>,
    /// A common multiple of the residuals' denominators.
    pub denominator: Poly<Rational>,
    /// The coefficient system's elimination.
    pub linear: LinearSolution<Rational>,
    /// The particular solution and the directions; `None` when no constants work.
    pub family: Option<(LimitedPair, Vec<LimitedPair>)>,
}

/// Σ c_j·values_j + initial.
fn combination(ctx: &mut Ctx, k: &Qx, initial: &QxElement, values: &[QxElement], cs: &[Rational]) -> Res<QxElement> {
    let mut out = initial.clone();
    for (v, c) in values.iter().zip(cs) {
        ctx.tick(1)?;
        let scalar = k.from_coefficient(ctx, c.clone())?;
        let term = k.mul(ctx, &scalar, v)?;
        out = k.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// The system whose solutions are the constants: the residual numerators over the common denominator, coefficient by
/// coefficient, those of w_j as columns and minus f's as the right-hand side.
fn system(
    ctx: &mut Ctx,
    k: &Qx,
    residuals: &[&QxElement],
    denominator: &Poly<Rational>,
) -> Res<LinearSystem<Rational>> {
    let r = &k.ring;
    let mut numerators = Vec::with_capacity(residuals.len());
    for v in residuals {
        let q = exact_divide(ctx, r, denominator, v.denominator())?;
        numerators.push(r.mul(ctx, v.numerator(), &q)?);
    }
    let rows = denominator.degree().max(0) as usize;
    let columns = residuals.len() - 1;
    ctx.allocate((rows * (columns + 1)) as u64)?;
    let zero = Rational::zero();
    let mut matrix = Vec::with_capacity(rows);
    let mut rhs = Vec::with_capacity(rows);
    for i in 0..rows {
        let row = numerators[1..]
            .iter()
            .map(|n| n.coefficient(i).cloned().unwrap_or(zero.clone()))
            .collect();
        matrix.push(row);
        rhs.push(numerators[0].coefficient(i).cloned().unwrap_or(zero.clone()).neg(ctx)?);
    }
    Ok(LinearSystem { columns, matrix, rhs })
}

/// The family read off the system's solution, with the matching combinations of rational parts.
fn family(
    ctx: &mut Ctx,
    k: &Qx,
    primitives: &[&QxElement],
    solution: &LinearSolution<Rational>,
) -> Res<Option<(LimitedPair, Vec<LimitedPair>)>> {
    let ps: Vec<QxElement> = primitives[1..].iter().map(|p| (*p).clone()).collect();
    Ok(match &solution.outcome {
        Outcome::Inconsistent { .. } => None,
        Outcome::Consistent { particular, nullspace } => {
            let value = combination(ctx, k, primitives[0], &ps, particular)?;
            let first = LimitedPair {
                coefficients: particular.clone(),
                primitive: value,
            };
            let zero = k.zero();
            let mut directions = Vec::with_capacity(nullspace.len());
            for d in nullspace {
                let value = combination(ctx, k, &zero, &ps, d)?;
                directions.push(LimitedPair {
                    coefficients: d.clone(),
                    primitive: value,
                });
            }
            Some((first, directions))
        }
    })
}

/// Solves the limited integration problem for f with the generators w_1, …, w_k (`solveRationalLimitedIntegration`).
pub fn solve_limited(ctx: &mut Ctx, k: &Qx, f: &QxElement, generators: &[QxElement]) -> Res<Limited> {
    ctx.producer("solve_limited")?;
    let r = &k.ring;
    let mut reductions = Vec::with_capacity(generators.len() + 1);
    for h in core::iter::once(f).chain(generators) {
        let reduction = hermite_reduce(ctx, k, h)?;
        let d = reduction.residual.denominator();
        let dd = r.derivative(ctx, d)?;
        let normal = extended_gcd(ctx, r, d, &dd)?;
        reductions.push((reduction.rational_part, reduction.residual, normal));
    }
    // The residuals over their least common denominator; each must combine to zero coefficient by coefficient.
    let mut denominator = r.one();
    for (_, v, _) in &reductions {
        let g = gcd(ctx, r, &denominator, v.denominator())?;
        let reduced = exact_divide(ctx, r, &denominator, &g)?;
        denominator = r.mul(ctx, &reduced, v.denominator())?;
    }
    let residuals: Vec<&QxElement> = reductions.iter().map(|(_, v, _)| v).collect();
    let system = system(ctx, k, &residuals, &denominator)?;
    let linear = solve_linear_system(ctx, &RationalField, &system)?;
    let primitives: Vec<&QxElement> = reductions.iter().map(|(p, _, _)| p).collect();
    let family = family(ctx, k, &primitives, &linear)?;
    Ok(Limited {
        reductions,
        denominator,
        linear,
        family,
    })
}

/// Checks a limited integration's family, or that there is none, without reducing or solving
/// (`verifyRationalLimitedIntegration`).
pub fn verify_limited(ctx: &mut Ctx, k: &Qx, f: &QxElement, generators: &[QxElement], e: &Limited) -> Res<()> {
    const FAIL: Code = Code::VerificationFailed;
    let r = &k.ring;
    demand(
        e.reductions.len() == generators.len() + 1 && !e.denominator.is_zero(),
        FAIL,
        "limited integration coverage",
    )?;
    for (h, (part, residual, normal)) in core::iter::once(f).chain(generators).zip(&e.reductions) {
        let d = residual.denominator();
        let dd = r.derivative(ctx, d)?;
        verify_bezout(ctx, r, d, &dd, normal)?;
        demand(
            normal.gcd == r.one() && residual.numerator().degree() < d.degree(),
            FAIL,
            "square-free proper residual",
        )?;
        let dp = k.derivative(ctx, part)?;
        demand(k.add(ctx, &dp, residual)? == *h, FAIL, "Hermite split")?;
    }
    let residuals: Vec<&QxElement> = e.reductions.iter().map(|(_, v, _)| v).collect();
    let system = system(ctx, k, &residuals, &e.denominator)?;
    verify_linear_solution(ctx, &RationalField, &system, &e.linear)?;
    let primitives: Vec<&QxElement> = e.reductions.iter().map(|(p, _, _)| p).collect();
    demand(
        family(ctx, k, &primitives, &e.linear)? == e.family,
        FAIL,
        "limited family mapping",
    )?;
    check_limited(ctx, k, f, generators, e)
}

/// Checks a family: each member's antiderivative differentiates to its combination (f + Σ c_j·w_j for the
/// particular solution, Σ c_j·w_j for a direction).
pub fn check_limited(ctx: &mut Ctx, k: &Qx, f: &QxElement, generators: &[QxElement], claim: &Limited) -> Res<()> {
    let Some((particular, directions)) = &claim.family else {
        return Ok(());
    };
    let zero = k.zero();
    for (pair, initial) in core::iter::once((particular, f)).chain(directions.iter().map(|d| (d, &zero))) {
        crate::execution::demand(
            pair.coefficients.len() == generators.len(),
            crate::execution::Code::VerificationFailed,
            "limited integration coefficients",
        )?;
        let target = combination(ctx, k, initial, generators, &pair.coefficients)?;
        let derivative = k.derivative(ctx, &pair.primitive)?;
        crate::execution::demand(
            derivative == target,
            crate::execution::Code::VerificationFailed,
            "limited integration antiderivative",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
