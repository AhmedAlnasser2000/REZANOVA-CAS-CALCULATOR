// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (G2): the Lazard–Rioboo–Trager logarithmic part (port of `core/lrt-reduction.ts`).
//!
//! For a proper residual A/D with D square-free, the residues are the roots of R(a) = res_x(D, A − a·D′). For each
//! factor q of R's square-free decomposition of multiplicity i, the log argument is the subresultant of degree i
//! (or D itself when i = deg D), made monic over Q[a]/(q). Where its leading coefficient is a zero divisor mod q,
//! q is split and each part handled on its own.
//!
//! The splitting depends on the algorithm, so this is a faithful port:
//! - the same PRS;
//! - the same partition stack (the complement pushed, then the factor; the factor popped first);
//! - unit analyses of the residue's coefficients from the top degree down;
//! - the same selection and normalization.
//!
//! The terms come out in the TypeScript order.

use alloc::vec;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::poly::{Poly, PolyRing};
use crate::primitive::{FormalDomain, QPoly, QPolyPoly, RootLogTerm};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::square_free::square_free;
use crate::subresultant::subresultants;

/// D(x) and A(x) − a·D′(x), both over Q[a], with a itself.
fn inputs(ctx: &mut Ctx, o: &FormalDomain, residual: &Fraction<Rational>) -> Res<(QPolyPoly, QPolyPoly, QPoly)> {
    let a = o.z.x(ctx)?;
    let (d, n) = (residual.denominator(), residual.numerator());
    ctx.allocate(d.coefficients().len() as u64)?;
    let mut lifted = Vec::with_capacity(d.coefficients().len());
    for c in d.coefficients() {
        lifted.push(o.z.constant(ctx, c.clone())?);
    }
    let denominator = o.arguments.make(ctx, lifted)?;
    let derivative = o.x.derivative(ctx, d)?;
    let length = derivative.coefficients().len().max(n.coefficients().len());
    ctx.allocate(length as u64)?;
    let mut coefficients = Vec::with_capacity(length);
    for j in 0..length {
        ctx.tick(1)?;
        let constant =
            o.z.constant(ctx, n.coefficient(j).cloned().unwrap_or_else(Rational::zero))?;
        let slope = derivative.coefficient(j).cloned().unwrap_or_else(Rational::zero);
        let term = o.z.scale(ctx, &a, &slope)?;
        coefficients.push(o.z.sub(ctx, &constant, &term)?);
    }
    Ok((denominator, o.arguments.make(ctx, coefficients)?, a))
}

/// `input` with each coefficient reduced in `algebra`.
fn specialize(ctx: &mut Ctx, ring: &PolyRing<Quotient<RationalField>>, input: &QPolyPoly) -> Res<Poly<QPoly>> {
    ctx.allocate(input.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(input.coefficients().len());
    for c in input.coefficients() {
        out.push(ring.base.make(ctx, c)?);
    }
    ring.make(ctx, out)
}

/// The root-log terms of ∫ residual for a nonzero proper residual with a square-free denominator.
pub fn lrt_reduce(ctx: &mut Ctx, o: &FormalDomain, residual: &Fraction<Rational>) -> Res<Vec<RootLogTerm>> {
    demand(
        !residual.numerator().is_zero(),
        Code::InvalidInput,
        "LRT requires nonzero residual",
    )?;
    let (denominator, residue, a) = inputs(ctx, o, residual)?;
    let prs = subresultants(ctx, &o.arguments, &denominator, &residue)?;
    let n = residual.denominator().degree();
    demand(
        prs.resultant.degree() == n,
        Code::VerificationFailed,
        "residue resultant degree",
    )?;
    let decomposition = square_free(ctx, &o.z, &prs.resultant)?;
    let mut terms = Vec::new();
    for part in &decomposition.factors {
        let multiplicity = part.multiplicity as isize;
        let mut pending = vec![part.factor.clone()];
        ctx.allocate(3)?;
        while let Some(modulus) = pending.pop() {
            ctx.tick(1)?;
            let algebra = Quotient::new(ctx, o.z.clone(), modulus.clone())?;
            ctx.allocate(residue.coefficients().len() as u64 + 2)?;
            let mut last = None;
            for c in residue.coefficients().iter().rev() {
                let analysis = algebra.analyze_unit(ctx, c)?;
                let zero = analysis == UnitAnalysis::Zero;
                last = Some(analysis);
                if !zero {
                    break;
                }
            }
            if let Some(UnitAnalysis::Nonunit { split, .. }) = last {
                ctx.allocate(2)?;
                pending.push(split.complement);
                pending.push(split.factor);
                continue;
            }
            ctx.allocate(4)?;
            let ring = PolyRing::new(algebra.clone(), &o.x.variable)?;
            let argument = if multiplicity == n {
                specialize(ctx, &ring, &denominator)?
            } else {
                let Some(selected) = prs.indexed.get(part.multiplicity as usize) else {
                    return crate::execution::fail(Code::VerificationFailed, "missing LRT index");
                };
                let specialized = specialize(ctx, &ring, &selected.polynomial)?;
                demand(
                    specialized.degree() == multiplicity,
                    Code::VerificationFailed,
                    "LRT selected degree",
                )?;
                let lead = ring.leading(&specialized)?;
                let UnitAnalysis::Unit { inverse, .. } = algebra.analyze_unit(ctx, &lead)? else {
                    return crate::execution::fail(Code::VerificationFailed, "LRT leading coefficient must be a unit");
                };
                ring.scale(ctx, &specialized, &inverse)?
            };
            ctx.allocate(argument.coefficients().len() as u64 + 8)?;
            let lifted = o.arguments.make(ctx, argument.coefficients().to_vec())?;
            terms.push(o.term(ctx, &modulus, &a, &lifted)?);
        }
    }
    Ok(terms)
}
