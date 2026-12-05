//! L4 (PORT3 G2a): the parametric Risch differential equation over Q(x) (port of `core/rational-parametric-rde.ts`):
//! all y ∈ Q(x) and constants c_1, …, c_k with y′ + a·y = b + Σ c_j·f_j.
//!
//! As in TypeScript: the denominators of a, b and the f_j are cleared by their lcm L, giving A·y′ + B·y = C_0 + Σ c_j·C_j
//! with A = L; the universal denominator U of A·y′ + B·y comes from PORT2's bound ([`crate::rde`], with the resonance
//! branch of G2a); y = P/U turns it into (A·U)·P′ + (B·U − A·U′)·P = Σ C_j·U²; the degree bound n comes from the
//! primitive equation with the forcing of largest degree; and the unknowns (P's coefficients up to degree n, then the
//! c_j) solve one linear system over Q. Its particular solution (free coordinates zero) and nullspace basis are unique
//! for that system, so they are TypeScript's.

use alloc::vec::Vec;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{exact_divide, gcd};
use crate::rational::Rational;
use crate::rde::{Triple, bound_denominator, columns, degree_bound, primitive_triple};

/// One member of the family: y and the constants c_j.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParametricPair {
    /// The constants c_1, …, c_k.
    pub coefficients: Vec<Rational>,
    /// y.
    pub value: QxElement,
}

/// The solutions of a parametric RDE.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParametricRde {
    /// The universal denominator U.
    pub denominator: crate::poly::Poly<Rational>,
    /// The bound on deg P (−1 when only P = 0).
    pub bound: rezanova_bigint::BigInt,
    /// The particular solution and the directions; `None` when there is no solution in Q(x).
    pub family: Option<(ParametricPair, Vec<ParametricPair>)>,
}

/// Solves y′ + a·y = b + Σ c_j·f_j over Q(x) (`solveRationalParametricRde`, with `forcing` = [f_1, …, f_k]).
pub fn solve_parametric_rde(
    ctx: &mut Ctx,
    k: &Qx,
    a: &QxElement,
    b: &QxElement,
    forcing: &[QxElement],
) -> Res<ParametricRde> {
    let r = &k.ring;
    let values: Vec<&QxElement> = [a, b].into_iter().chain(forcing).collect();
    // Clearing by the lcm of every denominator (`clear`).
    let mut lcm = r.one();
    for v in &values {
        let g = gcd(ctx, r, &lcm, v.denominator())?;
        let reduced = exact_divide(ctx, r, &lcm, &g)?;
        lcm = r.mul(ctx, &reduced, v.denominator())?;
    }
    let mut numerators = Vec::with_capacity(values.len());
    for v in &values {
        let q = exact_divide(ctx, r, &lcm, v.denominator())?;
        numerators.push(r.mul(ctx, &q, v.numerator())?);
    }
    let (big_a, big_b) = (lcm.clone(), numerators[0].clone());
    let cs = &numerators[1..];
    let denominator = bound_denominator(ctx, r, &big_a, &big_b)?.product;
    // The polynomial equation for P = U·y (`polynomial`).
    let au = r.mul(ctx, &big_a, &denominator)?;
    let bu = r.mul(ctx, &big_b, &denominator)?;
    let du = r.derivative(ctx, &denominator)?;
    let adu = r.mul(ctx, &big_a, &du)?;
    let bx = r.sub(ctx, &bu, &adu)?;
    let uu = r.mul(ctx, &denominator, &denominator)?;
    let mut forced = Vec::with_capacity(cs.len());
    for c in cs {
        forced.push(r.mul(ctx, c, &uu)?);
    }
    let mut largest = 0;
    for (i, c) in forced.iter().enumerate().skip(1) {
        if c.degree() > forced[largest].degree() {
            largest = i;
        }
    }
    let equation: Triple = primitive_triple(ctx, r, &au, &bx, &forced[largest])?;
    let bound = degree_bound(ctx, r, &equation)?;
    let count = columns(ctx, &bound)?;
    // The linear system (`matrix`): A·D(x^j) + B·x^j for j ≤ n, then −C_j for j ≥ 1; the right-hand side C_0.
    let mut images = Vec::with_capacity(count + forced.len() - 1);
    for j in 0..count {
        ctx.tick(1)?;
        let t = r.monomial(ctx, Rational::one(), j)?;
        let dt = r.derivative(ctx, &t)?;
        let x = r.mul(ctx, &au, &dt)?;
        let y = r.mul(ctx, &bx, &t)?;
        images.push(r.add(ctx, &x, &y)?);
    }
    for c in &forced[1..] {
        images.push(r.neg(ctx, c)?);
    }
    let mut rows = forced[0].coefficients().len();
    for image in &images {
        rows = rows.max(image.coefficients().len());
    }
    let width = images.len();
    ctx.allocate((rows * (width + 1)) as u64)?;
    let zero = Rational::zero();
    let mut matrix = Vec::with_capacity(rows);
    let mut rhs = Vec::with_capacity(rows);
    for i in 0..rows {
        matrix.push(
            images
                .iter()
                .map(|p| p.coefficient(i).cloned().unwrap_or(zero.clone()))
                .collect(),
        );
        rhs.push(forced[0].coefficient(i).cloned().unwrap_or(zero.clone()));
    }
    let system = LinearSystem {
        columns: width,
        matrix,
        rhs,
    };
    let solution = solve_linear_system(ctx, &RationalField, &system)?;
    let pair = |ctx: &mut Ctx, v: Vec<Rational>| -> Res<ParametricPair> {
        let p = r.make(ctx, v[..count].to_vec())?;
        Ok(ParametricPair {
            coefficients: v[count..].to_vec(),
            value: k.make(ctx, &p, &denominator)?,
        })
    };
    let family = match solution.outcome {
        Outcome::Inconsistent { .. } => None,
        Outcome::Consistent { particular, nullspace } => {
            let first = pair(ctx, particular)?;
            let mut directions = Vec::with_capacity(nullspace.len());
            for d in nullspace {
                directions.push(pair(ctx, d)?);
            }
            Some((first, directions))
        }
    };
    Ok(ParametricRde {
        denominator,
        bound,
        family,
    })
}

/// Checks a family: y′ + a·y = b + Σ c_j·f_j for the particular solution, y′ + a·y = Σ c_j·f_j for a direction.
pub fn check_parametric_rde(
    ctx: &mut Ctx,
    k: &Qx,
    a: &QxElement,
    b: &QxElement,
    forcing: &[QxElement],
    claim: &ParametricRde,
) -> Res<()> {
    let Some((particular, directions)) = &claim.family else {
        return Ok(());
    };
    let zero = k.zero();
    for (p, initial) in core::iter::once((particular, b)).chain(directions.iter().map(|d| (d, &zero))) {
        demand(
            p.coefficients.len() == forcing.len(),
            Code::VerificationFailed,
            "parametric coefficients",
        )?;
        let mut target = initial.clone();
        for (f, c) in forcing.iter().zip(&p.coefficients) {
            let s = k.from_coefficient(ctx, c.clone())?;
            let t = k.mul(ctx, &s, f)?;
            target = k.add(ctx, &target, &t)?;
        }
        let dy = k.derivative(ctx, &p.value)?;
        let ay = k.mul(ctx, a, &p.value)?;
        let lhs = k.add(ctx, &dy, &ay)?;
        demand(lhs == target, Code::VerificationFailed, "parametric RDE residual")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
