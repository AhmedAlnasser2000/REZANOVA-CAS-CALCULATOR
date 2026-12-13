// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L9 (PORT4 G3): divisors on a reduced curve, valuations and principal divisors (port of `core/reduced-divisor.ts`).
//!
//! A divisor is a list of (place, coefficient), equal places merged in first-occurrence order and zero
//! coefficients dropped, as TypeScript merges them. A valuation at a place: the value's coordinates in the place's
//! order, made integral by their common denominator d; the integral part's norm N (the determinant of its
//! multiplication matrix) bounds the order; then the largest k with the integral part in P^k, so
//! v_P = k − e·ord_p(d). A principal divisor takes every place over the primes of N and d, and every place at
//! infinity.

use alloc::rc::Rc;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_matrix::{Inversion, determinant, invert, transpose};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::fq::FqE;
use crate::fq_factor::{FqFactorization, factor_fq};
use crate::fq_lattice::denominators;
use crate::fq_poly::positive_bezout;
use crate::integer::{iadd, imul, isub};
use crate::poly::{Bezout, Poly, PolyRing, divide};
use crate::reduced_curve::{
    CurveValue, CurveView, ideal_contains, multiply_ideals, order_coordinates, unit_ideal, unit_vector, vector_product,
};
use crate::reduced_place::{Place, decompose_places, equal_places};

/// One (place, coefficient) of a divisor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DivisorEntry {
    /// The place.
    pub place: Rc<Place>,
    /// Its coefficient.
    pub coefficient: BigInt,
}

/// A divisor (TypeScript's `ReducedDivisor`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Divisor {
    /// The request, as given.
    pub input: Vec<DivisorEntry>,
    /// Equal places merged, zero coefficients dropped.
    pub entries: Vec<DivisorEntry>,
    /// Σ coefficient · degree.
    pub degree: BigInt,
}

/// The divisor of a request (TypeScript's `constructReducedDivisor`).
pub fn construct_divisor(ctx: &mut Ctx, curve: &CurveView, input: &[DivisorEntry]) -> Res<Divisor> {
    ctx.allocate(2 * input.len() as u64 + 4)?;
    let mut entries: Vec<DivisorEntry> = Vec::new();
    for e in input {
        let mut found = None;
        for (i, v) in entries.iter().enumerate() {
            if equal_places(ctx, curve, &v.place, &e.place)? {
                found = Some(i);
                break;
            }
        }
        match found {
            None => entries.push(e.clone()),
            Some(i) => entries[i].coefficient = iadd(ctx, &entries[i].coefficient, &e.coefficient)?,
        }
    }
    let entries: Vec<DivisorEntry> = entries.into_iter().filter(|e| !e.coefficient.is_zero()).collect();
    let mut degree = BigInt::ZERO;
    for e in &entries {
        let t = imul(ctx, &e.coefficient, &BigInt::from(e.place.degree))?;
        degree = iadd(ctx, &degree, &t)?;
    }
    Ok(Divisor {
        input: input.to_vec(),
        entries,
        degree,
    })
}

/// Checks that a divisor is its request's construction, entry by entry in order (TypeScript's
/// `verifyReducedDivisor` on the divisor's own request).
pub fn verify_divisor(ctx: &mut Ctx, curve: &CurveView, proof: &Divisor) -> Res<()> {
    let expected = construct_divisor(ctx, curve, &proof.input)?;
    let mut same = expected.degree == proof.degree && expected.entries.len() == proof.entries.len();
    if same {
        for (e, v) in expected.entries.iter().zip(&proof.entries) {
            if e.coefficient != v.coefficient || !equal_places(ctx, curve, &e.place, &v.place)? {
                same = false;
                break;
            }
        }
    }
    demand(same, Code::VerificationFailed, "complete ordered reduced divisor")
}

/// a + b (TypeScript's `addReducedDivisors`).
pub fn add_divisors(ctx: &mut Ctx, curve: &CurveView, a: &Divisor, b: &Divisor) -> Res<Divisor> {
    let mut input = a.entries.clone();
    input.extend(b.entries.iter().cloned());
    construct_divisor(ctx, curve, &input)
}

/// scale · a (TypeScript's `scaleReducedDivisor`).
pub fn scale_divisor(ctx: &mut Ctx, curve: &CurveView, a: &Divisor, scale: &BigInt) -> Res<Divisor> {
    let mut input = Vec::with_capacity(a.entries.len());
    for e in &a.entries {
        input.push(DivisorEntry {
            place: e.place.clone(),
            coefficient: imul(ctx, scale, &e.coefficient)?,
        });
    }
    construct_divisor(ctx, curve, &input)
}

/// Whether two divisors are equal (TypeScript's `equalReducedDivisors`).
pub fn equal_divisors(ctx: &mut Ctx, curve: &CurveView, a: &Divisor, b: &Divisor) -> Res<bool> {
    if a.degree != b.degree || a.entries.len() != b.entries.len() {
        return Ok(false);
    }
    for e in &a.entries {
        let mut found = false;
        for v in &b.entries {
            if e.coefficient == v.coefficient && equal_places(ctx, curve, &e.place, &v.place)? {
                found = true;
                break;
            }
        }
        if !found {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The order of a nonzero polynomial at a prime with its quotients (TypeScript's `ReducedPolynomialOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialOrder {
    /// input / prime^k for k = 1, 2, ….
    pub quotients: Vec<Poly<FqE>>,
    /// The last quotient, coprime to the prime.
    pub last: Poly<FqE>,
    /// gcd(last, prime) = 1.
    pub coprime: Bezout<FqE>,
}

/// TypeScript's `reducedPolynomialOrder`, checked.
pub fn polynomial_order(
    ctx: &mut Ctx,
    r: &PolyRing<crate::fq::Fq>,
    input: &Poly<FqE>,
    prime: &Poly<FqE>,
) -> Res<PolynomialOrder> {
    demand(!input.is_zero(), Code::InvalidInput, "finite order of zero")?;
    let mut quotients = Vec::new();
    let mut last = input.clone();
    loop {
        let d = divide(ctx, r, &last, prime)?;
        if !d.remainder.is_zero() {
            break;
        }
        ctx.allocate(1)?;
        quotients.push(d.quotient.clone());
        last = d.quotient;
    }
    let coprime = positive_bezout(ctx, r, &last, prime)?;
    let proof = PolynomialOrder {
        quotients,
        last,
        coprime,
    };
    verify_polynomial_order(ctx, r, input, prime, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyReducedPolynomialOrder`.
pub fn verify_polynomial_order(
    ctx: &mut Ctx,
    r: &PolyRing<crate::fq::Fq>,
    input: &Poly<FqE>,
    prime: &Poly<FqE>,
    proof: &PolynomialOrder,
) -> Res<()> {
    demand(
        !input.is_zero() && prime.degree() > 0,
        Code::VerificationFailed,
        "finite polynomial order request",
    )?;
    let mut current = input.clone();
    for q in &proof.quotients {
        let t = r.mul(ctx, q, prime)?;
        demand(
            !q.is_zero() && q.degree() < current.degree() && t == current,
            Code::VerificationFailed,
            "finite valuation division coverage",
        )?;
        current = q.clone();
    }
    demand(
        current == proof.last,
        Code::VerificationFailed,
        "finite valuation final",
    )?;
    crate::fq_poly::verify_positive_bezout(ctx, r, &current, prime, &proof.coprime)?;
    demand(
        proof.coprime.gcd == r.one(),
        Code::VerificationFailed,
        "finite valuation coprime termination",
    )
}

/// A valuation with its parts (TypeScript's `ReducedValuation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Valuation {
    /// k: the integral part lies in P^k and not in P^{k+1}.
    pub integral_order: BigInt,
    /// v_P(value).
    pub value: BigInt,
}

fn norm_of(
    ctx: &mut Ctx,
    curve: &CurveView,
    infinity: bool,
    integral: &[crate::fq_lattice::FqFraction],
) -> Res<Poly<FqE>> {
    let order = curve.order(infinity);
    let n = curve.algebra.dimension;
    let mut columns = Vec::with_capacity(n);
    for j in 0..n {
        let unit = unit_vector(order, j);
        columns.push(vector_product(ctx, order, integral, &unit)?);
    }
    let matrix = transpose(ctx, &columns, n)?;
    let Inversion::Inverse { first, .. } = invert(ctx, &order.field, &matrix)? else {
        return fail(Code::VerificationFailed, "finite nonzero norm");
    };
    let det = determinant(ctx, &order.field, n, &first)?;
    demand(
        det.denominator().degree() == 0,
        Code::VerificationFailed,
        "finite integral norm",
    )?;
    Ok(det.numerator().clone())
}

fn integral_part(
    ctx: &mut Ctx,
    curve: &CurveView,
    infinity: bool,
    input: &CurveValue,
) -> Res<(Vec<crate::fq_lattice::FqFraction>, Poly<FqE>)> {
    let order = curve.order(infinity);
    let f = &order.field;
    let coordinates = order_coordinates(ctx, order, input)?;
    let dens: Vec<Poly<FqE>> = coordinates.iter().map(|v| v.denominator().clone()).collect();
    let common = denominators(ctx, f, &dens)?.common;
    let scale = f.make(ctx, &common, &f.ring.one())?;
    let mut integral = Vec::with_capacity(coordinates.len());
    for v in &coordinates {
        integral.push(f.mul(ctx, v, &scale)?);
    }
    Ok((integral, common))
}

/// v_P(input) (TypeScript's `reducedValuation`).
pub fn valuation(ctx: &mut Ctx, curve: &CurveView, place: &Place, input: &CurveValue) -> Res<Valuation> {
    demand(
        !curve.algebra.is_zero(input),
        Code::InvalidInput,
        "finite valuation of zero",
    )?;
    let order = curve.order(place.infinity);
    let r = &order.field.ring;
    let (integral, common) = integral_part(ctx, curve, place.infinity, input)?;
    let norm = norm_of(ctx, curve, place.infinity, &integral)?;
    let norm_order = polynomial_order(ctx, r, &norm, &place.prime)?;
    let denominator_order = polynomial_order(ctx, r, &common, &place.prime)?;
    let mut power = unit_ideal(ctx, &curve.algebra, order)?;
    let mut k = 0u64;
    loop {
        power = multiply_ideals(ctx, &curve.algebra, order, &power, &place.ideal)?;
        ctx.allocate(1)?;
        if !ideal_contains(ctx, order, &power.lattice, &integral)? {
            break;
        }
        k += 1;
        demand(
            k * place.residue_degree <= norm_order.quotients.len() as u64,
            Code::VerificationFailed,
            "finite valuation norm bound",
        )?;
    }
    let shift = BigInt::from(place.ramification * denominator_order.quotients.len() as u64);
    let integral_order = BigInt::from(k);
    let value = isub(ctx, &integral_order, &shift)?;
    Ok(Valuation { integral_order, value })
}

/// The divisor of a nonzero value (TypeScript's `principalReducedDivisor`): every place over the primes of its
/// norm and of its denominator, then every place at infinity, each with its valuation.
pub fn principal_divisor(ctx: &mut Ctx, curve: &CurveView, input: &CurveValue) -> Res<Divisor> {
    demand(
        !curve.algebra.is_zero(input),
        Code::InvalidInput,
        "finite principal zero",
    )?;
    let r = curve.finite.field.ring.clone();
    let (integral, common) = integral_part(ctx, curve, false, input)?;
    let norm = norm_of(ctx, curve, false, &integral)?;
    let denominator_factors = factor_fq(ctx, &r, &common)?;
    let norm_factors = factor_fq(ctx, &r, &norm)?;
    let mut support: Vec<Poly<FqE>> = Vec::new();
    for factors in [&denominator_factors, &norm_factors] {
        let FqFactorization::Factors { factors, .. } = factors else {
            return fail(Code::VerificationFailed, "finite nonzero support factors");
        };
        for f in factors {
            if !support.contains(&f.polynomial) {
                support.push(f.polynomial.clone());
            }
        }
    }
    let mut places = Vec::new();
    for p in &support {
        places.extend(decompose_places(ctx, curve, p, false)?.places);
    }
    let u = curve.infinity.field.ring.x(ctx)?;
    places.extend(decompose_places(ctx, curve, &u, true)?.places);
    let mut entries = Vec::with_capacity(places.len());
    for place in places {
        let v = valuation(ctx, curve, &place, input)?;
        entries.push(DivisorEntry {
            place: Rc::new(place),
            coefficient: v.value,
        });
    }
    let divisor = construct_divisor(ctx, curve, &entries)?;
    demand(
        divisor.degree.is_zero(),
        Code::VerificationFailed,
        "finite principal degree zero",
    )?;
    Ok(divisor)
}

#[cfg(test)]
mod tests;
