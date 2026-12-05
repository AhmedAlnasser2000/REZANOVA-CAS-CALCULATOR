//! L4 (PORT3 G2b): the one-level logarithmic decision (port of `produceLogarithmicRationalCandidateWithin` in
//! `core/logarithmic-rational-decision.ts`, on the first-level parts PORT2 ported for exponentials).
//!
//! For f ∈ Q(x)(t), t = log a, in TypeScript's order:
//! 1. Hermite reduction in t ([`crate::first_hermite`]): f = D(field part) + polynomial part + residual. Nothing is
//!    special for a logarithm, so the whole denominator is normal.
//! 2. The residues ([`crate::first_residue`]): a nonconstant residue proves f non-elementary (`nonconstant-residue`).
//! 3. Otherwise the residues' logarithms L are differentiated, and polynomial part + residual − D(L) is a polynomial in
//!    t, reduced degree by degree ([`crate::log_polynomial`]). A top coefficient that limited integration cannot
//!    integrate proves f non-elementary (`polynomial-coefficient`).
//! 4. Otherwise what remains is in Q(x) and goes to PORT1's rational decision. f is elementary: the field part is
//!    Hermite's, plus the polynomial reduction's, plus the rational part's; the log terms are the residues' and then the
//!    rational part's, embedded in Q(x)(t).
//!
//! Every outcome carries TypeScript's conditions ([`crate::first_primitive::first_conditions`]).
//! [`check_log_candidate`] checks a candidate by its identities: Hermite's, the polynomial reduction's, the
//! remainder's, the conditions, and an elementary answer by exact differentiation. The certificates of the two
//! obstructions are G5's.

use alloc::vec::Vec;

use crate::admission::{FirstElement, QxElement};
use crate::decision::{Candidate, rational_candidate};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::first_hermite::{FirstHermite, check_first_hermite, first_hermite};
use crate::first_primitive::{
    Construction, FirstCondition, FirstPrimitive, embed_rational, first_conditions, log_derivative,
};
use crate::first_residue::{FirstResidue, first_residues};
use crate::log_admission::LogarithmicField;
use crate::log_polynomial::{PolynomialReduction, check_polynomial, reduce_polynomial};
use crate::primitive::FormalDomain;

/// The decision's outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogKind {
    /// An elementary antiderivative.
    Elementary,
    /// Non-elementary: a residue is not constant.
    NonconstantResidue,
    /// Non-elementary: a top coefficient of the polynomial part has no limited integral.
    PolynomialCoefficient,
}

impl LogKind {
    /// The TypeScript kind and obstruction.
    pub fn name(self) -> &'static str {
        match self {
            LogKind::Elementary => "elementary",
            LogKind::NonconstantResidue => "non-elementary:nonconstant-residue",
            LogKind::PolynomialCoefficient => "non-elementary:polynomial-coefficient",
        }
    }
}

/// What remains after the residues' logarithms, and its reduction (`LogarithmicRationalRemainder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogRemainder {
    /// The residues' log terms, with a zero field part.
    pub logarithms: FirstPrimitive,
    /// Their derivative.
    pub derivative: FirstElement,
    /// Polynomial part + residual − that derivative: a polynomial in t.
    pub polynomial: FirstElement,
    /// Its degree-by-degree reduction.
    pub reduction: PolynomialReduction,
}

/// The logarithmic decision's candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogCandidate {
    /// Hermite reduction in t.
    pub hermite: FirstHermite<QxElement>,
    /// The residues, when the residual is nonzero.
    pub residue: Option<FirstResidue>,
    /// The outcome.
    pub kind: LogKind,
    /// The polynomial remainder, unless a residue is nonconstant.
    pub remainder: Option<LogRemainder>,
    /// PORT1's decision on the remainder in Q(x), when elementary.
    pub rational: Option<Candidate>,
    /// Its antiderivative embedded in Q(x)(t), when elementary.
    pub embedding: Option<FirstPrimitive>,
    /// The antiderivative, when elementary.
    pub primitive: Option<FirstPrimitive>,
    /// The conditions.
    pub conditions: Vec<FirstCondition>,
}

/// The residues' log terms in order (`logarithmicResidueTerms`).
fn residue_terms(ctx: &mut Ctx, residue: Option<&FirstResidue>) -> Res<Vec<crate::first_residue::LogTerm>> {
    let Some(r) = residue else {
        return Ok(Vec::new());
    };
    ctx.allocate(r.terms.len() as u64)?;
    ctx.tick(r.terms.len() as u64)?;
    Ok(r.terms.clone())
}

/// The derivative of a field part and log terms.
fn derivative(ctx: &mut Ctx, log: &LogarithmicField, p: &FirstPrimitive) -> Res<FirstElement> {
    let field = &log.field;
    let mut out = field.derive(ctx, &p.field_part)?;
    for term in &p.terms {
        let d = log_derivative(ctx, field, term)?;
        out = field.add(ctx, &out, &d)?;
    }
    Ok(out)
}

/// The candidate antiderivative of `input` ∈ Q(x)(t), t = log a, or its non-elementarity obstruction.
pub fn log_candidate(
    ctx: &mut Ctx,
    o: &FormalDomain,
    log: &LogarithmicField,
    input: &FirstElement,
) -> Res<LogCandidate> {
    let field = &log.field;
    let construction = Construction::Logarithmic(&log.admission);
    let hermite = first_hermite(ctx, field, input)?;
    let residue = if field.is_zero(&hermite.residual) {
        None
    } else {
        Some(first_residues(ctx, field, &hermite.residual)?)
    };
    ctx.allocate(15)?;
    let mut candidate = LogCandidate {
        hermite,
        residue,
        kind: LogKind::NonconstantResidue,
        remainder: None,
        rational: None,
        embedding: None,
        primitive: None,
        conditions: Vec::new(),
    };
    if candidate.residue.as_ref().is_some_and(|r| r.nonconstant.is_some()) {
        candidate.conditions = first_conditions(ctx, field, construction, input, None)?;
        return Ok(candidate);
    }
    let terms = residue_terms(ctx, candidate.residue.as_ref())?;
    let logarithms = FirstPrimitive {
        field_part: field.zero(),
        terms,
    };
    let derived = derivative(ctx, log, &logarithms)?;
    let h = &candidate.hermite;
    let rest = field.add(ctx, &h.laurent, &h.residual)?;
    let polynomial = field.sub(ctx, &rest, &derived)?;
    let reduction = reduce_polynomial(ctx, field, &polynomial)?;
    if let Some(value) = &reduction.remainder {
        let rational = rational_candidate(ctx, o, value)?;
        let embedding = embed_rational(ctx, o, field, &rational)?;
        ctx.allocate((logarithms.terms.len() + embedding.terms.len()) as u64)?;
        let tail = field.add(ctx, &reduction.field_part, &embedding.field_part)?;
        let field_part = field.add(ctx, &candidate.hermite.field_part, &tail)?;
        let mut terms = logarithms.terms.clone();
        terms.extend(embedding.terms.iter().cloned());
        let primitive = FirstPrimitive { field_part, terms };
        candidate.conditions = first_conditions(ctx, field, construction, input, Some(&primitive))?;
        candidate.kind = LogKind::Elementary;
        candidate.rational = Some(rational);
        candidate.embedding = Some(embedding);
        candidate.primitive = Some(primitive);
    } else {
        candidate.conditions = first_conditions(ctx, field, construction, input, None)?;
        candidate.kind = LogKind::PolynomialCoefficient;
    }
    candidate.remainder = Some(LogRemainder {
        logarithms,
        derivative: derived,
        polynomial,
        reduction,
    });
    Ok(candidate)
}

/// Checks a candidate by its identities (see the module documentation).
pub fn check_log_candidate(ctx: &mut Ctx, log: &LogarithmicField, input: &FirstElement, c: &LogCandidate) -> Res<()> {
    let field = &log.field;
    let construction = Construction::Logarithmic(&log.admission);
    check_first_hermite(ctx, field, input, &c.hermite)?;
    demand(
        c.residue.is_none() == field.is_zero(&c.hermite.residual),
        Code::VerificationFailed,
        "residue coverage",
    )?;
    let nonconstant = c.residue.as_ref().is_some_and(|r| r.nonconstant.is_some());
    let primitive = match (c.kind, &c.remainder, &c.primitive) {
        (LogKind::NonconstantResidue, None, None) if nonconstant => None,
        (LogKind::PolynomialCoefficient, Some(r), None) if !nonconstant && r.reduction.failure.is_some() => None,
        (LogKind::Elementary, Some(r), Some(p)) if !nonconstant && r.reduction.failure.is_none() => Some(p),
        _ => return crate::execution::fail(Code::VerificationFailed, "logarithmic decision authority"),
    };
    if let Some(r) = &c.remainder {
        let terms = c.residue.as_ref().map_or(&[][..], |r| &r.terms[..]);
        demand(
            field.is_zero(&r.logarithms.field_part) && r.logarithms.terms == terms,
            Code::VerificationFailed,
            "residue logarithm assembly",
        )?;
        let derived = derivative(ctx, log, &r.logarithms)?;
        let rest = field.add(ctx, &c.hermite.laurent, &c.hermite.residual)?;
        let polynomial = field.sub(ctx, &rest, &derived)?;
        demand(
            derived == r.derivative && polynomial == r.polynomial && r.reduction.input == polynomial,
            Code::VerificationFailed,
            "polynomial remainder identity",
        )?;
        check_polynomial(ctx, field, &r.reduction)?;
    }
    if let Some(p) = primitive {
        let d = derivative(ctx, log, p)?;
        demand(d == *input, Code::VerificationFailed, "logarithmic antiderivative")?;
    }
    let expected = first_conditions(ctx, field, construction, input, primitive)?;
    demand(
        expected == c.conditions,
        Code::VerificationFailed,
        "retained logarithmic condition",
    )
}

#[cfg(test)]
mod tests;
