// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G2b): d/dx on towers of algebraic extensions of Q(x) (port of `core/algebraic-derivative.ts`).
//!
//! On the base, Q's derivative is zero and Q(x)'s is d/dx. A level's generator α (with m(α) = 0, m monic and
//! separable) has α′ = −m^∂(α) / m′(α), where m^∂ differentiates m's coefficients; an element Σ cᵢαⁱ has derivative
//! Σ cᵢ′αⁱ + (Σ i·cᵢαⁱ⁻¹)·α′. The values are unique, so they are TypeScript's, and so is the kind it reports (`base`,
//! `embedded` for a constant representative, `algebraic` otherwise). The checker is independent, as TypeScript's
//! is: dual numbers evaluate m at (α, α′), which must vanish in both parts, and the element at (α, α′), which must
//! give the element and its claimed derivative.

use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicBase, AlgebraicField, AlgebraicTower, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::rational::Rational;
use crate::tower::Element;

/// A base field with its derivation.
pub trait DerivationBase: AlgebraicBase {
    /// The derivative of a base value.
    fn base_derivative(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
}

impl DerivationBase for RationalField {
    fn base_derivative(&self, _: &mut Ctx, _: &Rational) -> Res<Rational> {
        Ok(Rational::zero())
    }
}

impl DerivationBase for RationalFunctions {
    fn base_derivative(&self, ctx: &mut Ctx, a: &Element) -> Res<Element> {
        self.tower().derive(ctx, 1, a)
    }
}

/// How TypeScript classifies a derivative.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DerivativeKind {
    /// A base value.
    Base,
    /// A constant representative (an element of the field below).
    Embedded,
    /// A representative of positive degree.
    Algebraic,
}

/// The derivative of an element of height h, with the generators' derivatives α₁′, …, α_h′ as evidence.
#[derive(Clone, Debug, PartialEq)]
pub struct Derivative<E> {
    /// The kind.
    pub kind: DerivativeKind,
    /// The derivative.
    pub value: Alg<E>,
    /// α_i′ for i = 1, …, h (in the field of height i).
    pub generators: Vec<Alg<E>>,
}

/// α_h′ = −m^∂(α) / m′(α), given the derivatives of the generators below.
fn generator<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    below: &[Alg<B::E>],
) -> Res<Alg<B::E>> {
    let k = tower.field(h)?;
    let m = k.modulus()?;
    let reps = tower.ring(h - 1, "t")?;
    let mut partial = Vec::with_capacity(m.coefficients().len());
    for c in m.coefficients() {
        partial.push(value(ctx, tower, h - 1, c, below)?);
    }
    let partial = reps.make(ctx, partial)?;
    let numerator = k.make(ctx, partial)?;
    let separant = reps.derivative(ctx, m)?;
    let separant = k.make(ctx, separant)?;
    let quotient = k.exact_divide(ctx, &numerator, &separant)?;
    k.neg(ctx, &quotient)
}

/// The derivative of an element of height h, given the generators' derivatives up to h.
fn value<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
    generators: &[Alg<B::E>],
) -> Res<Alg<B::E>> {
    ctx.tick(1)?;
    let k = tower.field(h)?;
    if h == 0 {
        return Ok(Alg::Base(tower.base().base_derivative(ctx, k.base_value(a)?)?));
    }
    let p = k.representative(a)?;
    let reps = tower.ring(h - 1, "t")?;
    let mut parts = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        parts.push(value(ctx, tower, h - 1, c, generators)?);
    }
    let parts = reps.make(ctx, parts)?;
    let parts = k.make(ctx, parts)?;
    if p.degree() <= 0 {
        return Ok(parts);
    }
    let dp = reps.derivative(ctx, p)?;
    let dp = k.make(ctx, dp)?;
    let chain = k.mul(ctx, &dp, &generators[h - 1])?;
    k.add(ctx, &parts, &chain)
}

/// The derivative of an element of the field of height h (TypeScript's `differentiateAlgebraic`), checked.
pub fn differentiate<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
) -> Res<Derivative<B::E>> {
    let k = tower.field(h)?;
    k.check(a)?;
    let mut generators = Vec::with_capacity(h);
    for level in 1..=h {
        let g = generator(ctx, tower, level, &generators)?;
        generators.push(g);
    }
    let kind = match a {
        Alg::Base(_) => DerivativeKind::Base,
        Alg::Ext(p) if p.degree() <= 0 => DerivativeKind::Embedded,
        Alg::Ext(_) => DerivativeKind::Algebraic,
    };
    let out = Derivative {
        kind,
        value: value(ctx, tower, h, a, &generators)?,
        generators,
    };
    verify_derivative(ctx, tower, h, a, &out)?;
    Ok(out)
}

/// The value and derivative of a polynomial at the dual number (α, α′) of level h, its coefficients' derivatives
/// computed by dual numbers one height below (Horner, independent of the producer's formula).
fn dual<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
    generators: &[Alg<B::E>],
) -> Res<Alg<B::E>> {
    let k = tower.field(h)?;
    if h == 0 {
        return Ok(Alg::Base(tower.base().base_derivative(ctx, k.base_value(a)?)?));
    }
    let p = k.representative(a)?;
    let (value, derivative) = horner(ctx, tower, h, p.coefficients(), generators)?;
    demand(
        value == *a,
        Code::VerificationFailed,
        "algebraic dual-number derivative",
    )?;
    Ok(derivative)
}

/// A value and its derivative.
type Dual<E> = (Alg<E>, Alg<E>);

/// Horner's rule on dual numbers for coefficients of height h − 1 at (α_h, α_h′).
fn horner<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    coefficients: &[Alg<B::E>],
    generators: &[Alg<B::E>],
) -> Res<Dual<B::E>> {
    let k: AlgebraicField<'_, B> = tower.field(h)?;
    let alpha = k.generator(ctx)?;
    let tangent = &generators[h - 1];
    let (mut value, mut derivative) = (k.zero(), k.zero());
    for c in coefficients.iter().rev() {
        let dc = dual(ctx, tower, h - 1, c, generators)?;
        let lifted_dc = k.embed(ctx, dc)?;
        let da = k.mul(ctx, &derivative, &alpha)?;
        let vt = k.mul(ctx, &value, tangent)?;
        let sum = k.add(ctx, &da, &vt)?;
        derivative = k.add(ctx, &sum, &lifted_dc)?;
        let va = k.mul(ctx, &value, &alpha)?;
        let lifted = k.embed(ctx, c.clone())?;
        value = k.add(ctx, &va, &lifted)?;
    }
    Ok((value, derivative))
}

/// Checks a derivative without the producer's formula: each generator's relation vanishes at (α, α′) in both parts,
/// and the element's dual evaluation gives the claimed derivative.
pub fn verify_derivative<B: DerivationBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
    d: &Derivative<B::E>,
) -> Res<()> {
    demand(
        d.generators.len() == h,
        Code::VerificationFailed,
        "generator derivative coverage",
    )?;
    for level in 1..=h {
        let k = tower.field(level)?;
        k.check(&d.generators[level - 1])?;
        let m = k.modulus()?;
        let (value, derivative) = horner(ctx, tower, level, m.coefficients(), &d.generators)?;
        demand(
            k.is_zero(&value) && k.is_zero(&derivative),
            Code::VerificationFailed,
            "differentiated defining relation",
        )?;
    }
    let k = tower.field(h)?;
    k.check(&d.value)?;
    let expected = dual(ctx, tower, h, a, &d.generators)?;
    demand(
        expected == d.value,
        Code::VerificationFailed,
        "algebraic dual-number derivative",
    )
}

#[cfg(test)]
mod tests;
