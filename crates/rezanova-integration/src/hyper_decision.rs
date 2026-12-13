// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT3 G4a): the hyperexponential decision over Q(x) (port of `core/hyperexponential-decision.ts`, which PORT1's
//! and PORT2's paths never ran): ∫ b·e^r for b, r ∈ Q(x) with r not constant.
//!
//! e^r is admitted over Q(x) (PORT2's [`crate::admission::build_exponential`], one argument, so its alias is t or 1/t).
//! By Liouville's theorem (`rational-exponential-liouville-v1`), b·e^r has an elementary antiderivative exactly when
//! y′ + r′·y = b has a solution y in Q(x) (PORT2's [`crate::rde::solve_rde`]); the admission rules out a homogeneous
//! one, so y is unique and the antiderivative is y·e^r. Otherwise the integral is not elementary, over C(x) too (the
//! admission and the RDE's bounds hold there, and its inconsistency witness stays contradictory).
//!
//! Since PORT3 G5b a decision without an antiderivative keeps PORT2's certificate that the Risch equation has no
//! solution in Q(x), and [`verify_hyperexponential`] checks a decision without producers: the admission by PORT2's
//! checker, the integrand, an antiderivative by exact differentiation, or the certificate.
use alloc::boxed::Box;

use crate::admission::{Admitted, AdmittedField, FirstElement, Qx, QxElement, build_exponential, scalar_value};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::Poly;
use crate::rational::Rational;
use crate::rde::solve_rde;

/// The values that must not vanish where the answer holds (`HyperexponentialConditions`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperConditions {
    /// b's denominator.
    pub coefficient_denominator: Poly<Rational>,
    /// r's denominator.
    pub exponent_denominator: Poly<Rational>,
    /// y's denominator, when there is an antiderivative.
    pub primitive_coefficient_denominator: Option<Poly<Rational>>,
}

/// The decision (`HyperexponentialDecision`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HyperDecision {
    /// Q(x)(t) with t's admission.
    pub field: AdmittedField,
    /// e^r: t or 1/t.
    pub alias: FirstElement,
    /// b·e^r.
    pub integrand: FirstElement,
    /// y and y·e^r, when there is an antiderivative.
    pub primitive: Option<(QxElement, FirstElement)>,
    /// The conditions.
    pub conditions: HyperConditions,
    /// When there is no antiderivative, PORT2's certificate that y′ + r′·y = b has no solution in Q(x).
    pub certificate: Option<crate::exp_certificate::RdeCertificate>,
}

/// The decision, or `Unsupported` for a constant exponent (`HyperexponentialResult`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HyperResult {
    /// r is constant (`constant-exponent`).
    Unsupported,
    /// The decision.
    Decided(Box<HyperDecision>),
}

/// The variable of e^r: `h`, or `h1` when Q(x)'s is `h` (`hyperexponentialVariable`).
pub fn hyper_variable(k: &Qx) -> &'static str {
    if k.ring.variable == "h" { "h1" } else { "h" }
}

/// ∫ b·e^r over Q(x) (`integrateHyperexponential`).
pub fn integrate_hyperexponential(ctx: &mut Ctx, k: &Qx, b: &QxElement, r: &QxElement) -> Res<HyperResult> {
    if scalar_value(r).is_some() {
        ctx.allocate(2)?;
        return Ok(HyperResult::Unsupported);
    }
    ctx.allocate(1)?;
    let admitted = match build_exponential(ctx, k, hyper_variable(k), core::slice::from_ref(r))? {
        Ok(Admitted::Field(f)) => *f,
        _ => return fail(Code::VerificationFailed, "nonconstant rational exponent admission"),
    };
    let field = &admitted.field;
    let Some(alias) = admitted.aliases.first().cloned() else {
        return fail(Code::VerificationFailed, "hyperexponential alias");
    };
    demand(
        admitted.admission.arguments.len() == 1 && admitted.admission.exponents.len() == 1,
        Code::VerificationFailed,
        "hyperexponential original exponent",
    )?;
    let exponent_derivative = k.derive(ctx, r)?;
    let rde = solve_rde(ctx, k, &exponent_derivative, b)?;
    let eb = field.embed(ctx, b.clone())?;
    let integrand = field.mul(ctx, &eb, &alias)?;
    let mut conditions = HyperConditions {
        coefficient_denominator: b.denominator().clone(),
        exponent_denominator: r.denominator().clone(),
        primitive_coefficient_denominator: None,
    };
    let certificate = match &rde.particular {
        None => Some(crate::exp_certificate::rde_certificate(ctx, k, &rde)?),
        Some(_) => None,
    };
    let primitive = match &rde.particular {
        None => None,
        Some(y) => {
            demand(
                rde.homogeneous.is_empty(),
                Code::VerificationFailed,
                "nonunique hyperexponential coefficient",
            )?;
            let ey = field.embed(ctx, y.clone())?;
            let value = field.mul(ctx, &ey, &alias)?;
            demand(
                field.derive(ctx, &value)? == integrand,
                Code::VerificationFailed,
                "hyperexponential final derivative",
            )?;
            conditions.primitive_coefficient_denominator = Some(y.denominator().clone());
            Some((y.clone(), value))
        }
    };
    ctx.allocate(16)?;
    Ok(HyperResult::Decided(Box::new(HyperDecision {
        field: admitted,
        alias,
        integrand,
        primitive,
        conditions,
        certificate,
    })))
}

/// Checks a decision of ∫ b·e^r without producers: the admission of e^r (PORT2's checker), the integrand b·e^r, an
/// antiderivative y·e^r by exact differentiation, or the certificate that y′ + r′·y = b has no solution in Q(x); and
/// the conditions.
pub fn verify_hyperexponential(ctx: &mut Ctx, k: &Qx, b: &QxElement, r: &QxElement, d: &HyperDecision) -> Res<()> {
    const FAIL: Code = Code::VerificationFailed;
    demand(scalar_value(r).is_none(), FAIL, "nonconstant rational exponent")?;
    let admitted = &d.field;
    crate::admission::check_admission(ctx, k, &admitted.field, &admitted.admission)?;
    demand(
        admitted.admission.arguments.len() == 1
            && admitted.admission.arguments[0] == *r
            && admitted.aliases.first() == Some(&d.alias),
        FAIL,
        "hyperexponential original exponent",
    )?;
    let field = &admitted.field;
    // Each alias is t to its admitted exponent (G5c: a proof read from bytes supplies the aliases).
    demand(
        admitted.aliases.len() == admitted.admission.exponents.len(),
        FAIL,
        "hyperexponential alias coverage",
    )?;
    let t = field.generator(ctx)?;
    for (alias, n) in admitted.aliases.iter().zip(&admitted.admission.exponents) {
        demand(field.power(ctx, &t, n)? == *alias, FAIL, "hyperexponential alias power")?;
    }
    let eb = field.embed(ctx, b.clone())?;
    demand(
        field.mul(ctx, &eb, &d.alias)? == d.integrand,
        FAIL,
        "hyperexponential integrand",
    )?;
    let mut expected = HyperConditions {
        coefficient_denominator: b.denominator().clone(),
        exponent_denominator: r.denominator().clone(),
        primitive_coefficient_denominator: None,
    };
    match (&d.primitive, &d.certificate) {
        (Some((y, value)), None) => {
            let ey = field.embed(ctx, y.clone())?;
            demand(
                field.mul(ctx, &ey, &d.alias)? == *value,
                FAIL,
                "hyperexponential primitive",
            )?;
            demand(
                field.derive(ctx, value)? == d.integrand,
                FAIL,
                "hyperexponential final derivative",
            )?;
            expected.primitive_coefficient_denominator = Some(y.denominator().clone());
        }
        (None, Some(c)) => {
            let dr = k.derive(ctx, r)?;
            crate::exp_certificate::check::check_no_solution(ctx, k, &dr, b, c)?;
        }
        _ => return fail(FAIL, "hyperexponential outcome coverage"),
    }
    demand(d.conditions == expected, FAIL, "hyperexponential conditions")
}

#[cfg(test)]
mod tests;
