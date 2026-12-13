// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G2b): the Laurent part of an integrand in Q(x)(t), t = e^g, integrated term by term (port of
//! `extractExponentialLaurent` in `core/exponential-rational-decision.ts` and of `core/exponential-sum-*.ts`).
//!
//! What remains after Hermite reduction and the residues' logarithms is a Laurent polynomial Σ c_k·t^k over Q(x):
//! - **Extraction:** the denominator is a power of t; each nonzero coefficient c_k with k ≠ 0 becomes a term with the
//!   argument k·g, and c_0 is the rational part.
//! - **Normalization:** terms with equal arguments are grouped and their coefficients added; groups with a zero
//!   argument join the rational part, and groups with a zero coefficient drop out.
//! - **Components:** the active arguments are admitted as one exponential (G1's `build_exponential`, named `h`), and
//!   the components are sorted by their exponent n over its argument g₀.
//! - **The Risch equation:** each component's antiderivative y·t^k needs y′ + n·g₀′·y = c_k in Q(x) (n·g₀′ = k·g′).
//!   The first component without a rational solution proves the integral non-elementary (`laurent`).
//! - **The rational part** is integrated by PORT1's rational decision.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Admitted, Qx, QxElement, build_exponential, scalar_value};
use crate::decision::{Candidate, rational_candidate};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::first_hermite::special_power;
use crate::primitive::FormalDomain;
use crate::rational_function::Fraction;
use crate::rde::{Rde, solve_rde};

/// One Laurent term c·t^k, with its argument k·g.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaurentTerm {
    /// k ≠ 0.
    pub power: BigInt,
    /// c_k, nonzero.
    pub coefficient: QxElement,
    /// k·g.
    pub argument: QxElement,
}

/// A Laurent polynomial in t over Q(x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Laurent {
    /// c_0.
    pub rational_part: QxElement,
    /// The terms with k ≠ 0, by increasing k.
    pub terms: Vec<LaurentTerm>,
}

/// Terms with one argument (`ExponentialSumGroup`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumGroup {
    /// The shared argument.
    pub argument: QxElement,
    /// The terms' indices, increasing.
    pub indices: Vec<usize>,
    /// The sum of their coefficients.
    pub coefficient: QxElement,
}

/// One admitted component (`ExponentialSumComponent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SumComponent {
    /// Its group.
    pub group: usize,
    /// Its exponent over the admitted argument.
    pub exponent: BigInt,
}

/// The term-by-term integration of a Laurent polynomial.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpSum {
    /// The groups, in order of first index.
    pub groups: Vec<SumGroup>,
    /// The rational part after grouping.
    pub rational_part: QxElement,
    /// The admitted components, by increasing exponent.
    pub components: Vec<SumComponent>,
    /// g₀′, the derivative of the admitted argument (zero without components); a component's equation is
    /// y′ + n·g₀′·y = c.
    pub derivative: QxElement,
    /// The Risch equations solved, in component order, stopping at the first without a rational solution.
    pub solved: Vec<Rde>,
    /// The rational part's antiderivative, when every component is solved.
    pub rational: Option<Candidate>,
}

impl ExpSum {
    /// Whether every component has a rational solution.
    pub fn elementary(&self) -> bool {
        self.rational.is_some()
    }
}

/// The Laurent polynomial `value` (whose denominator is a power of t), for t = e^g (`extractExponentialLaurent`).
pub fn extract_laurent(ctx: &mut Ctx, k: &Qx, g: &QxElement, value: &Fraction<QxElement>) -> Res<Laurent> {
    let den = value.denominator();
    let offset = special_power(den, |c| k.is_zero(c));
    demand(
        offset as isize == den.degree(),
        Code::VerificationFailed,
        "Laurent denominator",
    )?;
    let mut rational_part = k.zero();
    let mut terms = Vec::new();
    for (i, coefficient) in value.numerator().coefficients().iter().enumerate() {
        ctx.tick(1)?;
        if k.is_zero(coefficient) {
            continue;
        }
        if i == offset {
            rational_part = coefficient.clone();
            continue;
        }
        let power = BigInt::from(i as i64 - offset as i64);
        ctx.allocate(3)?;
        let scale = k.of_integer(ctx, &power)?;
        terms.push(LaurentTerm {
            argument: k.mul(ctx, g, &scale)?,
            coefficient: coefficient.clone(),
            power,
        });
    }
    Ok(Laurent { rational_part, terms })
}

/// The groups of equal arguments and the rational part (`normalizeSum`).
fn normalize_sum(ctx: &mut Ctx, k: &Qx, laurent: &Laurent) -> Res<(Vec<SumGroup>, QxElement)> {
    let mut groups: Vec<SumGroup> = Vec::new();
    ctx.allocate(2)?;
    for (i, term) in laurent.terms.iter().enumerate() {
        ctx.tick(1)?;
        match groups.iter_mut().find(|g| g.argument == term.argument) {
            Some(g) => {
                g.coefficient = k.add(ctx, &g.coefficient, &term.coefficient)?;
                ctx.allocate(1)?;
                g.indices.push(i);
            }
            None => {
                ctx.allocate(5)?;
                groups.push(SumGroup {
                    argument: term.argument.clone(),
                    indices: alloc::vec![i],
                    coefficient: term.coefficient.clone(),
                });
            }
        }
    }
    let mut rational_part = laurent.rational_part.clone();
    for g in &groups {
        ctx.tick(1)?;
        if k.is_zero(&g.argument) {
            rational_part = k.add(ctx, &rational_part, &g.coefficient)?;
        }
    }
    Ok((groups, rational_part))
}

/// The admission's variable: `h`, or `h1` when x is named `h` (`hyperexponentialVariable`).
fn sum_variable(k: &Qx) -> &'static str {
    if k.ring.variable == "h" { "h1" } else { "h" }
}

/// Integrates a Laurent polynomial term by term (`integrateExponentialSum`); a refused batch is an error here, as the
/// exponential decision demands.
pub fn integrate_sum(ctx: &mut Ctx, o: &FormalDomain, laurent: &Laurent) -> Res<ExpSum> {
    let k = &o.fractions;
    let (groups, rational_part) = normalize_sum(ctx, k, laurent)?;
    let active: Vec<usize> = (0..groups.len())
        .filter(|&i| !k.is_zero(&groups[i].argument) && !k.is_zero(&groups[i].coefficient))
        .collect();
    for &i in &active {
        ctx.tick(1)?;
        if scalar_value(&groups[i].argument).is_some() {
            return fail(Code::VerificationFailed, "one-family Laurent remainder refused");
        }
    }
    let mut components = Vec::new();
    let mut derivative = k.zero();
    ctx.allocate(active.len() as u64)?;
    if !active.is_empty() {
        let arguments: Vec<QxElement> = active.iter().map(|&i| groups[i].argument.clone()).collect();
        let Ok(Admitted::Field(admitted)) = build_exponential(ctx, k, sum_variable(k), &arguments)? else {
            return fail(Code::VerificationFailed, "one-family Laurent remainder refused");
        };
        for (i, exponent) in admitted.admission.exponents.iter().enumerate() {
            ctx.allocate(3)?;
            components.push(SumComponent {
                group: active[i],
                exponent: exponent.clone(),
            });
        }
        ctx.allocate(components.len() as u64)?;
        components.sort_by(|a, b| a.exponent.cmp(&b.exponent));
        derivative = admitted.admission.derivative;
    }
    let mut solved = Vec::new();
    let mut negative = false;
    ctx.allocate(1)?;
    for c in &components {
        ctx.tick(1)?;
        let scale = k.of_integer(ctx, &c.exponent)?;
        let target = k.mul(ctx, &scale, &derivative)?;
        let rde = solve_rde(ctx, k, &target, &groups[c.group].coefficient)?;
        ctx.allocate(3)?;
        let found = rde.particular.is_some();
        demand(
            !found || rde.homogeneous.is_empty(),
            Code::VerificationFailed,
            "nonunique sum coefficient",
        )?;
        solved.push(rde);
        if !found {
            negative = true;
            break;
        }
    }
    let rational = if negative {
        None
    } else {
        ctx.allocate(16)?;
        Some(rational_candidate(ctx, o, &rational_part)?)
    };
    Ok(ExpSum {
        groups,
        rational_part,
        components,
        derivative,
        solved,
        rational,
    })
}

#[cfg(test)]
mod tests;
