//! L4 (PORT3 G2a): limited integration over Q(x) (port of `core/rational-limited-integration.ts`): the constants
//! c_j for which f + Σ c_j·w_j has an antiderivative in Q(x), with that antiderivative.
//!
//! Hermite reduction splits each of f, w_1, …, w_k into the derivative of a rational part and a residual with a
//! square-free denominator. f + Σ c_j·w_j is a derivative in Q(x) exactly when the combination of residuals vanishes,
//! a linear system over Q in the c_j (one equation per coefficient of the residuals over their common denominator).
//! Its solutions form an affine family: a particular solution (free coordinates zero) and a nullspace basis, both
//! unique for the solution set, so they are TypeScript's; each comes with its antiderivative, the matching
//! combination of rational parts (an arbitrary rational constant may be added).

use alloc::vec::Vec;

use crate::admission::{Qx, QxElement};
use crate::execution::{Ctx, Res};
use crate::field::{RationalField, Ring};
use crate::hermite::hermite_reduce;
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{exact_divide, gcd};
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

/// Solves the limited integration problem for f with the generators w_1, …, w_k (`solveRationalLimitedIntegration`).
pub fn solve_limited(ctx: &mut Ctx, k: &Qx, f: &QxElement, generators: &[QxElement]) -> Res<Limited> {
    let r = &k.ring;
    let mut primitives = Vec::with_capacity(generators.len() + 1);
    let mut residuals = Vec::with_capacity(generators.len() + 1);
    for h in core::iter::once(f).chain(generators) {
        let reduction = hermite_reduce(ctx, k, h)?;
        primitives.push(reduction.rational_part);
        residuals.push(reduction.residual);
    }
    // The residuals over their least common denominator; each must combine to zero coefficient by coefficient.
    let mut denominator = r.one();
    for v in &residuals {
        let g = gcd(ctx, r, &denominator, v.denominator())?;
        let reduced = exact_divide(ctx, r, &denominator, &g)?;
        denominator = r.mul(ctx, &reduced, v.denominator())?;
    }
    let mut numerators = Vec::with_capacity(residuals.len());
    for v in &residuals {
        let q = exact_divide(ctx, r, &denominator, v.denominator())?;
        numerators.push(r.mul(ctx, v.numerator(), &q)?);
    }
    let rows = denominator.degree().max(0) as usize;
    let columns = generators.len();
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
    let system = LinearSystem { columns, matrix, rhs };
    let solution = solve_linear_system(ctx, &RationalField, &system)?;
    let family = match solution.outcome {
        Outcome::Inconsistent { .. } => None,
        Outcome::Consistent { particular, nullspace } => {
            let ps = &primitives[1..];
            let value = combination(ctx, k, &primitives[0], ps, &particular)?;
            let first = LimitedPair {
                coefficients: particular,
                primitive: value,
            };
            let zero = k.zero();
            let mut directions = Vec::with_capacity(nullspace.len());
            for d in nullspace {
                let value = combination(ctx, k, &zero, ps, &d)?;
                directions.push(LimitedPair {
                    coefficients: d,
                    primitive: value,
                });
            }
            Some((first, directions))
        }
    };
    Ok(Limited { family })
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
