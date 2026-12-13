// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT3 G2b): admitting t = log a(x) over Q(x) (port of `buildLogarithm` and the logarithmic branch of
//! `verifyAdmission` in `core/differential-admission.ts`).
//!
//! Every nonconstant a ∈ Q(x) gives a monomial t = log a, with t′ = a′/a. In the reduced a, the numerator's and the
//! denominator's divisors are disjoint, so a square-free component of multiplicity m of either is a pole of a′/a with
//! residue +m or −m. No derivative of an element of Q(x) has a nonzero residue, so a′/a has no antiderivative in Q(x),
//! and t is transcendental over it. The admission records that witness, as TypeScript does: the first component of the
//! numerator's square-free decomposition (the denominator's when the numerator is constant), and its residue.
//!
//! The logarithm is TypeScript's chosen local branch (`chosen-local-log`). Its conditions are that a's numerator and
//! denominator do not vanish. A constant argument would need a constant extension and is refused, and zero is invalid
//! input.

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, FirstField, Qx, QxElement, Refused, scalar_value};
use crate::differential::{Differential, Monomial, Rule};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, Ring};
use crate::poly::{Poly, gcd};
use crate::rational::Rational;
use crate::square_free::{SquareFree, square_free};

/// Which side of a holds the residue witness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidueSide {
    /// A zero of a: residue +m.
    Numerator,
    /// A pole of a: residue −m.
    Denominator,
}

impl ResidueSide {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            ResidueSide::Numerator => "numerator",
            ResidueSide::Denominator => "denominator",
        }
    }
}

/// The admission of t = log a over Q(x) (`LogarithmicAdmission`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogarithmicAdmission {
    /// a, nonconstant.
    pub argument: QxElement,
    /// a′.
    pub derivative: QxElement,
    /// The square-free decomposition of a's numerator.
    pub numerator: SquareFree<Rational>,
    /// The square-free decomposition of a's denominator.
    pub denominator: SquareFree<Rational>,
    /// The side of the witness: the numerator unless it is constant.
    pub side: ResidueSide,
    /// The residue of a′/a at the witness's first component: ±its multiplicity.
    pub residue: BigInt,
    /// Where the admission holds: a's numerator ≠ 0 and denominator ≠ 0.
    pub conditions: [Poly<Rational>; 2],
}

/// Q(x)(t) for t = log a, with its admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogarithmicField {
    /// Q(x)(t), with t′ = a′/a.
    pub field: FirstField,
    /// The admission.
    pub admission: LogarithmicAdmission,
}

impl LogarithmicField {
    /// The generator t, the logarithm's only alias.
    pub fn generator(&self, ctx: &mut Ctx) -> Res<FirstElement> {
        self.field.generator(ctx)
    }
}

/// The witness side and residue of a decomposition pair.
fn witness(numerator: &SquareFree<Rational>, denominator: &SquareFree<Rational>) -> Res<(ResidueSide, BigInt)> {
    let (side, chosen) = if numerator.factors.is_empty() {
        (ResidueSide::Denominator, denominator)
    } else {
        (ResidueSide::Numerator, numerator)
    };
    let Some(first) = chosen.factors.first() else {
        return crate::execution::fail(Code::VerificationFailed, "missing nonzero residue");
    };
    let m = BigInt::from(first.multiplicity);
    Ok((side, if side == ResidueSide::Numerator { m } else { -m }))
}

/// Admits t = log `argument` over Q(x) (`buildLogarithm`); a constant argument is refused.
pub fn build_logarithm(
    ctx: &mut Ctx,
    k: &Qx,
    variable: &str,
    argument: &QxElement,
) -> Res<Result<LogarithmicField, Refused>> {
    demand(!k.is_zero(argument), Code::InvalidInput, "logarithm of zero")?;
    if scalar_value(argument).is_some() {
        ctx.allocate(2)?;
        return Ok(Err(Refused::ConstantExtension));
    }
    let r = &k.ring;
    let derivative = k.derive(ctx, argument)?;
    let numerator = square_free(ctx, r, argument.numerator())?;
    let denominator = square_free(ctx, r, argument.denominator())?;
    let (side, residue) = witness(&numerator, &denominator)?;
    ctx.allocate(13)?;
    let admission = LogarithmicAdmission {
        argument: argument.clone(),
        derivative: derivative.clone(),
        numerator,
        denominator,
        side,
        residue,
        conditions: [argument.numerator().clone(), argument.denominator().clone()],
    };
    let rule = k.exact_divide(ctx, &derivative, argument)?;
    let field = Monomial::logarithmic(k.clone(), variable, rule)?;
    check_logarithm(ctx, k, &field, &admission)?;
    ctx.allocate(4)?;
    Ok(Ok(LogarithmicField { field, admission }))
}

/// Checks a logarithmic admission's hypotheses, as `verifyAdmission` does for a logarithm: no producer runs.
pub fn check_logarithm(ctx: &mut Ctx, k: &Qx, field: &FirstField, a: &LogarithmicAdmission) -> Res<()> {
    let r = &k.ring;
    demand(
        scalar_value(&a.argument).is_none(),
        Code::VerificationFailed,
        "constant function admission",
    )?;
    let derivative = k.derive(ctx, &a.argument)?;
    demand(
        derivative == a.derivative,
        Code::VerificationFailed,
        "admission derivative",
    )?;
    let (num, den) = (a.argument.numerator(), a.argument.denominator());
    demand(
        square_free(ctx, r, den)? == a.denominator,
        Code::VerificationFailed,
        "admission denominator decomposition",
    )?;
    ctx.allocate(4)?;
    demand(
        a.conditions[0] == *num && a.conditions[1] == *den,
        Code::VerificationFailed,
        "admission condition",
    )?;
    demand(
        square_free(ctx, r, num)? == a.numerator,
        Code::VerificationFailed,
        "admission numerator decomposition",
    )?;
    let (side, residue) = witness(&a.numerator, &a.denominator)?;
    demand(a.side == side, Code::VerificationFailed, "log residue side")?;
    demand(
        a.residue == residue && !residue.is_zero(),
        Code::VerificationFailed,
        "log residue",
    )?;
    // The reduced a has disjoint numerator and denominator divisors, so the witness's residue is ±m exactly.
    demand(
        gcd(ctx, r, num, den)? == r.one(),
        Code::VerificationFailed,
        "log divisors overlap",
    )?;
    let rule = k.exact_divide(ctx, &derivative, &a.argument)?;
    demand(
        field.rule == Rule::Logarithmic(rule),
        Code::VerificationFailed,
        "admitted derivation rule",
    )
}

#[cfg(test)]
mod tests;
