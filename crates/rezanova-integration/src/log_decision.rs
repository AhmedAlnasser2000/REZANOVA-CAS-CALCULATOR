// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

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
//! obstructions (PORT3 G5b) are a nonconstant residue's Brown chain ([`ResidueChain`]) and the failing coefficient's
//! limited integration with its evidence (PORT3 G5a); [`verify_log_candidate`] checks every outcome without producers.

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
    /// A nonconstant residue's certificate (PORT3 G5b).
    pub chain: Option<ResidueChain>,
}

/// A nonconstant residue's certificate over Q(x): the residual's normality, the residue resultant's Brown chain and
/// its leading coefficient (as PORT2's `ResidueCertificate`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidueChain {
    /// s and u with s·D + u·D′ = 1.
    pub normal: (crate::poly::Poly<QxElement>, crate::poly::Poly<QxElement>),
    /// The Brown chain of D and A − z·D′ over Q(x)[z].
    pub chain: Vec<crate::exp_certificate::ChainStep>,
    /// The resultant's leading coefficient.
    pub scalar: QxElement,
}

/// The certificate of a nonconstant residue of `residual`.
fn residue_chain(ctx: &mut Ctx, field: &crate::admission::FirstField, residual: &FirstElement) -> Res<ResidueChain> {
    let d = residual.denominator();
    let dn = field.total_derivative(ctx, d)?;
    let normal = crate::poly::extended_gcd(ctx, field.ring(), d, &dn)?;
    demand(
        normal.gcd == field.ring().one(),
        Code::VerificationFailed,
        "residual normality",
    )?;
    let pair = crate::first_residue::residue_inputs(ctx, field, residual, &dn)?;
    let (chain, resultant) = crate::exp_certificate::residue_chain(ctx, field, &pair)?;
    let scalar = crate::first_residue::elimination_ring(field)?
        .base
        .leading(&resultant)?;
    Ok(ResidueChain {
        normal: (normal.s, normal.t),
        chain,
        scalar,
    })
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
        chain: None,
    };
    if candidate.residue.as_ref().is_some_and(|r| r.nonconstant.is_some()) {
        candidate.chain = Some(residue_chain(ctx, field, &candidate.hermite.residual)?);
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

/// Checks a candidate and its certificates without producers: [`check_log_candidate`]'s identities, every polynomial
/// step's limited integration by its evidence, and a nonconstant residue by its chain (the resultant's normalization
/// and the first coefficient with a nonzero derivative).
pub fn verify_log_candidate(ctx: &mut Ctx, log: &LogarithmicField, input: &FirstElement, c: &LogCandidate) -> Res<()> {
    const FAIL: Code = Code::VerificationFailed;
    check_log_candidate(ctx, log, input, c)?;
    let field = &log.field;
    let k = field.base();
    if let Some(r) = &c.remainder {
        let generators = [field.log_derivative()?.clone()];
        for step in &r.reduction.steps {
            crate::limited::verify_limited(ctx, k, &step.leading, &generators, &step.limited)?;
        }
    }
    let nonconstant = c.residue.as_ref().and_then(|r| r.nonconstant.map(|i| (i, r)));
    let Some((witness, residue)) = nonconstant else {
        return demand(c.chain.is_none(), FAIL, "extraneous residue certificate");
    };
    let Some(chain) = &c.chain else {
        return crate::execution::fail(FAIL, "nonconstant residue certificate");
    };
    let residual = &c.hermite.residual;
    let (a, d) = (residual.numerator(), residual.denominator());
    demand(!a.is_zero() && a.degree() < d.degree(), FAIL, "proper nonzero residual")?;
    let r = field.ring();
    let dn = field.total_derivative(ctx, d)?;
    let sd = r.mul(ctx, &chain.normal.0, d)?;
    let ud = r.mul(ctx, &chain.normal.1, &dn)?;
    demand(r.add(ctx, &sd, &ud)? == r.one(), FAIL, "residual normality")?;
    let pair = crate::first_residue::residue_inputs(ctx, field, residual, &dn)?;
    let elimination = crate::first_residue::elimination_ring(field)?;
    let resultant = crate::exp_certificate::check::chain_resultant(ctx, &elimination, &pair.0, &pair.1, &chain.chain)?;
    let kz = &elimination.base;
    demand(resultant.degree() == d.degree(), FAIL, "residue resultant degree")?;
    let monic = &residue.monic;
    let normalized = !k.is_zero(&chain.scalar) && kz.leading(monic)? == k.one();
    demand(
        normalized && kz.scale(ctx, monic, &chain.scalar)? == resultant,
        FAIL,
        "normalized residue resultant",
    )?;
    demand(
        witness < monic.coefficients().len(),
        FAIL,
        "nonconstant residue witness",
    )?;
    for (i, coefficient) in monic.coefficients().iter().enumerate().take(witness + 1) {
        let constant = k.is_zero(&k.derive(ctx, coefficient)?);
        demand(constant == (i < witness), FAIL, "nonconstant residue witness")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
