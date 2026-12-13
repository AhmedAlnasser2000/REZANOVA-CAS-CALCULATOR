// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3b1): the Q-linear relations between elements of a tower field and logarithmic derivatives (ports of
//! `core/recursive-logarithmic-descent.ts`, `core/recursive-logarithmic-relations.ts`,
//! `core/recursive-logarithmic-membership.ts` and `core/recursive-hyperexponential-resonance.ts`).
//!
//! All (c, e) with Σ cᵢ·vᵢ = Σ e_j·D(f_j)/f_j, where the f_j are the normal irreducible factors of the inputs'
//! denominators at every level (and the exponential generators), found by descending one level at a time:
//! - **Descent** at height h ≥ 2: the normal prime factors p_j of the inputs' denominators over height h − 1 (in
//!   TypeScript's factor order, first appearances, the generator t skipped for an exponential level), and the
//!   combinations Σ λᵢ·hᵢ of the inputs and the −D(p_j)/p_j that lie in the field of height h − 1: the remainders and
//!   the positive powers of their polynomial parts over a common denominator must vanish, a homogeneous system over
//!   the field of height h − 1 descended to Q ([`crate::coefficients`]). Its nullspace (reduced echelon form, unique)
//!   gives the inputs of the level below: the combinations' values, with the level's rate for an exponential.
//! - **The base** Q(x): PORT3 G2a's relations ([`crate::log_relations`]).
//! - **Back up**, each relation below lifts to one of height h through the nullspace, the exponential generator's
//!   valuation being minus its rate's coefficient.
//!
//! Membership asks whether one element is a logarithmic derivative (index 1) or a radical one; the hyperexponential
//! resonance asks for which rational n the element α − n·η of the level below is a logarithmic derivative, η the
//! exponential level's rate (directly when α is a rational multiple of η).
//!
//! Since PORT3 G5a the relations keep every level's evidence, top level first (no recursion grows with the height):
//! each descent's factorizations, normal factors with their derivatives and normality, clearing, divisions, coefficient
//! comparison and elimination; each level's factors with their derivatives, basis, independence and conditions; and
//! at Q(x) PORT3 G2a's relations with their evidence. [`check`] verifies them without producers.

use alloc::boxed::Box;
use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{Descended, TowerSystem, descend_evidence};
use crate::conditions::{ConditionSource, Conditions, conditions, tower_sources};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSolution, LinearSystem, Outcome, solve_linear_system};
use crate::log_relations::{LogRelations, RadicalRelation, radical_valuations, solve_log_relations};
use crate::multivariate::Term;
use crate::poly::{Bezout, Division, Poly, PolyRing, divide, exact_divide, extended_gcd};
use crate::rational::Rational;
use crate::rational_function::FractionField;
use crate::tower::{Element, Kind, Tower};
use crate::tower_derivative::{Derivative, differentiate};
use crate::tower_factor::{TowerFactorization, factor_tower_polynomial};
use crate::tower_field::{fraction, level_ring, polynomial, value};
use crate::zmv::ZRing;

pub mod check;

pub use check::{verify_descent_step, verify_membership, verify_resonance, verify_tower_relations};

/// A normal factor of the descent (`RecursiveNormalLogFactor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalFactor {
    /// The monic irreducible polynomial over the level below.
    pub polynomial: Poly<Element>,
    /// Its value in the field of height h and D(value).
    pub derivative: Derivative,
    /// gcd(p, Dp) = 1: the factor is normal.
    pub normal: Bezout<Element>,
    /// D(value)/value.
    pub log_derivative: Element,
}

/// One descent step (`LogarithmicDescent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descent {
    /// Each input denominator's factorization over the level below.
    pub factorizations: Vec<TowerFactorization>,
    /// The normal factors, in TypeScript's order.
    pub factors: Vec<NormalFactor>,
    /// The product of the denominators of the inputs and the −D(p_j)/p_j.
    pub denominator: Poly<Element>,
    /// That product divided by each one's denominator.
    pub quotients: Vec<Poly<Element>>,
    /// Each one's numerator times its quotient, divided by the product.
    pub divisions: Vec<Division<Element>>,
    /// The vanishing of the remainders and positive powers, descended to Q.
    pub comparison: Descended,
    /// Its elimination; the nullspace gives the combinations that lie in the level below.
    pub linear: LinearSolution<Rational>,
    /// Those combinations' values, in the field of height h − 1.
    pub lower: Vec<Element>,
}

impl Descent {
    /// The nullspace of the comparison (empty when it is not consistent, which the producer and verifier refuse).
    pub fn nullspace(&self) -> &[Vec<Rational>] {
        match &self.linear.outcome {
            Outcome::Consistent { nullspace, .. } => nullspace,
            Outcome::Inconsistent { .. } => &[],
        }
    }
}

/// How a level's relations were found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    /// Q(x): PORT3 G2a's relations.
    Rational(Box<LogRelations>),
    /// Above: one descent to the level below.
    Recursive(Box<Descent>),
}

/// The relations at one level (`RecursiveLogarithmicRelations`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationLevel {
    /// The inputs at this level.
    pub inputs: Vec<Element>,
    /// The factors f_j with their derivatives.
    pub factors: Vec<Derivative>,
    /// A basis of the relations.
    pub basis: Vec<RadicalRelation>,
    /// The elimination of the basis' projections to the inputs' coefficients; its nullspace must be empty.
    pub independence: LinearSolution<Rational>,
    /// The conditions of the inputs and of the tower's construction.
    pub conditions: Conditions,
    /// The descent or the base relations.
    pub route: Route,
}

/// The relations among inputs of the field of height h, with every level's evidence, top level first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerRelations {
    /// The levels, height h first and Q(x) last.
    pub levels: Vec<RelationLevel>,
}

impl TowerRelations {
    /// The top level: the relations among the inputs.
    pub fn top(&self) -> &RelationLevel {
        &self.levels[0]
    }
    /// The top level's basis.
    pub fn basis(&self) -> &[RadicalRelation] {
        &self.levels[0].basis
    }
    /// The top level's factors' values.
    pub fn factor_values(&self) -> Vec<Element> {
        self.levels[0].factors.iter().map(|f| f.input.clone()).collect()
    }
}

/// Whether one element is a (radical) logarithmic derivative (`RecursiveLogarithmicMembership`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Membership {
    /// The relations of the one input.
    pub relations: TowerRelations,
    /// The relation with the input's coefficient 1, if any.
    pub witness: Option<RadicalRelation>,
    /// Whether some power of it is a logarithmic derivative.
    pub radical: bool,
    /// Whether it is one (index 1).
    pub actual: bool,
}

/// For which n the element α − n·η is a logarithmic derivative (`HyperexponentialResonance`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resonance {
    /// The relations of [α, η] below, or `None` when α is a rational multiple of η (`admission-rational-resonance-v1`).
    pub relations: Option<TowerRelations>,
    /// The exponent n, if any.
    pub exponent: Option<Rational>,
    /// The relation [1, −n] with its valuations.
    pub witness: Option<RadicalRelation>,
    /// Whether α − n·η is a logarithmic derivative (index 1).
    pub actual: bool,
}

/// Q(x) as PORT2's one-level field.
pub fn qx() -> Res<FractionField<RationalField>> {
    Ok(FractionField::new(PolyRing::new(RationalField, "x")?))
}

/// The coefficients of a polynomial of height 1 (degree 0 upward), over Q.
fn qx_poly(p: &crate::zmv::ZPoly) -> Vec<Rational> {
    let degree = p.terms().iter().map(|t| t.powers[0]).max().unwrap_or(0) as usize;
    let mut cs = vec![Rational::zero(); if p.is_zero() { 0 } else { degree + 1 }];
    for t in p.terms() {
        cs[t.powers[0] as usize] = Rational::integer(t.coefficient.clone());
    }
    cs
}

/// An element of height 1 as an element of PORT2's Q(x).
pub fn to_qx(
    ctx: &mut Ctx,
    k: &FractionField<RationalField>,
    a: &Element,
) -> Res<crate::rational_function::Fraction<Rational>> {
    let n = k.ring.make(ctx, qx_poly(&a.num))?;
    let d = k.ring.make(ctx, qx_poly(&a.den))?;
    k.make(ctx, &n, &d)
}

/// A polynomial over Q as an element of height 1.
pub(crate) fn from_q_poly(ctx: &mut Ctx, tower: &Tower, p: &Poly<Rational>) -> Res<Element> {
    let mut l = BigInt::ONE;
    for c in p.coefficients() {
        let g = crate::integer::igcd(ctx, &l, c.denominator())?;
        let reduced = crate::integer::iquot(ctx, &l, &g)?;
        l = crate::integer::imul(ctx, &reduced, c.denominator())?;
    }
    let mut terms = Vec::new();
    for (i, c) in p.coefficients().iter().enumerate() {
        if c.is_zero() {
            continue;
        }
        let scale = crate::integer::iquot(ctx, &l, c.denominator())?;
        terms.push(Term {
            powers: vec![i as u64],
            coefficient: crate::integer::imul(ctx, c.numerator(), &scale)?,
        });
    }
    let r = ZRing::new(1);
    let n = r.make(ctx, terms)?;
    tower.make(ctx, 1, n, r.constant(l))
}

/// An element of PORT2's Q(x) as an element of height 1.
pub fn from_qx(ctx: &mut Ctx, tower: &Tower, a: &crate::rational_function::Fraction<Rational>) -> Res<Element> {
    let n = from_q_poly(ctx, tower, a.numerator())?;
    let d = from_q_poly(ctx, tower, a.denominator())?;
    tower.div(ctx, 1, &n, &d)
}

/// The value of λ·v for a rational λ and an element of height h.
pub(crate) fn scaled(ctx: &mut Ctx, tower: &Tower, h: usize, q: &Rational, v: &Element) -> Res<Element> {
    let s = tower.rational(ctx, h, q)?;
    tower.mul(ctx, h, &s, v)
}

/// The vanishing of the remainders' coefficients and of the quotients' positive powers, as a system over the field of
/// height h − 1 (`constraints`).
pub(crate) fn constraints(ctx: &mut Ctx, tower: &Tower, h: usize, divisions: &[Division<Element>]) -> Res<TowerSystem> {
    let rsize = divisions
        .iter()
        .map(|d| d.remainder.coefficients().len())
        .max()
        .unwrap_or(0);
    let qsize = divisions
        .iter()
        .map(|d| d.quotient.coefficients().len())
        .max()
        .unwrap_or(0)
        .max(1);
    let zero = tower.zero(h - 1);
    ctx.allocate(((rsize + qsize) * (divisions.len() + 1)) as u64)?;
    let matrix: Vec<Vec<Element>> = (0..rsize + qsize - 1)
        .map(|i| {
            divisions
                .iter()
                .map(|d| {
                    let c = if i < rsize {
                        d.remainder.coefficient(i)
                    } else {
                        d.quotient.coefficient(i - rsize + 1)
                    };
                    c.cloned().unwrap_or_else(|| zero.clone())
                })
                .collect()
        })
        .collect();
    let rhs = vec![zero; matrix.len()];
    Ok(TowerSystem {
        columns: divisions.len(),
        matrix,
        rhs,
    })
}

/// Σ λ_i·(quotient_i's constant term): a combination's value in the level below (`constantCombination`).
pub(crate) fn constant_combination(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    divisions: &[Division<Element>],
    vector: &[Rational],
) -> Res<Element> {
    demand(
        vector.len() == divisions.len(),
        Code::VerificationFailed,
        "logarithmic descent vector coverage",
    )?;
    let mut sum = tower.zero(h - 1);
    for (c, d) in vector.iter().zip(divisions) {
        if c.is_zero() {
            continue;
        }
        let q0 = d.quotient.coefficient(0).cloned().unwrap_or_else(|| tower.zero(h - 1));
        let term = scaled(ctx, tower, h - 1, c, &q0)?;
        sum = tower.add(ctx, h - 1, &sum, &term)?;
    }
    Ok(sum)
}

/// The descent of inputs of the field of height h ≥ 2 to the level below (`produceLogarithmicDescent`).
pub fn log_descent(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element]) -> Res<Descent> {
    ctx.producer("log_descent")?;
    demand(
        h >= 2 && h <= tower.height(),
        Code::DomainMismatch,
        "logarithmic descent level",
    )?;
    let hyper = tower.levels[h - 2].kind == Kind::Exponential;
    let r = level_ring(tower, h)?;
    let generator = r.make(ctx, vec![tower.zero(h - 1), tower.one(h - 1)])?;
    let mut fractions = Vec::with_capacity(inputs.len());
    for v in inputs {
        fractions.push(fraction(ctx, &r, h, v)?);
    }
    let (mut factors, mut factorizations): (Vec<NormalFactor>, Vec<TowerFactorization>) = (Vec::new(), Vec::new());
    for (_, d) in &fractions {
        let Some(f) = factor_tower_polynomial(ctx, tower, h - 1, d.coefficients())? else {
            return fail(Code::VerificationFailed, "logarithmic descent nonzero denominator");
        };
        for (cs, _) in &f.factors {
            let p = r.make(ctx, cs.clone())?;
            if (hyper && p == generator) || factors.iter().any(|g| g.polynomial == p) {
                continue;
            }
            let pv = value(ctx, &r, h, &p)?;
            let derivative = differentiate(ctx, tower, h, &pv)?;
            let dp = polynomial(ctx, &r, h, &derivative.derivative)?;
            let normal = extended_gcd(ctx, &r, &p, &dp)?;
            demand(
                normal.gcd == r.one(),
                Code::VerificationFailed,
                "unexpected special factor in certified logarithmic descent",
            )?;
            let log_derivative = tower.div(ctx, h, &derivative.derivative, &pv)?;
            ctx.allocate(5)?;
            factors.push(NormalFactor {
                polynomial: p,
                derivative,
                normal,
                log_derivative,
            });
        }
        factorizations.push(f);
    }
    // h_i: the inputs, then −D(p_j)/p_j; cleared by the product of their denominators, as TypeScript.
    for f in &factors {
        let q = tower.neg(ctx, h, &f.log_derivative)?;
        fractions.push(fraction(ctx, &r, h, &q)?);
    }
    let mut denominator = r.one();
    for (_, d) in &fractions {
        denominator = r.mul(ctx, &denominator, d)?;
    }
    let (mut quotients, mut divisions) = (Vec::with_capacity(fractions.len()), Vec::with_capacity(fractions.len()));
    for (n, d) in &fractions {
        let quotient = exact_divide(ctx, &r, &denominator, d)?;
        let product = r.mul(ctx, n, &quotient)?;
        divisions.push(divide(ctx, &r, &product, &denominator)?);
        quotients.push(quotient);
    }
    let system = constraints(ctx, tower, h, &divisions)?;
    let comparison = descend_evidence(ctx, tower, h - 1, &system)?;
    let linear = solve_linear_system(ctx, &RationalField, &comparison.system)?;
    let Outcome::Consistent { nullspace, .. } = &linear.outcome else {
        return fail(Code::VerificationFailed, "homogeneous logarithmic descent");
    };
    let mut lower = Vec::with_capacity(nullspace.len());
    for v in nullspace {
        lower.push(constant_combination(ctx, tower, h, &divisions, v)?);
    }
    Ok(Descent {
        factorizations,
        factors,
        denominator,
        quotients,
        divisions,
        comparison,
        linear,
        lower,
    })
}

/// The inputs × basis system whose column j is relation j's coefficients (`projected`).
pub(crate) fn projected(ctx: &mut Ctx, inputs: usize, basis: &[RadicalRelation]) -> Res<LinearSystem<Rational>> {
    ctx.allocate((inputs * (basis.len() + 1)) as u64)?;
    Ok(LinearSystem {
        columns: basis.len(),
        matrix: (0..inputs)
            .map(|i| basis.iter().map(|b| b.coefficients[i].clone()).collect())
            .collect(),
        rhs: vec![Rational::zero(); inputs],
    })
}

/// Σ_j cs[j]·vectors[j], of length `count`.
fn combination(ctx: &mut Ctx, vectors: &[Vec<Rational>], cs: &[Rational], count: usize) -> Res<Vec<Rational>> {
    demand(
        cs.len() >= vectors.len(),
        Code::VerificationFailed,
        "recursive relation parent coordinate count",
    )?;
    let mut out = vec![Rational::zero(); count];
    for (v, c) in vectors.iter().zip(cs) {
        demand(
            v.len() == count,
            Code::VerificationFailed,
            "recursive relation descent coordinate count",
        )?;
        if c.is_zero() {
            continue;
        }
        for (o, x) in out.iter_mut().zip(v) {
            let p = c.mul(ctx, x)?;
            *o = o.add(ctx, &p)?;
        }
    }
    Ok(out)
}

/// The relations of height h lifted from the level below's through the descent (`recursiveBasis`): the exponential
/// generator's valuation is minus its rate's coefficient.
pub(crate) fn lift_basis(
    ctx: &mut Ctx,
    hyper: bool,
    inputs: usize,
    descent: &Descent,
    parent: &[RadicalRelation],
) -> Res<Vec<RadicalRelation>> {
    let vectors = descent.nullspace();
    let mut basis = Vec::with_capacity(parent.len());
    for b in parent {
        let vector = combination(ctx, vectors, &b.coefficients, inputs + descent.factors.len())?;
        let mut valuations = vector[inputs..].to_vec();
        if hyper {
            let c = b
                .coefficients
                .get(vectors.len())
                .cloned()
                .unwrap_or_else(Rational::zero);
            valuations.push(c.neg(ctx)?);
        }
        valuations.extend(b.valuations.iter().cloned());
        basis.push(radical_valuations(ctx, &vector[..inputs], &valuations)?);
    }
    Ok(basis)
}

/// The factors of height h: the descent's normal factors, the exponential generator (t′ = rate·t), then the level
/// below's factors embedded (`recursiveFactors`).
pub(crate) fn level_factors(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    descent: &Descent,
    parent: &[Derivative],
) -> Res<Vec<Derivative>> {
    let mut factors: Vec<Derivative> = descent.factors.iter().map(|f| f.derivative.clone()).collect();
    if tower.levels[h - 2].kind == Kind::Exponential {
        let t = tower.generator(ctx, h)?;
        let rate = tower.embed(ctx, h - 1, h, &tower.levels[h - 2].rule)?;
        let derivative = tower.mul(ctx, h, &rate, &t)?;
        factors.push(Derivative { input: t, derivative });
    }
    for f in parent {
        ctx.allocate(3)?;
        factors.push(Derivative {
            input: tower.embed(ctx, h - 1, h, &f.input)?,
            derivative: tower.embed(ctx, h - 1, h, &f.derivative)?,
        });
    }
    Ok(factors)
}

/// The inputs of the level below: the descent's combinations, with the rate for an exponential level
/// (`lowerInputs`).
pub(crate) fn lower_inputs(tower: &Tower, h: usize, descent: &Descent) -> Vec<Element> {
    let mut lower = descent.lower.clone();
    if tower.levels[h - 2].kind == Kind::Exponential {
        lower.push(tower.levels[h - 2].rule.clone());
    }
    lower
}

/// The condition sources of a level's request: its inputs, then the tower's construction (`conditionSources`).
pub(crate) fn level_sources(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element]) -> Res<Vec<ConditionSource>> {
    let mut sources: Vec<ConditionSource> = inputs
        .iter()
        .enumerate()
        .map(|(i, v)| ConditionSource {
            path: format!("input.{i}"),
            height: h,
            value: v.clone(),
            nonzero: false,
        })
        .collect();
    sources.extend(tower_sources(ctx, tower, h)?);
    Ok(sources)
}

/// The base level's factors: PORT3 G2a's, as elements of height 1.
pub(crate) fn rational_values(ctx: &mut Ctx, tower: &Tower, rational: &LogRelations) -> Res<Vec<Element>> {
    rational.factors.iter().map(|g| from_q_poly(ctx, tower, g)).collect()
}

/// The elimination of a level's projected system.
fn independence(ctx: &mut Ctx, inputs: usize, basis: &[RadicalRelation]) -> Res<LinearSolution<Rational>> {
    let system = projected(ctx, inputs, basis)?;
    solve_linear_system(ctx, &RationalField, &system)
}

/// The relations among inputs of the field of height h ≥ 1 (`solveRecursiveLogarithmicRelations`), descending one
/// level at a time with an explicit stack.
pub fn tower_relations(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element]) -> Res<TowerRelations> {
    ctx.producer("tower_relations")?;
    demand(
        h >= 1 && h <= tower.height(),
        Code::DomainMismatch,
        "tower relation height",
    )?;
    // Down: one descent per level, keeping its inputs.
    let mut frames: Vec<(usize, Vec<Element>, Descent)> = Vec::new();
    let (mut height, mut forcing) = (h, inputs.to_vec());
    while height >= 2 {
        ctx.tick(1)?;
        let descent = log_descent(ctx, tower, height, &forcing)?;
        let lower = lower_inputs(tower, height, &descent);
        frames.push((height, forcing, descent));
        forcing = lower;
        height -= 1;
    }
    // The base Q(x).
    let k = qx()?;
    let mut converted = Vec::with_capacity(forcing.len());
    for v in &forcing {
        converted.push(to_qx(ctx, &k, v)?);
    }
    let rational = solve_log_relations(ctx, &k, &converted)?;
    let mut factors = Vec::with_capacity(rational.factors.len());
    for v in rational_values(ctx, tower, &rational)? {
        factors.push(differentiate(ctx, tower, 1, &v)?);
    }
    let basis = rational.basis.clone();
    let sources = level_sources(ctx, tower, 1, &forcing)?;
    let mut levels = vec![RelationLevel {
        independence: independence(ctx, forcing.len(), &basis)?,
        conditions: conditions(ctx, tower, 1, &sources)?,
        inputs: forcing,
        factors,
        basis,
        route: Route::Rational(Box::new(rational)),
    }];
    // Up: lift the relations one level at a time.
    while let Some((height, inputs, descent)) = frames.pop() {
        ctx.tick(1)?;
        let hyper = tower.levels[height - 2].kind == Kind::Exponential;
        let Some(parent) = levels.last() else {
            return fail(Code::VerificationFailed, "recursive relation parent");
        };
        let factors = level_factors(ctx, tower, height, &descent, &parent.factors)?;
        let basis = lift_basis(ctx, hyper, inputs.len(), &descent, &parent.basis)?;
        let sources = level_sources(ctx, tower, height, &inputs)?;
        levels.push(RelationLevel {
            independence: independence(ctx, inputs.len(), &basis)?,
            conditions: conditions(ctx, tower, height, &sources)?,
            inputs,
            factors,
            basis,
            route: Route::Recursive(Box::new(descent)),
        });
    }
    levels.reverse();
    Ok(TowerRelations { levels })
}

/// Whether one element of height h is a (radical) logarithmic derivative (`solveRecursiveLogarithmicMembership`).
pub fn tower_membership(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<Membership> {
    ctx.producer("tower_membership")?;
    let relations = tower_relations(ctx, tower, h, core::slice::from_ref(input))?;
    demand(
        relations.basis().len() <= 1,
        Code::VerificationFailed,
        "recursive logarithmic membership dimension",
    )?;
    let witness = match relations.basis().first() {
        None => None,
        Some(b) => {
            demand(
                b.coefficients.len() == 1 && !b.coefficients[0].is_zero(),
                Code::VerificationFailed,
                "recursive membership projection",
            )?;
            let inverse = b.coefficients[0].inverse(ctx)?;
            let mut valuations = Vec::with_capacity(b.valuations.len());
            for v in &b.valuations {
                valuations.push(inverse.mul(ctx, v)?);
            }
            Some(radical_valuations(ctx, &[Rational::one()], &valuations)?)
        }
    };
    let radical = witness.is_some();
    let actual = witness.as_ref().is_some_and(|w| w.index == BigInt::ONE);
    Ok(Membership {
        relations,
        witness,
        radical,
        actual,
    })
}

/// The rational r with α = r·η, when there is one (`rationalRatio`).
fn rational_ratio(ctx: &mut Ctx, tower: &Tower, h: usize, alpha: &Element, eta: &Element) -> Res<Option<Rational>> {
    if tower.is_zero(alpha) {
        return Ok(Some(Rational::zero()));
    }
    if alpha == eta {
        return Ok(Some(Rational::one()));
    }
    let ratio = tower.div(ctx, h, alpha, eta)?;
    let constant = |p: &crate::zmv::ZPoly| p.terms().iter().all(|t| t.powers.iter().all(|&e| e == 0));
    if !constant(&ratio.num) || !constant(&ratio.den) {
        return Ok(None);
    }
    Ok(Some(Rational::new(ctx, &ratio.num.leading(), &ratio.den.leading())?))
}

/// For the exponential level of height h and α of height h − 1: the rational n, if any, with α − n·η a logarithmic
/// derivative (`solveHyperexponentialResonance`).
pub fn hyperexponential_resonance(ctx: &mut Ctx, tower: &Tower, h: usize, alpha: &Element) -> Res<Resonance> {
    ctx.producer("hyperexponential_resonance")?;
    demand(
        h >= 2 && h <= tower.height() && tower.levels[h - 2].kind == Kind::Exponential,
        Code::DomainMismatch,
        "certified hyperexponential resonance",
    )?;
    let eta = tower.levels[h - 2].rule.clone();
    if let Some(exponent) = rational_ratio(ctx, tower, h - 1, alpha, &eta)? {
        let minus = exponent.neg(ctx)?;
        let witness = radical_valuations(ctx, &[Rational::one(), minus], &[])?;
        return Ok(Resonance {
            relations: None,
            exponent: Some(exponent),
            witness: Some(witness),
            actual: true,
        });
    }
    let relations = tower_relations(ctx, tower, h - 1, &[alpha.clone(), eta])?;
    demand(
        relations.basis().len() <= 1,
        Code::VerificationFailed,
        "hyperexponential resonance dimension",
    )?;
    let Some(b) = relations.basis().first() else {
        return Ok(Resonance {
            relations: Some(relations),
            exponent: None,
            witness: None,
            actual: false,
        });
    };
    demand(
        b.coefficients.len() == 2 && !b.coefficients[0].is_zero(),
        Code::VerificationFailed,
        "hyperexponential admission resonance independence",
    )?;
    let inverse = b.coefficients[0].inverse(ctx)?;
    let exponent = b.coefficients[1].mul(ctx, &inverse)?.neg(ctx)?;
    let mut valuations = Vec::with_capacity(b.valuations.len());
    for v in &b.valuations {
        valuations.push(v.mul(ctx, &inverse)?);
    }
    let minus = exponent.neg(ctx)?;
    let witness = radical_valuations(ctx, &[Rational::one(), minus], &valuations)?;
    let actual = witness.index == BigInt::ONE;
    Ok(Resonance {
        relations: Some(relations),
        exponent: Some(exponent),
        witness: Some(witness),
        actual,
    })
}

#[cfg(test)]
mod tests;
