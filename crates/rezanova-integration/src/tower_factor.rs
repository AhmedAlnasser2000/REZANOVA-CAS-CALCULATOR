// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3a): factorization of polynomials over a tower field (port of
//! `core/recursive-polynomial-factorization.ts`), in TypeScript's order.
//!
//! A polynomial in z over the field of height h is cleared of denominators into Q[z, t_{h−1}, …, x] (z outermost, as
//! TypeScript's `convertFactorPolynomial`), its content in z removed and its coefficients made integral, which gives
//! TypeScript's working polynomial (it is canonical: the clearing denominator only changes the content). Then, as
//! TypeScript does: the square-free decomposition in z ([`crate::sparse::sparse_square_free`]), each component's
//! primitive part, its irreducible factors with their certificates and TypeScript's order
//! ([`crate::mv_factor::factor_certified_multivariate`]), and each factor brought back to the field and made monic.
//! The unit is the input's leading coefficient.
//!
//! The evidence (PORT3 G5a) is Rust's own, as G1 decided for factorizations: each square-free component's integral
//! primitive form with its certificate that the factors are irreducible ([`crate::mv_factor::verify_factored`]). The
//! verifier ([`verify_tower_factorization`]) checks those certificates, that each factor is its leaf made monic over
//! the field (irreducible there by Gauss's lemma), that the factors are distinct, and that the unit times their powers
//! is the input. By unique factorization nothing else is needed: TypeScript's conversion and square-free evidence are
//! not kept.
//!
//! Over the symbolic constants (9A G2a) the square-free step is settled by one image when it can
//! ([`crate::sparse::SquareFreeStep::Image`]), and skipped for a polynomial the caller has proved square-free
//! ([`factor_flat_square_free`]: Trager's norms). Both give the decomposition Musser and Yun give, so the factorization
//! and its evidence are unchanged; PORT3's towers keep the exact step.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::multivariate::{Mv, MvRing, Term, mv_content};
use crate::mv_factor::{Factored, factor_certified_multivariate, verify_factored};
use crate::poly::PolyRing;
use crate::rational::Rational;
use crate::sparse::{SquareFreeStep, integral, sparse_primitive, square_free_with};
use crate::tower::{Element, Tower};
use crate::tower_field::TowerField;
use crate::zmv::{ZPoly, ZRing, zgcd};

/// A factorization over the field of height h: the unit and the monic irreducible factors with their multiplicities,
/// in TypeScript's order (polynomials lowest coefficient first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerFactorization {
    /// The leading coefficient of the input.
    pub unit: Element,
    /// The factors and multiplicities.
    pub factors: Vec<(Vec<Element>, u64)>,
    /// The square-free components' certificates, in order; their leaves are the factors.
    pub components: Vec<FactorComponent>,
}

/// One square-free component: its integral primitive form in Q[z, t_{h−1}, …, x] and the certificate of its
/// irreducible factors (the leaves).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactorComponent {
    /// The integral primitive polynomial.
    pub working: Mv<Rational>,
    /// Its multiplicity.
    pub multiplicity: u64,
    /// Its irreducible factors with their certificate.
    pub factored: Factored,
}

/// A polynomial over Z as one over Q.
fn to_q(ctx: &mut Ctx, arity: usize, p: &ZPoly) -> Res<Mv<Rational>> {
    let terms = p
        .terms()
        .iter()
        .map(|t| Term {
            powers: t.powers.clone(),
            coefficient: Rational::integer(t.coefficient.clone()),
        })
        .collect();
    MvRing::new(RationalField, arity).make(ctx, terms)
}

/// An integral polynomial over Q as one over Z.
fn to_z(ctx: &mut Ctx, arity: usize, p: &Mv<Rational>) -> Res<ZPoly> {
    let terms = p
        .terms()
        .iter()
        .map(|t| Term {
            powers: t.powers.clone(),
            coefficient: t.coefficient.numerator().clone(),
        })
        .collect();
    ZRing::new(arity).make(ctx, terms)
}

/// Σ c_i z^i over a common denominator, in Z[z, …] (z outermost).
fn cleared(ctx: &mut Ctx, tower: &Tower, h: usize, cs: &[Element]) -> Res<ZPoly> {
    let r = tower.ring(h);
    let mut l = r.one();
    for c in cs.iter().filter(|c| !c.num.is_zero()) {
        let g = zgcd(ctx, &r, &l, &c.den)?;
        let reduced = r.exact_divide(ctx, &l, &g)?;
        l = r.mul(ctx, &reduced, &c.den)?;
    }
    let outer = ZRing::new(h + 1);
    let mut acc = outer.zero();
    for (i, c) in cs.iter().enumerate().filter(|(_, c)| !c.num.is_zero()) {
        let q = r.exact_divide(ctx, &l, &c.den)?;
        let n = r.mul(ctx, &c.num, &q)?;
        let lifted = outer.lift(ctx, &n, i as u64)?;
        acc = outer.add(ctx, &acc, &lifted)?;
    }
    Ok(acc)
}

/// The factorization of a polynomial over the field of height h (`factorRecursivePolynomial`); `None` for zero.
pub fn factor_tower_polynomial(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    p: &[Element],
) -> Res<Option<TowerFactorization>> {
    factor_tower_with(ctx, tower, h, p, SquareFreeStep::Exact)
}

/// [`factor_tower_polynomial`] with its square-free step settled as `step` says.
fn factor_tower_with(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    p: &[Element],
    step: SquareFreeStep,
) -> Res<Option<TowerFactorization>> {
    ctx.producer("factor_tower_polynomial")?;
    let Some(unit) = p.iter().rev().find(|c| !c.num.is_zero()).cloned() else {
        return Ok(None);
    };
    let degree = p.iter().rposition(|c| !c.num.is_zero()).unwrap_or(0);
    if degree == 0 {
        return Ok(Some(TowerFactorization {
            unit,
            factors: Vec::new(),
            components: Vec::new(),
        }));
    }
    let arity = h + 1;
    let ring = MvRing::new(RationalField, arity);
    let clear = cleared(ctx, tower, h, p)?;
    let clear = to_q(ctx, arity, &clear)?;
    let (_, primitive) = mv_content(ctx, &ring, &clear)?;
    let (_, working) = integral(ctx, &ring, &primitive)?;
    let decomposition = square_free_with(ctx, &ring, &working, step)?;
    let (mut factors, mut components) = (Vec::new(), Vec::new());
    for (component, multiplicity) in &decomposition.components {
        let part = sparse_primitive(ctx, &ring, component)?;
        let factored = factor_certified_multivariate(ctx, &ring, &part.working)?;
        for leaf in &factored.factors {
            ctx.tick(1)?;
            factors.push((monic_leaf(ctx, tower, h, leaf)?, *multiplicity));
        }
        components.push(FactorComponent {
            working: part.working,
            multiplicity: *multiplicity,
            factored,
        });
    }
    Ok(Some(TowerFactorization {
        unit,
        factors,
        components,
    }))
}

/// [`factor_tower_polynomial`] over the flat field Q(y₁, …, y_arity) of [`Tower::flat`] (9A G1: the symbolic
/// constants), each coefficient first checked canonical at that arity. The factorization reads no levels (only
/// `make`, `one` and `ring`), so it is the same at any arity. Its square-free step is settled by one image when it can
/// (9A G2a).
pub fn factor_flat_polynomial(ctx: &mut Ctx, arity: usize, p: &[Element]) -> Res<Option<TowerFactorization>> {
    factor_flat_with(ctx, arity, p, SquareFreeStep::Image)
}

/// [`factor_flat_polynomial`] of a polynomial the caller has proved square-free over the field (Trager's norm, whose
/// GCD with its derivative is one and is checked with the factorization): the square-free step is skipped (9A G2a). The
/// result is the same; if the caller's claim were false, the factorization would stop or fail its verification, never
/// pass it.
pub fn factor_flat_square_free(ctx: &mut Ctx, arity: usize, p: &[Element]) -> Res<Option<TowerFactorization>> {
    factor_flat_with(ctx, arity, p, SquareFreeStep::Proved)
}

fn factor_flat_with(
    ctx: &mut Ctx,
    arity: usize,
    p: &[Element],
    step: SquareFreeStep,
) -> Res<Option<TowerFactorization>> {
    let flat = Tower::flat();
    for c in p {
        flat.check_flat(ctx, arity, c)?;
    }
    factor_tower_with(ctx, &flat, arity, p, step)
}

/// [`verify_tower_factorization`] over the flat field Q(y₁, …, y_arity), each coefficient of the input first checked
/// canonical at that arity (the evidence's own values are compared with values computed at that arity).
pub fn verify_flat_factorization(ctx: &mut Ctx, arity: usize, p: &[Element], f: &TowerFactorization) -> Res<()> {
    let flat = Tower::flat();
    for c in p {
        flat.check_flat(ctx, arity, c)?;
    }
    verify_tower_factorization(ctx, &flat, arity, p, f)
}

/// A leaf of Q[z, t_{h−1}, …, x] as a monic polynomial in z over the field of height h.
fn monic_leaf(ctx: &mut Ctx, tower: &Tower, h: usize, leaf: &Mv<Rational>) -> Res<Vec<Element>> {
    let arity = h + 1;
    let leaf = to_z(ctx, arity, leaf)?;
    let cs = ZRing::new(arity).coefficients(ctx, &leaf)?;
    let lead = cs.last().cloned().unwrap_or_else(|| tower.ring(h).one());
    let mut monic = Vec::with_capacity(cs.len());
    for c in cs {
        monic.push(tower.make(ctx, h, c, lead.clone())?);
    }
    Ok(monic)
}

/// Checks a factorization over the field of height h without factoring (see the module documentation).
pub fn verify_tower_factorization(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    p: &[Element],
    f: &TowerFactorization,
) -> Res<()> {
    let zr = PolyRing::new(TowerField { tower, h }, "z")?;
    let input = zr.make(ctx, p.to_vec())?;
    demand(
        !input.is_zero() && zr.leading(&input)? == f.unit,
        Code::VerificationFailed,
        "recursive factorization unit",
    )?;
    let ring = MvRing::new(RationalField, h + 1);
    let mut next = 0usize;
    for component in &f.components {
        verify_factored(ctx, &ring, &component.working, &component.factored)?;
        for leaf in &component.factored.factors {
            ctx.tick(1)?;
            let expected = monic_leaf(ctx, tower, h, leaf)?;
            demand(
                f.factors
                    .get(next)
                    .is_some_and(|(cs, m)| *cs == expected && *m == component.multiplicity),
                Code::VerificationFailed,
                "recursive output correspondence",
            )?;
            next += 1;
        }
    }
    demand(
        next == f.factors.len(),
        Code::VerificationFailed,
        "extra recursive factors",
    )?;
    let mut product = zr.make(ctx, alloc::vec![f.unit.clone()])?;
    for (i, (cs, m)) in f.factors.iter().enumerate() {
        let factor = zr.make(ctx, cs.clone())?;
        demand(
            *m > 0 && factor.degree() > 0 && zr.leading(&factor)? == tower.one(h),
            Code::VerificationFailed,
            "recursive monic factor",
        )?;
        demand(
            f.factors[..i].iter().all(|(other, _)| other != cs),
            Code::VerificationFailed,
            "duplicate recursive factor",
        )?;
        for _ in 0..*m {
            product = zr.mul(ctx, &product, &factor)?;
        }
    }
    demand(
        product == input,
        Code::VerificationFailed,
        "recursive complete reconstruction",
    )
}

#[cfg(test)]
mod tests;
