// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT4 G5a): balanced divisor arithmetic on split even models (ports of `core/balanced-cantor-model.ts` and
//! `core/balanced-cantor-arithmetic.ts`).
//!
//! y² = h with deg h = 2g + 2 and a square leading coefficient has two points ∞± at infinity. Following Galbraith,
//! Harrison and Mireles Morales (ANTS VIII, 2008) and Sutherland (ANTS XIII, 2019), a class is D₀ − D∞ with the
//! balanced D∞ = ⌈g/2⌉∞⁺ + ⌊g/2⌋∞⁻ and D₀ = div[u, v] + n∞⁺ + (g − deg u − n)∞⁻, so a divisor is a reduced pair with a
//! weight 0 ≤ n ≤ g − deg u, the zero class (1, 0, ⌈g/2⌉). The model keeps V⁺ = −V⁻, the polynomial parts of the two
//! branches of √h, from a supplied root of the leading coefficient. Normalization reduces while deg u > g + 1 and then
//! flips at infinity (v interpolated against V⁺ or V⁻, chosen by the deficient side) until both weights are
//! nonnegative; each flip's weights follow GHM's Algorithm 2. The inverse renormalizes (u, −v) at weight
//! 2⌈g/2⌉ − deg u − n (the corrected formula: GHM's and the thesis's printed m₁ is n₁, Sutherland's footnote 4).
//! Multiples are binary over every digit, the inverse first for a negative coefficient. Every step is kept, with the
//! formal function products.

#[cfg(test)]
mod tests;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::cantor::{
    CantorPair, Composition, FactorKind, FunctionFactor, binary_digits, check_identities, composition_parts,
    composition_value, double_exponents, norm_quotient, remainder, verify_norm_quotient,
};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::integer::{iadd, imul, iquot, isub};
use crate::poly::{Poly, PolyRing};

/// The split model's arithmetic data (TypeScript's `BalancedModel`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedModel<E> {
    /// h, of degree 2g + 2.
    pub polynomial: Poly<E>,
    /// V⁺, of degree g + 1: V⁺² agrees with h in its top g + 2 coefficients.
    pub plus: Poly<E>,
    /// V⁻ = −V⁺.
    pub minus: Poly<E>,
    /// The genus.
    pub genus: usize,
}

/// The polynomial parts at the two infinite places (TypeScript's `BalancedInfinity`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Infinity<E> {
    /// V⁺.
    pub plus: Poly<E>,
    /// V⁻ = −V⁺.
    pub minus: Poly<E>,
    /// h − V⁺², of degree at most g.
    pub infinity_remainder: Poly<E>,
}

/// A class: a pair with its weight at ∞⁺ (TypeScript's `BalancedDivisor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedDivisor<E> {
    /// The affine part.
    pub pair: CantorPair<E>,
    /// The weight n at ∞⁺ (g − deg u − n at ∞⁻).
    pub n: BigInt,
}

/// How a flip interpolates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipMethod {
    /// An ordinary reduction: v itself.
    Ordinary,
    /// Against V⁺.
    Plus,
    /// Against V⁻.
    Minus,
}

/// One flip (TypeScript's `BalancedFlip`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flip<E> {
    /// The method.
    pub method: FlipMethod,
    /// The pair flipped.
    pub input: CantorPair<E>,
    /// The interpolating v.
    pub interpolation: Poly<E>,
    /// (h − v²)/u for the interpolation.
    pub norm_quotient: Poly<E>,
    /// The next pair.
    pub result: CantorPair<E>,
    /// The weight moved to ∞⁺.
    pub plus: BigInt,
    /// The weight moved to ∞⁻.
    pub minus: BigInt,
}

/// A normalization (TypeScript's `BalancedNormalization`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Normalization<E> {
    /// The semi-reduced pair.
    pub input: CantorPair<E>,
    /// Its weight at ∞⁺.
    pub n: BigInt,
    /// The ordinary reductions.
    pub ordinary: Vec<Flip<E>>,
    /// The flips at infinity.
    pub infinity: Vec<Flip<E>>,
    /// The canonical divisor.
    pub result: BalancedDivisor<E>,
}

/// An addition (TypeScript's `BalancedAddition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition<E> {
    /// Cantor's composition.
    pub composition: Composition<E>,
    /// Its normalization.
    pub normalization: Normalization<E>,
    /// The sum.
    pub result: BalancedDivisor<E>,
}

/// An inverse (TypeScript's `BalancedInverse`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inverse<E> {
    /// The divisor inverted.
    pub input: BalancedDivisor<E>,
    /// The normalization of (u, −v).
    pub normalization: Normalization<E>,
    /// The inverse.
    pub result: BalancedDivisor<E>,
}

/// One bit of a multiple.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step<E> {
    /// The doubling.
    pub double: Addition<E>,
    /// The addition of the base, on a one bit.
    pub add: Option<Addition<E>>,
}

/// A signed multiple (TypeScript's `BalancedMultiple`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multiple<E> {
    /// The divisor multiplied.
    pub input: BalancedDivisor<E>,
    /// The coefficient.
    pub coefficient: BigInt,
    /// The inverse, for a negative coefficient.
    pub inverse: Option<Inverse<E>>,
    /// One step per binary digit of |coefficient|, most significant first.
    pub steps: Vec<Step<E>>,
    /// The multiple.
    pub result: BalancedDivisor<E>,
}

fn int(v: isize) -> BigInt {
    BigInt::from(v as i64)
}

/// ⌈g/2⌉, the zero class's weight.
fn ceiling_half(ctx: &mut Ctx, genus: usize) -> Res<BigInt> {
    ctx.tick(1)?;
    Ok(BigInt::from(genus.div_ceil(2) as u64))
}

/// g − deg u − n, the weight at ∞⁻.
fn remaining<E>(ctx: &mut Ctx, m: &BalancedModel<E>, pair: &CantorPair<E>, n: &BigInt) -> Res<BigInt> {
    let free = int(m.genus as isize - pair.u.degree());
    isub(ctx, &free, n)
}

/// Checks the polynomial parts at infinity (TypeScript's `verifyBalancedInfinity`).
pub fn verify_infinity<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    infinity: &Infinity<F::E>,
) -> Res<()> {
    let (degree, half) = (h.degree(), infinity.plus.degree());
    let minus = r.neg(ctx, &infinity.plus)?;
    demand(
        degree >= 2
            && degree % 2 == 0
            && half == degree / 2
            && genus as isize == half - 1
            && infinity.minus == minus
            && infinity.infinity_remainder.coefficients().len() <= genus + 1,
        Code::VerificationFailed,
        "complete split infinity polynomial parts",
    )?;
    let root = &infinity.plus.coefficients()[half as usize];
    let leading = r.base.mul(ctx, root, root)?;
    let two = r.base.of_integer(ctx, &BigInt::from(2))?;
    let twice = r.base.mul(ctx, &two, root)?;
    demand(
        leading == h.coefficients()[degree as usize] && !r.base.is_zero(&twice),
        Code::VerificationFailed,
        "distinct split infinity roots",
    )?;
    verify_norm_quotient(ctx, r, h, &r.one(), &infinity.plus, &infinity.infinity_remainder)
}

/// V± from a root of h's leading coefficient, solved from the top g + 2 coefficients of V⁺² = h (TypeScript's
/// `constructBalancedInfinity`).
pub fn construct_infinity<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    root: &F::E,
) -> Res<Infinity<F::E>> {
    let degree = h.degree();
    let shape = degree >= 2 && degree % 2 == 0;
    let square = r.base.mul(ctx, root, root)?;
    demand(
        shape && square == h.coefficients()[degree as usize],
        Code::InvalidInput,
        "supplied split infinity root",
    )?;
    let half = (degree / 2) as usize;
    let two = r.base.of_integer(ctx, &BigInt::from(2))?;
    let denominator = r.base.mul(ctx, &two, root)?;
    demand(
        !r.base.is_zero(&denominator),
        Code::InvalidInput,
        "distinct split infinity roots",
    )?;
    let inverse = r.base.inverse(ctx, &denominator)?;
    ctx.allocate(half as u64 + 1)?;
    let mut values = vec![r.base.zero(); half + 1];
    values[half] = root.clone();
    for j in (0..half).rev() {
        let mut value = h.coefficients()[half + j].clone();
        for i in j + 1..half {
            ctx.tick(1)?;
            let term = r.base.mul(ctx, &values[i], &values[half + j - i])?;
            value = r.base.sub(ctx, &value, &term)?;
        }
        values[j] = r.base.mul(ctx, &value, &inverse)?;
    }
    let plus = r.make(ctx, values)?;
    let minus = r.neg(ctx, &plus)?;
    let infinity_remainder = norm_quotient(ctx, r, h, &r.one(), &plus)?;
    ctx.allocate(3)?;
    let proof = Infinity {
        plus,
        minus,
        infinity_remainder,
    };
    verify_infinity(ctx, r, h, half - 1, &proof)?;
    Ok(proof)
}

/// Checks a semi-reduced pair (TypeScript's `verifyBalancedPair`): the norm identity, deg v < deg u and a nonzero
/// quotient.
pub fn verify_pair<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, m: &BalancedModel<F::E>, p: &CantorPair<F::E>) -> Res<()> {
    verify_norm_quotient(ctx, r, &m.polynomial, &p.u, &p.v, &p.norm_quotient)?;
    demand(
        p.v.degree() < p.u.degree() && p.norm_quotient.degree() >= 0,
        Code::VerificationFailed,
        "balanced semireduced pair",
    )
}

/// A checked semi-reduced pair (TypeScript's `constructBalancedPair`).
pub fn construct_pair<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    u: Poly<F::E>,
    v: Poly<F::E>,
) -> Res<CantorPair<F::E>> {
    let norm_quotient = norm_quotient(ctx, r, &m.polynomial, &u, &v)?;
    ctx.allocate(3)?;
    let p = CantorPair { u, v, norm_quotient };
    verify_pair(ctx, r, m, &p)?;
    Ok(p)
}

/// Checks a canonical divisor (TypeScript's `verifyBalancedDivisor`).
pub fn verify_divisor<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    d: &BalancedDivisor<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, m, &d.pair)?;
    let rest = remaining(ctx, m, &d.pair, &d.n)?;
    demand(
        d.pair.u.degree() <= m.genus as isize && !d.n.is_negative() && !rest.is_negative(),
        Code::VerificationFailed,
        "canonical balanced infinity weights",
    )
}

/// The zero class (1, 0, ⌈g/2⌉) (TypeScript's `neutralBalancedDivisor`).
pub fn neutral<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, m: &BalancedModel<F::E>) -> Res<BalancedDivisor<F::E>> {
    ctx.allocate(5)?;
    Ok(BalancedDivisor {
        pair: CantorPair {
            u: r.one(),
            v: r.zero(),
            norm_quotient: m.polynomial.clone(),
        },
        n: ceiling_half(ctx, m.genus)?,
    })
}

fn flip_weights<E: PartialEq>(
    ctx: &mut Ctx,
    m: &BalancedModel<E>,
    input: &CantorPair<E>,
    v: &Poly<E>,
    result: &CantorPair<E>,
) -> Res<(BigInt, BigInt)> {
    let (du, next, half) = (input.u.degree(), result.u.degree(), m.genus as isize + 1);
    let dv = v.degree();
    if dv == half {
        let leading = &v.coefficients()[dv as usize];
        if *leading == m.plus.coefficients()[dv as usize] {
            ctx.allocate(2)?;
            return Ok((int(du - half), int(half - next)));
        }
        if *leading == m.minus.coefficients()[dv as usize] {
            ctx.allocate(2)?;
            return Ok((int(half - next), int(du - half)));
        }
    }
    let difference = du - next;
    demand(
        difference % 2 == 0,
        Code::VerificationFailed,
        "balanced equal counterweight parity",
    )?;
    let value = iquot(ctx, &int(difference), &BigInt::from(2))?;
    ctx.allocate(2)?;
    Ok((value.clone(), value))
}

fn interpolate<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &CantorPair<F::E>,
    method: FlipMethod,
) -> Res<Poly<F::E>> {
    let branch = match method {
        FlipMethod::Ordinary => return Ok(input.v.clone()),
        FlipMethod::Plus => &m.plus,
        FlipMethod::Minus => &m.minus,
    };
    let difference = r.sub(ctx, &input.v, branch)?;
    let reduced = remainder(ctx, r, &difference, &input.u)?;
    r.add(ctx, branch, &reduced)
}

fn monic<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, q: &Poly<F::E>) -> Res<Poly<F::E>> {
    let inverse = r.base.inverse(ctx, &r.leading(q)?)?;
    r.scale(ctx, q, &inverse)
}

/// Checks a flip (TypeScript's `verifyBalancedFlip`).
pub fn verify_flip<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &CantorPair<F::E>,
    p: &Flip<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, m, input)?;
    verify_pair(ctx, r, m, &p.result)?;
    demand(*input == p.input, Code::VerificationFailed, "balanced flip exact input")?;
    let (du, limit) = (input.u.degree(), m.genus as isize + 1);
    if p.method == FlipMethod::Ordinary {
        demand(
            du > limit && p.interpolation == input.v && p.result.u.degree() < du,
            Code::VerificationFailed,
            "strict ordinary balanced reduction",
        )?;
    } else {
        demand(du <= limit, Code::VerificationFailed, "balanced infinity flip method")?;
        let v = interpolate(ctx, r, m, input, p.method)?;
        demand(
            v == p.interpolation && p.result.u.degree() <= m.genus as isize,
            Code::VerificationFailed,
            "complete infinity interpolation/degree",
        )?;
    }
    verify_norm_quotient(ctx, r, &m.polynomial, &input.u, &p.interpolation, &p.norm_quotient)?;
    demand(
        p.norm_quotient.degree() >= 0,
        Code::VerificationFailed,
        "nonzero balanced flip norm",
    )?;
    let u = monic(ctx, r, &p.norm_quotient)?;
    let minus = r.neg(ctx, &p.interpolation)?;
    let v = remainder(ctx, r, &minus, &u)?;
    demand(
        u == p.result.u && v == p.result.v,
        Code::VerificationFailed,
        "balanced exact flip result",
    )?;
    let (plus, minus) = flip_weights(ctx, m, input, &p.interpolation, &p.result)?;
    let total = iadd(ctx, &plus, &minus)?;
    demand(
        p.plus == plus && p.minus == minus && total == int(du - p.result.u.degree()),
        Code::VerificationFailed,
        "balanced complete infinity counterweights",
    )
}

fn flip<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &CantorPair<F::E>,
    method: FlipMethod,
) -> Res<Flip<F::E>> {
    let interpolation = interpolate(ctx, r, m, input, method)?;
    let quotient = norm_quotient(ctx, r, &m.polynomial, &input.u, &interpolation)?;
    demand(
        quotient.degree() >= 0,
        Code::VerificationFailed,
        "nonzero balanced smooth norm",
    )?;
    let u = monic(ctx, r, &quotient)?;
    let minus = r.neg(ctx, &interpolation)?;
    let v = remainder(ctx, r, &minus, &u)?;
    let result = construct_pair(ctx, r, m, u, v)?;
    let (plus, minus) = flip_weights(ctx, m, input, &interpolation, &result)?;
    ctx.allocate(7)?;
    let p = Flip {
        method,
        input: input.clone(),
        interpolation,
        norm_quotient: quotient,
        result,
        plus,
        minus,
    };
    verify_flip(ctx, r, m, input, &p)?;
    Ok(p)
}

/// The deficient side's flip: V⁺ when the weight at ∞⁺ exceeds the one at ∞⁻.
fn method<E>(ctx: &mut Ctx, m: &BalancedModel<E>, pair: &CantorPair<E>, n: &BigInt) -> Res<FlipMethod> {
    let rest = remaining(ctx, m, pair, n)?;
    Ok(if *n > rest { FlipMethod::Plus } else { FlipMethod::Minus })
}

fn progress<E>(
    ctx: &mut Ctx,
    m: &BalancedModel<E>,
    input: &CantorPair<E>,
    n: &BigInt,
    p: &Flip<E>,
    next: &BigInt,
) -> Res<()> {
    let before = remaining(ctx, m, input, n)?;
    let after = remaining(ctx, m, &p.result, next)?;
    let minimum = if *n < before { n.clone() } else { before };
    let new_minimum = if *next < after { next.clone() } else { after.clone() };
    // Once the affine degree is at most g + 1, the selected flip promotes the deficient side; an overshoot leaves
    // both sides nonnegative.
    demand(
        new_minimum > minimum || (!next.is_negative() && !after.is_negative()),
        Code::VerificationFailed,
        "strict balanced infinity progress",
    )
}

fn unbalanced<E>(ctx: &mut Ctx, m: &BalancedModel<E>, pair: &CantorPair<E>, weight: &BigInt) -> Res<bool> {
    Ok(weight.is_negative() || remaining(ctx, m, pair, weight)?.is_negative())
}

/// Checks a normalization (TypeScript's `verifyBalancedNormalization`).
pub fn verify_normalization<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &CantorPair<F::E>,
    n: &BigInt,
    p: &Normalization<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, m, input)?;
    demand(
        *input == p.input && p.n == *n,
        Code::VerificationFailed,
        "balanced normalization exact request",
    )?;
    let (mut pair, mut weight) = (input, n.clone());
    for step in &p.ordinary {
        verify_flip(ctx, r, m, pair, step)?;
        demand(
            step.method == FlipMethod::Ordinary,
            Code::VerificationFailed,
            "ordinary step coverage",
        )?;
        weight = iadd(ctx, &weight, &step.plus)?;
        pair = &step.result;
    }
    demand(
        pair.u.degree() <= m.genus as isize + 1,
        Code::VerificationFailed,
        "complete ordinary degree reduction",
    )?;
    for step in &p.infinity {
        let needed = unbalanced(ctx, m, pair, &weight)?;
        demand(needed, Code::VerificationFailed, "unnecessary infinity reduction")?;
        verify_flip(ctx, r, m, pair, step)?;
        let expected = method(ctx, m, pair, &weight)?;
        demand(
            step.method == expected,
            Code::VerificationFailed,
            "balanced infinity sign",
        )?;
        let next = iadd(ctx, &weight, &step.plus)?;
        progress(ctx, m, pair, &weight, step, &next)?;
        weight = next;
        pair = &step.result;
    }
    verify_divisor(ctx, r, m, &p.result)?;
    demand(
        p.result.n == weight && p.result.pair == *pair,
        Code::VerificationFailed,
        "complete balanced normalization result",
    )
}

/// The canonical divisor of a semi-reduced pair with a weight (TypeScript's `normalizeBalancedDivisor`).
pub fn normalize<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &CantorPair<F::E>,
    n: &BigInt,
) -> Res<Normalization<F::E>> {
    verify_pair(ctx, r, m, input)?;
    let (mut pair, mut weight) = (input.clone(), n.clone());
    let (mut ordinary, mut infinity) = (Vec::new(), Vec::new());
    while pair.u.degree() > m.genus as isize + 1 {
        let p = flip(ctx, r, m, &pair, FlipMethod::Ordinary)?;
        ctx.allocate(1)?;
        weight = iadd(ctx, &weight, &p.plus)?;
        pair = p.result.clone();
        ordinary.push(p);
    }
    while unbalanced(ctx, m, &pair, &weight)? {
        let chosen = method(ctx, m, &pair, &weight)?;
        let p = flip(ctx, r, m, &pair, chosen)?;
        let next = iadd(ctx, &weight, &p.plus)?;
        progress(ctx, m, &pair, &weight, &p, &next)?;
        ctx.allocate(1)?;
        weight = next;
        pair = p.result.clone();
        infinity.push(p);
    }
    ctx.allocate(7)?;
    let proof = Normalization {
        input: input.clone(),
        n: n.clone(),
        ordinary,
        infinity,
        result: BalancedDivisor { pair, n: weight },
    };
    verify_normalization(ctx, r, m, input, n, &proof)?;
    Ok(proof)
}

fn verify_composition<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
    p: &Composition<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, m, left)?;
    verify_pair(ctx, r, m, right)?;
    verify_pair(ctx, r, m, &p.result)?;
    demand(
        *left == p.left && *right == p.right,
        Code::VerificationFailed,
        "balanced composition exact operands",
    )?;
    let holds = check_identities(ctx, r, left, right, p)? && composition_value(ctx, r, p)? == p.result.v;
    demand(
        holds,
        Code::VerificationFailed,
        "balanced complete composition correspondence",
    )
}

/// n₁ + n₂ − ⌈g/2⌉ + deg d, the composition's weight at ∞⁺.
fn sum_weight<E>(
    ctx: &mut Ctx,
    m: &BalancedModel<E>,
    left: &BalancedDivisor<E>,
    right: &BalancedDivisor<E>,
    d: &Poly<E>,
) -> Res<BigInt> {
    let both = iadd(ctx, &left.n, &right.n)?;
    let zero_class = ceiling_half(ctx, m.genus)?;
    let shifted = isub(ctx, &both, &zero_class)?;
    iadd(ctx, &shifted, &int(d.degree()))
}

/// Checks an addition (TypeScript's `verifyBalancedAddition`).
pub fn verify_addition<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    left: &BalancedDivisor<F::E>,
    right: &BalancedDivisor<F::E>,
    p: &Addition<F::E>,
) -> Res<()> {
    verify_divisor(ctx, r, m, left)?;
    verify_divisor(ctx, r, m, right)?;
    verify_composition(ctx, r, m, &left.pair, &right.pair, &p.composition)?;
    let weight = sum_weight(ctx, m, left, right, &p.composition.opposite.gcd)?;
    verify_normalization(ctx, r, m, &p.composition.result, &weight, &p.normalization)?;
    demand(
        p.result == p.normalization.result,
        Code::VerificationFailed,
        "balanced sum complete result",
    )
}

/// The sum of two classes: Cantor's composition, then normalization (TypeScript's `addBalancedDivisors`).
pub fn add<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    left: &BalancedDivisor<F::E>,
    right: &BalancedDivisor<F::E>,
) -> Res<Addition<F::E>> {
    verify_divisor(ctx, r, m, left)?;
    verify_divisor(ctx, r, m, right)?;
    let mut composition = composition_parts(ctx, r, &left.pair, &right.pair)?;
    let v = composition_value(ctx, r, &composition)?;
    let u = core::mem::replace(&mut composition.result.u, r.zero());
    composition.result = construct_pair(ctx, r, m, u, v)?;
    let weight = sum_weight(ctx, m, left, right, &composition.opposite.gcd)?;
    let normalization = normalize(ctx, r, m, &composition.result, &weight)?;
    ctx.allocate(10)?;
    let proof = Addition {
        composition,
        result: normalization.result.clone(),
        normalization,
    };
    verify_addition(ctx, r, m, left, right, &proof)?;
    Ok(proof)
}

/// 2⌈g/2⌉ − deg u − n, the conjugate's weight at ∞⁺.
fn inverse_weight<E>(ctx: &mut Ctx, m: &BalancedModel<E>, input: &BalancedDivisor<E>) -> Res<BigInt> {
    let zero_class = ceiling_half(ctx, m.genus)?;
    let twice = imul(ctx, &BigInt::from(2), &zero_class)?;
    let shifted = isub(ctx, &twice, &int(input.pair.u.degree()))?;
    isub(ctx, &shifted, &input.n)
}

/// Checks an inverse (TypeScript's `verifyBalancedInverse`).
pub fn verify_inverse<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &BalancedDivisor<F::E>,
    p: &Inverse<F::E>,
) -> Res<()> {
    verify_divisor(ctx, r, m, input)?;
    demand(
        *input == p.input,
        Code::VerificationFailed,
        "balanced inverse original input",
    )?;
    let pair = &p.normalization.input;
    let weight = inverse_weight(ctx, m, input)?;
    let minus = r.neg(ctx, &input.pair.v)?;
    demand(
        pair.u == input.pair.u && pair.v == minus,
        Code::VerificationFailed,
        "balanced inverse conjugate",
    )?;
    verify_normalization(ctx, r, m, pair, &weight, &p.normalization)?;
    demand(
        p.result == p.normalization.result,
        Code::VerificationFailed,
        "balanced inverse result",
    )
}

/// The inverse class (TypeScript's `inverseBalancedDivisor`).
pub fn inverse<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &BalancedDivisor<F::E>,
) -> Res<Inverse<F::E>> {
    verify_divisor(ctx, r, m, input)?;
    let minus = r.neg(ctx, &input.pair.v)?;
    let pair = construct_pair(ctx, r, m, input.pair.u.clone(), minus)?;
    let weight = inverse_weight(ctx, m, input)?;
    let normalization = normalize(ctx, r, m, &pair, &weight)?;
    ctx.allocate(3)?;
    let p = Inverse {
        input: input.clone(),
        result: normalization.result.clone(),
        normalization,
    };
    verify_inverse(ctx, r, m, input, &p)?;
    Ok(p)
}

/// Checks a signed multiple (TypeScript's `verifyBalancedMultiple`).
pub fn verify_multiple<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &BalancedDivisor<F::E>,
    coefficient: &BigInt,
    p: &Multiple<F::E>,
) -> Res<()> {
    verify_divisor(ctx, r, m, input)?;
    demand(
        p.coefficient == *coefficient && p.input == *input,
        Code::VerificationFailed,
        "balanced exact signed request",
    )?;
    let base = if coefficient.is_negative() {
        let Some(inverse) = &p.inverse else {
            return demand(false, Code::VerificationFailed, "missing balanced inverse");
        };
        verify_inverse(ctx, r, m, input, inverse)?;
        &inverse.result
    } else {
        demand(p.inverse.is_none(), Code::VerificationFailed, "extra balanced inverse")?;
        input
    };
    let digits = binary_digits(ctx, coefficient)?;
    demand(
        p.steps.len() == digits.len(),
        Code::VerificationFailed,
        "complete balanced binary coverage",
    )?;
    let mut result = neutral(ctx, r, m)?;
    for (bit, step) in digits.iter().zip(&p.steps) {
        verify_addition(ctx, r, m, &result, &result, &step.double)?;
        result = step.double.result.clone();
        match (bit, &step.add) {
            (true, Some(add)) => {
                verify_addition(ctx, r, m, &result, base, add)?;
                result = add.result.clone();
            }
            (true, None) => return demand(false, Code::VerificationFailed, "missing balanced add bit"),
            (false, Some(_)) => return demand(false, Code::VerificationFailed, "extra balanced add bit"),
            (false, None) => {}
        }
    }
    demand(
        result == p.result,
        Code::VerificationFailed,
        "balanced complete multiple result",
    )
}

/// The signed multiple by binary doubling and adding, the inverse first for a negative coefficient (TypeScript's
/// `multiplyBalancedDivisor`).
pub fn multiply<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    m: &BalancedModel<F::E>,
    input: &BalancedDivisor<F::E>,
    coefficient: &BigInt,
) -> Res<Multiple<F::E>> {
    verify_divisor(ctx, r, m, input)?;
    let inverse = if coefficient.is_negative() {
        Some(inverse(ctx, r, m, input)?)
    } else {
        None
    };
    let base = inverse.as_ref().map_or(input, |i| &i.result).clone();
    let mut steps = Vec::new();
    let mut result = neutral(ctx, r, m)?;
    for bit in binary_digits(ctx, coefficient)? {
        let double = add(ctx, r, m, &result, &result)?;
        result = double.result.clone();
        let add = if bit {
            let sum = add(ctx, r, m, &result, &base)?;
            result = sum.result.clone();
            Some(sum)
        } else {
            None
        };
        ctx.allocate(3)?;
        steps.push(Step { double, add });
    }
    ctx.allocate(5)?;
    let p = Multiple {
        input: input.clone(),
        coefficient: coefficient.clone(),
        inverse,
        steps,
        result,
    };
    verify_multiple(ctx, r, m, input, coefficient, &p)?;
    Ok(p)
}

fn factor<E: Clone>(kind: FactorKind, polynomial: &Poly<E>, exponent: BigInt) -> FunctionFactor<E> {
    FunctionFactor {
        kind,
        polynomial: polynomial.clone(),
        exponent,
    }
}

/// A normalization's functions: (y − v)·u′⁻¹ per flip, ordinary ones first (TypeScript's
/// `balancedNormalizationFunctions`); the weights stay with the normalization.
pub fn normalization_functions<E: Clone>(ctx: &mut Ctx, p: &Normalization<E>) -> Res<Vec<FunctionFactor<E>>> {
    ctx.allocate(6 * (p.ordinary.len() + p.infinity.len()) as u64)?;
    let mut factors = Vec::new();
    for step in p.ordinary.iter().chain(&p.infinity) {
        factors.push(factor(
            FactorKind::YMinusPolynomial,
            &step.interpolation,
            BigInt::from(1),
        ));
        factors.push(factor(FactorKind::Polynomial, &step.result.u, BigInt::from(-1)));
    }
    Ok(factors)
}

/// An addition's functions: d, then the normalization's (TypeScript's `balancedAdditionFunctions`).
pub fn addition_functions<E: Clone>(ctx: &mut Ctx, p: &Addition<E>) -> Res<Vec<FunctionFactor<E>>> {
    let rest = normalization_functions(ctx, &p.normalization)?;
    ctx.allocate(4 + rest.len() as u64)?;
    let mut factors = vec![factor(
        FactorKind::Polynomial,
        &p.composition.opposite.gcd,
        BigInt::from(1),
    )];
    factors.extend(rest);
    Ok(factors)
}

/// A multiple's functions (TypeScript's `balancedMultipleFunctions`): exponents double at each bit; for a negative
/// coefficient, input + inverse = div(u / the inverse normalization's function), scaled by |coefficient|.
pub fn multiple_functions<E: Clone>(ctx: &mut Ctx, p: &Multiple<E>) -> Res<Vec<FunctionFactor<E>>> {
    let mut factors: Vec<FunctionFactor<E>> = Vec::new();
    let mut degree = BigInt::from(0);
    for step in &p.steps {
        double_exponents(ctx, &mut factors)?;
        degree = imul(ctx, &degree, &BigInt::from(2))?;
        let more = addition_functions(ctx, &step.double)?;
        ctx.allocate(more.len() as u64)?;
        factors.extend(more);
        if let Some(add) = &step.add {
            let extra = addition_functions(ctx, add)?;
            ctx.allocate(extra.len() as u64)?;
            factors.extend(extra);
            degree = iadd(ctx, &degree, &BigInt::from(1))?;
        }
    }
    if let Some(inverse) = &p.inverse {
        let extra = normalization_functions(ctx, &inverse.normalization)?;
        ctx.allocate(3 * extra.len() as u64 + 3)?;
        let negative = isub(ctx, &BigInt::from(0), &degree)?;
        factors.push(factor(FactorKind::Polynomial, &p.input.pair.u, negative));
        for f in extra {
            let exponent = imul(ctx, &degree, &f.exponent)?;
            factors.push(FunctionFactor { exponent, ..f });
        }
    }
    Ok(factors)
}
