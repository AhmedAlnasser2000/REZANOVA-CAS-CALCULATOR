// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (PORT4 G7): the class order of c·(∞⁺ − ∞⁻) on a reduced split hyperelliptic curve through the Pell
//! equation (port of `core/reduced-infinity-pell-order.ts`).
//!
//! On y′² = h with h monic of degree 2g + 2, a unit p + q·y′ of the coordinate ring with p² − h·q² a nonzero constant
//! has divisor d·(∞⁻ − ∞⁺) up to sign, d = deg p; the least such unit (the first constant-norm convergent of √h,
//! [`crate::pell`]) gives the order d of ∞⁺ − ∞⁻, and c·(∞⁺ − ∞⁻) has order d/gcd(d, c). Over F_q the class has
//! finite order at most #J ≤ (⌈√q⌉ + 1)^{2g}, so the unit exists below that bound. The two infinite places are told
//! apart by the residue of y′/x^{g+1} (1 at ∞⁺, −1 at ∞⁻), and each prime ℓ of the order is excluded by
//! c·(order/ℓ) ≢ 0 modulo d. The verifier repeats no search.

#[cfg(test)]
mod tests;

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::fq::FqE;
use crate::fq_hyper::{solve_finite_pell, verify_finite_pell};
use crate::integer::{igcd, imul, iquot, irem};
use crate::pell::{self, Kind};
use crate::poly::Poly;
use crate::reduced_class::{
    JacobianBound, factor_positive_integer, jacobian_bound, verify_integer_factors, verify_jacobian_bound,
};
use crate::reduced_curve::{CurveValue, CurveView};
use crate::reduced_divisor::{Divisor, verify_divisor};
use crate::reduced_hyper::{Presentation, Shape, presentation};
use crate::reduced_model::CurveModel;
use crate::reduced_place::{Place, equal_places, evaluate_integral, verify_place};

/// A two-infinity class order (TypeScript's `ReducedInfinityPellOrder`).
#[derive(Clone, Debug)]
pub struct InfinityPellOrder {
    /// The divisor c·∞⁺ − c·∞⁻.
    pub divisor: Divisor,
    /// y′² = h.
    pub presentation: Presentation,
    /// g + 1.
    pub half_degree: usize,
    /// ∞⁺.
    pub positive: Place,
    /// ∞⁻.
    pub negative: Place,
    /// y′/x^{g+1}.
    pub scaled_y: CurveValue,
    /// Its residue at ∞⁺ (1).
    pub positive_residue: FqE,
    /// Its residue at ∞⁻ (−1).
    pub negative_residue: FqE,
    /// c, the coefficient of ∞⁺.
    pub coefficient: BigInt,
    /// The Hasse–Weil bound, the Pell search's degree bound.
    pub bound: JacobianBound,
    /// The least unit.
    pub pell: pell::Decision<FqE>,
    /// p + q·y′.
    pub argument: CurveValue,
    /// d/gcd(d, c).
    pub order: BigInt,
    /// The order's factorization.
    pub factors: Vec<(BigInt, BigInt)>,
    /// For each prime ℓ: (ℓ, order/ℓ, c·(order/ℓ) mod d), the remainder nonzero.
    pub exclusions: Vec<(BigInt, BigInt, BigInt)>,
    /// −c·order/d: (p + q·y′)^exponent has divisor order · divisor.
    pub exponent: BigInt,
}

struct Split {
    presentation: Presentation,
    half_degree: usize,
    scaled_y: CurveValue,
}

fn split(ctx: &mut Ctx, model: &CurveModel) -> Res<Split> {
    let a = &model.view.algebra;
    let p = presentation(ctx, model, Shape::Pell)?;
    let f = &a.scalar;
    let half_degree = (p.polynomial.degree() / 2) as usize;
    let power = f.ring.monomial(ctx, f.ring.base.one(), half_degree)?;
    let one = f.ring.one();
    let scale = f.make(ctx, &one, &power)?;
    let mut scaled = Vec::with_capacity(p.y.len());
    for v in &p.y {
        scaled.push(f.mul(ctx, v, &scale)?);
    }
    let scaled_y = a.make(ctx, scaled)?;
    Ok(Split {
        presentation: p,
        half_degree,
        scaled_y,
    })
}

fn infinite_place(ctx: &mut Ctx, curve: &CurveView, place: &Place) -> Res<()> {
    verify_place(ctx, curve, place)?;
    let x = curve.infinity.field.ring.x(ctx)?;
    demand(
        place.infinity && place.ramification == 1 && place.residue_degree == 1 && place.degree == 1 && place.prime == x,
        Code::VerificationFailed,
        "split complete reduced infinity place",
    )
}

fn unit_parts(proof: &pell::Decision<FqE>) -> Option<(&Poly<FqE>, &Poly<FqE>, &BigInt)> {
    match (&proof.kind, &proof.numerator, &proof.denominator, &proof.least_degree) {
        (Kind::Unit, Some(p), Some(q), Some(d)) => Some((p, q, d)),
        _ => None,
    }
}

fn argument(ctx: &mut Ctx, model: &CurveModel, y: &CurveValue, p: &Poly<FqE>, q: &Poly<FqE>) -> Res<CurveValue> {
    let a = &model.view.algebra;
    let one = a.scalar.ring.one();
    let pf = a.scalar.make(ctx, p, &one)?;
    let qf = a.scalar.make(ctx, q, &one)?;
    let pv = a.from_scalar(ctx, pf)?;
    let qv = a.from_scalar(ctx, qf)?;
    let qy = a.mul(ctx, &qv, y)?;
    a.add(ctx, &pv, &qy)
}

/// The order of c·(∞⁺ − ∞⁻) (TypeScript's `decideReducedInfinityPellOrderWithin`).
pub fn infinity_pell_order(ctx: &mut Ctx, model: &CurveModel, divisor: &Divisor) -> Res<InfinityPellOrder> {
    let curve = &model.view;
    demand(
        divisor.degree.is_zero() && divisor.entries.len() == 2 && divisor.entries.iter().all(|e| e.place.infinity),
        Code::InvalidInput,
        "finite two-infinity divisor request",
    )?;
    let s = split(ctx, model)?;
    let (mut positive, mut negative) = (None, None);
    for e in &divisor.entries {
        let residue = evaluate_integral(ctx, curve, &e.place, &s.scaled_y)?;
        let field = &e.place.residue;
        let minus = field.neg(ctx, &field.one())?;
        if residue == field.one() {
            positive = Some(e);
        } else if residue == minus {
            negative = Some(e);
        }
    }
    let (Some(positive), Some(negative)) = (positive, negative) else {
        return fail(Code::VerificationFailed, "complete finite infinity class signs");
    };
    demand(
        positive.coefficient == -negative.coefficient.clone(),
        Code::VerificationFailed,
        "complete finite infinity class signs",
    )?;
    let a = &curve.algebra;
    let bound = jacobian_bound(ctx, a.constants.size(), curve.genus)?;
    let r = &a.scalar.ring;
    let decision = solve_finite_pell(ctx, r, &s.presentation.polynomial, &bound.upper)?;
    let Some((p, q, least)) = unit_parts(&decision) else {
        return fail(
            Code::VerificationFailed,
            "finite complete Jacobian-bound unit existence",
        );
    };
    let argument = argument(ctx, model, &s.presentation.y, p, q)?;
    let coefficient = positive.coefficient.clone();
    let gcd = igcd(ctx, least, &coefficient)?;
    let order = iquot(ctx, least, &gcd)?;
    let factors = factor_positive_integer(ctx, &order)?;
    let mut exclusions = Vec::with_capacity(factors.len());
    for (prime, _) in &factors {
        let quotient = iquot(ctx, &order, prime)?;
        let product = imul(ctx, &coefficient, &quotient)?;
        let remainder = irem(ctx, &product, least)?;
        exclusions.push((prime.clone(), quotient, remainder));
    }
    let product = imul(ctx, &-coefficient.clone(), &order)?;
    let exponent = iquot(ctx, &product, least)?;
    let positive_residue = evaluate_integral(ctx, curve, &positive.place, &s.scaled_y)?;
    let negative_residue = evaluate_integral(ctx, curve, &negative.place, &s.scaled_y)?;
    ctx.allocate(18 + 3 * factors.len() as u64)?;
    let proof = InfinityPellOrder {
        divisor: divisor.clone(),
        presentation: s.presentation,
        half_degree: s.half_degree,
        positive: (*positive.place).clone(),
        negative: (*negative.place).clone(),
        scaled_y: s.scaled_y,
        positive_residue,
        negative_residue,
        coefficient,
        bound,
        pell: decision,
        argument,
        order,
        factors,
        exclusions,
        exponent,
    };
    verify_infinity_pell_order(ctx, model, divisor, &proof)?;
    Ok(proof)
}

/// Checks a two-infinity class order without searches (TypeScript's `verifyReducedInfinityPellOrderWithin`).
pub fn verify_infinity_pell_order(
    ctx: &mut Ctx,
    model: &CurveModel,
    divisor: &Divisor,
    proof: &InfinityPellOrder,
) -> Res<()> {
    let curve = &model.view;
    verify_divisor(ctx, curve, divisor)?;
    let s = split(ctx, model)?;
    demand(
        proof.divisor == *divisor
            && divisor.degree.is_zero()
            && divisor.entries.len() == 2
            && proof.presentation == s.presentation
            && proof.half_degree == s.half_degree
            && proof.scaled_y == s.scaled_y,
        Code::VerificationFailed,
        "complete finite Pell order request/model",
    )?;
    infinite_place(ctx, curve, &proof.positive)?;
    infinite_place(ctx, curve, &proof.negative)?;
    demand(
        !equal_places(ctx, curve, &proof.positive, &proof.negative)?,
        Code::VerificationFailed,
        "finite two-place coverage",
    )?;
    let positive = evaluate_integral(ctx, curve, &proof.positive, &s.scaled_y)?;
    let negative = evaluate_integral(ctx, curve, &proof.negative, &s.scaled_y)?;
    let (fp, fm) = (&proof.positive.residue, &proof.negative.residue);
    let minus = fm.neg(ctx, &fm.one())?;
    demand(
        positive == proof.positive_residue
            && positive == fp.one()
            && negative == proof.negative_residue
            && negative == minus,
        Code::VerificationFailed,
        "finite infinity residue orientation",
    )?;
    demand(
        !proof.coefficient.is_zero(),
        Code::VerificationFailed,
        "finite nonzero class coefficient",
    )?;
    for e in &divisor.entries {
        let plus = equal_places(ctx, curve, &e.place, &proof.positive)?;
        let minus = equal_places(ctx, curve, &e.place, &proof.negative)?;
        let expected = if plus {
            proof.coefficient.clone()
        } else {
            -proof.coefficient.clone()
        };
        demand(
            plus != minus && e.coefficient == expected,
            Code::VerificationFailed,
            "finite signed divisor coverage",
        )?;
    }
    let a = &curve.algebra;
    verify_jacobian_bound(ctx, a.constants.size(), &BigInt::from(curve.genus), &proof.bound)?;
    verify_finite_pell(
        ctx,
        &a.scalar.ring,
        &s.presentation.polynomial,
        &proof.bound.upper,
        &proof.pell,
    )?;
    let Some((p, q, least)) = unit_parts(&proof.pell).filter(|(_, _, d)| **d > BigInt::ZERO) else {
        return fail(Code::VerificationFailed, "finite group complete infinity unit");
    };
    let argument = argument(ctx, model, &s.presentation.y, p, q)?;
    let gcd = igcd(ctx, least, &proof.coefficient)?;
    let order = iquot(ctx, least, &gcd)?;
    let product = imul(ctx, &-proof.coefficient.clone(), &order)?;
    let exponent = iquot(ctx, &product, least)?;
    demand(
        proof.argument == argument && proof.order == order && proof.exponent == exponent,
        Code::VerificationFailed,
        "finite fundamental unit/order/function correspondence",
    )?;
    verify_integer_factors(ctx, &order, &proof.factors)?;
    demand(
        proof.exclusions.len() == proof.factors.len(),
        Code::VerificationFailed,
        "finite complete prime exclusions",
    )?;
    for ((prime, _), (excluded, quotient, remainder)) in proof.factors.iter().zip(&proof.exclusions) {
        let expected = iquot(ctx, &order, prime)?;
        let product = imul(ctx, &proof.coefficient, &expected)?;
        let rest = irem(ctx, &product, least)?;
        demand(
            excluded == prime && *quotient == expected && *remainder == rest && !rest.is_zero(),
            Code::VerificationFailed,
            "finite exact least-order exclusion",
        )?;
    }
    Ok(())
}
