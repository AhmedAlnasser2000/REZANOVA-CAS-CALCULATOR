// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G2a): the Q-linear relations between elements of Q(x) and logarithmic derivatives (port of
//! `core/rational-logarithmic-relations.ts`, the Q(x) base case of the radical logarithmic-derivative procedure):
//! all (c, e) ∈ Q^n × Q^m with Σ cᵢ·vᵢ = Σ e_j·g_j′/g_j, where g_1, …, g_m are the distinct irreducible factors of the
//! vᵢ's denominators.
//!
//! The factors come in TypeScript's order (each denominator's `factorRecursivePolynomial`, which is
//! `factorRationalPolynomial` over Q[x]: [`crate::mv_factor::factor_rational_ordered`]), first appearances kept. The
//! relation is one equation over Q(x); comparing coefficients over a common denominator gives a homogeneous linear
//! system over Q whose nullspace basis (from the reduced echelon form, unknowns in TypeScript's order) is unique, so it
//! is TypeScript's. Each basis vector becomes a radical relation: its valuations e_j over a common denominator N
//! (the index), so that Π g_j^{N·e_j} is a polynomial power product (`radicalValuations`).
//!
//! Since PORT3 G5a the relations keep their evidence (each denominator's certified factorization, the clearing, the
//! system's elimination and the projection's), and [`verify_log_relations`] checks that the basis is complete
//! without factoring or solving again.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::integer::{igcd, imul, iquot};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::mv_factor::{RationalFactorEvidence, factor_rational_evidence, verify_rational_factorization};
use crate::poly::{Poly, exact_divide, gcd};
use crate::rational::Rational;

/// One relation: the coefficients cᵢ of the inputs, the valuations e_j of the factors, the common denominator N of
/// the valuations, and the integer powers N·e_j.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadicalRelation {
    /// cᵢ.
    pub coefficients: Vec<Rational>,
    /// e_j.
    pub valuations: Vec<Rational>,
    /// N, the lcm of the valuations' denominators.
    pub index: BigInt,
    /// N·e_j.
    pub powers: Vec<BigInt>,
}

/// The relations, with the factors they refer to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRelations {
    /// Each input denominator's certified factorization.
    pub factorizations: Vec<RationalFactorEvidence>,
    /// The distinct monic irreducible factors of the denominators, in TypeScript's order.
    pub factors: Vec<Poly<Rational>>,
    /// A common denominator of the inputs and the −g_j′/g_j.
    pub denominator: Poly<Rational>,
    /// Their numerators over it: the columns of the coefficient system.
    pub columns: Vec<Poly<Rational>>,
    /// The coefficient system's elimination; its nullspace is the basis.
    pub linear: LinearSolution<Rational>,
    /// A basis of the relations.
    pub basis: Vec<RadicalRelation>,
    /// The elimination of the basis' projections to the inputs' coefficients, when the basis is not empty.
    pub projection: Option<LinearSolution<Rational>>,
    /// The nullspace of those projections (`independence`).
    pub independence: Vec<Vec<Rational>>,
}

/// N and N·e_j for valuations e_j (`radicalValuations`).
pub fn radical_valuations(ctx: &mut Ctx, coefficients: &[Rational], valuations: &[Rational]) -> Res<RadicalRelation> {
    let mut index = BigInt::ONE;
    for v in valuations {
        let g = igcd(ctx, &index, v.denominator())?;
        let reduced = iquot(ctx, &index, &g)?;
        index = imul(ctx, &reduced, v.denominator())?;
    }
    let mut powers = Vec::with_capacity(valuations.len());
    for v in valuations {
        let scale = iquot(ctx, &index, v.denominator())?;
        powers.push(imul(ctx, v.numerator(), &scale)?);
    }
    Ok(RadicalRelation {
        coefficients: coefficients.to_vec(),
        valuations: valuations.to_vec(),
        index,
        powers,
    })
}

/// The homogeneous system over Q whose columns are polynomials' coefficients.
fn column_system(ctx: &mut Ctx, columns: &[Poly<Rational>]) -> Res<LinearSystem<Rational>> {
    let rows = columns.iter().map(|p| p.coefficients().len()).max().unwrap_or(0);
    ctx.allocate((rows * (columns.len() + 1)) as u64)?;
    let zero = Rational::zero();
    let matrix = (0..rows)
        .map(|i| {
            columns
                .iter()
                .map(|p| p.coefficient(i).cloned().unwrap_or(zero.clone()))
                .collect()
        })
        .collect();
    Ok(LinearSystem {
        columns: columns.len(),
        matrix,
        rhs: alloc::vec![zero.clone(); rows],
    })
}

/// The nullspace of a consistent homogeneous solution.
fn nullspace_of<'a>(solution: &'a LinearSolution<Rational>, what: &str) -> Res<&'a Vec<Vec<Rational>>> {
    match &solution.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => crate::execution::fail(Code::VerificationFailed, what),
    }
}

/// The inputs, then −g_j′/g_j.
fn entries(ctx: &mut Ctx, k: &Qx, inputs: &[QxElement], factors: &[Poly<Rational>]) -> Res<Vec<QxElement>> {
    let r = &k.ring;
    let mut entries: Vec<QxElement> = inputs.to_vec();
    for g in factors {
        let dg = r.derivative(ctx, g)?;
        let quotient = k.make(ctx, &dg, g)?;
        entries.push(k.neg(ctx, &quotient)?);
    }
    Ok(entries)
}

/// The n × |basis| system whose column j is basis j's coefficients.
fn projection_system(ctx: &mut Ctx, basis: &[RadicalRelation], n: usize) -> Res<LinearSystem<Rational>> {
    ctx.allocate((n * (basis.len() + 1)) as u64)?;
    let matrix = (0..n)
        .map(|i| basis.iter().map(|b| b.coefficients[i].clone()).collect())
        .collect();
    Ok(LinearSystem {
        columns: basis.len(),
        matrix,
        rhs: alloc::vec![Rational::zero(); n],
    })
}

/// The relations among `inputs` and the logarithmic derivatives of their denominators' factors
/// (`solveRationalLogarithmicDerivativeRelations`).
pub fn solve_log_relations(ctx: &mut Ctx, k: &Qx, inputs: &[QxElement]) -> Res<LogRelations> {
    ctx.producer("solve_log_relations")?;
    let r = &k.ring;
    let (mut factors, mut factorizations): (Vec<Poly<Rational>>, Vec<RationalFactorEvidence>) =
        (Vec::new(), Vec::new());
    for v in inputs {
        let Some(f) = factor_rational_evidence(ctx, r, v.denominator())? else {
            return crate::execution::fail(Code::VerificationFailed, "zero logarithmic denominator");
        };
        for (g, _) in &f.factorization.factors {
            if !factors.contains(g) {
                factors.push(g.clone());
            }
        }
        factorizations.push(f);
    }
    // Σ cᵢ·vᵢ − Σ e_j·g_j′/g_j = 0 over the lcm of the denominators, coefficient by coefficient.
    let entries = entries(ctx, k, inputs, &factors)?;
    let mut lcm = r.one();
    for e in &entries {
        let g = gcd(ctx, r, &lcm, e.denominator())?;
        let reduced = exact_divide(ctx, r, &lcm, &g)?;
        lcm = r.mul(ctx, &reduced, e.denominator())?;
    }
    let mut columns = Vec::with_capacity(entries.len());
    for e in &entries {
        let q = exact_divide(ctx, r, &lcm, e.denominator())?;
        columns.push(r.mul(ctx, e.numerator(), &q)?);
    }
    let n = inputs.len();
    let system = column_system(ctx, &columns)?;
    let linear = solve_linear_system(ctx, &RationalField, &system)?;
    let mut basis = Vec::new();
    for v in nullspace_of(&linear, "homogeneous radical relation system")? {
        basis.push(radical_valuations(ctx, &v[..n], &v[n..])?);
    }
    // The projections to the inputs' coefficients: their dependencies (`independence`).
    let (projection, independence) = if basis.is_empty() {
        (None, Vec::new())
    } else {
        let system = projection_system(ctx, &basis, n)?;
        let solution = solve_linear_system(ctx, &RationalField, &system)?;
        let nullspace = nullspace_of(&solution, "homogeneous independence system")?.clone();
        (Some(solution), nullspace)
    };
    Ok(LogRelations {
        factorizations,
        factors,
        denominator: lcm,
        columns,
        linear,
        basis,
        projection,
        independence,
    })
}

/// Checks that the relations are all of them, without factoring or solving (`verifyRationalLogarithmicRelations`):
/// each denominator's factorization, the factors in order of first appearance, the clearing over a nonzero common
/// denominator, the system's elimination with the basis as its nullspace, each relation, and the projections'
/// independence.
pub fn verify_log_relations(ctx: &mut Ctx, k: &Qx, inputs: &[QxElement], e: &LogRelations) -> Res<()> {
    let r = &k.ring;
    demand(
        e.factorizations.len() == inputs.len(),
        Code::VerificationFailed,
        "logarithmic relation input coverage",
    )?;
    let mut distinct: Vec<&Poly<Rational>> = Vec::new();
    for (v, f) in inputs.iter().zip(&e.factorizations) {
        verify_rational_factorization(ctx, r, v.denominator(), f)?;
        for (g, _) in &f.factorization.factors {
            if !distinct.contains(&g) {
                distinct.push(g);
            }
        }
    }
    demand(
        distinct.len() == e.factors.len() && distinct.iter().zip(&e.factors).all(|(a, b)| *a == b),
        Code::VerificationFailed,
        "logarithmic relation prime coverage",
    )?;
    let entries = entries(ctx, k, inputs, &e.factors)?;
    demand(
        !e.denominator.is_zero() && e.columns.len() == entries.len(),
        Code::VerificationFailed,
        "logarithmic relation clearing coverage",
    )?;
    for (entry, column) in entries.iter().zip(&e.columns) {
        let q = exact_divide(ctx, r, &e.denominator, entry.denominator())?;
        demand(
            r.mul(ctx, entry.numerator(), &q)? == *column,
            Code::VerificationFailed,
            "logarithmic relation clearing identity",
        )?;
    }
    let system = column_system(ctx, &e.columns)?;
    verify_linear_solution(ctx, &RationalField, &system, &e.linear)?;
    let n = inputs.len();
    let nullspace = nullspace_of(&e.linear, "logarithmic complete rational basis")?;
    demand(
        nullspace.len() == e.basis.len(),
        Code::VerificationFailed,
        "logarithmic complete rational basis",
    )?;
    for (v, b) in nullspace.iter().zip(&e.basis) {
        demand(
            radical_valuations(ctx, &v[..n], &v[n..])? == *b,
            Code::VerificationFailed,
            "radical witness mapping",
        )?;
    }
    check_log_relations(ctx, k, inputs, e)?;
    match &e.projection {
        None => demand(
            e.basis.is_empty() && e.independence.is_empty(),
            Code::VerificationFailed,
            "logarithmic projected basis independence",
        ),
        Some(solution) => {
            let system = projection_system(ctx, &e.basis, n)?;
            verify_linear_solution(ctx, &RationalField, &system, solution)?;
            let nullspace = nullspace_of(solution, "logarithmic projected basis independence")?;
            demand(
                nullspace.is_empty() && e.independence.is_empty(),
                Code::VerificationFailed,
                "logarithmic projected basis independence",
            )
        }
    }
}

/// Checks each relation: Σ cᵢ·vᵢ = Σ e_j·g_j′/g_j, and its index and powers.
pub fn check_log_relations(ctx: &mut Ctx, k: &Qx, inputs: &[QxElement], claim: &LogRelations) -> Res<()> {
    let r = &k.ring;
    for b in &claim.basis {
        demand(
            b.coefficients.len() == inputs.len() && b.valuations.len() == claim.factors.len(),
            Code::VerificationFailed,
            "relation coverage",
        )?;
        let mut sum = k.zero();
        for (v, c) in inputs.iter().zip(&b.coefficients) {
            let s = k.from_coefficient(ctx, c.clone())?;
            let t = k.mul(ctx, &s, v)?;
            sum = k.add(ctx, &sum, &t)?;
        }
        for (g, e) in claim.factors.iter().zip(&b.valuations) {
            let dg = r.derivative(ctx, g)?;
            let quotient = k.make(ctx, &dg, g)?;
            let s = k.from_coefficient(ctx, e.clone())?;
            let t = k.mul(ctx, &s, &quotient)?;
            sum = k.sub(ctx, &sum, &t)?;
        }
        demand(sum == k.zero(), Code::VerificationFailed, "logarithmic relation")?;
        let expected = radical_valuations(ctx, &b.coefficients, &b.valuations)?;
        demand(expected == *b, Code::VerificationFailed, "relation index and powers")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
