// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G2b): the polynomial part of a logarithmic integrand (port of `core/logarithmic-rational-polynomial.ts`).
//!
//! For t = log a with t′ = η = a′/a and p = Σ p_i·t^i ∈ Q(x)[t] of degree m > 0, the top coefficient is integrated by
//! limited integration (G2a's [`crate::limited`]): constants c and u ∈ Q(x) with p_m + c·η = u′. Then
//! D(u·t^m − c/(m+1)·t^{m+1}) = p_m·t^m + (terms of lower degree), so subtracting that derivative lowers the degree.
//! The correction is repeated until the degree is 0, and the rest is an element of Q(x), left to PORT1's rational
//! decision. When p_m + c·η has no antiderivative in Q(x) for any c, p has no elementary integral (Liouville's theorem
//! for a primitive monomial), and that step is the obstruction (`polynomial-coefficient`).
//!
//! η has a pole with a nonzero residue (the admission's witness), so its Hermite residual is nonzero and the constant c
//! is unique: each step's limited integration has one solution, without directions.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, FirstField, QxElement};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, Ring};
use crate::limited::{Limited, check_limited, solve_limited};
use crate::poly::Poly;

/// One degree-lowering step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialStep {
    /// The degree m of the polynomial reduced at this step.
    pub degree: usize,
    /// That polynomial.
    pub input: FirstElement,
    /// Its top coefficient p_m.
    pub leading: QxElement,
    /// The limited integration of p_m against η.
    pub limited: Limited,
    /// u·t^m − c/(m+1)·t^{m+1}; `None` at the obstruction.
    pub correction: Option<FirstElement>,
    /// The input minus the correction's derivative; `None` at the obstruction.
    pub next: Option<FirstElement>,
}

/// The reduction of a polynomial in t (`LogarithmicPolynomialReduction`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PolynomialReduction {
    /// The polynomial reduced.
    pub input: FirstElement,
    /// The steps, ending at the obstruction when there is one.
    pub steps: Vec<PolynomialStep>,
    /// The sum of the corrections.
    pub field_part: FirstElement,
    /// What remains, in Q(x), when no step fails.
    pub remainder: Option<QxElement>,
    /// The index of the failing step.
    pub failure: Option<usize>,
}

/// The polynomial in t that an element of Q(x)(t) is (`polynomialValue`).
pub fn polynomial_value(value: &FirstElement) -> Res<&Poly<QxElement>> {
    demand(
        value.denominator().degree() == 0,
        Code::VerificationFailed,
        "expected polynomial in first-level transcendental",
    )?;
    Ok(value.numerator())
}

/// The element of Q(x) that a polynomial of degree ≤ 0 is (`logarithmicBaseValue`).
pub fn base_value(ctx: &mut Ctx, field: &FirstField, value: &FirstElement) -> Res<QxElement> {
    let p = polynomial_value(value)?;
    demand(p.degree() <= 0, Code::VerificationFailed, "base remainder degree")?;
    let out = p.coefficient(0).cloned().unwrap_or_else(|| field.base().zero());
    let back = field.embed(ctx, out.clone())?;
    demand(
        back == *value,
        Code::VerificationFailed,
        "base remainder reconstruction",
    )?;
    Ok(out)
}

/// u·t^m − c/(m+1)·t^{m+1} from a step's limited integration (`logarithmicCorrection`).
pub fn correction(ctx: &mut Ctx, field: &FirstField, degree: usize, limited: &Limited) -> Res<FirstElement> {
    let k = field.base();
    demand(degree > 0, Code::VerificationFailed, "polynomial degree index")?;
    let unique = match &limited.family {
        Some((particular, directions)) if particular.coefficients.len() == 1 && directions.is_empty() => {
            Some(particular)
        }
        _ => None,
    };
    let Some(particular) = unique else {
        return crate::execution::fail(Code::VerificationFailed, "unique primitive coefficient choice");
    };
    let c = k.from_coefficient(ctx, particular.coefficients[0].clone())?;
    let next = k.of_integer(ctx, &BigInt::from(degree as u64 + 1))?;
    let quotient = k.exact_divide(ctx, &c, &next)?;
    let top = k.neg(ctx, &quotient)?;
    let size = degree + if k.is_zero(&top) { 1 } else { 2 };
    ctx.allocate(size as u64)?;
    let mut cs = alloc::vec![k.zero(); size];
    cs[degree] = particular.primitive.clone();
    if size == degree + 2 {
        cs[degree + 1] = top;
    }
    let r = field.ring();
    let p = r.make(ctx, cs)?;
    field.make(ctx, &p, &r.one())
}

/// Reduces a polynomial in t (`reduceLogarithmicPolynomial`).
pub fn reduce_polynomial(ctx: &mut Ctx, field: &FirstField, input: &FirstElement) -> Res<PolynomialReduction> {
    let eta = field.log_derivative()?.clone();
    let k = field.base();
    let generators = [eta];
    let (mut current, mut field_part) = (input.clone(), field.zero());
    let (mut steps, mut failure) = (Vec::new(), None);
    loop {
        let p = polynomial_value(&current)?;
        let m = p.degree();
        if m <= 0 {
            break;
        }
        let degree = m as usize;
        let leading = p.coefficient(degree).cloned().unwrap_or_else(|| k.zero());
        let limited = solve_limited(ctx, k, &leading, &generators)?;
        ctx.allocate(8)?;
        if limited.family.is_none() {
            failure = Some(steps.len());
            steps.push(PolynomialStep {
                degree,
                input: current.clone(),
                leading,
                limited,
                correction: None,
                next: None,
            });
            break;
        }
        let corrected = correction(ctx, field, degree, &limited)?;
        let derivative = field.derive(ctx, &corrected)?;
        let next = field.sub(ctx, &current, &derivative)?;
        demand(
            polynomial_value(&next)?.degree() < m,
            Code::VerificationFailed,
            "strict polynomial reduction",
        )?;
        field_part = field.add(ctx, &field_part, &corrected)?;
        steps.push(PolynomialStep {
            degree,
            input: current,
            leading,
            limited,
            correction: Some(corrected),
            next: Some(next.clone()),
        });
        current = next;
    }
    ctx.allocate(5)?;
    let remainder = match failure {
        None => Some(base_value(ctx, field, &current)?),
        Some(_) => None,
    };
    Ok(PolynomialReduction {
        input: input.clone(),
        steps,
        field_part,
        remainder,
        failure,
    })
}

/// Checks a reduction's successful steps by their identities: each step's degree and top coefficient, its limited
/// integration, its correction, and next = input − D(correction) of lower degree; then the field part and, without
/// a failure, the remainder. A failing step is the obstruction, which only a producer can find (its certificate is
/// G5's), so it is only checked to be the last step.
pub fn check_polynomial(ctx: &mut Ctx, field: &FirstField, claim: &PolynomialReduction) -> Res<()> {
    let generators = [field.log_derivative()?.clone()];
    let k = field.base();
    let (mut current, mut field_part) = (claim.input.clone(), field.zero());
    for (i, step) in claim.steps.iter().enumerate() {
        ctx.tick(1)?;
        let p = polynomial_value(&current)?;
        demand(
            p.degree() > 0 && step.degree as isize == p.degree() && step.input == current,
            Code::VerificationFailed,
            "polynomial step degree/target",
        )?;
        demand(
            p.coefficient(step.degree) == Some(&step.leading),
            Code::VerificationFailed,
            "polynomial step leading coefficient",
        )?;
        check_limited(ctx, k, &step.leading, &generators, &step.limited)?;
        let (Some(corrected), Some(next)) = (&step.correction, &step.next) else {
            demand(
                claim.failure == Some(i) && i + 1 == claim.steps.len() && claim.remainder.is_none(),
                Code::VerificationFailed,
                "polynomial obstruction stop",
            )?;
            return demand(
                step.limited.family.is_none() && field_part == claim.field_part,
                Code::VerificationFailed,
                "polynomial obstruction",
            );
        };
        let expected = correction(ctx, field, step.degree, &step.limited)?;
        demand(
            expected == *corrected,
            Code::VerificationFailed,
            "polynomial coefficient mapping",
        )?;
        let derivative = field.derive(ctx, corrected)?;
        let difference = field.sub(ctx, &current, &derivative)?;
        demand(
            difference == *next && polynomial_value(next)?.degree() < p.degree(),
            Code::VerificationFailed,
            "polynomial descent identity",
        )?;
        field_part = field.add(ctx, &field_part, corrected)?;
        current = next.clone();
    }
    demand(
        field_part == claim.field_part && claim.failure.is_none(),
        Code::VerificationFailed,
        "polynomial prefix assembly",
    )?;
    let remainder = base_value(ctx, field, &current)?;
    demand(
        claim.remainder.as_ref() == Some(&remainder),
        Code::VerificationFailed,
        "complete polynomial coverage",
    )
}

#[cfg(test)]
mod tests;
