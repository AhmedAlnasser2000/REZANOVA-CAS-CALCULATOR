// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT2 G3b): certificates that an integrand in Q(x)(t), t = e^g, has no elementary antiderivative, and their
//! producer. Owner decision (2026-12-04): a saved non-elementarity proof holds the claim plus its certificates, and
//! reopening checks identities only ([`check_nonelementary`]).
//!
//! Each certificate holds what soundness needs (TypeScript's LRT-selection evidence is not needed, so not stored):
//! - **A nonconstant residue** ([`ResidueCertificate`]): f = D(F) + L + A/D with L's denominator a power of t,
//!   deg A < deg D, t ∤ D and D normal (s·D + u·D(D) = 1). Then R(z) = res_t(D, A − z·D(D)), certified step by
//!   step by its Brown chain, has a root that is not constant: a coefficient of R/lc(R) has a nonzero derivative. By
//!   the residue criterion, f has no elementary antiderivative.
//! - **A Laurent coefficient** ([`LaurentCertificate`]): f = D(F) + Σ log-term derivatives + Σ c_k·t^k, the logs
//!   with G3a's derivative certificates. Then f is elementary-integrable only if every y′ + k·g′·y = c_k (k ≠ 0) has a
//!   solution in Q(x), and the certificate shows one that has none ([`RdeCertificate`]).

use alloc::boxed::Box;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, QxElement};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_decision::{ExpCandidate, ExpKind};
use crate::field::Ring;
use crate::first_primitive::{FirstCondition, LogTermCertificate, certify_log_term};
use crate::first_residue::{LogTerm, elimination_ring, residue_inputs};
use crate::poly::{Bezout, Poly, extended_gcd};
use crate::rational::Rational;
use crate::rde::{Rde, Triple};
use crate::square_free::SquareFree;
use crate::subresultant::subresultants;

pub mod check;

pub use check::check_nonelementary;

/// One step of the Brown chain: pseudo-quotient, next remainder, and its negative principal coefficient, over a base
/// whose elements are `E` (Q(x) by default; tower levels since PORT3 G5b).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChainStep<E = QxElement> {
    /// The pseudo-quotient.
    pub quotient: Poly<Poly<E>>,
    /// The next remainder (the pseudo-remainder over Brown's divisor).
    pub next: Poly<Poly<E>>,
    /// Brown's negative principal coefficient for `next`; `None` at the end.
    pub principal: Option<Poly<E>>,
}

/// A Brown chain with the resultant it proves.
pub type Chain<E> = (Vec<ChainStep<E>>, Poly<E>);

/// The Brown chain of the residue resultant's inputs over K[z], with the resultant (a producer).
pub fn residue_chain<F: crate::differential::RationalBase>(
    ctx: &mut Ctx,
    field: &crate::differential::Monomial<F>,
    pair: &crate::first_residue::EliminationPair<F::E>,
) -> Res<Chain<F::E>> {
    let elimination = elimination_ring(field)?;
    let prs = subresultants(ctx, &elimination, &pair.0, &pair.1)?;
    let chain = prs
        .steps
        .into_iter()
        .map(|s| ChainStep {
            quotient: s.pseudo.quotient,
            next: s.next,
            principal: s.negative_principal,
        })
        .collect();
    Ok((chain, prs.resultant))
}

/// A nonconstant residue.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResidueCertificate {
    /// Hermite's field part F.
    pub field_part: FirstElement,
    /// Hermite's Laurent part L (its denominator is a power of t).
    pub laurent: FirstElement,
    /// Hermite's residual A/D.
    pub residual: FirstElement,
    /// s and u with s·D + u·D(D) = 1.
    pub normal: (Poly<QxElement>, Poly<QxElement>),
    /// The Brown chain of D and A − z·D(D) over Q(x)[z].
    pub chain: Vec<ChainStep>,
    /// The resultant's leading coefficient.
    pub scalar: QxElement,
    /// The resultant made monic.
    pub monic: Poly<QxElement>,
    /// The first coefficient of `monic` with a nonzero derivative.
    pub witness: usize,
}

/// A Risch equation y′ + a·y = b with no solution in Q(x).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RdeCertificate {
    /// A·y′ + B·y = C, proportional to (1, a, b).
    pub cleared: Triple,
    /// A's square-free decomposition.
    pub decomposition: SquareFree<Rational>,
    /// u and v with u·P + v·P′ = 1 for P the product of the factors.
    pub square_free: (Poly<Rational>, Poly<Rational>),
    /// Per block p^s, the gcds of the remaining part with B's Hasse derivatives, with Bezout cofactors.
    pub splits: Vec<Vec<Bezout<Rational>>>,
    /// The polynomial equation for P = U·y, proportional to (A·U, B·U − A·U′, C·U²).
    pub polynomial: Triple,
    /// A row combination of the coefficient system that vanishes on every column and is 1 on the right-hand side.
    pub witness: Vec<Rational>,
}

/// A Laurent coefficient whose Risch equation has no rational solution.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaurentCertificate {
    /// Hermite's field part F.
    pub field_part: FirstElement,
    /// The residues' log terms.
    pub logs: Vec<LogTerm>,
    /// Their derivative certificates.
    pub certificates: Vec<LogTermCertificate>,
    /// k ≠ 0, the power whose coefficient fails.
    pub power: BigInt,
    /// The failing equation's certificate.
    pub rde: RdeCertificate,
}

/// Why the integrand has no elementary antiderivative.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Obstruction {
    /// A residue is not constant.
    Residue(Box<ResidueCertificate>),
    /// A Laurent coefficient's Risch equation has no rational solution.
    Laurent(Box<LaurentCertificate>),
}

/// A verified non-elementarity proof: what binds it to its integrand, the conditions, and the certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NonElementaryProof {
    /// g (t = e^g).
    pub argument: QxElement,
    /// The admission's original arguments.
    pub arguments: Vec<QxElement>,
    /// The integrand f.
    pub input: FirstElement,
    /// The input's conditions.
    pub conditions: Vec<FirstCondition>,
    /// The certificate.
    pub obstruction: Obstruction,
}

/// u and v with u·P + v·P′ = 1, for P the product of a square-free decomposition's factors.
fn square_free_bezout(
    ctx: &mut Ctx,
    r: &crate::poly::PolyRing<crate::field::RationalField>,
    sf: &SquareFree<Rational>,
) -> Res<(Poly<Rational>, Poly<Rational>)> {
    let mut p = r.one();
    for f in &sf.factors {
        p = r.mul(ctx, &p, &f.factor)?;
    }
    let dp = r.derivative(ctx, &p)?;
    let b = extended_gcd(ctx, r, &p, &dp)?;
    demand(b.gcd == r.one(), Code::VerificationFailed, "square-free factors")?;
    Ok((b.s, b.t))
}

pub(crate) fn rde_certificate(ctx: &mut Ctx, k: &crate::admission::Qx, rde: &Rde) -> Res<RdeCertificate> {
    let Some(witness) = rde.witness.clone() else {
        return fail(Code::VerificationFailed, "a solved Risch equation is no obstruction");
    };
    Ok(RdeCertificate {
        cleared: rde.cleared.clone(),
        square_free: square_free_bezout(ctx, &k.ring, &rde.decomposition)?,
        decomposition: rde.decomposition.clone(),
        splits: rde.splits.clone(),
        polynomial: rde.polynomial.clone(),
        witness,
    })
}

/// The certificate of a nonconstant residue, from Hermite's parts and the residue resultant's chain.
fn residue_certificate(ctx: &mut Ctx, e: &ExponentialInput, candidate: &ExpCandidate) -> Res<ResidueCertificate> {
    let (field, h) = (&e.field, &candidate.hermite);
    let Some(residue) = &candidate.residue else {
        return fail(Code::VerificationFailed, "missing residues");
    };
    let Some(witness) = residue.nonconstant else {
        return fail(Code::VerificationFailed, "constant residues");
    };
    let d = h.residual.denominator();
    let dn = field.total_derivative(ctx, d)?;
    let normal = extended_gcd(ctx, field.ring(), d, &dn)?;
    demand(
        normal.gcd == field.ring().one(),
        Code::VerificationFailed,
        "residual normality",
    )?;
    let pair = residue_inputs(ctx, field, &h.residual, &dn)?;
    let (chain, resultant) = residue_chain(ctx, field, &pair)?;
    let scalar = elimination_ring(field)?.base.leading(&resultant)?;
    Ok(ResidueCertificate {
        field_part: h.field_part.clone(),
        laurent: h.laurent.clone(),
        residual: h.residual.clone(),
        normal: (normal.s, normal.t),
        chain,
        scalar,
        monic: residue.monic.clone(),
        witness,
    })
}

/// The certificate of a Laurent obstruction: the residue logs' certificates and the failing equation's.
fn laurent_certificate(ctx: &mut Ctx, e: &ExponentialInput, candidate: &ExpCandidate) -> Res<LaurentCertificate> {
    let field = &e.field;
    let Some(remainder) = &candidate.remainder else {
        return fail(Code::VerificationFailed, "missing Laurent remainder");
    };
    let logs = candidate.residue.as_ref().map_or_else(Vec::new, |r| r.terms.clone());
    let mut certificates = Vec::with_capacity(logs.len());
    for t in &logs {
        certificates.push(certify_log_term(ctx, field, t)?);
    }
    let sum = &remainder.sum;
    let (Some(rde), Some(component)) = (sum.solved.last(), sum.components.get(sum.solved.len().wrapping_sub(1))) else {
        return fail(Code::VerificationFailed, "missing Laurent component");
    };
    let [index] = sum.groups[component.group].indices.as_slice() else {
        return fail(Code::VerificationFailed, "Laurent coefficient correspondence");
    };
    Ok(LaurentCertificate {
        field_part: candidate.hermite.field_part.clone(),
        logs,
        certificates,
        power: remainder.laurent.terms[*index].power.clone(),
        rde: rde_certificate(ctx, field.base(), rde)?,
    })
}

/// Builds the certificate of a non-elementary candidate for `e`, and checks the resulting proof.
pub fn certify_nonelementary(ctx: &mut Ctx, e: &ExponentialInput, candidate: &ExpCandidate) -> Res<NonElementaryProof> {
    let obstruction = match candidate.kind {
        ExpKind::NonconstantResidue => Obstruction::Residue(Box::new(residue_certificate(ctx, e, candidate)?)),
        ExpKind::Laurent => Obstruction::Laurent(Box::new(laurent_certificate(ctx, e, candidate)?)),
        ExpKind::Elementary => return fail(Code::InvalidInput, "an elementary candidate"),
    };
    let proof = NonElementaryProof {
        argument: e.admission.argument.clone(),
        arguments: e.admission.arguments.clone(),
        input: e.input.clone(),
        conditions: candidate.conditions.clone(),
        obstruction,
    };
    check_nonelementary(ctx, e, &proof)?;
    Ok(proof)
}
