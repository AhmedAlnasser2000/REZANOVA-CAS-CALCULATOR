// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (G2): the rational decision's candidate (port of `core/rational-decision-internal.ts` and the producing side
//! of `core/rational-elementary-evidence.ts`).
//!
//! Every rational function over Q has an elementary antiderivative. The candidate is:
//! - Hermite's rational part;
//! - plus the Lazard–Rioboo–Trager root-log terms of the residual, in factor-first component order;
//! - with the conditions the answer keeps: the input's denominator, the rational part's denominator and each log
//!   norm.
//!
//! It carries no claim yet that its derivative is the input: that is the verifier's job (G3).

use alloc::vec::Vec;

use crate::execution::{Ctx, Res};
use crate::field::Ring;
use crate::hermite::hermite_reduce;
use crate::lrt::lrt_reduce;
use crate::normalize::{Normalization, NormalizationInput, QFraction, normalize};
use crate::primitive::{FormalDomain, QPoly, RootLogTerm};

/// The nonvanishing conditions of a rational antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conditions {
    /// The input's (monic) denominator.
    pub input_denominator: QPoly,
    /// The rational part's denominator.
    pub rational_denominator: QPoly,
    /// Each root-log term's norm, in term order.
    pub log_norms: Vec<QPoly>,
}

/// A computed, not yet verified, rational antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    /// The integrand.
    pub input: QFraction,
    /// The rational part (polynomial part with zero constant term, plus proper fractions).
    pub rational_part: QFraction,
    /// The root-log terms.
    pub terms: Vec<RootLogTerm>,
    /// The conditions.
    pub conditions: Conditions,
}

/// The candidate antiderivative of `input` in Q(x).
pub fn rational_candidate(ctx: &mut Ctx, o: &FormalDomain, input: &QFraction) -> Res<Candidate> {
    let hermite = hermite_reduce(ctx, &o.fractions, input)?;
    let terms = if o.fractions.is_zero(&hermite.residual) {
        Vec::new()
    } else {
        lrt_reduce(ctx, o, &hermite.residual)?
    };
    ctx.allocate(terms.len() as u64 + 10)?;
    let conditions = Conditions {
        input_denominator: input.denominator().clone(),
        rational_denominator: hermite.rational_part.denominator().clone(),
        log_norms: terms.iter().map(|t| t.norm.clone()).collect(),
    };
    Ok(Candidate {
        input: input.clone(),
        rational_part: hermite.rational_part,
        terms,
        conditions,
    })
}

/// Normalizes the lowered integrand and produces its candidate antiderivative.
pub fn integrate_rational(
    ctx: &mut Ctx,
    o: &FormalDomain,
    input: &NormalizationInput,
) -> Res<(Normalization, Candidate)> {
    let normalization = normalize(ctx, &o.fractions, input)?;
    let candidate = rational_candidate(ctx, o, &normalization.integrand)?;
    Ok((normalization, candidate))
}
