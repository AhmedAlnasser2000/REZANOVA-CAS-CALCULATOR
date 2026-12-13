// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The identity checks of an exponential antiderivative's certificate. This file is the whole replay path's
//! mathematics for exponential answers: it never computes an inverse, a unit analysis, Hermite reduction, residues or
//! a Risch solution (a test reads this source to keep it that way). Validating a modulus (monic, square-free),
//! recomputing a norm's resultant and recomputing the conditions are checks of the stated answer, not production.

use crate::admission::{FirstElement, FirstField};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand};
use crate::execution_input::ExponentialInput;
use crate::field::{RationalField, Ring};
use crate::first_primitive::{LogTermCertificate, argument_derivative, conditions, lift, residue_ring};
use crate::first_residue::LogTerm;
use crate::poly::{Poly, PolyRing, divide};
use crate::quotient::Quotient;
use crate::rational::Rational;
use crate::subresultant::resultant;

use super::ExponentialProof;

/// A log argument's scale is fixed, since a constant factor leaves its derivative unchanged: its coefficients are
/// polynomials in t; with positive degree in t, its leading coefficient in t is 1 (Lazard–Rioboo–Trager's monic
/// arguments); with degree 0 in t, it is a polynomial in x over Q[z], monic in x (the embedded rational terms').
fn canonical_argument(ctx: &mut Ctx, field: &FirstField, s: &Poly<FirstElement>) -> Res<()> {
    let fail = Code::VerificationFailed;
    let (r, k) = (field.ring(), field.base());
    let polynomial = s.coefficients().iter().all(|c| *c.denominator() == r.one());
    demand(polynomial, fail, "log argument coefficients must be polynomials in t")?;
    let dt = s
        .coefficients()
        .iter()
        .map(|c| c.numerator().degree())
        .max()
        .unwrap_or(-1);
    demand(dt >= 0, fail, "zero log argument")?;
    let leading = |ctx: &mut Ctx, index: usize, at: &dyn Fn(&FirstElement) -> Option<Rational>| -> Res<bool> {
        ctx.tick(s.coefficients().len() as u64)?;
        Ok(s.coefficients().iter().enumerate().all(|(j, c)| {
            let value = at(c).unwrap_or_else(Rational::zero);
            value == if j == index { Rational::one() } else { Rational::zero() }
        }))
    };
    if dt > 0 {
        let d = dt as usize;
        let one = k.one();
        ctx.tick(s.coefficients().len() as u64)?;
        let monic = s.coefficients().iter().enumerate().all(|(j, c)| {
            let lead = c.numerator().coefficient(d).cloned().unwrap_or_else(|| k.zero());
            lead == if j == 0 { one.clone() } else { k.zero() }
        });
        return demand(monic, fail, "log argument must be monic in t");
    }
    let constant = |c: &FirstElement| c.numerator().coefficient(0).cloned().unwrap_or_else(|| k.zero());
    let in_x = s.coefficients().iter().all(|c| constant(c).denominator().degree() == 0);
    demand(in_x, fail, "log argument coefficients must be polynomials in x")?;
    let dx = s
        .coefficients()
        .iter()
        .map(|c| constant(c).numerator().degree())
        .max()
        .unwrap_or(-1);
    demand(dx >= 0, fail, "zero log argument")?;
    let at = |c: &FirstElement| constant(c).numerator().coefficient(dx as usize).cloned();
    let monic = leading(ctx, 0, &at)?;
    demand(monic, fail, "log argument must be monic in x")
}

/// Checks one log term and its derivative certificate: the modulus monic and square-free over Q, the weight the
/// residue, the argument reduced and canonical, the norm the resultant, then S·S⁻¹ ≡ 1, h·S ≡ w·D(S) and the trace
/// of h by Newton sums. The trace is the term's derivative.
pub fn check_log_term(ctx: &mut Ctx, field: &FirstField, t: &LogTerm, c: &LogTermCertificate) -> Res<()> {
    let fail = Code::VerificationFailed;
    let qz = PolyRing::new(RationalField, "z")?;
    let residue = qz.x(ctx)?;
    let fz = residue_ring(field)?;
    let n = t.modulus.degree();
    let monic = n > 0 && qz.leading(&t.modulus)? == Rational::one();
    demand(monic, fail, "log modulus must be monic and nonconstant")?;
    // Q[z]/(q): this rejects a modulus that is not square-free (over Q, hence over Q(x)(t)).
    Quotient::new(ctx, qz.clone(), t.modulus.clone())?;
    // Each term sums c·log S(c) over the roots c of its modulus: the weight is the residue c, reduced.
    let weight = divide(ctx, &qz, &residue, &t.modulus)?.remainder;
    demand(t.weight == weight, fail, "log weight must be the residue")?;
    demand(t.argument.degree() < n, fail, "unreduced log argument")?;
    canonical_argument(ctx, field, &t.argument)?;
    // The norm is the stated condition; it must be the resultant and must not vanish.
    let lifted = lift(ctx, field, &fz, &t.modulus)?;
    let norm = resultant(ctx, &fz, &lifted, &t.argument)?;
    demand(!field.is_zero(&t.norm) && norm == t.norm, fail, "log norm")?;
    let algebra = Quotient {
        ring: fz.clone(),
        modulus: lifted,
    };
    let certified = c.inverse.degree() < n && c.log_derivative.degree() < n;
    demand(certified, fail, "unreduced derivative certificate")?;
    demand(
        algebra.mul(ctx, &t.argument, &c.inverse)? == fz.one(),
        fail,
        "log argument inverse identity",
    )?;
    let w = lift(ctx, field, &fz, &t.weight)?;
    let ds = argument_derivative(ctx, field, &fz, &t.argument)?;
    let ds = algebra.make(ctx, &ds)?;
    let left = algebra.mul(ctx, &c.log_derivative, &t.argument)?;
    let right = algebra.mul(ctx, &w, &ds)?;
    demand(left == right, fail, "weighted logarithmic derivative identity")?;
    demand(
        algebra.trace_by_newton_sums(ctx, &c.log_derivative)? == c.trace,
        fail,
        "trace Newton identity",
    )
}

/// Checks `proof` against the separately supplied integrand `e`: the binding, every term's identities, the
/// derivative's sum, the canonical forms and the conditions. Fails with a verification failure on any mismatch.
pub fn check_exponential(ctx: &mut Ctx, e: &ExponentialInput, proof: &ExponentialProof) -> Res<()> {
    let fail = Code::VerificationFailed;
    let (field, k) = (&e.field, e.field.base());
    let bound =
        proof.argument == e.admission.argument && proof.arguments == e.admission.arguments && proof.input == e.input;
    demand(bound, fail, "the proof belongs to another integrand")?;
    let (primitive, certificate) = (&proof.primitive, &proof.certificate);
    demand(
        certificate.terms.len() == primitive.terms.len(),
        fail,
        "certificate term coverage",
    )?;
    // An antiderivative is fixed only up to a constant: as in PORT1, the rational part's polynomial part (the t⁰
    // coefficient of the field part's polynomial part in t) has no constant term.
    let f = &primitive.field_part;
    let polynomial = divide(ctx, field.ring(), f.numerator(), f.denominator())?.quotient;
    if let Some(c0) = polynomial.coefficient(0) {
        let part = divide(ctx, &k.ring, c0.numerator(), c0.denominator())?.quotient;
        demand(
            part.coefficient(0).is_none_or(|c| c.is_zero()),
            fail,
            "the field part has a constant term",
        )?;
    }
    let mut sum = field.derive(ctx, f)?;
    for (t, c) in primitive.terms.iter().zip(&certificate.terms) {
        ctx.tick(1)?;
        check_log_term(ctx, field, t, c)?;
        sum = field.add(ctx, &sum, &c.trace)?;
    }
    demand(sum == certificate.derivative, fail, "certificate derivative")?;
    demand(
        sum == e.input,
        fail,
        "the antiderivative's derivative differs from the integrand",
    )?;
    let expected = conditions(ctx, e, Some(primitive))?;
    demand(expected == proof.conditions, fail, "conditions")
}
