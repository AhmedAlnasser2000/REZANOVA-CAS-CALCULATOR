// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L33 (PORT4 G12): whether a divisor of the curve over C is torsion, on any curve (TypeScript's
//! `core/algebraic-divisor-torsion.ts` by its results: torsion or not, the order, a witness of N·D).
//!
//! - deg D ≠ 0: not torsion; D = 0: torsion of order 1 (the witness 1).
//! - Otherwise Katz's primes ([`crate::alg_torsion_order`]): a screen that disagrees proves D is not torsion; else the
//!   first prime's order m is the only possible order, and m·D is tested over C by doubling with reduction
//!   ([`crate::alg_class_double`]): principal ⇒ torsion of order exactly m (a smaller order would reduce to a smaller
//!   one at the first prime), with the factored witness; not principal ⇒ not torsion.
//! - Genus one over Q (owner, 2026-12-12): the Jacobian is an elliptic curve over Q, so a torsion class has an order in
//!   Mazur's list 1–10, 12 (Mazur 1977); a candidate outside it proves D is not torsion before any test over C.
//!
//! TypeScript instead takes N = lcm(m₁, m₂) from two characteristics and solves L(−N·D) once.

extern crate alloc;

use rezanova_bigint::BigInt;

use crate::alg_class_double::{MultipleClass, multiple_class, verify_multiple_class};
use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_divisor::{Divisor, verify_divisor};
use crate::alg_torsion_order::{TorsionOrder, torsion_order, verify_torsion_order};
use crate::execution::{Code, Ctx, Res, demand, fail};

/// The decision (module docs).
#[derive(Clone, Debug)]
pub enum Torsion {
    /// deg D ≠ 0: not torsion.
    NonzeroDegree,
    /// D = 0: torsion of order 1.
    Zero,
    /// A screen at a Katz prime disagrees: not torsion.
    Refuted(TorsionOrder),
    /// Genus one over Q, the candidate outside Mazur's list: not torsion.
    Mazur(TorsionOrder),
    /// m·D tested over C.
    Tested(TorsionOrder, MultipleClass),
}

impl Torsion {
    /// The order, when D is torsion.
    pub fn order(&self) -> Option<BigInt> {
        match self {
            Torsion::NonzeroDegree | Torsion::Refuted(_) | Torsion::Mazur(_) => None,
            Torsion::Zero => Some(BigInt::from(1)),
            Torsion::Tested(order, test) => test.principal().then(|| order.candidate().clone()),
        }
    }
}

/// TypeScript's `decideAlgebraicDivisorTorsionWithin`, by Katz's primes and doubling (module docs).
pub fn decide_torsion(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, divisor: &Divisor) -> Res<Torsion> {
    if divisor.degree != 0 {
        return Ok(Torsion::NonzeroDegree);
    }
    if divisor.entries.is_empty() {
        return Ok(Torsion::Zero);
    }
    let order = torsion_order(ctx, s, curve, divisor)?;
    decide_torsion_at(ctx, s, curve, divisor, order)
}

/// The decision from screens already taken (G13's shared primes): refuted, outside Mazur's list, or m·D tested.
pub fn decide_torsion_at(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    order: TorsionOrder,
) -> Res<Torsion> {
    if order.refuted() {
        return Ok(Torsion::Refuted(order));
    }
    if order.outside_mazur(s)? {
        return Ok(Torsion::Mazur(order));
    }
    let g = order.genus()?;
    let test = multiple_class(ctx, s, curve, g, divisor, order.candidate())?;
    Ok(Torsion::Tested(order, test))
}

/// TypeScript's `verifyAlgebraicDivisorTorsionWithin`.
pub fn verify_torsion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    divisor: &Divisor,
    decision: &Torsion,
) -> Res<()> {
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    match decision {
        Torsion::NonzeroDegree => demand(
            divisor.degree != 0,
            Code::VerificationFailed,
            "torsion degree obstruction",
        ),
        Torsion::Zero => demand(
            divisor.degree == 0 && divisor.entries.is_empty(),
            Code::VerificationFailed,
            "zero divisor least order",
        ),
        Torsion::Refuted(order) => {
            demand(
                divisor.degree == 0 && order.refuted(),
                Code::VerificationFailed,
                "Katz screen refutation",
            )?;
            verify_torsion_order(ctx, s, curve, divisor, order)
        }
        Torsion::Mazur(order) => {
            demand(
                divisor.degree == 0 && !order.refuted() && order.outside_mazur(s)?,
                Code::VerificationFailed,
                "Mazur's bound",
            )?;
            verify_torsion_order(ctx, s, curve, divisor, order)
        }
        Torsion::Tested(order, test) => {
            if divisor.degree != 0 || order.refuted() || order.outside_mazur(s)? || test.multiple != *order.candidate()
            {
                return fail(Code::VerificationFailed, "torsion test at the Katz candidate");
            }
            verify_torsion_order(ctx, s, curve, divisor, order)?;
            verify_multiple_class(ctx, s, curve, order.genus()?, divisor, test)
        }
    }
}

#[cfg(test)]
mod tests;
