// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT2 G1): admitting t = e^{a(x)} over Q(x) (port of `core/differential-admission.ts`, the exponential part:
//! `buildExponential`, `verifyAdmission`, `scalarValue`).
//!
//! A batch of arguments is admitted when every argument is a rational multiple of one nonconstant argument. That
//! argument is scaled so the multiples are integers with gcd 1 and its leading coefficient is positive; it becomes a,
//! and each original argument is the alias t^k. The admission carries the theorem's hypotheses that make t
//! transcendental over Q(x): a nonconstant polynomial part (`polynomial-part`), or a finite pole of order m where a′ has
//! order m + 1 (`finite-pole`). A nonzero constant argument needs a constant extension, and arguments that are not
//! rational multiples need independent families; both are refused with TypeScript's reasons. Logarithms (PORT3) and
//! towers deeper than Q(x)(t) are not admitted here.

use alloc::boxed::Box;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::differential::{Differential, Monomial, Rule};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::integer::{iexact, igcd, imul};
use crate::poly::{Poly, exact_divide, gcd};
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};
use crate::square_free::{SquareFree, square_free};

/// Q(x).
pub type Qx = FractionField<RationalField>;
/// An element of Q(x).
pub type QxElement = Fraction<Rational>;
/// Q(x)(t) for one exponential t.
pub type FirstField = Monomial<Qx>;
/// An element of Q(x)(t).
pub type FirstElement = Fraction<QxElement>;

/// Why t = e^a is transcendental over Q(x).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Obstruction {
    /// a has a nonconstant polynomial part (its denominator is constant).
    PolynomialPart,
    /// a has a finite pole.
    FinitePole,
}

impl Obstruction {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            Obstruction::PolynomialPart => "polynomial-part",
            Obstruction::FinitePole => "finite-pole",
        }
    }
}

/// The admission of t = e^a over Q(x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExponentialAdmission {
    /// a: primitive, with a positive leading coefficient.
    pub argument: QxElement,
    /// a′.
    pub derivative: QxElement,
    /// Why e^a is transcendental.
    pub obstruction: Obstruction,
    /// The square-free decomposition of a's denominator.
    pub denominator: SquareFree<Rational>,
    /// Where the admission holds: a's denominator ≠ 0.
    pub conditions: Vec<Poly<Rational>>,
    /// The original arguments, each `argument · exponent`.
    pub arguments: Vec<QxElement>,
    /// Their exponents (gcd 1).
    pub exponents: Vec<BigInt>,
}

/// Q(x)(t) with its admission and the aliases t^k, one per argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AdmittedField {
    /// Q(x)(t).
    pub field: FirstField,
    /// The admission.
    pub admission: ExponentialAdmission,
    /// t^k for each argument.
    pub aliases: Vec<FirstElement>,
}

/// An admitted batch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admitted {
    /// Every argument is zero: no extension is needed, and every alias is 1.
    Base,
    /// Q(x)(t) with its admission and aliases.
    Field(Box<AdmittedField>),
}

/// Why a batch is refused (the TypeScript reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refused {
    /// A nonzero constant argument: e^c would need a constant extension.
    ConstantExtension,
    /// Two arguments are not rational multiples of each other: independent families.
    NotRationalMultiples,
}

impl Refused {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            Refused::ConstantExtension => "constant-extension",
            Refused::NotRationalMultiples => "not-rational-multiples",
        }
    }
}

/// The rational value of an element of Q(x) that is constant, or `None`.
pub fn scalar_value(a: &QxElement) -> Option<Rational> {
    if a.numerator().degree() > 0 || a.denominator().degree() != 0 {
        return None;
    }
    Some(a.numerator().coefficient(0).cloned().unwrap_or_else(Rational::zero))
}

/// a as a constant multiple `c · a`.
fn scaled(ctx: &mut Ctx, k: &Qx, a: &QxElement, c: &Rational) -> Res<QxElement> {
    let c = k.from_coefficient(ctx, c.clone())?;
    k.mul(ctx, a, &c)
}

fn lcm(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let g = igcd(ctx, a, b)?;
    let q = iexact(ctx, a, &g)?;
    imul(ctx, &q, b)
}

/// Admits t = e^a for a batch of arguments over Q(x), as `buildExponential` does; `variable` names t.
pub fn build_exponential(
    ctx: &mut Ctx,
    k: &Qx,
    variable: &str,
    arguments: &[QxElement],
) -> Res<Result<Admitted, Refused>> {
    demand(!arguments.is_empty(), Code::InvalidInput, "empty exponential batch")?;
    ctx.allocate(arguments.len() as u64)?;
    let mut first: Option<&QxElement> = None;
    for a in arguments {
        match scalar_value(a) {
            Some(c) if !c.is_zero() => return Ok(Err(Refused::ConstantExtension)),
            Some(_) => {}
            None => first = first.or(Some(a)),
        }
    }
    let Some(first) = first else {
        return Ok(Ok(Admitted::Base));
    };
    let mut ratios = Vec::with_capacity(arguments.len());
    let mut common = BigInt::from(1u64);
    for a in arguments {
        let quotient = k.exact_divide(ctx, a, first)?;
        let Some(ratio) = scalar_value(&quotient) else {
            return Ok(Err(Refused::NotRationalMultiples));
        };
        common = lcm(ctx, &common, ratio.denominator())?;
        ratios.push(ratio);
    }
    ctx.allocate(arguments.len() as u64)?;
    let mut exponents = Vec::with_capacity(ratios.len());
    let mut divisor = BigInt::ZERO;
    for r in &ratios {
        let factor = iexact(ctx, &common, r.denominator())?;
        let n = imul(ctx, r.numerator(), &factor)?;
        divisor = igcd(ctx, &divisor, &n)?;
        exponents.push(n);
    }
    let scale = Rational::new(ctx, &divisor, &common)?;
    let mut argument = scaled(ctx, k, first, &scale)?;
    let negative = k.ring.leading(argument.numerator())?.numerator().is_negative();
    if negative {
        argument = k.neg(ctx, &argument)?;
    }
    let sign = BigInt::from(if negative { -1i64 } else { 1 });
    for n in exponents.iter_mut() {
        let q = iexact(ctx, n, &divisor)?;
        *n = imul(ctx, &q, &sign)?;
    }
    let derivative = k.derive(ctx, &argument)?;
    let den = argument.denominator().clone();
    let obstruction = if den.degree() == 0 {
        Obstruction::PolynomialPart
    } else {
        Obstruction::FinitePole
    };
    let admission = ExponentialAdmission {
        denominator: square_free(ctx, &k.ring, &den)?,
        conditions: alloc::vec![den],
        argument,
        derivative: derivative.clone(),
        obstruction,
        arguments: arguments.to_vec(),
        exponents,
    };
    let field = Monomial::exponential(k.clone(), variable, derivative)?;
    check_admission(ctx, k, &field, &admission)?;
    ctx.allocate(arguments.len() as u64 + 3)?;
    let t = field.generator(ctx)?;
    let mut aliases = Vec::with_capacity(admission.exponents.len());
    for n in &admission.exponents {
        aliases.push(field.power(ctx, &t, n)?);
    }
    Ok(Ok(Admitted::Field(Box::new(AdmittedField {
        field,
        admission,
        aliases,
    }))))
}

/// Checks an admission's hypotheses, as `verifyAdmission` does for an exponential: no producer runs.
pub fn check_admission(ctx: &mut Ctx, k: &Qx, field: &FirstField, a: &ExponentialAdmission) -> Res<()> {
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
    let den = a.argument.denominator();
    demand(
        square_free(ctx, r, den)? == a.denominator,
        Code::VerificationFailed,
        "admission square-free denominator",
    )?;
    demand(
        a.conditions.len() == 1 && a.conditions[0] == *den,
        Code::VerificationFailed,
        "admission condition",
    )?;
    if den.degree() == 0 {
        let ok = a.obstruction == Obstruction::PolynomialPart
            && derivative.denominator().degree() == 0
            && !k.is_zero(&derivative);
        demand(ok, Code::VerificationFailed, "exponential polynomial obstruction")?;
    } else {
        let first = a.denominator.factors.first();
        demand(
            a.obstruction == Obstruction::FinitePole && first.is_some(),
            Code::VerificationFailed,
            "exponential pole obstruction",
        )?;
        let first = first.expect("checked above");
        // At each root of this square-free factor, a′ must have pole order m + 1.
        let power = r.power(ctx, &first.factor, first.multiplicity + 1)?;
        let cofactor = exact_divide(ctx, r, derivative.denominator(), &power)?;
        demand(
            gcd(ctx, r, &cofactor, &first.factor)? == r.one(),
            Code::VerificationFailed,
            "exponential pole order",
        )?;
    }
    let ok = !a.arguments.is_empty() && a.arguments.len() == a.exponents.len();
    demand(ok, Code::VerificationFailed, "exponential alias coverage")?;
    let mut divisor = BigInt::ZERO;
    for (argument, n) in a.arguments.iter().zip(&a.exponents) {
        ctx.tick(1)?;
        let multiple = scaled(ctx, k, &a.argument, &Rational::integer(n.clone()))?;
        demand(
            *argument == multiple,
            Code::VerificationFailed,
            "exponential alias reconstruction",
        )?;
        divisor = igcd(ctx, &divisor, n)?;
    }
    demand(
        divisor == BigInt::from(1u64),
        Code::VerificationFailed,
        "exponential exponents not primitive",
    )?;
    demand(
        r.leading(a.argument.numerator())?.numerator().is_positive(),
        Code::VerificationFailed,
        "exponential basis orientation",
    )?;
    demand(
        field.rule == Rule::Exponential(derivative),
        Code::VerificationFailed,
        "admitted derivation rule",
    )
}

#[cfg(test)]
mod tests;
