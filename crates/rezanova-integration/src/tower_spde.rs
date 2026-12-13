// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G3b2b, with evidence and replay since G5a): the polynomial solutions of A·P′ + B·P = Σ c_j·C_j over a
//! tower level (port of `core/recursive-rde-polynomial.ts`): SPDE's steps while A has positive degree, the scalar
//! equation, and the descending coefficient equations, whose constraints are systems over Q.
//!
//! The producer keeps TypeScript's evidence ([`SpdeStep`], [`CoefficientStep`], the terminal [`Constraint`]); the
//! replay functions rebuild the same states from it without dividing, differentiating, solving or descending: every
//! division, Bezout identity, derivative and constraint is checked by its evidence. The machine of
//! [`crate::tower_rde_solve`] drives the producer and [`crate::tower_rde_check`] the replay.

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use crate::coefficients::{Descended, descend_evidence, verify_descent};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::linear::{LinearSolution, Outcome, solve_linear_system, verify_linear_solution};
use crate::poly::{Bezout, Division, Poly, divide, extended_gcd, verify_division};
use crate::quotient::verify_bezout;
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::tower_derivative::{Derivative, differentiate, verify_derivative};
use crate::tower_field::{polynomial, value};
use crate::tower_rde::{
    LevelRing, homogeneous_constraints, native_combination, polynomial_combination, rational_vector_combination,
};
use crate::tower_rde_solve::{BasisMember, Homogeneous};

const FAIL: Code = Code::VerificationFailed;

/// A homogeneous constraint Σ λ_i·polynomials[i] = 0 over the level below, descended to Q, with its elimination
/// (`PolynomialConstraint`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constraint {
    /// The descent to Q.
    pub comparison: Descended,
    /// Its elimination; the nullspace gives the constant solutions.
    pub linear: LinearSolution<Rational>,
}

/// The constant solutions of Σ λ_i·polynomials[i] = 0 over the level below, with their evidence (`constrain`).
pub(crate) fn constrain(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    polynomials: &[Poly<Element>],
) -> Res<(Constraint, Vec<Vec<Rational>>)> {
    let system = homogeneous_constraints(r, polynomials);
    let comparison = descend_evidence(ctx, r.base.tower, r.base.h, &system)?;
    let linear = solve_linear_system(ctx, &RationalField, &comparison.system)?;
    let Outcome::Consistent { nullspace, .. } = &linear.outcome else {
        return fail(FAIL, "homogeneous polynomial constraints");
    };
    let nullspace = nullspace.clone();
    Ok((Constraint { comparison, linear }, nullspace))
}

/// Checks a constraint and returns its constant solutions (`verifyConstraint`).
pub(crate) fn verify_constraint(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    polynomials: &[Poly<Element>],
    e: &Constraint,
) -> Res<Vec<Vec<Rational>>> {
    let system = homogeneous_constraints(r, polynomials);
    verify_descent(ctx, r.base.tower, r.base.h, &system, &e.comparison)?;
    verify_linear_solution(ctx, &RationalField, &e.comparison.system, &e.linear)?;
    match &e.linear.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace.clone()),
        Outcome::Inconsistent { .. } => fail(FAIL, "homogeneous polynomial complete kernel"),
    }
}

/// One SPDE step's evidence (`SpdeStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpdeStep {
    /// g = gcd(A, B) with its cofactors.
    pub gcd: Bezout<Element>,
    /// A / g (exact).
    pub a: Division<Element>,
    /// B / g (exact).
    pub b: Division<Element>,
    /// Each C_j / g.
    pub forcing: Vec<Division<Element>>,
    /// The combinations whose remainders vanish.
    pub constraint: Constraint,
    /// gcd(A/g, B/g) = 1, when A/g has positive degree.
    pub inverse: Option<Bezout<Element>>,
    /// Each (t·C) mod A: the residue R.
    pub residues: Vec<Division<Element>>,
    /// Each (C − B·R) / A (exact).
    pub quotients: Vec<Division<Element>>,
    /// Each D(R).
    pub derivatives: Vec<Derivative>,
    /// D(A/g), when it has positive degree.
    pub derivative_a: Option<Derivative>,
}

/// One descending coefficient equation's evidence (`PolynomialCoefficientStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CoefficientStep {
    /// A forcing degree out of reach: its top coefficients cancel.
    Truncate {
        /// The forcing degree.
        degree: isize,
        /// The cancellation.
        constraint: Constraint,
    },
    /// B dominates: the corrections c/lc(B)·t^degree, with their derivatives.
    Dominant {
        /// The correction degree.
        degree: isize,
        /// The corrections.
        corrections: Vec<Element>,
        /// Their derivatives.
        derivatives: Vec<Derivative>,
    },
    /// The coefficient of t^degree: the homogeneous family one level down, its members' corrections' derivatives.
    Parent {
        /// The degree.
        degree: i64,
        /// The level below's family.
        parent: Rc<Homogeneous>,
        /// The corrections' derivatives.
        derivatives: Vec<Derivative>,
    },
}

/// The polynomial solutions with their evidence (`RecursivePolynomialSolution`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialSolution {
    /// SPDE's steps.
    pub spde: Vec<SpdeStep>,
    /// The coefficient equations, in order.
    pub coefficients: Vec<CoefficientStep>,
    /// The final constraint: every remaining equation vanishes.
    pub terminal: Constraint,
    /// The basis.
    pub basis: Vec<BasisMember>,
}

/// SPDE's state: A·P′ + B·P = Σ c_j·C_j with P = scale·Q + Σ correction, the constants mapped to the original ones.
#[derive(Clone, Debug)]
pub(crate) struct SpdeState {
    pub(crate) a: Poly<Element>,
    pub(crate) b: Poly<Element>,
    pub(crate) c: Vec<Poly<Element>>,
    pub(crate) n: i64,
    pub(crate) map: Vec<Vec<Rational>>,
    pub(crate) correction: Vec<Element>,
    pub(crate) scale: Element,
}

pub(crate) fn initial(
    tower: &Tower,
    h: usize,
    a: Poly<Element>,
    b: Poly<Element>,
    c: Vec<Poly<Element>>,
    n: i64,
) -> SpdeState {
    let k = c.len();
    let map = (0..k)
        .map(|i| {
            (0..k)
                .map(|j| if i == j { Rational::one() } else { Rational::zero() })
                .collect()
        })
        .collect();
    SpdeState {
        a,
        b,
        c,
        n,
        map,
        correction: vec![tower.zero(h); k],
        scale: tower.one(h),
    }
}

pub(crate) fn max_degree(c: &[Poly<Element>]) -> isize {
    c.iter().map(Poly::degree).max().unwrap_or(-1)
}

/// The state restricted to the combinations `vectors` of its equations (`remap`).
pub(crate) fn remap(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    vectors: &[Vec<Rational>],
    original: usize,
) -> Res<SpdeState> {
    let tower = r.base.tower;
    let (mut map, mut correction, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for v in vectors {
        map.push(rational_vector_combination(ctx, &s.map, v, original)?);
        correction.push(native_combination(ctx, tower, h, &s.correction, v)?);
        c.push(polynomial_combination(ctx, r, &s.c, v)?);
    }
    Ok(SpdeState {
        map,
        correction,
        c,
        ..s
    })
}

/// The combinations of the divided forcings, checked against the remapped C_j (`C[i]·g = next.C[i]`).
fn divided(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    vectors: &[Vec<Rational>],
    forcing: &[Division<Element>],
    g: &Poly<Element>,
    next: &SpdeState,
) -> Res<Vec<Poly<Element>>> {
    let quotients: Vec<Poly<Element>> = forcing.iter().map(|d| d.quotient.clone()).collect();
    let mut c = Vec::with_capacity(vectors.len());
    for (v, full) in vectors.iter().zip(&next.c) {
        let q = polynomial_combination(ctx, r, &quotients, v)?;
        demand(
            r.mul(ctx, &q, g)? == *full,
            FAIL,
            "SPDE divisible forcing reconstruction",
        )?;
        c.push(q);
    }
    Ok(c)
}

/// The step after the residues: C ← (C − B·R)/A − D(R), the corrections and scale updated (shared by producer and
/// replay, the derivatives given).
fn advance(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    mut next: SpdeState,
    (residues, quotients, derivatives): (&[Division<Element>], &[Division<Element>], &[Derivative]),
    derivative_a: &Derivative,
) -> Res<SpdeState> {
    let tower = r.base.tower;
    let degree = next.a.degree();
    let (mut new_c, mut corrections) = (Vec::with_capacity(next.c.len()), Vec::with_capacity(next.c.len()));
    for (((residue, q), d), correction) in residues.iter().zip(quotients).zip(derivatives).zip(&next.correction) {
        let rv = value(ctx, r, h, &residue.remainder)?;
        let dr = polynomial(ctx, r, h, &d.derivative)?;
        new_c.push(r.sub(ctx, &q.quotient, &dr)?);
        let scaled = tower.mul(ctx, h, &next.scale, &rv)?;
        corrections.push(tower.add(ctx, h, correction, &scaled)?);
    }
    let da = polynomial(ctx, r, h, &derivative_a.derivative)?;
    let av = value(ctx, r, h, &next.a)?;
    next.b = r.add(ctx, &next.b, &da)?;
    next.scale = tower.mul(ctx, h, &next.scale, &av)?;
    next.c = new_c;
    next.correction = corrections;
    next.n -= degree as i64;
    Ok(next)
}

/// One SPDE step with its evidence (`produceSpde`).
pub(crate) fn spde_step(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    original: usize,
) -> Res<(SpdeState, SpdeStep)> {
    let tower = r.base.tower;
    let gcd = extended_gcd(ctx, r, &s.a, &s.b)?;
    let g = gcd.gcd.clone();
    let da = divide(ctx, r, &s.a, &g)?;
    let db = divide(ctx, r, &s.b, &g)?;
    demand(
        da.remainder.is_zero() && db.remainder.is_zero(),
        FAIL,
        "SPDE exact content extraction",
    )?;
    let mut forcing = Vec::with_capacity(s.c.len());
    for c in &s.c {
        forcing.push(divide(ctx, r, c, &g)?);
    }
    let remainders: Vec<Poly<Element>> = forcing.iter().map(|d| d.remainder.clone()).collect();
    let (constraint, vectors) = constrain(ctx, r, &remainders)?;
    let mut next = remap(ctx, r, h, s, &vectors, original)?;
    next.c = divided(ctx, r, &vectors, &forcing, &g, &next)?;
    next.a = da.quotient.clone();
    next.b = db.quotient.clone();
    let mut step = SpdeStep {
        gcd,
        a: da,
        b: db,
        forcing,
        constraint,
        inverse: None,
        residues: Vec::new(),
        quotients: Vec::new(),
        derivatives: Vec::new(),
        derivative_a: None,
    };
    if next.a.degree() == 0 {
        return Ok((next, step));
    }
    let inverse = extended_gcd(ctx, r, &next.a, &next.b)?;
    demand(inverse.gcd == r.one(), FAIL, "SPDE invertible coefficient residue")?;
    let av = value(ctx, r, h, &next.a)?;
    let derivative_a = differentiate(ctx, tower, h, &av)?;
    for ci in &next.c {
        let tc = r.mul(ctx, &inverse.t, ci)?;
        let residue = divide(ctx, r, &tc, &next.a)?;
        let rv = value(ctx, r, h, &residue.remainder)?;
        let br = r.mul(ctx, &next.b, &residue.remainder)?;
        let rest = r.sub(ctx, ci, &br)?;
        let q = divide(ctx, r, &rest, &next.a)?;
        demand(q.remainder.is_zero(), FAIL, "SPDE exact residue correction")?;
        step.derivatives.push(differentiate(ctx, tower, h, &rv)?);
        step.residues.push(residue);
        step.quotients.push(q);
    }
    let next = advance(
        ctx,
        r,
        h,
        next,
        (&step.residues, &step.quotients, &step.derivatives),
        &derivative_a,
    )?;
    step.inverse = Some(inverse);
    step.derivative_a = Some(derivative_a);
    Ok((next, step))
}

/// Replays one SPDE step from its evidence (`replaySpde`).
pub(crate) fn replay_spde(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    e: &SpdeStep,
    original: usize,
) -> Res<SpdeState> {
    let tower = r.base.tower;
    demand(s.a.degree() > 0 && s.n >= 0, FAIL, "SPDE decreasing-measure entry")?;
    verify_bezout(ctx, r, &s.a, &s.b, &e.gcd)?;
    let g = &e.gcd.gcd;
    verify_division(ctx, r, &s.a, g, &e.a)?;
    verify_division(ctx, r, &s.b, g, &e.b)?;
    demand(
        e.a.remainder.is_zero() && e.b.remainder.is_zero() && e.forcing.len() == s.c.len(),
        FAIL,
        "SPDE exact content extraction",
    )?;
    for (c, d) in s.c.iter().zip(&e.forcing) {
        verify_division(ctx, r, c, g, d)?;
    }
    let remainders: Vec<Poly<Element>> = e.forcing.iter().map(|d| d.remainder.clone()).collect();
    let vectors = verify_constraint(ctx, r, &remainders, &e.constraint)?;
    let mut next = remap(ctx, r, h, s, &vectors, original)?;
    next.c = divided(ctx, r, &vectors, &e.forcing, g, &next)?;
    next.a = e.a.quotient.clone();
    next.b = e.b.quotient.clone();
    if next.a.degree() == 0 {
        demand(
            e.inverse.is_none()
                && e.derivative_a.is_none()
                && e.residues.is_empty()
                && e.quotients.is_empty()
                && e.derivatives.is_empty(),
            FAIL,
            "SPDE constant differential coefficient",
        )?;
        return Ok(next);
    }
    let (Some(inverse), Some(derivative_a)) = (&e.inverse, &e.derivative_a) else {
        return fail(FAIL, "SPDE complete residue transformations");
    };
    let k = next.c.len();
    demand(
        e.residues.len() == k && e.quotients.len() == k && e.derivatives.len() == k,
        FAIL,
        "SPDE complete residue transformations",
    )?;
    verify_bezout(ctx, r, &next.a, &next.b, inverse)?;
    demand(inverse.gcd == r.one(), FAIL, "SPDE invertible coefficient residue")?;
    let av = value(ctx, r, h, &next.a)?;
    verify_derivative(ctx, tower, h, &av, derivative_a)?;
    for (((ci, residue), q), d) in next.c.iter().zip(&e.residues).zip(&e.quotients).zip(&e.derivatives) {
        let tc = r.mul(ctx, &inverse.t, ci)?;
        verify_division(ctx, r, &tc, &next.a, residue)?;
        let rv = value(ctx, r, h, &residue.remainder)?;
        verify_derivative(ctx, tower, h, &rv, d)?;
        let br = r.mul(ctx, &next.b, &residue.remainder)?;
        let rest = r.sub(ctx, ci, &br)?;
        verify_division(ctx, r, &rest, &next.a, q)?;
        demand(q.remainder.is_zero(), FAIL, "SPDE exact residue correction")?;
    }
    advance(
        ctx,
        r,
        h,
        next,
        (&e.residues, &e.quotients, &e.derivatives),
        derivative_a,
    )
}

/// A = 1, dividing B and the C_j by A's constant (`scalarEquation`).
pub(crate) fn scalar_equation(ctx: &mut Ctx, r: &LevelRing<'_>, s: SpdeState) -> Res<SpdeState> {
    demand(s.a.degree() == 0, FAIL, "polynomial terminal differential coefficient")?;
    let lead = r.leading(&s.a)?;
    let inverse = r.base.inverse(ctx, &lead)?;
    let b = r.scale(ctx, &s.b, &inverse)?;
    let mut c = Vec::with_capacity(s.c.len());
    for ci in &s.c {
        c.push(r.scale(ctx, ci, &inverse)?);
    }
    Ok(SpdeState { a: r.one(), b, c, ..s })
}

/// coefficient·t^degree as an element of height h (`monomial`).
pub(crate) fn monomial(ctx: &mut Ctx, r: &LevelRing<'_>, h: usize, coefficient: &Element, degree: u64) -> Res<Element> {
    let tower = r.base.tower;
    if tower.is_zero(coefficient) {
        return Ok(tower.zero(h));
    }
    ctx.allocate(degree.saturating_add(1))?;
    let mut cs = vec![tower.zero(h - 1); degree as usize + 1];
    cs[degree as usize] = coefficient.clone();
    let p = r.make(ctx, cs)?;
    value(ctx, r, h, &p)
}

/// Subtracts the corrections' images D(x) + B·x from the C_j, their derivatives given (`removeCorrections`).
pub(crate) fn apply_corrections(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    corrections: &[Element],
    derivatives: &[Derivative],
) -> Res<SpdeState> {
    let tower = r.base.tower;
    demand(
        corrections.len() == s.c.len() && derivatives.len() == s.c.len(),
        FAIL,
        "polynomial correction coverage",
    )?;
    let b = value(ctx, r, h, &s.b)?;
    let (mut c, mut correction) = (Vec::with_capacity(s.c.len()), Vec::with_capacity(s.c.len()));
    for (((ci, total), x), d) in s.c.iter().zip(&s.correction).zip(corrections).zip(derivatives) {
        demand(d.input == *x, FAIL, "polynomial correction derivative input")?;
        let bx = tower.mul(ctx, h, &b, x)?;
        let image = tower.add(ctx, h, &d.derivative, &bx)?;
        let p = polynomial(ctx, r, h, &image)?;
        c.push(r.sub(ctx, ci, &p)?);
        let scaled = tower.mul(ctx, h, &s.scale, x)?;
        correction.push(tower.add(ctx, h, total, &scaled)?);
    }
    Ok(SpdeState { c, correction, ..s })
}

/// The corrections' derivatives (a producer).
pub(crate) fn correction_derivatives(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    corrections: &[Element],
) -> Res<Vec<Derivative>> {
    corrections.iter().map(|x| differentiate(ctx, tower, h, x)).collect()
}

/// Checks the corrections' derivatives by dual numbers.
pub(crate) fn verify_corrections(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    corrections: &[Element],
    derivatives: &[Derivative],
) -> Res<()> {
    demand(
        corrections.len() == derivatives.len(),
        FAIL,
        "polynomial correction coverage",
    )?;
    for (x, d) in corrections.iter().zip(derivatives) {
        verify_derivative(ctx, tower, h, x, d)?;
    }
    Ok(())
}

/// The coefficient of t^k (zero beyond the degree).
pub(crate) fn coefficient_at(r: &LevelRing<'_>, p: &Poly<Element>, k: i64) -> Element {
    usize::try_from(k)
        .ok()
        .and_then(|k| p.coefficient(k).cloned())
        .unwrap_or_else(|| r.base.zero())
}

/// The basis of a state whose equations all vanish.
fn basis_of(next: SpdeState) -> Res<Vec<BasisMember>> {
    demand(
        next.c.iter().all(Poly::is_zero),
        FAIL,
        "complete polynomial terminal zero equation",
    )?;
    Ok(next
        .map
        .into_iter()
        .zip(next.correction)
        .map(|(coefficients, value)| BasisMember { coefficients, value })
        .collect())
}

/// The basis once no degree is left, with the terminal constraint (`finish`).
pub(crate) fn finish(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    original: usize,
) -> Res<(Vec<BasisMember>, Constraint)> {
    let (constraint, vectors) = constrain(ctx, r, &s.c)?;
    let next = remap(ctx, r, h, s, &vectors, original)?;
    Ok((basis_of(next)?, constraint))
}

/// Replays the terminal constraint.
pub(crate) fn replay_finish(
    ctx: &mut Ctx,
    r: &LevelRing<'_>,
    h: usize,
    s: SpdeState,
    original: usize,
    terminal: &Constraint,
) -> Res<Vec<BasisMember>> {
    let vectors = verify_constraint(ctx, r, &s.c, terminal)?;
    let next = remap(ctx, r, h, s, &vectors, original)?;
    basis_of(next)
}
