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

use alloc::vec::Vec;

use crate::execution::{Ctx, Res};
use crate::field::{RationalField, Ring};
use crate::multivariate::{Mv, MvRing, Term, mv_content};
use crate::mv_factor::factor_certified_multivariate;
use crate::rational::Rational;
use crate::sparse::{integral, sparse_primitive, sparse_square_free};
use crate::tower::{Element, Tower};
use crate::zmv::{ZPoly, ZRing, zgcd};

/// A factorization over the field of height h: the unit and the monic irreducible factors with their multiplicities,
/// in TypeScript's order (polynomials lowest coefficient first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerFactorization {
    /// The leading coefficient of the input.
    pub unit: Element,
    /// The factors and multiplicities.
    pub factors: Vec<(Vec<Element>, u64)>,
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
    let Some(unit) = p.iter().rev().find(|c| !c.num.is_zero()).cloned() else {
        return Ok(None);
    };
    let degree = p.iter().rposition(|c| !c.num.is_zero()).unwrap_or(0);
    if degree == 0 {
        return Ok(Some(TowerFactorization {
            unit,
            factors: Vec::new(),
        }));
    }
    let arity = h + 1;
    let ring = MvRing::new(RationalField, arity);
    let clear = cleared(ctx, tower, h, p)?;
    let clear = to_q(ctx, arity, &clear)?;
    let (_, primitive) = mv_content(ctx, &ring, &clear)?;
    let (_, working) = integral(ctx, &ring, &primitive)?;
    let decomposition = sparse_square_free(ctx, &ring, &working)?;
    let mut factors = Vec::new();
    for (component, multiplicity) in &decomposition.components {
        let part = sparse_primitive(ctx, &ring, component)?;
        for leaf in factor_certified_multivariate(ctx, &ring, &part.working)?.factors {
            ctx.tick(1)?;
            let leaf = to_z(ctx, arity, &leaf)?;
            let outer = ZRing::new(arity);
            let cs = outer.coefficients(ctx, &leaf)?;
            let lead = cs.last().cloned().unwrap_or_else(|| tower.ring(h).one());
            let mut monic = Vec::with_capacity(cs.len());
            for c in cs {
                monic.push(tower.make(ctx, h, c, lead.clone())?);
            }
            factors.push((monic, *multiplicity));
        }
    }
    let _ = ring.zero();
    Ok(Some(TowerFactorization { unit, factors }))
}

#[cfg(test)]
mod tests;
