// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT4 G5a): Cantor's arithmetic on Mumford pairs over any field (port of `core/cantor-arithmetic.ts`).
//!
//! A pair (u, v, q) has u monic, deg v < deg u and the norm quotient q = (h − v²)/u, checked coefficient by
//! coefficient without forming v². Composition is Cantor's 1987 algorithm (Math. Comp. 48, (C₁)–(C₃ₐ)): d₀ =
//! gcd(u₁, u₂) and d = gcd(d₀, v₁ + v₂) with their Bézout identities, u = (u₁/d)(u₂/d) and v from both identities and
//! q₂ modulo u; reduction is the classical step u′ = q made monic, v′ = −v mod u′. Multiples are binary, most
//! significant bit first (double, then add the base on a one bit), a negative multiple using (u, −v). Every step is
//! kept, and the formal function products (TypeScript's `cantorAdditionFunctions` and `cantorMultipleFunctions`,
//! Miller's functions in factored form) are read from the steps without expanding anything.
//!
//! These identities carry no curve or coefficient authority: the registered domains ([`crate::hyper_domain`] over
//! number fields, G6 over finite fields) certify the model first. Every producer checks its own output.

#[cfg(test)]
mod tests;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::integer::imul;
use crate::poly::{Bezout, Poly, PolyRing, divide, exact_divide, extended_gcd};
use crate::quotient::verify_bezout;

/// A Mumford pair with its norm quotient (TypeScript's `CantorPair`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorPair<E> {
    /// u, monic.
    pub u: Poly<E>,
    /// v, of degree below u's.
    pub v: Poly<E>,
    /// q = (h − v²)/u.
    pub norm_quotient: Poly<E>,
}

/// One composition (TypeScript's `CantorComposition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Composition<E> {
    /// The left operand.
    pub left: CantorPair<E>,
    /// The right operand.
    pub right: CantorPair<E>,
    /// gcd(u₁, u₂) with its Bézout identity.
    pub common: Bezout<E>,
    /// d = gcd(gcd(u₁, u₂), v₁ + v₂) with its Bézout identity.
    pub opposite: Bezout<E>,
    /// u₁/d.
    pub left_quotient: Poly<E>,
    /// u₂/d.
    pub right_quotient: Poly<E>,
    /// The semi-reduced result.
    pub result: CantorPair<E>,
}

/// One reduction step (TypeScript's `CantorReduction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reduction<E> {
    /// The pair reduced.
    pub input: CantorPair<E>,
    /// Its successor of lower degree.
    pub result: CantorPair<E>,
}

/// An addition: a composition and the reductions to degree at most the genus (TypeScript's `CantorAddition`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Addition<E> {
    /// The composition.
    pub composition: Composition<E>,
    /// The reductions, in order.
    pub reductions: Vec<Reduction<E>>,
    /// The reduced sum.
    pub result: CantorPair<E>,
}

/// One bit of a multiple: the doubling and, on a one bit, the addition of the base.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MultipleStep<E> {
    /// The doubling.
    pub double: Addition<E>,
    /// The addition of the base, on a one bit.
    pub add: Option<Addition<E>>,
}

/// A signed multiple (TypeScript's `CantorMultiple`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Multiple<E> {
    /// The pair multiplied.
    pub input: CantorPair<E>,
    /// The coefficient.
    pub coefficient: BigInt,
    /// The pair added at the one bits: the input, or (u, −v) for a negative coefficient.
    pub base: CantorPair<E>,
    /// One step per binary digit of |coefficient|, most significant first (none for the neutral input).
    pub steps: Vec<MultipleStep<E>>,
    /// The multiple.
    pub result: CantorPair<E>,
}

/// The shape of a formal function factor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactorKind {
    /// p(x).
    Polynomial,
    /// y − p(x).
    YMinusPolynomial,
}

/// A formal factor of a function, raised to an exponent (TypeScript's `CantorFunctionFactor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionFactor<E> {
    /// The shape.
    pub kind: FactorKind,
    /// The polynomial p.
    pub polynomial: Poly<E>,
    /// The exponent.
    pub exponent: BigInt,
}

fn coefficient<F: Field>(r: &PolyRing<F>, p: &Poly<F::E>, i: isize) -> F::E {
    if i < 0 {
        return r.base.zero();
    }
    p.coefficient(i as usize).cloned().unwrap_or_else(|| r.base.zero())
}

fn product_coefficient<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    index: isize,
) -> Res<F::E> {
    let mut value = r.base.zero();
    let (low, high) = ((index - b.degree()).max(0), index.min(a.degree()));
    for j in low..=high {
        ctx.tick(1)?;
        let term = r.base.mul(
            ctx,
            &a.coefficients()[j as usize],
            &b.coefficients()[(index - j) as usize],
        )?;
        value = r.base.add(ctx, &value, &term)?;
    }
    Ok(value)
}

/// The coefficient of x^index in h − v², without forming v².
fn norm_coefficient<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    v: &Poly<F::E>,
    index: isize,
) -> Res<F::E> {
    let square = product_coefficient(ctx, r, v, v, index)?;
    r.base.sub(ctx, &coefficient(r, h, index), &square)
}

fn monic_leading<F: Field>(r: &PolyRing<F>, p: &Poly<F::E>) -> bool {
    p.leading().is_some_and(|c| *c == r.base.one())
}

fn norm_degree<E>(h: &Poly<E>, v: &Poly<E>) -> isize {
    h.degree().max(2 * v.degree())
}

/// Checks h − v² = u·q coefficient by coefficient (TypeScript's `verifyCantorNormQuotient`); it also covers a leading
/// cancellation of even degree.
pub fn verify_norm_quotient<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    u: &Poly<F::E>,
    v: &Poly<F::E>,
    quotient: &Poly<F::E>,
) -> Res<()> {
    let (du, n) = (u.degree(), norm_degree(h, v));
    demand(
        du >= 0 && quotient.degree() <= n - du && monic_leading(r, u),
        Code::VerificationFailed,
        "monic norm quotient shape",
    )?;
    for i in 0..=n {
        ctx.tick(1)?;
        let left = norm_coefficient(ctx, r, h, v, i)?;
        let right = product_coefficient(ctx, r, u, quotient, i)?;
        demand(
            left == right,
            Code::VerificationFailed,
            "complete Mumford norm quotient",
        )?;
    }
    Ok(())
}

/// Checks a canonical pair (TypeScript's `verifyCantorPair`): u monic, deg v < deg u, the quotient's full degree and
/// the norm identity.
pub fn verify_pair<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, h: &Poly<F::E>, pair: &CantorPair<F::E>) -> Res<()> {
    let (du, dv, n) = (pair.u.degree(), pair.v.degree(), norm_degree(h, &pair.v));
    demand(
        du >= 0 && dv < du && monic_leading(r, &pair.u) && pair.norm_quotient.degree() == n - du,
        Code::VerificationFailed,
        "canonical Mumford coordinates/norm degree",
    )?;
    verify_norm_quotient(ctx, r, h, &pair.u, &pair.v, &pair.norm_quotient)
}

/// The norm quotient (h − v²)/u by monic division of the streamed numerator, only the quotient allocated
/// (TypeScript's `cantorNormQuotient`).
pub fn norm_quotient<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    u: &Poly<F::E>,
    v: &Poly<F::E>,
) -> Res<Poly<F::E>> {
    let du = u.degree();
    demand(
        du >= 0 && monic_leading(r, u),
        Code::InvalidInput,
        "monic norm quotient request",
    )?;
    let zero = r.base.zero();
    let mut n = norm_degree(h, v);
    while n >= 0 && norm_coefficient(ctx, r, h, v, n)? == zero {
        ctx.tick(1)?;
        n -= 1;
    }
    if n < 0 {
        let result = r.zero();
        verify_norm_quotient(ctx, r, h, u, v, &result)?;
        return Ok(result);
    }
    let dq = n - du;
    demand(dq >= 0, Code::InvalidInput, "Mumford divisor exceeds norm degree")?;
    ctx.allocate(dq as u64 + 1)?;
    let mut q = vec![zero; dq as usize + 1];
    for k in (du..=n).rev() {
        let mut value = norm_coefficient(ctx, r, h, v, k)?;
        for j in (k - dq).max(0)..du {
            ctx.tick(1)?;
            let term = r.base.mul(ctx, &u.coefficients()[j as usize], &q[(k - j) as usize])?;
            value = r.base.sub(ctx, &value, &term)?;
        }
        q[(k - du) as usize] = value;
    }
    let result = r.make(ctx, q)?;
    verify_norm_quotient(ctx, r, h, u, v, &result)?;
    Ok(result)
}

/// A checked pair from u and v (TypeScript's `constructCantorPair`).
pub fn construct_pair<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    u: Poly<F::E>,
    v: Poly<F::E>,
) -> Res<CantorPair<F::E>> {
    demand(v.degree() < u.degree(), Code::InvalidInput, "canonical Mumford request")?;
    let norm_quotient = norm_quotient(ctx, r, h, &u, &v)?;
    ctx.allocate(3)?;
    let pair = CantorPair { u, v, norm_quotient };
    verify_pair(ctx, r, h, &pair)?;
    Ok(pair)
}

/// The neutral pair (1, 0, h).
pub fn neutral<F: Field>(r: &PolyRing<F>, h: &Poly<F::E>) -> CantorPair<F::E> {
    CantorPair {
        u: r.one(),
        v: r.zero(),
        norm_quotient: h.clone(),
    }
}

pub(crate) fn remainder<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Poly<F::E>> {
    Ok(divide(ctx, r, a, b)?.remainder)
}

/// a·b modulo the monic u (TypeScript's Horner `multiplyModulo`; the remainder is unique, so any exact route gives it).
fn multiply_modulo<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    u: &Poly<F::E>,
) -> Res<Poly<F::E>> {
    demand(u.degree() >= 0, Code::InvalidInput, "nonzero Mumford modulus")?;
    if u.degree() == 0 {
        return Ok(r.zero());
    }
    let reduced = remainder(ctx, r, b, u)?;
    let product = r.mul(ctx, a, &reduced)?;
    remainder(ctx, r, &product, u)
}

/// v of a composition from its two Bézout identities and q₂ (TypeScript's `cantorCompositionValue`):
/// v ≡ v₂ + (u₂/d)·(s₂t₁(v₁ − v₂) + t₂q₂) modulo u.
pub fn composition_value<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, proof: &Composition<F::E>) -> Res<Poly<F::E>> {
    let u = &proof.result.u;
    let s2 = multiply_modulo(ctx, r, &proof.opposite.s, &proof.common.t, u)?;
    let difference = r.sub(ctx, &proof.left.v, &proof.right.v)?;
    let first = multiply_modulo(ctx, r, &s2, &difference, u)?;
    let second = multiply_modulo(ctx, r, &proof.opposite.t, &proof.right.norm_quotient, u)?;
    let correction = r.add(ctx, &first, &second)?;
    let base = remainder(ctx, r, &proof.right.v, u)?;
    let shift = multiply_modulo(ctx, r, &proof.right_quotient, &correction, u)?;
    let sum = r.add(ctx, &base, &shift)?;
    remainder(ctx, r, &sum, u)
}

fn reduced_operands<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
) -> Res<bool> {
    verify_pair(ctx, r, h, left)?;
    verify_pair(ctx, r, h, right)?;
    Ok(left.u.degree() <= genus as isize && right.u.degree() <= genus as isize)
}

/// Checks a composition (TypeScript's `verifyCantorComposition`): both identities, the cancellation quotients and v.
pub fn verify_composition<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
    proof: &Composition<F::E>,
) -> Res<()> {
    let reduced = reduced_operands(ctx, r, h, genus, left, right)?;
    demand(
        reduced && *left == proof.left && *right == proof.right,
        Code::VerificationFailed,
        "reduced Cantor composition operands",
    )?;
    let cancelled = check_identities(ctx, r, left, right, proof)?;
    demand(
        cancelled,
        Code::VerificationFailed,
        "complete Cantor cancellation quotients",
    )?;
    verify_pair(ctx, r, h, &proof.result)?;
    let v = composition_value(ctx, r, proof)?;
    demand(
        v == proof.result.v,
        Code::VerificationFailed,
        "Cantor coefficient/ideal-product congruence",
    )
}

/// The two Bézout identities of a composition, and whether its cancellation quotients hold (shared with the balanced
/// arithmetic, which words its own failure).
pub(crate) fn check_identities<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
    proof: &Composition<F::E>,
) -> Res<bool> {
    verify_bezout(ctx, r, &left.u, &right.u, &proof.common)?;
    let sum = r.add(ctx, &left.v, &right.v)?;
    verify_bezout(ctx, r, &proof.common.gcd, &sum, &proof.opposite)?;
    let d = &proof.opposite.gcd;
    let cancelled = r.mul(ctx, d, &proof.left_quotient)? == left.u
        && r.mul(ctx, d, &proof.right_quotient)? == right.u
        && r.mul(ctx, &proof.left_quotient, &proof.right_quotient)? == proof.result.u;
    Ok(cancelled)
}

/// The composition's identities and quotients, with a placeholder result whose u is final (shared with the balanced
/// arithmetic, which makes its own pair).
pub(crate) fn composition_parts<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
) -> Res<Composition<F::E>> {
    let common = extended_gcd(ctx, r, &left.u, &right.u)?;
    verify_bezout(ctx, r, &left.u, &right.u, &common)?;
    let sum = r.add(ctx, &left.v, &right.v)?;
    let opposite = extended_gcd(ctx, r, &common.gcd, &sum)?;
    verify_bezout(ctx, r, &common.gcd, &sum, &opposite)?;
    let left_quotient = exact_divide(ctx, r, &left.u, &opposite.gcd)?;
    let right_quotient = exact_divide(ctx, r, &right.u, &opposite.gcd)?;
    let u = r.mul(ctx, &left_quotient, &right_quotient)?;
    Ok(Composition {
        left: left.clone(),
        right: right.clone(),
        common,
        opposite,
        left_quotient,
        right_quotient,
        result: CantorPair {
            u,
            v: r.zero(),
            norm_quotient: r.zero(),
        },
    })
}

/// Cantor's composition of two reduced pairs (TypeScript's `composeCantorPairs`).
pub fn compose<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
) -> Res<Composition<F::E>> {
    let reduced = reduced_operands(ctx, r, h, genus, left, right)?;
    demand(reduced, Code::InvalidInput, "reduced composition request")?;
    let mut proof = composition_parts(ctx, r, left, right)?;
    let v = composition_value(ctx, r, &proof)?;
    let u = core::mem::replace(&mut proof.result.u, r.zero());
    proof.result = construct_pair(ctx, r, h, u, v)?;
    ctx.allocate(7)?;
    verify_composition(ctx, r, h, genus, left, right, &proof)?;
    Ok(proof)
}

fn monic_quotient<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, q: &Poly<F::E>) -> Res<Poly<F::E>> {
    let inverse = r.base.inverse(ctx, &r.leading(q)?)?;
    r.scale(ctx, q, &inverse)
}

/// Checks a reduction step (TypeScript's `verifyCantorReduction`).
pub fn verify_reduction<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    input: &CantorPair<F::E>,
    proof: &Reduction<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, h, input)?;
    verify_pair(ctx, r, h, &proof.result)?;
    let monic = monic_quotient(ctx, r, &input.norm_quotient)?;
    let minus = r.neg(ctx, &input.v)?;
    let v = remainder(ctx, r, &minus, &monic)?;
    demand(
        *input == proof.input
            && input.u.degree() > genus as isize
            && proof.result.u.degree() < input.u.degree()
            && monic == proof.result.u
            && v == proof.result.v,
        Code::VerificationFailed,
        "complete strictly decreasing Cantor reduction",
    )
}

/// One classical reduction step (TypeScript's `reduceCantorPair`).
pub fn reduce<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    input: &CantorPair<F::E>,
) -> Res<Reduction<F::E>> {
    verify_pair(ctx, r, h, input)?;
    demand(
        input.u.degree() > genus as isize,
        Code::InvalidInput,
        "Cantor reduction degree",
    )?;
    let u = monic_quotient(ctx, r, &input.norm_quotient)?;
    let minus = r.neg(ctx, &input.v)?;
    let v = remainder(ctx, r, &minus, &u)?;
    let result = construct_pair(ctx, r, h, u, v)?;
    ctx.allocate(2)?;
    let proof = Reduction {
        input: input.clone(),
        result,
    };
    verify_reduction(ctx, r, h, genus, input, &proof)?;
    Ok(proof)
}

/// Checks an addition (TypeScript's `verifyCantorAddition`).
pub fn verify_addition<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
    proof: &Addition<F::E>,
) -> Res<()> {
    verify_composition(ctx, r, h, genus, left, right, &proof.composition)?;
    let mut previous = &proof.composition.result;
    for step in &proof.reductions {
        ctx.tick(1)?;
        verify_reduction(ctx, r, h, genus, previous, step)?;
        previous = &step.result;
    }
    demand(
        previous.u.degree() <= genus as isize && *previous == proof.result,
        Code::VerificationFailed,
        "complete Cantor reduction coverage",
    )
}

/// The reduced sum: composition, then reductions while the degree exceeds the genus (TypeScript's `addCantorPairs`).
pub fn add<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    left: &CantorPair<F::E>,
    right: &CantorPair<F::E>,
) -> Res<Addition<F::E>> {
    let composition = compose(ctx, r, h, genus, left, right)?;
    let mut reductions = Vec::new();
    let mut result = composition.result.clone();
    while result.u.degree() > genus as isize {
        ctx.tick(1)?;
        let step = reduce(ctx, r, h, genus, &result)?;
        ctx.allocate(1)?;
        result = step.result.clone();
        reductions.push(step);
    }
    ctx.allocate(3)?;
    let proof = Addition {
        composition,
        reductions,
        result,
    };
    verify_addition(ctx, r, h, genus, left, right, &proof)?;
    Ok(proof)
}

/// The binary digits of |coefficient|, most significant first.
pub(crate) fn binary_digits(ctx: &mut Ctx, coefficient: &BigInt) -> Res<Vec<bool>> {
    let n = coefficient.abs();
    let length = n.bit_len();
    ctx.allocate(length)?;
    Ok((0..length).rev().map(|i| n.shr_floor(i).is_odd()).collect())
}

fn signed_base<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    input: &CantorPair<F::E>,
    coefficient: &BigInt,
) -> Res<CantorPair<F::E>> {
    if !coefficient.is_negative() {
        return Ok(input.clone());
    }
    Ok(CantorPair {
        u: input.u.clone(),
        v: r.neg(ctx, &input.v)?,
        norm_quotient: input.norm_quotient.clone(),
    })
}

/// Checks a signed multiple (TypeScript's `verifyCantorMultiple`).
pub fn verify_multiple<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    input: &CantorPair<F::E>,
    coefficient: &BigInt,
    proof: &Multiple<F::E>,
) -> Res<()> {
    verify_pair(ctx, r, h, input)?;
    ctx.allocate(3)?;
    let base = signed_base(ctx, r, input, coefficient)?;
    demand(
        input.u.degree() <= genus as isize
            && proof.coefficient == *coefficient
            && proof.input == *input
            && proof.base == base,
        Code::VerificationFailed,
        "signed Cantor multiplication request",
    )?;
    let bits = if input.u.degree() == 0 {
        Vec::new()
    } else {
        binary_digits(ctx, coefficient)?
    };
    demand(
        proof.steps.len() == bits.len(),
        Code::VerificationFailed,
        "complete Cantor binary coverage",
    )?;
    ctx.allocate(3)?;
    let mut previous = neutral(r, h);
    for (bit, step) in bits.iter().zip(&proof.steps) {
        verify_addition(ctx, r, h, genus, &previous, &previous, &step.double)?;
        previous = step.double.result.clone();
        match (bit, &step.add) {
            (true, Some(add)) => {
                verify_addition(ctx, r, h, genus, &previous, &proof.base, add)?;
                previous = add.result.clone();
            }
            (true, None) => return demand(false, Code::VerificationFailed, "missing Cantor add bit"),
            (false, Some(_)) => return demand(false, Code::VerificationFailed, "extra Cantor add bit"),
            (false, None) => {}
        }
    }
    demand(
        previous == proof.result,
        Code::VerificationFailed,
        "Cantor multiple exact result",
    )
}

/// The signed multiple by binary doubling and adding (TypeScript's `multiplyCantorPair`).
pub fn multiply<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    h: &Poly<F::E>,
    genus: usize,
    input: &CantorPair<F::E>,
    coefficient: &BigInt,
) -> Res<Multiple<F::E>> {
    verify_pair(ctx, r, h, input)?;
    demand(
        input.u.degree() <= genus as isize,
        Code::InvalidInput,
        "reduced Cantor multiplication request",
    )?;
    ctx.allocate(3)?;
    let base = signed_base(ctx, r, input, coefficient)?;
    ctx.allocate(3)?;
    let mut result = neutral(r, h);
    let bits = if input.u.degree() == 0 {
        Vec::new()
    } else {
        binary_digits(ctx, coefficient)?
    };
    let mut steps = Vec::with_capacity(bits.len());
    for bit in bits {
        let double = add(ctx, r, h, genus, &result, &result)?;
        result = double.result.clone();
        let add = if bit {
            let sum = add(ctx, r, h, genus, &result, &base)?;
            result = sum.result.clone();
            Some(sum)
        } else {
            None
        };
        ctx.allocate(3)?;
        steps.push(MultipleStep { double, add });
    }
    ctx.allocate(5)?;
    let proof = Multiple {
        input: input.clone(),
        coefficient: coefficient.clone(),
        base,
        steps,
        result,
    };
    verify_multiple(ctx, r, h, genus, input, coefficient, &proof)?;
    Ok(proof)
}

fn factor<E: Clone>(kind: FactorKind, polynomial: &Poly<E>, exponent: i64) -> FunctionFactor<E> {
    FunctionFactor {
        kind,
        polynomial: polynomial.clone(),
        exponent: BigInt::from(exponent),
    }
}

/// The formal product of an addition's functions: d, then (y − v)·u′⁻¹ per reduction (TypeScript's
/// `cantorAdditionFunctions`).
pub fn addition_functions<E: Clone>(ctx: &mut Ctx, proof: &Addition<E>) -> Res<Vec<FunctionFactor<E>>> {
    ctx.allocate(3 * (1 + 2 * proof.reductions.len() as u64))?;
    let mut factors = vec![factor(FactorKind::Polynomial, &proof.composition.opposite.gcd, 1)];
    for step in &proof.reductions {
        factors.push(factor(FactorKind::YMinusPolynomial, &step.input.v, 1));
        factors.push(factor(FactorKind::Polynomial, &step.result.u, -1));
    }
    Ok(factors)
}

pub(crate) fn double_exponents<E: Clone>(ctx: &mut Ctx, factors: &mut [FunctionFactor<E>]) -> Res<()> {
    ctx.allocate(3 * factors.len() as u64)?;
    let two = BigInt::from(2);
    for f in factors {
        f.exponent = imul(ctx, &two, &f.exponent)?;
    }
    Ok(())
}

/// The formal product of a multiple's functions (TypeScript's `cantorMultipleFunctions`): at each bit the earlier
/// exponents double, the doubling's and the addition's functions follow, and a negative multiple ends with u^c.
pub fn multiple_functions<E: Clone>(ctx: &mut Ctx, proof: &Multiple<E>) -> Res<Vec<FunctionFactor<E>>> {
    let mut factors: Vec<FunctionFactor<E>> = Vec::new();
    for step in &proof.steps {
        double_exponents(ctx, &mut factors)?;
        let twice = addition_functions(ctx, &step.double)?;
        ctx.allocate(twice.len() as u64)?;
        factors.extend(twice);
        if let Some(add) = &step.add {
            let more = addition_functions(ctx, add)?;
            ctx.allocate(more.len() as u64)?;
            factors.extend(more);
        }
    }
    if proof.coefficient.is_negative() {
        ctx.allocate(3)?;
        factors.push(FunctionFactor {
            kind: FactorKind::Polynomial,
            polynomial: proof.input.u.clone(),
            exponent: proof.coefficient.clone(),
        });
    }
    Ok(factors)
}
