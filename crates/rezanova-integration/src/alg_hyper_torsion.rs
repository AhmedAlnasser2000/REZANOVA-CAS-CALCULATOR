// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L33 (PORT4 G12): torsion on hyperelliptic models by Cantor's and the balanced arithmetic (TypeScript's
//! `core/ramified-divisor-torsion.ts`, `core/balanced-divisor-torsion.ts` and `core/hyperelliptic-infinity-torsion.ts`,
//! by their results).
//!
//! - D's class on the model (G10, every function kept): deg D ≠ 0, not torsion; a principal class, order 1 with the
//!   class's witness.
//! - Katz's primes ([`crate::alg_torsion_order`], owner decision 1): a disagreeing screen proves D is not torsion; in
//!   genus one over Q a candidate outside Mazur's list does too; else the candidate m.
//! - m·[D] from D's reduced class by G5's binary multiple (owner decision 2: doubling with reduction): principal iff the
//!   result is neutral; the witness is D's factors to the power m and the multiple's (decision 5, factored).
//! - c·(∞⁺ − ∞⁻) on a split model is a balanced divisor: the balanced doubling replaces TypeScript's bounded Pell
//!   solve (raw infrastructure steps; Jacobson, Rezai Rad and Scheidler, *Comparison of scalar multiplication on real
//!   hyperelliptic curves*, Adv. Math. Commun. 8 (2014) 389–406, compare the two).
//!
//! TypeScript instead takes lcm(m₁, m₂) of two characteristics, a third reduction as a filter, and multiplies each of
//! the divisor's terms by N before adding.

extern crate alloc;

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveSetting};
use crate::alg_divisor::{Divisor, verify_divisor};
use crate::alg_hyper_class::{
    BalancedCurveModel, BalancedDivisorClass, CantorDivisorClass, WitnessFactor, balanced_curve_model,
    multiply_balanced_class, multiply_cantor_class, reduce_balanced_divisor, reduce_cantor_divisor,
    verify_balanced_class, verify_cantor_class,
};
use crate::alg_models::{RamifiedModel, try_ramified, try_split};
use crate::alg_torsion_order::{TorsionOrder, torsion_order, verify_torsion_order};
use crate::balanced;
use crate::execution::{Code, Ctx, Res, demand, fail};

/// A hyperelliptic model of the curve.
#[derive(Clone, Debug)]
pub enum Model<'a> {
    /// y² = h, deg h odd (Cantor).
    Ramified(RamifiedModel<'a>),
    /// y² = h, h monic of even degree (balanced).
    Balanced(BalancedCurveModel<'a>),
}

/// The curve's hyperelliptic model, odd first (TypeScript's order), or `None`.
pub fn hyperelliptic_model<'a>(ctx: &mut Ctx, s: &CurveSetting<'a>, curve: &AlgebraicCurve) -> Res<Option<Model<'a>>> {
    if let Some(m) = try_ramified(ctx, s, &curve.coordinates)? {
        return Ok(Some(Model::Ramified(m)));
    }
    match try_split(ctx, s, &curve.coordinates)? {
        Some(m) => Ok(Some(Model::Balanced(balanced_curve_model(ctx, s, &m)?))),
        None => Ok(None),
    }
}

/// D's class on the model.
#[derive(Clone, Debug)]
pub enum Class {
    /// A reduced Mumford pair.
    Cantor(CantorDivisorClass),
    /// A balanced divisor.
    Balanced(BalancedDivisorClass),
}

impl Class {
    /// Factors whose product has divisor D − class.
    pub fn factors(&self) -> &[WitnessFactor] {
        match self {
            Class::Cantor(c) => &c.factors,
            Class::Balanced(c) => &c.factors,
        }
    }
}

/// The decision (module docs).
#[derive(Clone, Debug)]
pub enum HyperTorsion {
    /// deg D ≠ 0: not torsion.
    NonzeroDegree,
    /// D is principal: order 1, the class's factors the witness.
    Principal(Class),
    /// A Katz screen disagrees, or (genus one over Q) the candidate is outside Mazur's list: not torsion.
    Refuted(Class, TorsionOrder),
    /// m·[D] by the binary multiple of D's class.
    Tested {
        /// D's class.
        class: Class,
        /// The screens and the candidate m.
        order: TorsionOrder,
        /// Whether m·D is principal.
        principal: bool,
        /// Factors whose product has divisor m·D − class(m·D) (m·D itself when principal).
        factors: Vec<WitnessFactor>,
    },
}

impl HyperTorsion {
    /// The order, when D is torsion.
    pub fn order(&self) -> Option<BigInt> {
        match self {
            HyperTorsion::Principal(_) => Some(BigInt::from(1)),
            HyperTorsion::Tested {
                order, principal: true, ..
            } => Some(order.candidate().clone()),
            _ => None,
        }
    }

    /// The factored witness of order·D, when D is torsion.
    pub fn witness(&self) -> Option<&[WitnessFactor]> {
        match self {
            HyperTorsion::Principal(class) => Some(class.factors()),
            HyperTorsion::Tested {
                principal: true,
                factors,
                ..
            } => Some(factors),
            _ => None,
        }
    }
}

fn class_of(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, model: &Model<'_>, d: &Divisor) -> Res<Class> {
    Ok(match model {
        Model::Ramified(m) => Class::Cantor(reduce_cantor_divisor(ctx, s, curve, m, d)?),
        Model::Balanced(m) => Class::Balanced(reduce_balanced_divisor(ctx, s, curve, m, d)?),
    })
}

fn principal_class(ctx: &mut Ctx, model: &Model<'_>, class: &Class) -> Res<bool> {
    Ok(match (model, class) {
        (Model::Ramified(_), Class::Cantor(c)) => c.pair.u.degree() == 0,
        (Model::Balanced(m), Class::Balanced(c)) => {
            c.result == balanced::neutral(ctx, m.domain.ring(), m.domain.model())?
        }
        _ => return fail(Code::DomainMismatch, "hyperelliptic class model"),
    })
}

fn multiple(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    model: &Model<'_>,
    class: &Class,
    n: &BigInt,
) -> Res<(bool, Vec<WitnessFactor>)> {
    Ok(match (model, class) {
        (Model::Ramified(m), Class::Cantor(c)) => {
            let (pair, factors) = multiply_cantor_class(ctx, s, m, c, n)?;
            (pair.u.degree() == 0, factors)
        }
        (Model::Balanced(m), Class::Balanced(c)) => {
            let (_, factors, principal) = multiply_balanced_class(ctx, s, m, c, n)?;
            (principal, factors)
        }
        _ => return fail(Code::DomainMismatch, "hyperelliptic class model"),
    })
}

/// Whether D is torsion on a hyperelliptic model (module docs).
pub fn hyper_torsion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &Model<'_>,
    divisor: &Divisor,
) -> Res<HyperTorsion> {
    if divisor.degree != 0 {
        return Ok(HyperTorsion::NonzeroDegree);
    }
    let class = class_of(ctx, s, curve, model, divisor)?;
    if principal_class(ctx, model, &class)? {
        return Ok(HyperTorsion::Principal(class));
    }
    let order = torsion_order(ctx, s, curve, divisor)?;
    finish(ctx, s, model, class, order)
}

/// [`hyper_torsion`] from screens already taken (G13's shared primes).
pub fn hyper_torsion_at(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &Model<'_>,
    divisor: &Divisor,
    order: TorsionOrder,
) -> Res<HyperTorsion> {
    if divisor.degree != 0 {
        return Ok(HyperTorsion::NonzeroDegree);
    }
    let class = class_of(ctx, s, curve, model, divisor)?;
    if principal_class(ctx, model, &class)? {
        return Ok(HyperTorsion::Principal(class));
    }
    finish(ctx, s, model, class, order)
}

fn finish(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    model: &Model<'_>,
    class: Class,
    order: TorsionOrder,
) -> Res<HyperTorsion> {
    if order.refuted() || order.outside_mazur(s)? {
        return Ok(HyperTorsion::Refuted(class, order));
    }
    let (principal, factors) = multiple(ctx, s, model, &class, order.candidate())?;
    Ok(HyperTorsion::Tested {
        class,
        order,
        principal,
        factors,
    })
}

fn verify_class(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &Model<'_>,
    divisor: &Divisor,
    class: &Class,
) -> Res<()> {
    match (model, class) {
        (Model::Ramified(m), Class::Cantor(c)) => verify_cantor_class(ctx, s, curve, m, divisor, c),
        (Model::Balanced(m), Class::Balanced(c)) => verify_balanced_class(ctx, s, curve, m, divisor, c),
        _ => fail(Code::DomainMismatch, "hyperelliptic class model"),
    }
}

/// Checks a [`HyperTorsion`]: D's class (G10's verifier), the screens, and m·[D] recomputed from the class.
pub fn verify_hyper_torsion(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    model: &Model<'_>,
    divisor: &Divisor,
    decision: &HyperTorsion,
) -> Res<()> {
    verify_divisor(ctx, s, &divisor.input, divisor)?;
    let class = match decision {
        HyperTorsion::NonzeroDegree => {
            return demand(
                divisor.degree != 0,
                Code::VerificationFailed,
                "torsion degree obstruction",
            );
        }
        HyperTorsion::Principal(class) | HyperTorsion::Refuted(class, _) | HyperTorsion::Tested { class, .. } => class,
    };
    demand(
        divisor.degree == 0,
        Code::VerificationFailed,
        "torsion degree-zero request",
    )?;
    verify_class(ctx, s, curve, model, divisor, class)?;
    let principal = principal_class(ctx, model, class)?;
    match decision {
        HyperTorsion::Principal(_) => demand(principal, Code::VerificationFailed, "principal hyperelliptic class"),
        HyperTorsion::Refuted(_, order) => {
            demand(
                !principal && (order.refuted() || order.outside_mazur(s)?),
                Code::VerificationFailed,
                "hyperelliptic torsion refutation",
            )?;
            verify_torsion_order(ctx, s, curve, divisor, order)
        }
        HyperTorsion::Tested {
            order,
            principal: claimed,
            factors,
            ..
        } => {
            demand(
                !principal && !order.refuted() && !order.outside_mazur(s)?,
                Code::VerificationFailed,
                "hyperelliptic torsion test at the Katz candidate",
            )?;
            verify_torsion_order(ctx, s, curve, divisor, order)?;
            let (expected, expected_factors) = multiple(ctx, s, model, class, order.candidate())?;
            demand(
                expected == *claimed && expected_factors == *factors,
                Code::VerificationFailed,
                "multiple of a hyperelliptic class",
            )
        }
        HyperTorsion::NonzeroDegree => Ok(()),
    }
}

#[cfg(test)]
mod tests;
