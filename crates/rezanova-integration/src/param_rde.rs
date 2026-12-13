// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G2a): the parametric Risch differential equation over Q(x) (port of `core/rational-parametric-rde.ts`):
//! all y ∈ Q(x) and constants c_1, …, c_k with y′ + a·y = b + Σ c_j·f_j.
//!
//! As in TypeScript: the denominators of a, b and the f_j are cleared by their lcm L, giving A·y′ + B·y = C_0 + Σ c_j·C_j
//! with A = L; the universal denominator U of A·y′ + B·y comes from PORT2's bound ([`crate::rde`], with the resonance
//! branch of G2a); y = P/U turns it into (A·U)·P′ + (B·U − A·U′)·P = Σ C_j·U²; the degree bound n comes from the
//! primitive equation with the forcing of largest degree; and the unknowns (P's coefficients up to degree n, then the
//! c_j) solve one linear system over Q. Its particular solution (free coordinates zero) and nullspace basis are unique
//! for that system, so they are TypeScript's.
//!
//! Since PORT3 G5a the result keeps its evidence in PORT2's certificate style (owner decisions of 2026-12-04 and
//! 2026-12-08): the clearing's common denominator, the universal denominator's square-free decomposition with its
//! coprimality cofactors, valuation splits and resonances ([`RdeDenominator`]), the degree equation, and the linear
//! system's elimination. [`verify_parametric_rde`] checks a family, or that there is none, without solving.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer_roots::verify_integer_roots;
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Bezout, Poly, PolyRing, divide, exact_divide, extended_gcd, gcd};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::rde::{
    Resonance, Triple, bound_denominator, columns, degree_bound, hasse, indicial_resultant, multiply_factor,
    primitive_triple, resonance_exponent,
};
use crate::square_free::SquareFree;

type QPoly = Poly<Rational>;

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
    /// The least common denominator L of a, b and the f_j.
    pub clearing: QPoly,
    /// The universal denominator U.
    pub denominator: QPoly,
    /// Its evidence.
    pub bound_evidence: RdeDenominator,
    /// The degree equation: (A·U, B·U − A·U′, the largest C_j·U²) made primitive.
    pub equation: Triple,
    /// The bound on deg P (−1 when only P = 0).
    pub bound: BigInt,
    /// The coefficient system's elimination.
    pub linear: LinearSolution<Rational>,
    /// The particular solution and the directions; `None` when there is no solution in Q(x).
    pub family: Option<(ParametricPair, Vec<ParametricPair>)>,
}

/// The universal denominator of A·y′ + B·y with its evidence (PORT2's `RdeCertificate` denominator, with the
/// resonance branch).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RdeDenominator {
    /// A's square-free decomposition.
    pub decomposition: SquareFree<Rational>,
    /// u and v with u·P + v·P′ = 1, P the product of the decomposition's factors.
    pub cofactors: (QPoly, QPoly),
    /// Per block, the valuation splits with B's Hasse derivatives.
    pub splits: Vec<Vec<Bezout<Rational>>>,
    /// Per block, the resonance at its last step, when that step's component has positive degree.
    pub resonance: Vec<Option<Resonance>>,
    /// U.
    pub denominator: QPoly,
}

/// The universal denominator of A·y′ + B·y with its evidence.
pub fn rde_denominator(ctx: &mut Ctx, r: &PolyRing<RationalField>, a: &QPoly, b: &QPoly) -> Res<RdeDenominator> {
    let d = bound_denominator(ctx, r, a, b)?;
    let mut all = r.one();
    for f in &d.decomposition.factors {
        all = r.mul(ctx, &all, &f.factor)?;
    }
    let dall = r.derivative(ctx, &all)?;
    let bezout = extended_gcd(ctx, r, &all, &dall)?;
    demand(bezout.gcd == r.one(), Code::VerificationFailed, "square-free factors")?;
    Ok(RdeDenominator {
        decomposition: d.decomposition,
        cofactors: (bezout.s, bezout.t),
        splits: d.splits,
        resonance: d.resonance,
        denominator: d.product,
    })
}

/// Checks a universal denominator's evidence by identities and returns U (PORT2's denominator check, with the
/// resonance branch: the indicial resultant is recomputed from the stated split, its positive integer roots checked by
/// their certificate, and each root's split by its Bezout identity).
pub fn verify_rde_denominator(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    a: &QPoly,
    b: &QPoly,
    e: &RdeDenominator,
) -> Res<QPoly> {
    const FAIL: Code = Code::VerificationFailed;
    let sf = &e.decomposition;
    demand(!sf.scalar.is_zero(), FAIL, "square-free scalar")?;
    let (mut product, mut all, mut previous) = (r.constant(ctx, sf.scalar.clone())?, r.one(), 0);
    for f in &sf.factors {
        let ordered = f.multiplicity > previous && f.factor.degree() > 0 && r.leading(&f.factor)? == Rational::one();
        demand(ordered, FAIL, "square-free factor order")?;
        previous = f.multiplicity;
        let p = r.power(ctx, &f.factor, f.multiplicity)?;
        product = r.mul(ctx, &product, &p)?;
        all = r.mul(ctx, &all, &f.factor)?;
    }
    demand(product == *a, FAIL, "square-free product")?;
    let dall = r.derivative(ctx, &all)?;
    let u = r.mul(ctx, &e.cofactors.0, &all)?;
    let v = r.mul(ctx, &e.cofactors.1, &dall)?;
    demand(r.add(ctx, &u, &v)? == r.one(), FAIL, "square-free factors")?;
    let largest = sf.factors.last().map_or(0, |f| f.multiplicity) as usize;
    let hb = hasse(ctx, r, b, largest)?;
    let ha = hasse(ctx, r, a, largest)?;
    demand(
        e.splits.len() == sf.factors.len() && e.resonance.len() == sf.factors.len(),
        FAIL,
        "valuation coverage",
    )?;
    let mut bound = r.one();
    for ((block, splits), found) in sf.factors.iter().zip(&e.splits).zip(&e.resonance) {
        let s = block.multiplicity as usize;
        demand(splits.len() == s, FAIL, "valuation coverage")?;
        let mut remaining = block.factor.clone();
        let mut resonated = false;
        for (j, (split, h)) in splits.iter().zip(&hb).enumerate() {
            verify_bezout(ctx, r, &remaining, h, split)?;
            let component = divide(ctx, r, &remaining, &split.gcd)?;
            demand(component.remainder.is_zero(), FAIL, "valuation split divides")?;
            remaining = split.gcd.clone();
            if j + 1 < s {
                bound = multiply_factor(ctx, r, &bound, &component.quotient, j as u64)?;
            } else if component.quotient.degree() > 0 {
                let Some(res) = found else {
                    return fail(FAIL, "missing RDE resonance");
                };
                resonated = true;
                verify_bezout(ctx, r, &component.quotient, &ha[s], &res.leading_unit)?;
                demand(res.leading_unit.gcd == r.one(), FAIL, "singular indicial leading term")?;
                let indicial = indicial_resultant(ctx, r, &component.quotient, &ha[s], &hb[s - 1])?;
                demand(
                    indicial == res.resultant && !indicial.is_zero(),
                    FAIL,
                    "indicial resultant",
                )?;
                let orders = PolyRing::new(RationalField, "m")?;
                verify_integer_roots(ctx, &orders, &indicial, &res.integers)?;
                demand(
                    res.splits.len() == res.integers.roots.len(),
                    FAIL,
                    "resonance split coverage",
                )?;
                let mut rest = component.quotient.clone();
                for (m, split) in res.integers.roots.iter().zip(&res.splits) {
                    let scale = r.base.of_integer(ctx, m)?;
                    let am = r.scale(ctx, &ha[s], &scale)?;
                    let target = r.sub(ctx, &hb[s - 1], &am)?;
                    verify_bezout(ctx, r, &rest, &target, split)?;
                    let power = resonance_exponent(ctx, s, m)?;
                    bound = multiply_factor(ctx, r, &bound, &split.gcd, power)?;
                    rest = exact_divide(ctx, r, &rest, &split.gcd)?;
                }
                bound = multiply_factor(ctx, r, &bound, &rest, s as u64 - 1)?;
            }
        }
        demand(resonated || found.is_none(), FAIL, "extraneous RDE resonance")?;
        bound = multiply_factor(ctx, r, &bound, &remaining, s as u64 - 1)?;
    }
    demand(bound == e.denominator, FAIL, "universal denominator")?;
    Ok(bound)
}

/// The cleared equation's polynomial form for P = U·y: (A·U, B·U − A·U′, [C_j·U²]) (`polynomial`).
fn transformed(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    big_a: &QPoly,
    big_b: &QPoly,
    cs: &[QPoly],
    u: &QPoly,
) -> Res<(QPoly, QPoly, Vec<QPoly>)> {
    let au = r.mul(ctx, big_a, u)?;
    let bu = r.mul(ctx, big_b, u)?;
    let du = r.derivative(ctx, u)?;
    let adu = r.mul(ctx, big_a, &du)?;
    let bx = r.sub(ctx, &bu, &adu)?;
    let uu = r.mul(ctx, u, u)?;
    let mut forced = Vec::with_capacity(cs.len());
    for c in cs {
        forced.push(r.mul(ctx, c, &uu)?);
    }
    Ok((au, bx, forced))
}

/// The forcing of largest degree, the first on ties.
fn largest(forced: &[QPoly]) -> usize {
    let mut largest = 0;
    for (i, c) in forced.iter().enumerate().skip(1) {
        if c.degree() > forced[largest].degree() {
            largest = i;
        }
    }
    largest
}

/// The linear system (`matrix`): A·D(x^j) + B·x^j for j ≤ n, then −C_j for j ≥ 1; the right-hand side C_0.
fn system(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    (au, bx, forced): (&QPoly, &QPoly, &[QPoly]),
    count: usize,
) -> Res<LinearSystem<Rational>> {
    let mut images = Vec::with_capacity(count + forced.len() - 1);
    for j in 0..count {
        ctx.tick(1)?;
        let t = r.monomial(ctx, Rational::one(), j)?;
        let dt = r.derivative(ctx, &t)?;
        let x = r.mul(ctx, au, &dt)?;
        let y = r.mul(ctx, bx, &t)?;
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
    Ok(LinearSystem {
        columns: width,
        matrix,
        rhs,
    })
}

/// The members of a solution: y = P/U and the constants.
fn family(
    ctx: &mut Ctx,
    k: &Qx,
    u: &QPoly,
    count: usize,
    solution: &LinearSolution<Rational>,
) -> Res<Option<(ParametricPair, Vec<ParametricPair>)>> {
    let r = &k.ring;
    let pair = |ctx: &mut Ctx, v: &[Rational]| -> Res<ParametricPair> {
        let p = r.make(ctx, v[..count].to_vec())?;
        Ok(ParametricPair {
            coefficients: v[count..].to_vec(),
            value: k.make(ctx, &p, u)?,
        })
    };
    Ok(match &solution.outcome {
        Outcome::Inconsistent { .. } => None,
        Outcome::Consistent { particular, nullspace } => {
            let first = pair(ctx, particular)?;
            let mut directions = Vec::with_capacity(nullspace.len());
            for d in nullspace {
                directions.push(pair(ctx, d)?);
            }
            Some((first, directions))
        }
    })
}

/// The numerators of the values over a common multiple of their denominators.
fn numerators(ctx: &mut Ctx, r: &PolyRing<RationalField>, values: &[&QxElement], lcm: &QPoly) -> Res<Vec<QPoly>> {
    let mut numerators = Vec::with_capacity(values.len());
    for v in values {
        let q = exact_divide(ctx, r, lcm, v.denominator())?;
        numerators.push(r.mul(ctx, &q, v.numerator())?);
    }
    Ok(numerators)
}

/// Solves y′ + a·y = b + Σ c_j·f_j over Q(x) (`solveRationalParametricRde`, with `forcing` = [f_1, …, f_k]).
pub fn solve_parametric_rde(
    ctx: &mut Ctx,
    k: &Qx,
    a: &QxElement,
    b: &QxElement,
    forcing: &[QxElement],
) -> Res<ParametricRde> {
    ctx.producer("solve_parametric_rde")?;
    let r = &k.ring;
    let values: Vec<&QxElement> = [a, b].into_iter().chain(forcing).collect();
    // Clearing by the lcm of every denominator (`clear`).
    let mut lcm = r.one();
    for v in &values {
        let g = gcd(ctx, r, &lcm, v.denominator())?;
        let reduced = exact_divide(ctx, r, &lcm, &g)?;
        lcm = r.mul(ctx, &reduced, v.denominator())?;
    }
    let numerators = numerators(ctx, r, &values, &lcm)?;
    let bound_evidence = rde_denominator(ctx, r, &lcm, &numerators[0])?;
    let denominator = bound_evidence.denominator.clone();
    let (au, bx, forced) = transformed(ctx, r, &lcm, &numerators[0], &numerators[1..], &denominator)?;
    let equation: Triple = primitive_triple(ctx, r, &au, &bx, &forced[largest(&forced)])?;
    let bound = degree_bound(ctx, r, &equation)?;
    let count = columns(ctx, &bound)?;
    let system = system(ctx, r, (&au, &bx, &forced), count)?;
    let linear = solve_linear_system(ctx, &RationalField, &system)?;
    let family = family(ctx, k, &denominator, count, &linear)?;
    Ok(ParametricRde {
        clearing: lcm,
        denominator,
        bound_evidence,
        equation,
        bound,
        linear,
        family,
    })
}

/// Checks a parametric RDE's solutions, or that it has none, without solving (`verifyRationalParametricRde`): the
/// clearing over a common multiple of the denominators, the universal denominator's evidence, the degree equation
/// (proportional to the transformed equation with the largest forcing) and its bound, the system's elimination, the
/// family read off it, and each member's equation.
pub fn verify_parametric_rde(
    ctx: &mut Ctx,
    k: &Qx,
    a: &QxElement,
    b: &QxElement,
    forcing: &[QxElement],
    e: &ParametricRde,
) -> Res<()> {
    const FAIL: Code = Code::VerificationFailed;
    let r = &k.ring;
    let values: Vec<&QxElement> = [a, b].into_iter().chain(forcing).collect();
    demand(!e.clearing.is_zero(), FAIL, "parametric clearing")?;
    let numerators = numerators(ctx, r, &values, &e.clearing)?;
    let u = verify_rde_denominator(ctx, r, &e.clearing, &numerators[0], &e.bound_evidence)?;
    demand(u == e.denominator, FAIL, "parametric universal denominator")?;
    let (au, bx, forced) = transformed(ctx, r, &e.clearing, &numerators[0], &numerators[1..], &u)?;
    let c = &forced[largest(&forced)];
    let p = &e.equation;
    let (pb, bp) = (r.mul(ctx, &p.a, &bx)?, r.mul(ctx, &p.b, &au)?);
    let (pc, cp) = (r.mul(ctx, &p.a, c)?, r.mul(ctx, &p.c, &au)?);
    demand(
        !p.a.is_zero() && pb == bp && pc == cp,
        FAIL,
        "parametric degree equation",
    )?;
    demand(degree_bound(ctx, r, p)? == e.bound, FAIL, "parametric degree bound")?;
    let count = columns(ctx, &e.bound)?;
    let system = system(ctx, r, (&au, &bx, &forced), count)?;
    verify_linear_solution(ctx, &RationalField, &system, &e.linear)?;
    demand(
        family(ctx, k, &u, count, &e.linear)? == e.family,
        FAIL,
        "parametric family mapping",
    )?;
    check_parametric_rde(ctx, k, a, b, forcing, e)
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
