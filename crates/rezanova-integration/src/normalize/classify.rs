// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The classification of a normalized integrand (port of `core/exponential-normalization-classification.ts`).
//!
//! Each monomial of the reduced fraction is read relative to the denominator's first monomial, which removes
//! irrelevant Laurent units. If every relative exponent vanishes, the integrand is rational. Otherwise every relative
//! exponent must be a rational multiple of the first nonzero one, a. That one is scaled so the multiples are integers
//! with gcd 1 and its leading coefficient is positive, and the integrand becomes Σ cₖ e^{k·a} / Σ dₖ e^{k·a}. A constant
//! a needs a constant extension, and a direction that is not a multiple of a means independent families; both are
//! unsupported, with TypeScript's reasons.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement, scalar_value};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{IntegralDomain, Ring};
use crate::integer::{iexact, igcd, imul, isub};
use crate::multivariate::{Mv, Term};
use crate::rational::Rational;

/// One term c·t^power of a classified exponential integrand.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PowerTerm {
    /// The power of t = e^a.
    pub power: BigInt,
    /// The coefficient, in Q(x).
    pub coefficient: QxElement,
}

/// Why an integrand is outside one exponential family (the TypeScript reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedReason {
    /// e^c for a constant c ≠ 0 would need a constant extension.
    ConstantExtension,
    /// Two exponential directions are independent.
    IndependentFamilies,
}

impl UnsupportedReason {
    /// The TypeScript name.
    pub fn name(self) -> &'static str {
        match self {
            UnsupportedReason::ConstantExtension => "constant-extension",
            UnsupportedReason::IndependentFamilies => "independent-families",
        }
    }
}

/// What the integrand is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Classification {
    /// A rational function of x.
    Rational(QxElement),
    /// Σ numerator terms / Σ denominator terms in t = e^argument, each side sorted by power.
    Exponential {
        /// a, primitive and with a positive leading coefficient.
        argument: QxElement,
        /// The numerator's terms.
        numerator: Vec<PowerTerm>,
        /// The denominator's terms.
        denominator: Vec<PowerTerm>,
    },
    /// Outside one exponential family.
    Unsupported(UnsupportedReason),
}

fn lcm(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let g = igcd(ctx, a, b)?;
    let q = iexact(ctx, a, &g)?;
    imul(ctx, &q, b)
}

/// Classifies the reduced fraction `numerator / denominator` over the exponent `basis`.
pub fn classify(
    ctx: &mut Ctx,
    k: &Qx,
    basis: &[QxElement],
    numerator: &Mv<QxElement>,
    denominator: &Mv<QxElement>,
) -> Res<Classification> {
    demand(
        !denominator.is_zero(),
        Code::VerificationFailed,
        "classification denominator",
    )?;
    if numerator.is_zero() {
        return Ok(Classification::Rational(k.zero()));
    }
    let anchor = &denominator.terms()[0].powers;
    let terms: Vec<&Term<QxElement>> = numerator.terms().iter().chain(denominator.terms()).collect();
    ctx.allocate(terms.len() as u64 + 5)?;
    let mut arguments = Vec::with_capacity(terms.len());
    for term in &terms {
        let mut argument = k.zero();
        for (i, b) in basis.iter().enumerate() {
            ctx.tick(1)?;
            let n = isub(ctx, &BigInt::from(term.powers[i]), &BigInt::from(anchor[i]))?;
            let c = k.of_integer(ctx, &n)?;
            let m = k.mul(ctx, b, &c)?;
            argument = k.add(ctx, &argument, &m)?;
        }
        arguments.push(argument);
    }
    let Some(first) = arguments.iter().find(|a| !k.is_zero(a)).cloned() else {
        let value = k.exact_divide(
            ctx,
            &numerator.terms()[0].coefficient,
            &denominator.terms()[0].coefficient,
        )?;
        return Ok(Classification::Rational(value));
    };
    if scalar_value(&first).is_some() {
        return Ok(Classification::Unsupported(UnsupportedReason::ConstantExtension));
    }
    let (mut ratios, mut common) = (Vec::with_capacity(arguments.len()), BigInt::from(1u64));
    for a in &arguments {
        let quotient = k.exact_divide(ctx, a, &first)?;
        let Some(ratio) = scalar_value(&quotient) else {
            return Ok(Classification::Unsupported(UnsupportedReason::IndependentFamilies));
        };
        common = lcm(ctx, &common, ratio.denominator())?;
        ratios.push(ratio);
    }
    ctx.allocate(ratios.len() as u64 * 3 + 4)?;
    let mut powers = Vec::with_capacity(ratios.len());
    let mut divisor = BigInt::ZERO;
    for r in &ratios {
        let factor = iexact(ctx, &common, r.denominator())?;
        let n = imul(ctx, r.numerator(), &factor)?;
        divisor = igcd(ctx, &divisor, &n)?;
        powers.push(n);
    }
    let ratio = Rational::new(ctx, &divisor, &common)?;
    let scale = k.from_coefficient(ctx, ratio)?;
    let mut argument = k.mul(ctx, &first, &scale)?;
    let negative = k.ring.leading(argument.numerator())?.numerator().is_negative();
    if negative {
        argument = k.neg(ctx, &argument)?;
    }
    let sign = BigInt::from(if negative { -1i64 } else { 1 });
    for n in powers.iter_mut() {
        let q = iexact(ctx, n, &divisor)?;
        *n = imul(ctx, &sign, &q)?;
    }
    let split = numerator.terms().len();
    let side = |ctx: &mut Ctx, range: core::ops::Range<usize>| -> Res<Vec<PowerTerm>> {
        ctx.allocate((range.len() * 2) as u64)?;
        let mut out: Vec<PowerTerm> = range
            .map(|i| PowerTerm {
                power: powers[i].clone(),
                coefficient: terms[i].coefficient.clone(),
            })
            .collect();
        // A stable sort by power, as the TypeScript `sort` is.
        out.sort_by(|a, b| a.power.cmp(&b.power));
        Ok(out)
    };
    let numerator_terms = side(ctx, 0..split)?;
    let denominator_terms = side(ctx, split..terms.len())?;
    Ok(Classification::Exponential {
        argument,
        numerator: numerator_terms,
        denominator: denominator_terms,
    })
}
