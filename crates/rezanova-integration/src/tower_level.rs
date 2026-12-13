// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G4a): the pieces of the transcendental decision at one level of a certified tower (ports of
//! `core/transcendental-residue.ts`, `core/transcendental-primitive.ts`, `core/transcendental-bridge.ts`,
//! `core/transcendental-polynomial.ts` and `core/transcendental-laurent.ts`).
//!
//! The field of height h ≥ 2 is seen one level at a time ([`crate::tower_field::level_field`]), so the first-level
//! algorithms run on it unchanged, as TypeScript's generic first-level modules do:
//! - **Residues:** PORT2's residues and log terms ([`crate::first_residue`]) over the level, with each constant
//!   coefficient of the monic resultant descended to Q ([`crate::tower_poles::extract_constant`]).
//! - **Primitives:** a field part and log terms; their derivative is D(field part) plus each log term's trace.
//! - **The bridge:** an antiderivative one level down (or PORT1's over Q(x), for level 1) carried up into this level,
//!   each log term rebuilt over it.
//! - **The polynomial reduction** (logarithmic level, on flat elements): while the polynomial part has a top power
//!   t^m with m > 0, limited integration of its coefficient one level down, with the level's rate as generator,
//!   gives v and c with v′ = a_m + c·η; then v·t^m − c/(m+1)·t^(m+1) removes the top power. No solution is the
//!   logarithmic-coefficient obstruction. What remains lies one level down.
//! - **The Laurent reduction** (exponential level): each power θ^k, k ≠ 0, of the special part needs y′ + k·η·y = c_k
//!   one level down (the recursive RDE); its solution y gives y·θ^k, and no solution is the exponential-component
//!   obstruction. The power θ^0 lies one level down.

use alloc::rc::Rc;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::QxElement;
use crate::decision::Candidate;
use crate::differential::{Differential, Monomial};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::first_primitive::{FirstPrimitive, log_derivative};
use crate::first_residue::{FirstResidue, first_residues, log_term};
use crate::poly::{Poly, PolyRing};
use crate::primitive::FormalDomain;
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::tower::{Element, Kind, Tower};
use crate::tower_derivative::{Derivative, differentiate};
use crate::tower_field::{TowerField, from_level, level_ring, polynomial, value};
use crate::tower_poles::{ConstantExtraction, extract_constant};
use crate::tower_rde_solve::{Limited, Parametric, solve_limited, solve_parametric};

/// A level of a tower, one level at a time.
pub type Level<'a> = Monomial<TowerField<'a>>;

/// The residues of a residual at a level, with each constant coefficient descended to Q (`TranscendentalResidue`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerResidue {
    /// The residues and log terms.
    pub residue: FirstResidue<Element>,
    /// The monic resultant's coefficients descended to Q, with their evidence, when every residue is constant.
    pub descent: Vec<ConstantExtraction>,
}

/// The residues of a nonzero residual with a square-free normal denominator (`transcendentalResiduesWithin`).
pub fn tower_residues(ctx: &mut Ctx, field: &Level<'_>, residual: &Fraction<Element>) -> Res<TowerResidue> {
    let residue = first_residues(ctx, field, residual)?;
    let base = field.base();
    let mut descent = Vec::new();
    if residue.nonconstant.is_none() {
        ctx.allocate(residue.monic.coefficients().len() as u64)?;
        for c in residue.monic.coefficients() {
            let q = extract_constant(ctx, base.tower, base.h, c)?;
            demand(
                base.tower.rational(ctx, base.h, &q.constant)? == *c,
                Code::VerificationFailed,
                "inverse constant residue conversion",
            )?;
            descent.push(q);
        }
    }
    Ok(TowerResidue { residue, descent })
}

/// The derivative of a primitive: D(field part) plus each log term's derivative (`differentiateFirstLevelPrimitive`).
pub fn primitive_derivative(ctx: &mut Ctx, field: &Level<'_>, p: &FirstPrimitive<Element>) -> Res<Fraction<Element>> {
    let mut out = field.derive(ctx, &p.field_part)?;
    for term in &p.terms {
        let d = log_derivative(ctx, field, term)?;
        out = field.add(ctx, &out, &d)?;
    }
    Ok(out)
}

/// An element of the level below as an element of this level.
fn lift_element(ctx: &mut Ctx, field: &Level<'_>, below: &Level<'_>, f: &Fraction<Element>) -> Res<Fraction<Element>> {
    let e = from_level(ctx, below, f)?;
    field.embed(ctx, e)
}

/// The antiderivative one level down carried up into this level (`embedTranscendentalPrimitive`).
pub fn embed_parent(
    ctx: &mut Ctx,
    field: &Level<'_>,
    below: &Level<'_>,
    source: &FirstPrimitive<Element>,
) -> Res<FirstPrimitive<Element>> {
    let qz = PolyRing::new(RationalField, "z")?;
    let fz = PolyRing::new(field.clone(), "z")?;
    let field_part = lift_element(ctx, field, below, &source.field_part)?;
    let mut terms = Vec::with_capacity(source.terms.len());
    for t in &source.terms {
        let mut cs = Vec::with_capacity(t.argument.coefficients().len());
        for c in t.argument.coefficients() {
            cs.push(lift_element(ctx, field, below, c)?);
        }
        let argument = fz.make(ctx, cs)?;
        terms.push(log_term(ctx, field, &qz, &t.modulus, &t.weight, &argument)?);
    }
    Ok(FirstPrimitive { field_part, terms })
}

/// A polynomial over Q as one over Q at height 0.
fn rationals(ctx: &mut Ctx, tower: &Tower, p: &Poly<Rational>) -> Res<Vec<Element>> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        out.push(tower.rational(ctx, 0, c)?);
    }
    Ok(out)
}

/// An element of PORT1's Q(x) as an element of level 1.
fn qx_level(ctx: &mut Ctx, field: &Level<'_>, a: &QxElement) -> Res<Fraction<Element>> {
    let tower = field.base().tower;
    let n = rationals(ctx, tower, a.numerator())?;
    let d = rationals(ctx, tower, a.denominator())?;
    let ring = field.ring();
    let (n, d) = (ring.make(ctx, n)?, ring.make(ctx, d)?);
    field.make(ctx, &n, &d)
}

/// PORT1's antiderivative in Q(x) as a primitive of level 1 (`embedTranscendentalRationalPrimitive`).
pub fn embed_rational_level(
    ctx: &mut Ctx,
    o: &FormalDomain,
    field: &Level<'_>,
    source: &Candidate,
) -> Res<FirstPrimitive<Element>> {
    demand(field.base().h == 0, Code::DomainMismatch, "rational primitive level")?;
    let field_part = qx_level(ctx, field, &source.rational_part)?;
    let fz = PolyRing::new(field.clone(), &o.z.variable)?;
    let mut terms = Vec::with_capacity(source.terms.len());
    for term in &source.terms {
        let transposed = o.transpose(ctx, &term.argument)?;
        let mut cs = Vec::with_capacity(transposed.coefficients().len());
        for c in transposed.coefficients() {
            let one = o.x.one();
            let q = o.fractions.make(ctx, c, &one)?;
            cs.push(qx_level(ctx, field, &q)?);
        }
        let argument = fz.make(ctx, cs)?;
        terms.push(log_term(ctx, field, &o.z, &term.modulus, &term.weight, &argument)?);
    }
    Ok(FirstPrimitive { field_part, terms })
}

/// One step of the polynomial reduction (`TranscendentalPolynomialStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialStep {
    /// m.
    pub degree: u64,
    /// The coefficient of t^m, one level down.
    pub leading: Element,
    /// Its limited integration with the level's rate.
    pub limited: Rc<Limited>,
    /// v·t^m − c/(m+1)·t^(m+1), when it has a solution.
    pub correction: Option<Element>,
    /// Its derivative (PORT3 G5b).
    pub derivative: Option<Derivative>,
}

/// The polynomial reduction (`TranscendentalPolynomialReduction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialReduction {
    /// The steps, from the top power down.
    pub steps: Vec<PolynomialStep>,
    /// The sum of the corrections.
    pub field_part: Element,
    /// What remains, one level down, when every step succeeded.
    pub remainder: Option<Element>,
    /// The step without a solution: the logarithmic-coefficient obstruction.
    pub failure: Option<usize>,
}

/// The value one level down of an element of degree ≤ 0 in the generator (`transcendentalParentValue`).
pub(crate) fn parent_value(ctx: &mut Ctx, tower: &Tower, h: usize, value: &Element) -> Res<Element> {
    let r = level_ring(tower, h)?;
    let p = polynomial(ctx, &r, h, value)?;
    demand(
        p.degree() <= 0,
        Code::VerificationFailed,
        "parent polynomial remainder degree",
    )?;
    let out = p.coefficient(0).cloned().unwrap_or_else(|| tower.zero(h - 1));
    demand(
        tower.embed(ctx, h - 1, h, &out)? == *value,
        Code::VerificationFailed,
        "parent exact inverse conversion",
    )?;
    Ok(out)
}

/// v·t^m − c/(m+1)·t^(m+1) from the limited family (`correction`).
pub(crate) fn correction(ctx: &mut Ctx, tower: &Tower, h: usize, degree: u64, limited: &Limited) -> Res<Element> {
    let Some(family) = &limited.family else {
        return fail(Code::VerificationFailed, "admitted logarithm unique coefficient choice");
    };
    demand(
        family.particular.coefficients.len() == 1 && family.directions.is_empty(),
        Code::VerificationFailed,
        "admitted logarithm unique coefficient choice",
    )?;
    let c = &family.particular.coefficients[0];
    let ratio = c.div(ctx, &Rational::integer(BigInt::from(degree + 1)))?;
    let minus = ratio.neg(ctx)?;
    let top = tower.rational(ctx, h - 1, &minus)?;
    let m = usize::try_from(degree).map_err(|_| crate::execution::Error {
        code: Code::VerificationFailed,
        reason: "checked polynomial coefficient position".into(),
    })?;
    let size = m + if tower.is_zero(&top) { 1 } else { 2 };
    ctx.allocate(size as u64)?;
    let mut cs = vec![tower.zero(h - 1); size];
    cs[m] = family.particular.value.clone();
    if size == m + 2 {
        cs[m + 1] = top;
    }
    let r = level_ring(tower, h)?;
    let p = r.make(ctx, cs)?;
    value(ctx, &r, h, &p)
}

/// The polynomial reduction of a polynomial in the generator of a logarithmic level h ≥ 2
/// (`reduceTranscendentalPolynomial`).
pub fn reduce_polynomial(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<PolynomialReduction> {
    demand(
        h >= 2 && h <= tower.height() && tower.levels[h - 2].kind == Kind::Logarithmic,
        Code::DomainMismatch,
        "logarithmic polynomial level",
    )?;
    let r = level_ring(tower, h)?;
    let rate = tower.levels[h - 2].rule.clone();
    let (mut steps, mut current, mut field_part, mut failure) = (Vec::new(), input.clone(), tower.zero(h), None);
    loop {
        ctx.tick(1)?;
        let p = polynomial(ctx, &r, h, &current)?;
        let m = p.degree();
        if m <= 0 {
            break;
        }
        let leading = p.coefficient(m as usize).cloned().unwrap_or_else(|| tower.zero(h - 1));
        let limited = solve_limited(ctx, tower, h - 1, &leading, core::slice::from_ref(&rate))?;
        if limited.family.is_none() {
            failure = Some(steps.len());
            steps.push(PolynomialStep {
                degree: m as u64,
                leading,
                limited,
                correction: None,
                derivative: None,
            });
            break;
        }
        let part = correction(ctx, tower, h, m as u64, &limited)?;
        let evidence = differentiate(ctx, tower, h, &part)?;
        let next = tower.sub(ctx, h, &current, &evidence.derivative)?;
        demand(
            polynomial(ctx, &r, h, &next)?.degree() < m,
            Code::VerificationFailed,
            "strict logarithmic polynomial descent",
        )?;
        field_part = tower.add(ctx, h, &field_part, &part)?;
        steps.push(PolynomialStep {
            degree: m as u64,
            leading,
            limited,
            correction: Some(part),
            derivative: Some(evidence),
        });
        current = next;
    }
    let remainder = if failure.is_none() {
        Some(parent_value(ctx, tower, h, &current)?)
    } else {
        None
    };
    Ok(PolynomialReduction {
        steps,
        field_part,
        remainder,
        failure,
    })
}

/// One step of the Laurent reduction (`TranscendentalLaurentStep`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaurentStep {
    /// k.
    pub power: i64,
    /// The coefficient of θ^k, one level down.
    pub coefficient: Element,
    /// y′ + k·η·y = c_k one level down.
    pub rde: Rc<Parametric>,
    /// y·θ^k, when it has a solution.
    pub correction: Option<Element>,
    /// Its derivative (PORT3 G5b).
    pub derivative: Option<Derivative>,
}

/// The Laurent reduction (`TranscendentalLaurentReduction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaurentReduction {
    /// The powers k ≠ 0 of the special part, in order.
    pub powers: Vec<i64>,
    /// The steps.
    pub steps: Vec<LaurentStep>,
    /// The sum of the corrections.
    pub field_part: Element,
    /// The coefficient of θ^0, one level down.
    pub remainder: Element,
    /// The step without a solution: the exponential-component obstruction.
    pub failure: Option<usize>,
}

/// value·θ^power at level h (`transcendentalMonomial`).
pub fn monomial(ctx: &mut Ctx, tower: &Tower, h: usize, power: i64, value: &Element) -> Res<Element> {
    if tower.is_zero(value) {
        return Ok(tower.zero(h));
    }
    let g = tower.generator(ctx, h)?;
    let lifted = tower.embed(ctx, h - 1, h, value)?;
    let mut p = tower.one(h);
    for _ in 0..power.unsigned_abs() {
        ctx.tick(1)?;
        p = tower.mul(ctx, h, &p, &g)?;
    }
    if power < 0 {
        tower.div(ctx, h, &lifted, &p)
    } else {
        tower.mul(ctx, h, &lifted, &p)
    }
}

/// The powers k ≠ 0 of a Laurent polynomial in θ with their coefficients, and its coefficient of θ^0
/// (`extractTranscendentalLaurent`).
pub(crate) fn laurent_support(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    input: &Element,
) -> Res<(Vec<i64>, Vec<Element>, Element)> {
    let (n, d) = tower.view(ctx, h, input)?;
    let degree = d.len().saturating_sub(1);
    demand(
        d.last().is_some_and(|c| *c == tower.one(h - 1)) && d[..degree].iter().all(|c| tower.is_zero(c)),
        Code::VerificationFailed,
        "Laurent special denominator support",
    )?;
    let (mut powers, mut coefficients, mut remainder) = (Vec::new(), Vec::new(), tower.zero(h - 1));
    for (i, c) in n.iter().enumerate() {
        ctx.tick(1)?;
        if tower.is_zero(c) {
            continue;
        }
        let power = i as i64 - degree as i64;
        if power == 0 {
            remainder = c.clone();
        } else {
            powers.push(power);
            coefficients.push(c.clone());
        }
    }
    Ok((powers, coefficients, remainder))
}

/// The Laurent reduction of an element with a monic power of θ as denominator, at an exponential level h ≥ 2
/// (`reduceTranscendentalLaurent`).
pub fn reduce_laurent(ctx: &mut Ctx, tower: &Tower, h: usize, input: &Element) -> Res<LaurentReduction> {
    demand(
        h >= 2 && h <= tower.height() && tower.levels[h - 2].kind == Kind::Exponential,
        Code::DomainMismatch,
        "exponential Laurent level",
    )?;
    let (powers, coefficients, remainder) = laurent_support(ctx, tower, h, input)?;
    let rate = tower.levels[h - 2].rule.clone();
    let (mut steps, mut field_part, mut failure) = (Vec::new(), tower.zero(h), None);
    for (i, (&power, coefficient)) in powers.iter().zip(&coefficients).enumerate() {
        let k = tower.rational(ctx, h - 1, &Rational::integer(BigInt::from(power)))?;
        let a = tower.mul(ctx, h - 1, &k, &rate)?;
        let rde = solve_parametric(ctx, tower, h - 1, &a, coefficient, &[])?;
        let Some(family) = &rde.family else {
            failure = Some(i);
            steps.push(LaurentStep {
                power,
                coefficient: coefficient.clone(),
                rde,
                correction: None,
                derivative: None,
            });
            break;
        };
        demand(
            family.directions.is_empty(),
            Code::VerificationFailed,
            "admission excludes homogeneous Laurent freedom",
        )?;
        let part = monomial(ctx, tower, h, power, &family.particular.value)?;
        let evidence = differentiate(ctx, tower, h, &part)?;
        demand(
            evidence.derivative == monomial(ctx, tower, h, power, coefficient)?,
            Code::VerificationFailed,
            "independent Laurent derivative target",
        )?;
        field_part = tower.add(ctx, h, &field_part, &part)?;
        steps.push(LaurentStep {
            power,
            coefficient: coefficient.clone(),
            rde,
            correction: Some(part),
            derivative: Some(evidence),
        });
    }
    Ok(LaurentReduction {
        powers,
        steps,
        field_part,
        remainder,
        failure,
    })
}

#[cfg(test)]
mod tests;
