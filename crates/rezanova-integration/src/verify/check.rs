// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The identity checks of a rational antiderivative's certificate. This file is the whole replay path's
//! mathematics: it never computes an inverse, a unit analysis, Hermite or LRT (a test reads this source to keep
//! it that way). Validating a modulus (monic, square-free) and recomputing a norm's resultant are checks of the
//! stated answer, not production.

use crate::decision::Candidate;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::normalize::QFraction;
use crate::poly::divide;
use crate::quotient::Quotient;
use crate::rational::Rational;
use crate::subresultant::resultant;

use super::{Certificate, lift_argument, lift_residue, residue_ring};
use crate::primitive::FormalDomain;

/// Checks `certificate` for `candidate` against the separately supplied `target`: every term's identities, the
/// derivative's sum, and the conditions. Fails with a verification failure on any mismatch.
pub fn check_rational(
    ctx: &mut Ctx,
    o: &FormalDomain,
    target: &QFraction,
    candidate: &Candidate,
    certificate: &Certificate,
) -> Res<()> {
    let fail = Code::VerificationFailed;
    demand(
        candidate.input == *target,
        fail,
        "candidate integrand differs from the target",
    )?;
    demand(
        certificate.terms.len() == candidate.terms.len(),
        fail,
        "certificate term coverage",
    )?;
    // The answer must be canonical, not merely correct: an antiderivative is fixed only up to a constant, and a log
    // argument only up to a constant factor. As in the TypeScript kernel, the polynomial part has no constant term,
    // every log argument is monic in x, and every weight is the residue itself.
    let r = &candidate.rational_part;
    let polynomial = divide(ctx, &o.x, r.numerator(), r.denominator())?.quotient;
    demand(
        polynomial.coefficient(0).is_none_or(|c| c.is_zero()),
        fail,
        "polynomial part has a constant term",
    )?;
    let residue = o.z.x(ctx)?;
    for t in &candidate.terms {
        demand(
            o.arguments.leading(&t.argument)? == o.z.one(),
            fail,
            "log argument must be monic in x",
        )?;
        // Each term sums a·log S(a, x) over the roots a of its modulus: the weight is the residue a, reduced.
        let weight = divide(ctx, &o.z, &residue, &t.modulus)?.remainder;
        demand(t.weight == weight, fail, "log weight must be the residue")?;
    }
    let ra = residue_ring(o)?;
    let mut sum = o.fractions.derivative(ctx, &candidate.rational_part)?;
    for (t, c) in candidate.terms.iter().zip(&certificate.terms) {
        ctx.tick(1)?;
        let n = t.modulus.degree();
        let monic = n > 0 && o.z.leading(&t.modulus)? == Rational::one();
        demand(monic, fail, "log modulus must be monic and nonconstant")?;
        let reduced = t.weight.degree() < n && t.argument.coefficients().iter().all(|a| a.degree() < n);
        demand(reduced, fail, "unreduced log term")?;
        // The norm is the stated condition; it must be the resultant and must not vanish.
        let mut lifted = alloc::vec::Vec::with_capacity(t.modulus.coefficients().len());
        for a in t.modulus.coefficients() {
            lifted.push(o.x.constant(ctx, a.clone())?);
        }
        let lifted = o.elimination.make(ctx, lifted)?;
        let transposed = o.transpose(ctx, &t.argument)?;
        let norm = resultant(ctx, &o.elimination, &lifted, &transposed)?;
        demand(!t.norm.is_zero() && norm == t.norm, fail, "log norm")?;
        // Q(x)[a]/(q): this also rejects a modulus that is not square-free.
        let q = lift_residue(ctx, o, &ra, &t.modulus)?;
        let algebra = Quotient::new(ctx, ra.clone(), q)?;
        let s = lift_argument(ctx, o, &ra, &t.argument)?;
        let s = algebra.make(ctx, &s)?;
        let certified = c.inverse.degree() < n && c.log_derivative.degree() < n;
        demand(certified, fail, "unreduced derivative certificate")?;
        demand(
            algebra.mul(ctx, &s, &c.inverse)? == ra.one(),
            fail,
            "log argument inverse identity",
        )?;
        let w = lift_residue(ctx, o, &ra, &t.weight)?;
        let w = algebra.make(ctx, &w)?;
        let ds = o.arguments.derivative(ctx, &t.argument)?;
        let ds = lift_argument(ctx, o, &ra, &ds)?;
        let ds = algebra.make(ctx, &ds)?;
        let left = algebra.mul(ctx, &c.log_derivative, &s)?;
        let right = algebra.mul(ctx, &w, &ds)?;
        demand(left == right, fail, "weighted logarithmic derivative identity")?;
        demand(
            algebra.trace_by_newton_sums(ctx, &c.log_derivative)? == c.trace,
            fail,
            "trace Newton identity",
        )?;
        sum = o.fractions.add(ctx, &sum, &c.trace)?;
    }
    demand(sum == certificate.derivative, fail, "certificate derivative")?;
    demand(sum == *target, fail, "candidate derivative differs from the target")?;
    let k = &candidate.conditions;
    demand(
        k.input_denominator == *target.denominator(),
        fail,
        "input denominator condition",
    )?;
    demand(
        k.rational_denominator == *candidate.rational_part.denominator(),
        fail,
        "rational denominator condition",
    )?;
    let norms = k.log_norms.len() == candidate.terms.len()
        && k.log_norms.iter().zip(&candidate.terms).all(|(a, t)| *a == t.norm);
    demand(norms, fail, "log norm conditions")
}
