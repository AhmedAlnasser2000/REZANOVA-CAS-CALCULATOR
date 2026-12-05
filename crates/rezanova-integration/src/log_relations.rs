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

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::integer::{igcd, imul, iquot};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::mv_factor::factor_rational_ordered;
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
    /// The distinct monic irreducible factors of the denominators, in TypeScript's order.
    pub factors: Vec<Poly<Rational>>,
    /// A basis of the relations.
    pub basis: Vec<RadicalRelation>,
    /// The nullspace of the basis' projections to the inputs' coefficients (`independence`).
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

/// The nullspace of a homogeneous system over Q given by its columns (each a polynomial's coefficients).
fn nullspace(ctx: &mut Ctx, columns: &[Poly<Rational>]) -> Res<Vec<Vec<Rational>>> {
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
    let system = LinearSystem {
        columns: columns.len(),
        matrix,
        rhs: alloc::vec![zero.clone(); rows],
    };
    match solve_linear_system(ctx, &RationalField, &system)?.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => {
            crate::execution::fail(Code::VerificationFailed, "homogeneous radical relation system")
        }
    }
}

/// The relations among `inputs` and the logarithmic derivatives of their denominators' factors
/// (`solveRationalLogarithmicDerivativeRelations`).
pub fn solve_log_relations(ctx: &mut Ctx, k: &Qx, inputs: &[QxElement]) -> Res<LogRelations> {
    let r = &k.ring;
    let mut factors: Vec<Poly<Rational>> = Vec::new();
    for v in inputs {
        let Some(f) = factor_rational_ordered(ctx, r, v.denominator())? else {
            return crate::execution::fail(Code::VerificationFailed, "zero logarithmic denominator");
        };
        for (g, _) in f.factors {
            if !factors.contains(&g) {
                factors.push(g);
            }
        }
    }
    // Σ cᵢ·vᵢ − Σ e_j·g_j′/g_j = 0 over the lcm of the denominators, coefficient by coefficient.
    let mut entries: Vec<QxElement> = inputs.to_vec();
    for g in &factors {
        let dg = r.derivative(ctx, g)?;
        let quotient = k.make(ctx, &dg, g)?;
        entries.push(k.neg(ctx, &quotient)?);
    }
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
    let mut basis = Vec::new();
    for v in nullspace(ctx, &columns)? {
        basis.push(radical_valuations(ctx, &v[..n], &v[n..])?);
    }
    // The projections to the inputs' coefficients: their dependencies (`independence`).
    let independence = if basis.is_empty() {
        Vec::new()
    } else {
        projection_nullspace(ctx, &basis, n)?
    };
    Ok(LogRelations {
        factors,
        basis,
        independence,
    })
}

/// The nullspace of the n × |basis| system whose column j is basis j's coefficients.
fn projection_nullspace(ctx: &mut Ctx, basis: &[RadicalRelation], n: usize) -> Res<Vec<Vec<Rational>>> {
    ctx.allocate((n * (basis.len() + 1)) as u64)?;
    let matrix = (0..n)
        .map(|i| basis.iter().map(|b| b.coefficients[i].clone()).collect())
        .collect();
    let system = LinearSystem {
        columns: basis.len(),
        matrix,
        rhs: alloc::vec![Rational::zero(); n],
    };
    match solve_linear_system(ctx, &RationalField, &system)?.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => {
            crate::execution::fail(Code::VerificationFailed, "homogeneous independence system")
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
