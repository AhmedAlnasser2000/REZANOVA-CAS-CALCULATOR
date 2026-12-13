// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT2 G3a): independent verification of an exponential antiderivative (the Q(x)(t) counterpart of
//! [`crate::verify`]; TypeScript's `checkCompactExponentialCandidateWithin` with its `first-level-primitive-derivative`
//! rule).
//!
//! An answer F + Σ_{q(c)=0} w(c)·log S(c) is checked against a **separately supplied** integrand f ∈ Q(x)(t),
//! t = e^g, by exact differentiation: D(F) + Σ traces of w·D(S)·S⁻¹ in Q(x)(t)[z]/(q) must be f. So the
//! certificate holds, for each log term, S⁻¹ mod q, h = w·D(S)·S⁻¹ mod q and its trace, then the total derivative.
//!
//! [`certify_exponential`] computes that certificate (the inverses come from a unit analysis) and then checks it;
//! [`check_exponential`] checks a certificate, computed now or decoded from a saved proof, by identities alone.

use alloc::vec::Vec;

use crate::admission::{FirstElement, QxElement};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_decision::{ExpCandidate, ExpKind};
use crate::field::Ring;
use crate::first_primitive::{FirstCondition, FirstPrimitive, LogTermCertificate, certify_log_term};

pub mod check;

pub use check::{check_exponential, check_log_term};

/// The derivative certificate of an exponential antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpCertificate {
    /// One per log term, in term order.
    pub terms: Vec<LogTermCertificate>,
    /// D(field part) + Σ traces.
    pub derivative: FirstElement,
}

/// A verified exponential antiderivative: what binds it to its integrand, the answer, and its certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExponentialProof {
    /// g, the generator's argument (t = e^g).
    pub argument: QxElement,
    /// The admission's original arguments, each a multiple of g.
    pub arguments: Vec<QxElement>,
    /// The integrand f.
    pub input: FirstElement,
    /// The antiderivative.
    pub primitive: FirstPrimitive,
    /// Its conditions.
    pub conditions: Vec<FirstCondition>,
    /// Its derivative certificate.
    pub certificate: ExpCertificate,
}

/// Computes the derivative certificate of an elementary candidate for `e`, and checks the resulting proof.
pub fn certify_exponential(ctx: &mut Ctx, e: &ExponentialInput, candidate: &ExpCandidate) -> Res<ExponentialProof> {
    let (Some(primitive), ExpKind::Elementary) = (&candidate.primitive, candidate.kind) else {
        return fail(Code::InvalidInput, "not an elementary candidate");
    };
    let field = &e.field;
    let mut derivative = field.derive(ctx, &primitive.field_part)?;
    let mut terms = Vec::with_capacity(primitive.terms.len());
    for t in &primitive.terms {
        ctx.tick(1)?;
        let term = certify_log_term(ctx, field, t)?;
        derivative = field.add(ctx, &derivative, &term.trace)?;
        terms.push(term);
    }
    let proof = ExponentialProof {
        argument: e.admission.argument.clone(),
        arguments: e.admission.arguments.clone(),
        input: e.input.clone(),
        primitive: primitive.clone(),
        conditions: candidate.conditions.clone(),
        certificate: ExpCertificate { terms, derivative },
    };
    check_exponential(ctx, e, &proof)?;
    Ok(proof)
}
