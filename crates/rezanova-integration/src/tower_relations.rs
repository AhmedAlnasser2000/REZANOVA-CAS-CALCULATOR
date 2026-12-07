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

use alloc::format;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::coefficients::{TowerSystem, descend};
use crate::conditions::{ConditionSource, Conditions, conditions, tower_sources};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::log_relations::{RadicalRelation, radical_valuations, solve_log_relations};
use crate::multivariate::Term;
use crate::poly::{Poly, PolyRing, divide, exact_divide, extended_gcd};
use crate::rational::Rational;
use crate::rational_function::FractionField;
use crate::tower::{Element, Kind, Tower};
use crate::tower_factor::factor_tower_polynomial;
use crate::tower_field::{TowerField, fraction, level_ring, polynomial, value};
use crate::zmv::ZRing;

/// A normal factor of the descent (`RecursiveNormalLogFactor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalFactor {
    /// The monic irreducible polynomial over the level below.
    pub polynomial: Poly<Element>,
    /// Its value in the field of height h.
    pub value: Element,
    /// D(value).
    pub derivative: Element,
}

/// One descent step (`LogarithmicDescent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descent {
    /// The normal factors, in TypeScript's order.
    pub factors: Vec<NormalFactor>,
    /// The nullspace over Q of the combinations of the inputs and the −D(p_j)/p_j lying in the level below.
    pub nullspace: Vec<Vec<Rational>>,
    /// Those combinations' values, in the field of height h − 1.
    pub lower: Vec<Element>,
}

/// The relations among inputs of the field of height h (`RecursiveLogarithmicRelations`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerRelations {
    /// The factors f_j, in the field of height h.
    pub factors: Vec<Element>,
    /// Their derivatives.
    pub derivatives: Vec<Element>,
    /// A basis of the relations.
    pub basis: Vec<RadicalRelation>,
    /// The nullspace of the basis' projections to the inputs' coefficients; empty when they are independent.
    pub independence: Vec<Vec<Rational>>,
    /// The conditions of the inputs and of the tower's construction.
    pub conditions: Conditions,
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
pub(crate) fn qx() -> Res<FractionField<RationalField>> {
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
pub(crate) fn to_qx(
    ctx: &mut Ctx,
    k: &FractionField<RationalField>,
    a: &Element,
) -> Res<crate::rational_function::Fraction<Rational>> {
    let n = k.ring.make(ctx, qx_poly(&a.num))?;
    let d = k.ring.make(ctx, qx_poly(&a.den))?;
    k.make(ctx, &n, &d)
}

/// A polynomial over Q as an element of height 1.
fn from_q_poly(ctx: &mut Ctx, tower: &Tower, p: &Poly<Rational>) -> Res<Element> {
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
pub(crate) fn from_qx(ctx: &mut Ctx, tower: &Tower, a: &crate::rational_function::Fraction<Rational>) -> Res<Element> {
    let n = from_q_poly(ctx, tower, a.numerator())?;
    let d = from_q_poly(ctx, tower, a.denominator())?;
    tower.div(ctx, 1, &n, &d)
}

/// The value of λ·v for a rational λ and an element of height h.
fn scaled(ctx: &mut Ctx, tower: &Tower, h: usize, q: &Rational, v: &Element) -> Res<Element> {
    let s = tower.rational(ctx, h, q)?;
    tower.mul(ctx, h, &s, v)
}

/// The descent of inputs of the field of height h ≥ 2 to the level below (`produceLogarithmicDescent`).
pub fn log_descent(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element]) -> Res<Descent> {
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
    let mut factors: Vec<NormalFactor> = Vec::new();
    for (_, d) in &fractions {
        let Some(f) = factor_tower_polynomial(ctx, tower, h - 1, d.coefficients())? else {
            return fail(Code::VerificationFailed, "logarithmic descent nonzero denominator");
        };
        for (cs, _) in f.factors {
            let p = r.make(ctx, cs)?;
            if (hyper && p == generator) || factors.iter().any(|g| g.polynomial == p) {
                continue;
            }
            let pv = value(ctx, &r, h, &p)?;
            let derivative = tower.derive(ctx, h, &pv)?;
            let dp = polynomial(ctx, &r, h, &derivative)?;
            let normal = extended_gcd(ctx, &r, &p, &dp)?;
            demand(
                normal.gcd == r.one(),
                Code::VerificationFailed,
                "unexpected special factor in certified logarithmic descent",
            )?;
            ctx.allocate(5)?;
            factors.push(NormalFactor {
                polynomial: p,
                value: pv,
                derivative,
            });
        }
    }
    // h_i: the inputs, then −D(p_j)/p_j; cleared by the product of their denominators, as TypeScript.
    for f in &factors {
        let q = tower.div(ctx, h, &f.derivative, &f.value)?;
        let q = tower.neg(ctx, h, &q)?;
        fractions.push(fraction(ctx, &r, h, &q)?);
    }
    let mut denominator = r.one();
    for (_, d) in &fractions {
        denominator = r.mul(ctx, &denominator, d)?;
    }
    let mut divisions = Vec::with_capacity(fractions.len());
    for (n, d) in &fractions {
        let quotient = exact_divide(ctx, &r, &denominator, d)?;
        let product = r.mul(ctx, n, &quotient)?;
        divisions.push(divide(ctx, &r, &product, &denominator)?);
    }
    // The remainders' coefficients and the quotients' positive powers must vanish.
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
    let below = TowerField { tower, h: h - 1 };
    let zero = below.zero();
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
    let rhs = vec![zero.clone(); matrix.len()];
    let system = TowerSystem {
        columns: divisions.len(),
        matrix,
        rhs,
    };
    let comparison = descend(ctx, tower, h - 1, &system)?;
    let nullspace = match solve_linear_system(ctx, &RationalField, &comparison)?.outcome {
        Outcome::Consistent { nullspace, .. } => nullspace,
        Outcome::Inconsistent { .. } => return fail(Code::VerificationFailed, "homogeneous logarithmic descent"),
    };
    let mut lower = Vec::with_capacity(nullspace.len());
    for v in &nullspace {
        let mut sum = zero.clone();
        for (c, d) in v.iter().zip(&divisions) {
            if c.is_zero() {
                continue;
            }
            let q0 = d.quotient.coefficient(0).cloned().unwrap_or_else(|| zero.clone());
            let term = scaled(ctx, tower, h - 1, c, &q0)?;
            sum = tower.add(ctx, h - 1, &sum, &term)?;
        }
        lower.push(sum);
    }
    Ok(Descent {
        factors,
        nullspace,
        lower,
    })
}

/// The nullspace of the inputs × basis system whose column j is relation j's coefficients (`projected`).
fn independence(ctx: &mut Ctx, inputs: usize, basis: &[RadicalRelation]) -> Res<Vec<Vec<Rational>>> {
    ctx.allocate((inputs * (basis.len() + 1)) as u64)?;
    let system = LinearSystem {
        columns: basis.len(),
        matrix: (0..inputs)
            .map(|i| basis.iter().map(|b| b.coefficients[i].clone()).collect())
            .collect(),
        rhs: vec![Rational::zero(); inputs],
    };
    match solve_linear_system(ctx, &RationalField, &system)?.outcome {
        Outcome::Consistent { nullspace, .. } => Ok(nullspace),
        Outcome::Inconsistent { .. } => fail(Code::VerificationFailed, "homogeneous independence system"),
    }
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

/// The factors, their derivatives and the basis of the relations of height 1 (PORT3 G2a).
type Stage = (Vec<Element>, Vec<Element>, Vec<RadicalRelation>);

/// The relations among inputs of the field of height h ≥ 1 (`solveRecursiveLogarithmicRelations`), descending one
/// level at a time with an explicit stack.
pub fn tower_relations(ctx: &mut Ctx, tower: &Tower, h: usize, inputs: &[Element]) -> Res<TowerRelations> {
    demand(
        h >= 1 && h <= tower.height(),
        Code::DomainMismatch,
        "tower relation height",
    )?;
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
    let conditions = conditions(ctx, tower, h, &sources)?;
    // Down: one descent per level, keeping its input count.
    let mut frames: Vec<(usize, usize, Descent)> = Vec::new();
    let (mut height, mut forcing) = (h, inputs.to_vec());
    while height >= 2 {
        ctx.tick(1)?;
        let descent = log_descent(ctx, tower, height, &forcing)?;
        let mut lower = descent.lower.clone();
        if tower.levels[height - 2].kind == Kind::Exponential {
            lower.push(tower.levels[height - 2].rule.clone());
        }
        frames.push((height, forcing.len(), descent));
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
    let (mut factors, mut derivatives) = (Vec::new(), Vec::new());
    for g in &rational.factors {
        let v = from_q_poly(ctx, tower, g)?;
        derivatives.push(tower.derive(ctx, 1, &v)?);
        factors.push(v);
    }
    let mut current: Stage = (factors, derivatives, rational.basis);
    let mut count = forcing.len();
    // Up: lift the relations one level at a time.
    while let Some((height, n, descent)) = frames.pop() {
        ctx.tick(1)?;
        let hyper = tower.levels[height - 2].kind == Kind::Exponential;
        let (parent_factors, parent_derivatives, parent_basis) = current;
        let (mut factors, mut derivatives) = (Vec::new(), Vec::new());
        for f in &descent.factors {
            factors.push(f.value.clone());
            derivatives.push(f.derivative.clone());
        }
        if hyper {
            let t = tower.generator(ctx, height)?;
            let rate = tower.embed(ctx, height - 1, height, &tower.levels[height - 2].rule)?;
            derivatives.push(tower.mul(ctx, height, &rate, &t)?);
            factors.push(t);
        }
        for (f, d) in parent_factors.iter().zip(&parent_derivatives) {
            factors.push(tower.embed(ctx, height - 1, height, f)?);
            derivatives.push(tower.embed(ctx, height - 1, height, d)?);
        }
        let vectors = &descent.nullspace;
        let mut basis = Vec::with_capacity(parent_basis.len());
        for b in &parent_basis {
            let vector = combination(ctx, vectors, &b.coefficients, n + descent.factors.len())?;
            let mut valuations = vector[n..].to_vec();
            if hyper {
                let c = b
                    .coefficients
                    .get(vectors.len())
                    .cloned()
                    .unwrap_or_else(Rational::zero);
                valuations.push(c.neg(ctx)?);
            }
            valuations.extend(b.valuations.iter().cloned());
            basis.push(radical_valuations(ctx, &vector[..n], &valuations)?);
        }
        current = (factors, derivatives, basis);
        count = n;
    }
    let (factors, derivatives, basis) = current;
    let independence = independence(ctx, count, &basis)?;
    let relations = TowerRelations {
        factors,
        derivatives,
        basis,
        independence,
        conditions,
    };
    check_tower_relations(ctx, tower, h, inputs, &relations)?;
    Ok(relations)
}

/// Checks each relation of height h: Σ cᵢ·vᵢ = Σ e_j·D(f_j)/f_j with nonzero factors and their derivatives, its
/// index and powers, and that the basis' projections are independent.
pub fn check_tower_relations(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    inputs: &[Element],
    claim: &TowerRelations,
) -> Res<()> {
    demand(
        claim.factors.len() == claim.derivatives.len(),
        Code::VerificationFailed,
        "recursive relation factor coverage",
    )?;
    for (f, d) in claim.factors.iter().zip(&claim.derivatives) {
        demand(
            !tower.is_zero(f),
            Code::VerificationFailed,
            "zero multiplicative witness factor",
        )?;
        demand(
            tower.derive(ctx, h, f)? == *d,
            Code::VerificationFailed,
            "factor derivative",
        )?;
    }
    for b in &claim.basis {
        demand(
            b.coefficients.len() == inputs.len() && b.valuations.len() == claim.factors.len(),
            Code::VerificationFailed,
            "recursive relation coverage",
        )?;
        let mut sum = tower.zero(h);
        for (v, c) in inputs.iter().zip(&b.coefficients) {
            if !c.is_zero() {
                let term = scaled(ctx, tower, h, c, v)?;
                sum = tower.add(ctx, h, &sum, &term)?;
            }
        }
        for ((f, d), e) in claim.factors.iter().zip(&claim.derivatives).zip(&b.valuations) {
            if !e.is_zero() {
                let q = tower.div(ctx, h, d, f)?;
                let term = scaled(ctx, tower, h, e, &q)?;
                sum = tower.sub(ctx, h, &sum, &term)?;
            }
        }
        demand(
            tower.is_zero(&sum),
            Code::VerificationFailed,
            "recursive factored logarithmic derivative target",
        )?;
        let expected = radical_valuations(ctx, &b.coefficients, &b.valuations)?;
        demand(
            expected == *b,
            Code::VerificationFailed,
            "recursive radical relation index",
        )?;
    }
    demand(
        claim.independence.is_empty(),
        Code::VerificationFailed,
        "recursive projected relation independence",
    )
}

/// Whether one element of height h is a (radical) logarithmic derivative (`solveRecursiveLogarithmicMembership`).
pub fn tower_membership(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<Membership> {
    let relations = tower_relations(ctx, tower, h, core::slice::from_ref(input))?;
    demand(
        relations.basis.len() <= 1,
        Code::VerificationFailed,
        "recursive logarithmic membership dimension",
    )?;
    let witness = match relations.basis.first() {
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
        relations.basis.len() <= 1,
        Code::VerificationFailed,
        "hyperexponential resonance dimension",
    )?;
    let Some(b) = relations.basis.first() else {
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
