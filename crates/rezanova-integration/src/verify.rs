// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (G3): independent verification of a rational antiderivative (the Rust counterpart of
//! `core/primitive-verification-internal.ts` and `core/rational-proof-arithmetic.ts`).
//!
//! A candidate is checked against a **separately supplied** target integrand by exact differentiation. The
//! derivative of Σ_{q(a)=0} w(a)·log S(a, x) is the trace, in Q(x)[a]/(q), of w·S′·S⁻¹ (S′ = ∂S/∂x). So the
//! verifier needs:
//! - for each term, the inverse of S modulo q, the log-derivative h = w·S′·S⁻¹, and its trace;
//! - then rational part′ + Σ traces, which must equal the target.
//!
//! [`certify_rational`] computes that certificate and then checks it; [`check_rational`] checks a certificate
//! (computed now, or decoded from a saved proof) by identities alone: multiplications, reductions and power sums,
//! never an inverse, a GCD-based unit analysis, Hermite or LRT. Arithmetic is in canonical Q(x), so the
//! TypeScript kernel's shared-denominator proof arithmetic is not needed.

use alloc::vec::Vec;

use crate::decision::Candidate;
use crate::execution::{Code, Ctx, Res, fail};
use crate::field::{RationalField, Ring};
use crate::normalize::QFraction;
use crate::poly::{Poly, PolyRing};
use crate::primitive::{FormalDomain, QPoly, QPolyPoly};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational_function::FractionField;

pub mod check;

pub use check::check_rational;

/// A polynomial in the residue variable a over Q(x).
pub type QxPoly = Poly<QFraction>;

/// The derivative certificate of one root-log term.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TermCertificate {
    /// S⁻¹ modulo q, reduced.
    pub inverse: QxPoly,
    /// h = w·S′·S⁻¹ modulo q, reduced.
    pub log_derivative: QxPoly,
    /// The trace of h: the term's derivative.
    pub trace: QFraction,
}

/// The derivative certificate of a whole candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// One per root-log term, in term order.
    pub terms: Vec<TermCertificate>,
    /// rational part′ + Σ traces.
    pub derivative: QFraction,
}

/// Q(x)[a], the residue variable over Q(x).
pub fn residue_ring(o: &FormalDomain) -> Res<PolyRing<FractionField<RationalField>>> {
    PolyRing::new(o.fractions.clone(), &o.z.variable)
}

/// A polynomial in a over Q, with its coefficients read in Q(x).
pub fn lift_residue(
    ctx: &mut Ctx,
    o: &FormalDomain,
    ra: &PolyRing<FractionField<RationalField>>,
    p: &QPoly,
) -> Res<QxPoly> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        out.push(o.fractions.from_coefficient(ctx, c.clone())?);
    }
    ra.make(ctx, out)
}

/// A log argument (a polynomial in x over Q[a]) read as a polynomial in a over Q(x).
pub fn lift_argument(
    ctx: &mut Ctx,
    o: &FormalDomain,
    ra: &PolyRing<FractionField<RationalField>>,
    s: &QPolyPoly,
) -> Res<QxPoly> {
    let transposed = o.transpose(ctx, s)?;
    let coefficients = transposed
        .coefficients()
        .iter()
        .map(|c| o.fractions.from_poly(c.clone()))
        .collect();
    ra.make(ctx, coefficients)
}

/// The certificate of one root-log term, the sum of w(a)·log S(a, x) over the roots a of `modulus`: S⁻¹, h and the
/// trace, which is the term's derivative.
pub fn certify_term(
    ctx: &mut Ctx,
    o: &FormalDomain,
    ra: &PolyRing<FractionField<RationalField>>,
    modulus: &QPoly,
    weight: &QPoly,
    argument: &QPolyPoly,
) -> Res<TermCertificate> {
    let q = lift_residue(ctx, o, ra, modulus)?;
    let algebra = Quotient::new(ctx, ra.clone(), q)?;
    let lifted = lift_argument(ctx, o, ra, argument)?;
    let s = algebra.make(ctx, &lifted)?;
    let UnitAnalysis::Unit { inverse, .. } = algebra.analyze_unit(ctx, &s)? else {
        return fail(Code::VerificationFailed, "a nonzero norm must give a unit log argument");
    };
    let w = lift_residue(ctx, o, ra, weight)?;
    let w = algebra.make(ctx, &w)?;
    let ds = o.arguments.derivative(ctx, argument)?;
    let ds = lift_argument(ctx, o, ra, &ds)?;
    let ds = algebra.make(ctx, &ds)?;
    let wds = algebra.mul(ctx, &w, &ds)?;
    let log_derivative = algebra.mul(ctx, &wds, &inverse)?;
    let trace = algebra.trace(ctx, &log_derivative)?;
    Ok(TermCertificate {
        inverse,
        log_derivative,
        trace,
    })
}

/// Computes the derivative certificate of `candidate` and checks it against `target`.
pub fn certify_rational(
    ctx: &mut Ctx,
    o: &FormalDomain,
    target: &QFraction,
    candidate: &Candidate,
) -> Res<Certificate> {
    let ra = residue_ring(o)?;
    let mut derivative = o.fractions.derivative(ctx, &candidate.rational_part)?;
    let mut terms = Vec::with_capacity(candidate.terms.len());
    for t in &candidate.terms {
        ctx.tick(1)?;
        let term = certify_term(ctx, o, &ra, &t.modulus, &t.weight, &t.argument)?;
        derivative = o.fractions.add(ctx, &derivative, &term.trace)?;
        terms.push(term);
    }
    let certificate = Certificate { terms, derivative };
    check_rational(ctx, o, target, candidate, &certificate)?;
    Ok(certificate)
}
