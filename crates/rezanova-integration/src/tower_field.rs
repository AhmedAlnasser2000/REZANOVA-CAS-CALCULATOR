// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3b1): one level of a flat tower as a field, so that PORT1's polynomial algorithms (division, the
//! extended Euclidean algorithm) run over it, and TypeScript's one-level fractions (`recursiveFraction`,
//! `recursivePolynomialValue`) over the flat representation.
//!
//! An element of height h is seen as a fraction of polynomials in t_{h−1} over the field of height h − 1, the
//! denominator monic ([`Tower::view`]); a polynomial over the field of height h − 1 is the element of height h it
//! denotes ([`Tower::from_view`]). Height 0 is Q, as elements of arity 0.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::differential::{Differential, Monomial, RationalBase};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, Ring};
use crate::poly::{Poly, PolyRing, gcd};
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::tower::{Element, Kind, Tower};

/// The field of height h of a tower.
#[derive(Clone, Copy, Debug)]
pub struct TowerField<'a> {
    /// The tower.
    pub tower: &'a Tower,
    /// The height.
    pub h: usize,
}

impl Ring for TowerField<'_> {
    type E = Element;
    fn zero(&self) -> Element {
        self.tower.zero(self.h)
    }
    fn one(&self) -> Element {
        self.tower.one(self.h)
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Element> {
        self.tower.rational(ctx, self.h, &Rational::integer(n.clone()))
    }
    fn add(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.tower.add(ctx, self.h, a, b)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.tower.sub(ctx, self.h, a, b)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.tower.neg(ctx, self.h, a)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.tower.mul(ctx, self.h, a, b)
    }
    fn is_zero(&self, a: &Element) -> bool {
        self.tower.is_zero(a)
    }
}

impl IntegralDomain for TowerField<'_> {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Element, b: &Element) -> Res<Element> {
        self.tower.div(ctx, self.h, a, b)
    }
}

impl Field for TowerField<'_> {
    fn inverse(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.tower.inverse(ctx, self.h, a)
    }
}

/// The field of height h with the tower's derivation (zero on Q).
impl Differential for TowerField<'_> {
    fn derive(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        if self.h == 0 {
            ctx.tick(1)?;
            return Ok(self.tower.zero(0));
        }
        self.tower.derive(ctx, self.h, a)
    }

    /// The monic GCD by the flat tower's (G3a's TypeScript-compatible clearing and `zgcd`); Euclid over Q.
    fn poly_gcd(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        a: &Poly<Element>,
        b: &Poly<Element>,
    ) -> Res<Poly<Element>> {
        if self.h == 0 {
            return gcd(ctx, ring, a, b);
        }
        let g = self.tower.poly_gcd(ctx, self.h, a.coefficients(), b.coefficients())?;
        ring.make(ctx, g)
    }
}

/// The field of height h as the base of the first-level algorithms: its constants are the elements without variables.
impl RationalBase for TowerField<'_> {
    fn scalar(&self, ctx: &mut Ctx, a: &Element) -> Res<Option<Rational>> {
        let constant = |p: &crate::zmv::ZPoly| p.terms().iter().all(|t| t.powers.iter().all(|&e| e == 0));
        if !constant(&a.num) || !constant(&a.den) {
            return Ok(None);
        }
        if a.num.is_zero() {
            return Ok(Some(Rational::zero()));
        }
        Ok(Some(Rational::new(ctx, &a.num.leading(), &a.den.leading())?))
    }
    fn of_rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<Element> {
        self.tower.rational(ctx, self.h, q)
    }
    fn variables(&self) -> Vec<alloc::string::String> {
        (0..self.h)
            .map(|i| if i == 0 { "x".into() } else { alloc::format!("t{i}") })
            .collect()
    }
}

/// The field of height h ≥ 1 one level at a time (TypeScript's `TranscendentalDomain`'s field over its base): fractions
/// of polynomials in its generator over the field of height h − 1, the generator differentiating by the level's rule
/// (x′ = 1 for h = 1, Q(x) over Q).
pub fn level_field(tower: &Tower, h: usize) -> Res<Monomial<TowerField<'_>>> {
    demand(h >= 1 && h <= tower.height(), Code::DomainMismatch, "tower level field")?;
    let base = TowerField { tower, h: h - 1 };
    if h == 1 {
        return Monomial::logarithmic(base, "x", tower.one(0));
    }
    let level = &tower.levels[h - 2];
    let variable = alloc::format!("t{}", h - 1);
    match level.kind {
        Kind::Exponential => Monomial::exponential(base, &variable, level.rule.clone()),
        Kind::Logarithmic => Monomial::logarithmic(base, &variable, level.rule.clone()),
    }
}

/// An element of height h in its one-level view (already canonical: coprime, the denominator monic).
pub fn to_level(ctx: &mut Ctx, field: &Monomial<TowerField<'_>>, a: &Element) -> Res<Fraction<Element>> {
    let tower = field.base().tower;
    let (n, d) = tower.view(ctx, field.base().h + 1, a)?;
    let ring = field.ring();
    Ok(Fraction::from_canonical(ring.make(ctx, n)?, ring.make(ctx, d)?))
}

/// The element of height h a one-level fraction is.
pub fn from_level(ctx: &mut Ctx, field: &Monomial<TowerField<'_>>, f: &Fraction<Element>) -> Res<Element> {
    let tower = field.base().tower;
    tower.from_view(
        ctx,
        field.base().h + 1,
        f.numerator().coefficients(),
        f.denominator().coefficients(),
    )
}

/// Polynomials in t_{h−1} over the field of height h − 1 (`owner.fractions.ring` for the field of height h ≥ 1).
pub fn level_ring(tower: &Tower, h: usize) -> Res<PolyRing<TowerField<'_>>> {
    demand(h >= 1 && h <= tower.height(), Code::DomainMismatch, "tower level ring")?;
    PolyRing::new(TowerField { tower, h: h - 1 }, "t")
}

/// An element of height h as numerator and monic denominator over height h − 1 (`recursiveFraction`).
pub fn fraction(
    ctx: &mut Ctx,
    r: &PolyRing<TowerField<'_>>,
    h: usize,
    a: &Element,
) -> Res<(Poly<Element>, Poly<Element>)> {
    let tower = r.base.tower;
    let (n, d) = tower.view(ctx, h, a)?;
    Ok((r.make(ctx, n)?, r.make(ctx, d)?))
}

/// The element of height h that a polynomial over height h − 1 denotes (`recursivePolynomialValue`).
pub fn value(ctx: &mut Ctx, r: &PolyRing<TowerField<'_>>, h: usize, p: &Poly<Element>) -> Res<Element> {
    let tower = r.base.tower;
    let one = vec![tower.one(h - 1)];
    tower.from_view(ctx, h, p.coefficients(), &one)
}

/// The polynomial an element of height h is, failing when its denominator is not 1 (`checkedDerivativePolynomial`).
pub fn polynomial(ctx: &mut Ctx, r: &PolyRing<TowerField<'_>>, h: usize, a: &Element) -> Res<Poly<Element>> {
    let (n, d) = fraction(ctx, r, h, a)?;
    demand(d == r.one(), Code::VerificationFailed, "total derivative is polynomial")?;
    Ok(n)
}

/// The rational an element of height 0 is.
pub fn scalar(ctx: &mut Ctx, a: &Element) -> Res<Rational> {
    let (n, d) = (a.num.leading(), a.den.leading());
    demand(
        a.num.terms().iter().chain(a.den.terms()).all(|t| t.powers.is_empty()),
        Code::DomainMismatch,
        "recursive scalar constant",
    )?;
    Rational::new(ctx, &n, &d)
}

/// The elements of a tower field as a list of coefficients of a polynomial ring's elements (`p.coefficients[i]`, zero
/// beyond the degree).
pub fn coefficient(r: &PolyRing<TowerField<'_>>, p: &Poly<Element>, i: usize) -> Element {
    p.coefficient(i).cloned().unwrap_or_else(|| r.base.zero())
}

/// The polynomials as owned coefficient lists.
pub fn coefficient_lists(ps: &[Poly<Element>]) -> Vec<Vec<Element>> {
    ps.iter().map(|p| p.coefficients().to_vec()).collect()
}

#[cfg(test)]
mod tests;
