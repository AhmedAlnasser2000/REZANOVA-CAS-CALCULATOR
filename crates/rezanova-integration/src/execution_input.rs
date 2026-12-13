// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G1): the integrand as the decision receives it (port of New Integration's `constructExecutionInput` and
//! `classifiedFieldInput`, which sit in the TypeScript adapter but are mathematics).
//!
//! A rational classification is the rational path's input, an element of Q(x). An exponential one admits t = e^a for
//! the classified argument a and becomes Σ cₖtᵏ / Σ dₖtᵏ in Q(x)(t). The generator is named `t`, or `t_1` (and so on)
//! when the integration variable is already `t`. An unsupported classification stays unsupported.

use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;

use crate::admission::{
    Admitted, AdmittedField, ExponentialAdmission, FirstElement, FirstField, Qx, QxElement, build_exponential,
};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, Ring};
use crate::normalize::classify::{Classification, PowerTerm};

/// An integrand in Q(x)(t), with the field and its admission.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExponentialInput {
    /// Q(x)(t).
    pub field: FirstField,
    /// Its admission.
    pub admission: ExponentialAdmission,
    /// The integrand.
    pub input: FirstElement,
}

/// The decision's input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionInput {
    /// A rational function of x.
    Rational(QxElement),
    /// An element of Q(x)(t).
    Exponential(Box<ExponentialInput>),
}

/// The generator's name: `t`, extended by `_1` until it differs from the integration variable.
pub fn generator_name(variable: &str) -> String {
    let mut name = String::from("t");
    while name == variable {
        name.push_str("_1");
    }
    name
}

fn side(ctx: &mut Ctx, field: &FirstField, alias: &FirstElement, terms: &[PowerTerm]) -> Res<FirstElement> {
    let mut sum = field.zero();
    for term in terms {
        ctx.tick(1)?;
        let c = field.embed(ctx, term.coefficient.clone())?;
        let p = field.power(ctx, alias, &term.power)?;
        let m = field.mul(ctx, &c, &p)?;
        sum = field.add(ctx, &sum, &m)?;
    }
    Ok(sum)
}

/// The decision's input for a classified integrand over Q(x) (`k`, in the variable `variable`).
pub fn construct_execution_input(
    ctx: &mut Ctx,
    k: &Qx,
    variable: &str,
    classification: &Classification,
) -> Res<ExecutionInput> {
    match classification {
        Classification::Unsupported(reason) => fail(
            Code::Unsupported,
            &format!("the surviving expression is {}", reason.name()),
        ),
        Classification::Rational(v) => Ok(ExecutionInput::Rational(v.clone())),
        Classification::Exponential {
            argument,
            numerator,
            denominator,
        } => {
            let name = generator_name(variable);
            let admitted = build_exponential(ctx, k, &name, core::slice::from_ref(argument))?;
            let Ok(Admitted::Field(admitted)) = admitted else {
                return fail(Code::VerificationFailed, "normalized exponential admission");
            };
            let AdmittedField {
                field,
                admission,
                aliases,
            } = *admitted;
            demand(
                aliases.len() == 1,
                Code::VerificationFailed,
                "normalized exponential admission",
            )?;
            let n = side(ctx, &field, &aliases[0], numerator)?;
            let d = side(ctx, &field, &aliases[0], denominator)?;
            let input = field.exact_divide(ctx, &n, &d)?;
            Ok(ExecutionInput::Exponential(Box::new(ExponentialInput {
                field,
                admission,
                input,
            })))
        }
    }
}
