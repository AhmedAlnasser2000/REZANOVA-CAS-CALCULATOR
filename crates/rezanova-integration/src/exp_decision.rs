//! L4 (PORT2 G2b): the exponential decision's candidate (port of `produceExponentialRationalCandidateWithin` in
//! `core/exponential-rational-decision.ts`, with the log terms' derivative of `first-level-rational-primitive.ts`, the
//! rational embedding of `first-level-rational-bridge.ts` and the conditions of `first-level-rational-conditions.ts`).
//!
//! For f ∈ Q(x)(t), t = e^g, in TypeScript's order:
//! 1. Hermite reduction in t (G2a): f = D(field part) + Laurent part + residual.
//! 2. The residues (G2a): a nonconstant residue proves f non-elementary (`nonconstant-residue`).
//! 3. Otherwise the residues' logarithms L are differentiated (the trace of w·D(S)/S in Q(x)(t)[z]/(q)), and
//!    Laurent part + residual − D(L) is a Laurent polynomial in t, integrated term by term (`exp_sum`). A Risch
//!    equation without a rational solution proves f non-elementary (`laurent`).
//! 4. Otherwise f is elementary: the field part is Hermite's, plus the rational part's, plus Σ y_k·t^k; the log terms
//!    are the residues' and then the rational part's, embedded in Q(x)(t).
//!
//! Every outcome carries TypeScript's conditions ([`crate::exp_primitive`]). The candidate is not checked here: that is
//! [`crate::exp_verify`]'s.

use alloc::vec::Vec;

use crate::admission::{ExpElement, ExpField, QxElement};
use crate::decision::Candidate;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_hermite::{ExpHermite, exp_hermite};
use crate::exp_primitive::conditions;
pub use crate::exp_primitive::{Category, ExpCondition, ExpPrimitive, log_derivative};
use crate::exp_residue::{ExpResidue, exp_residues, log_term};
use crate::exp_sum::{ExpSum, Laurent, extract_laurent, integrate_sum};
use crate::field::Ring;
use crate::poly::PolyRing;
use crate::primitive::FormalDomain;

/// The decision's outcome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExpKind {
    /// An elementary antiderivative.
    Elementary,
    /// Non-elementary: a residue is not constant.
    NonconstantResidue,
    /// Non-elementary: a Laurent coefficient's Risch equation has no rational solution.
    Laurent,
}

impl ExpKind {
    /// The TypeScript kind and obstruction.
    pub fn name(self) -> &'static str {
        match self {
            ExpKind::Elementary => "elementary",
            ExpKind::NonconstantResidue => "non-elementary:nonconstant-residue",
            ExpKind::Laurent => "non-elementary:laurent",
        }
    }
}

/// What remains after the residues' logarithms, and its term-by-term integration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpRemainder {
    /// The derivative of the residues' logarithms.
    pub derivative: ExpElement,
    /// Laurent part + residual − that derivative.
    pub value: ExpElement,
    /// The value as a Laurent polynomial.
    pub laurent: Laurent,
    /// Its integration.
    pub sum: ExpSum,
}

/// The exponential decision's candidate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExpCandidate {
    /// Hermite reduction in t.
    pub hermite: ExpHermite<QxElement>,
    /// The residues, when the residual is nonzero.
    pub residue: Option<ExpResidue>,
    /// The outcome.
    pub kind: ExpKind,
    /// The Laurent remainder, unless a residue is nonconstant.
    pub remainder: Option<ExpRemainder>,
    /// The rational part's antiderivative embedded in Q(x)(t), when elementary.
    pub embedding: Option<ExpPrimitive>,
    /// The antiderivative, when elementary.
    pub primitive: Option<ExpPrimitive>,
    /// The conditions.
    pub conditions: Vec<ExpCondition>,
}

/// PORT1's rational antiderivative embedded in Q(x)(t) (`embedRationalPrimitive`).
fn embed_rational(ctx: &mut Ctx, o: &FormalDomain, field: &ExpField, source: &Candidate) -> Res<ExpPrimitive> {
    let k = field.base();
    let field_part = field.embed(ctx, source.rational_part.clone())?;
    let fz = PolyRing::new(field.clone(), &o.z.variable)?;
    ctx.allocate(source.terms.len() as u64)?;
    let mut terms = Vec::with_capacity(source.terms.len());
    for term in &source.terms {
        let transposed = o.transpose(ctx, &term.argument)?;
        ctx.allocate(transposed.coefficients().len() as u64)?;
        let mut coefficients = Vec::with_capacity(transposed.coefficients().len());
        for c in transposed.coefficients() {
            coefficients.push(field.embed(ctx, k.from_poly(c.clone()))?);
        }
        let argument = fz.make(ctx, coefficients)?;
        terms.push(log_term(ctx, field, &o.z, &term.modulus, &term.weight, &argument)?);
    }
    Ok(ExpPrimitive { field_part, terms })
}

/// Σ y_k·t^k over the solved components (`reconstructExponentialSum`).
fn reconstruct(ctx: &mut Ctx, field: &ExpField, laurent: &Laurent, sum: &ExpSum) -> Res<ExpElement> {
    demand(
        sum.solved.len() == laurent.terms.len(),
        Code::VerificationFailed,
        "Laurent solved coverage",
    )?;
    ctx.allocate(laurent.terms.len() as u64)?;
    let t = field.generator(ctx)?;
    let mut out = field.zero();
    for (component, rde) in sum.components.iter().zip(&sum.solved) {
        ctx.tick(1)?;
        let group = &sum.groups[component.group];
        let (Some(y), [index]) = (&rde.particular, group.indices.as_slice()) else {
            return fail(Code::VerificationFailed, "Laurent coefficient correspondence");
        };
        let y = field.embed(ctx, y.clone())?;
        let power = field.power(ctx, &t, &laurent.terms[*index].power)?;
        let term = field.mul(ctx, &y, &power)?;
        out = field.add(ctx, &out, &term)?;
    }
    Ok(out)
}

/// The candidate antiderivative of an integrand in Q(x)(t), or its non-elementarity obstruction.
pub fn exp_candidate(ctx: &mut Ctx, o: &FormalDomain, e: &ExponentialInput) -> Res<ExpCandidate> {
    let field = &e.field;
    let hermite = exp_hermite(ctx, field, &e.input)?;
    let residue = if field.is_zero(&hermite.residual) {
        None
    } else {
        Some(exp_residues(ctx, field, &hermite.residual)?)
    };
    ctx.allocate(12)?;
    let mut candidate = ExpCandidate {
        hermite,
        kind: ExpKind::NonconstantResidue,
        remainder: None,
        embedding: None,
        primitive: None,
        conditions: Vec::new(),
        residue,
    };
    if candidate.residue.as_ref().is_some_and(|r| r.nonconstant.is_some()) {
        candidate.conditions = conditions(ctx, e, None)?;
        return Ok(candidate);
    }
    let terms = candidate.residue.as_ref().map_or_else(Vec::new, |r| r.terms.clone());
    let mut derivative = field.zero();
    for term in &terms {
        let d = log_derivative(ctx, field, term)?;
        derivative = field.add(ctx, &derivative, &d)?;
    }
    let h = &candidate.hermite;
    let rest = field.add(ctx, &h.laurent, &h.residual)?;
    let value = field.sub(ctx, &rest, &derivative)?;
    let laurent = extract_laurent(ctx, field.base(), &e.admission.argument, &value)?;
    let sum = integrate_sum(ctx, o, &laurent)?;
    if let Some(rational) = &sum.rational {
        let embedding = embed_rational(ctx, o, field, rational)?;
        let exponential = reconstruct(ctx, field, &laurent, &sum)?;
        ctx.allocate((terms.len() + embedding.terms.len()) as u64)?;
        let rest = field.add(ctx, &embedding.field_part, &exponential)?;
        let field_part = field.add(ctx, &candidate.hermite.field_part, &rest)?;
        let mut all = terms;
        all.extend(embedding.terms.iter().cloned());
        let primitive = ExpPrimitive { field_part, terms: all };
        candidate.conditions = conditions(ctx, e, Some(&primitive))?;
        candidate.kind = ExpKind::Elementary;
        candidate.embedding = Some(embedding);
        candidate.primitive = Some(primitive);
    } else {
        candidate.conditions = conditions(ctx, e, None)?;
        candidate.kind = ExpKind::Laurent;
    }
    candidate.remainder = Some(ExpRemainder {
        derivative,
        value,
        laurent,
        sum,
    });
    Ok(candidate)
}
