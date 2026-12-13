// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT2 G2a, generalized over the base in PORT3 G4a): the residues and log terms of a residual in K(t) (port of
//! `core/first-level-rational-residue.ts`, `-residue-algebra.ts`, `-selection.ts` and the log-term construction of
//! `-primitive.ts`), K being Q(x) or a tower level ([`crate::differential::RationalBase`]), as TypeScript's modules are
//! generic over their domain.
//!
//! For a residual A/D with a square-free normal denominator, the residues are the roots of R(z) = res_t(D, A − z·D′),
//! with D′ the total derivative. R is computed by Brown's subresultant PRS over K[z] (PORT1's `subresultant`, whose
//! scaling the selection reads) and made monic.
//! - **A nonconstant residue:** if a coefficient of R has a nonzero derivative, a residue is not a constant, and the
//!   integral is not elementary (Risch's theorem). The first such coefficient is the witness.
//! - **Otherwise** R descends to Q[z] (each coefficient a constant of Q). For each factor q of its square-free decomposition, of multiplicity i, the log
//!   argument is the subresultant of degree i (or D itself when i = deg D), made monic over K[z]/(q). Where its
//!   leading coefficient is a zero divisor mod q, q is split and each part handled on its own, in PORT1's partition
//!   order (the complement pushed, then the factor; the factor popped first).
//!
//! Each log term is TypeScript's `FirstLevelLogTerm`: the modulus q ∈ Q[z], the weight z mod q, the argument as a
//! polynomial in z over K(t) reduced mod q, and its norm res_z(q, argument) ∈ K(t).

use alloc::vec;
use alloc::vec::Vec;

use crate::admission::QxElement;
use crate::differential::{Monomial, RationalBase};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::poly::{Poly, PolyRing, divide};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;
use crate::rational_function::Fraction;
use crate::square_free::{SquareFree, square_free};
use crate::subresultant::subresultants;

/// A log term c·log(argument) summed over the roots c of the modulus, over a base whose elements are `E` (Q(x) by
/// default).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogTerm<E = QxElement> {
    /// The modulus q ∈ Q[z], monic and square-free.
    pub modulus: Poly<Rational>,
    /// The weight, z mod q.
    pub weight: Poly<Rational>,
    /// The argument, a polynomial in z over K(t) reduced mod q.
    pub argument: Poly<Fraction<E>>,
    /// Its norm res_z(q, argument), in K(t).
    pub norm: Fraction<E>,
}

/// The residues of a residual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstResidue<E = QxElement> {
    /// The monic resultant R(z) ∈ K[z].
    pub monic: Poly<E>,
    /// The first coefficient of R with a nonzero derivative: a nonconstant residue.
    pub nonconstant: Option<usize>,
    /// For constant residues, R's square-free decomposition over Q.
    pub decomposition: Option<SquareFree<Rational>>,
    /// The log terms, group by group in TypeScript's order.
    pub terms: Vec<LogTerm<E>>,
}

/// A polynomial in t over Q(x)[z].
pub type Elimination = Poly<Poly<QxElement>>;

/// The residue resultant's two inputs, polynomials in t over K[z].
pub type EliminationPair<E> = (Poly<Poly<E>>, Poly<Poly<E>>);

/// K[z] and (K[z])[t], with z itself.
struct Rings<F: Field> {
    kz: PolyRing<F>,
    elimination: PolyRing<PolyRing<F>>,
    qz: PolyRing<RationalField>,
}

/// The residue variable: `z`, extended by `1` until it differs from the variables of K(t).
fn residue_variable<F: RationalBase>(field: &Monomial<F>) -> alloc::string::String {
    let mut names = field.base().variables();
    names.push(field.ring().variable.clone());
    let mut z = alloc::string::String::from("z");
    while names.contains(&z) {
        z.push('1');
    }
    z
}

/// The rings of the residue resultant for `field`.
fn rings<F: RationalBase>(field: &Monomial<F>) -> Res<Rings<F>> {
    let z = residue_variable(field);
    let kz = PolyRing::new(field.base().clone(), &z)?;
    Ok(Rings {
        elimination: PolyRing::new(kz.clone(), &field.ring().variable)?,
        qz: PolyRing::new(RationalField, &z)?,
        kz,
    })
}

/// (K[z])[t], the ring of the residue resultant's inputs.
pub fn elimination_ring<F: RationalBase>(field: &Monomial<F>) -> Res<PolyRing<PolyRing<F>>> {
    Ok(rings(field)?.elimination)
}

/// The residue resultant's inputs for a residual A/D: D(t) and A(t) − z·D′(t) over K[z], with `dn` = D′ the total
/// derivative of D.
pub fn residue_inputs<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    residual: &Fraction<F::E>,
    dn: &Poly<F::E>,
) -> Res<EliminationPair<F::E>> {
    inputs(ctx, &rings(field)?, residual, dn)
}

/// D(t) and A(t) − z·D′(t), both over K[z].
fn inputs<F: RationalBase>(
    ctx: &mut Ctx,
    rings: &Rings<F>,
    residual: &Fraction<F::E>,
    dn: &Poly<F::E>,
) -> Res<EliminationPair<F::E>> {
    let (kz, k) = (&rings.kz, &rings.kz.base);
    let (a, n) = (residual.numerator(), residual.denominator());
    ctx.allocate(n.coefficients().len() as u64)?;
    let mut lifted = Vec::with_capacity(n.coefficients().len());
    for c in n.coefficients() {
        lifted.push(kz.constant(ctx, c.clone())?);
    }
    let denominator = rings.elimination.make(ctx, lifted)?;
    let length = a.coefficients().len().max(dn.coefficients().len());
    ctx.allocate(length as u64)?;
    let mut coefficients = Vec::with_capacity(length);
    for j in 0..length {
        ctx.tick(1)?;
        let aj = a.coefficient(j).cloned().unwrap_or_else(|| k.zero());
        let dj = dn.coefficient(j).cloned().unwrap_or_else(|| k.zero());
        let slope = k.neg(ctx, &dj)?;
        coefficients.push(kz.make(ctx, vec![aj, slope])?);
    }
    Ok((denominator, rings.elimination.make(ctx, coefficients)?))
}

/// A polynomial over K with constant coefficients, as a polynomial over Q.
fn descend<F: RationalBase>(ctx: &mut Ctx, rings: &Rings<F>, p: &Poly<F::E>) -> Res<Poly<Rational>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let Some(v) = rings.kz.base.scalar(ctx, c)? else {
            return fail(Code::VerificationFailed, "residue coefficient must descend to Q");
        };
        cs.push(v);
    }
    rings.qz.make(ctx, cs)
}

/// A polynomial over Q lifted to K[z].
fn lift<F: RationalBase>(ctx: &mut Ctx, rings: &Rings<F>, p: &Poly<Rational>) -> Res<Poly<F::E>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        cs.push(rings.kz.base.of_rational(ctx, c)?);
    }
    rings.kz.make(ctx, cs)
}

/// `input` with each coefficient reduced in `algebra`.
fn specialize<F: RationalBase>(
    ctx: &mut Ctx,
    ring: &PolyRing<Quotient<F>>,
    input: &Poly<Poly<F::E>>,
) -> Res<Poly<Poly<F::E>>> {
    ctx.allocate(input.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(input.coefficients().len());
    for c in input.coefficients() {
        out.push(ring.base.make(ctx, c)?);
    }
    ring.make(ctx, out)
}

/// A polynomial in t over K[z]/(q) as a polynomial in z over K(t) (`selectionArgument`).
fn selection_argument<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    fz: &PolyRing<Monomial<F>>,
    argument: &Poly<Poly<F::E>>,
) -> Res<Poly<Fraction<F::E>>> {
    let k = field.base();
    let length = argument
        .coefficients()
        .iter()
        .map(|c| c.coefficients().len())
        .max()
        .unwrap_or(0);
    ctx.allocate((length * argument.coefficients().len() + length) as u64)?;
    let mut out = Vec::with_capacity(length);
    for j in 0..length {
        ctx.tick(1)?;
        let cs: Vec<F::E> = argument
            .coefficients()
            .iter()
            .map(|c| c.coefficient(j).cloned().unwrap_or_else(|| k.zero()))
            .collect();
        let p = field.ring().make(ctx, cs)?;
        out.push(field.fractions.from_poly(p));
    }
    fz.make(ctx, out)
}

/// The log term for modulus q, a weight in Q[z] and an argument in K(t)[z] (`makeFirstLevelLogTerm`).
pub fn log_term<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    qz: &PolyRing<RationalField>,
    modulus: &Poly<Rational>,
    weight: &Poly<Rational>,
    argument: &Poly<Fraction<F::E>>,
) -> Res<LogTerm<F::E>> {
    Quotient::new(ctx, qz.clone(), modulus.clone())?;
    let fz = PolyRing::new(field.clone(), &qz.variable)?;
    let mut lifted = Vec::with_capacity(modulus.coefficients().len());
    for c in modulus.coefficients() {
        let e = field.base().of_rational(ctx, c)?;
        lifted.push(field.embed(ctx, e)?);
    }
    let lifted = fz.make(ctx, lifted)?;
    let algebra = Quotient::new(ctx, fz.clone(), lifted)?;
    let reduced = algebra.make(ctx, argument)?;
    let UnitAnalysis::Unit { .. } = algebra.analyze_unit(ctx, &reduced)? else {
        return fail(Code::InvalidInput, "logarithm argument vanishes on a component");
    };
    let norm = subresultants(ctx, &fz, &algebra.modulus, &reduced)?.resultant;
    demand(!field.is_zero(&norm), Code::VerificationFailed, "logarithm norm")?;
    let weight = divide(ctx, qz, weight, modulus)?.remainder;
    ctx.allocate(9)?;
    Ok(LogTerm {
        modulus: modulus.clone(),
        weight,
        argument: reduced,
        norm,
    })
}

/// The residues and log terms of a nonzero residual with a square-free normal denominator.
pub fn first_residues<F: RationalBase>(
    ctx: &mut Ctx,
    field: &Monomial<F>,
    residual: &Fraction<F::E>,
) -> Res<FirstResidue<F::E>> {
    demand(
        !field.is_zero(residual),
        Code::InvalidInput,
        "nonzero residual required",
    )?;
    let k = field.base();
    let rings = rings(field)?;
    let z = rings.qz.variable.clone();
    let dn = field.total_derivative(ctx, residual.denominator())?;
    let (denominator, residue) = inputs(ctx, &rings, residual, &dn)?;
    let prs = subresultants(ctx, &rings.elimination, &denominator, &residue)?;
    let scalar = rings.kz.leading(&prs.resultant)?;
    demand(!k.is_zero(&scalar), Code::VerificationFailed, "zero residue resultant")?;
    let inverse = k.inverse(ctx, &scalar)?;
    let monic = rings.kz.scale(ctx, &prs.resultant, &inverse)?;
    ctx.allocate(monic.coefficients().len() as u64 + 8)?;
    let mut nonconstant = None;
    for (i, c) in monic.coefficients().iter().enumerate() {
        if !k.is_zero(&k.derive(ctx, c)?) {
            nonconstant = Some(i);
            break;
        }
    }
    if nonconstant.is_some() {
        return Ok(FirstResidue {
            monic,
            nonconstant,
            decomposition: None,
            terms: Vec::new(),
        });
    }
    let constant = descend(ctx, &rings, &monic)?;
    let decomposition = square_free(ctx, &rings.qz, &constant)?;
    let fz = PolyRing::new(field.clone(), &z)?;
    let n = residual.denominator().degree();
    let mut terms = Vec::new();
    ctx.allocate(decomposition.factors.len() as u64)?;
    for part in &decomposition.factors {
        let multiplicity = part.multiplicity as isize;
        let mut pending = vec![lift(ctx, &rings, &part.factor)?];
        ctx.allocate(3)?;
        while let Some(modulus) = pending.pop() {
            ctx.tick(1)?;
            let algebra = Quotient::new(ctx, rings.kz.clone(), modulus.clone())?;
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
            let ring = PolyRing::new(algebra.clone(), &field.ring().variable)?;
            let argument = if multiplicity == n {
                specialize(ctx, &ring, &denominator)?
            } else {
                let Some(selected) = prs.indexed.get(part.multiplicity as usize) else {
                    return fail(Code::VerificationFailed, "missing LRT index");
                };
                let specialized = specialize(ctx, &ring, &selected.polynomial)?;
                demand(
                    specialized.degree() == multiplicity,
                    Code::VerificationFailed,
                    "LRT selected degree",
                )?;
                let lead = ring.leading(&specialized)?;
                let UnitAnalysis::Unit { inverse, .. } = algebra.analyze_unit(ctx, &lead)? else {
                    return fail(Code::VerificationFailed, "LRT leading coefficient must be a unit");
                };
                ring.scale(ctx, &specialized, &inverse)?
            };
            ctx.allocate(argument.coefficients().len() as u64 + 8)?;
            let q = descend(ctx, &rings, &modulus)?;
            let selected = selection_argument(ctx, field, &fz, &argument)?;
            let z = rings.qz.x(ctx)?;
            terms.push(log_term(ctx, field, &rings.qz, &q, &z, &selected)?);
        }
    }
    Ok(FirstResidue {
        monic,
        nonconstant: None,
        decomposition: Some(decomposition),
        terms,
    })
}
