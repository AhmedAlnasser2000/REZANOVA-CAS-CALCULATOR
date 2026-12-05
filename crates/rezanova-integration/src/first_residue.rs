//! L4 (PORT2 G2a): the residues and log terms of a residual in Q(x)(t) (port of `core/first-level-rational-residue.ts`,
//! `-residue-algebra.ts`, `-selection.ts` and the log-term construction of `-primitive.ts`, for an exponential).
//!
//! For a residual A/D with a square-free normal denominator, the residues are the roots of R(z) = res_t(D, A − z·D′),
//! with D′ the total derivative. R is computed by Brown's subresultant PRS over Q(x)[z] (PORT1's `subresultant`, whose
//! scaling the selection reads) and made monic.
//! - **A nonconstant residue:** if a coefficient of R has a nonzero derivative, a residue is not a constant, and the
//!   integral is not elementary (Risch's theorem). The first such coefficient is the witness.
//! - **Otherwise** R descends to Q[z]. For each factor q of its square-free decomposition, of multiplicity i, the log
//!   argument is the subresultant of degree i (or D itself when i = deg D), made monic over Q(x)[z]/(q). Where its
//!   leading coefficient is a zero divisor mod q, q is split and each part handled on its own, in PORT1's partition
//!   order (the complement pushed, then the factor; the factor popped first).
//!
//! Each log term is TypeScript's `FirstLevelLogTerm`: the modulus q ∈ Q[z], the weight z mod q, the argument as a
//! polynomial in z over Q(x)(t) reduced mod q, and its norm res_z(q, argument) ∈ Q(x)(t).

use alloc::vec;
use alloc::vec::Vec;

use crate::admission::{FirstElement, FirstField, Qx, QxElement, scalar_value};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::poly::{Poly, PolyRing, divide};
use crate::quotient::{Quotient, UnitAnalysis};
use crate::rational::Rational;
use crate::square_free::{SquareFree, square_free};
use crate::subresultant::subresultants;

/// A log term c·log(argument) summed over the roots c of the modulus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogTerm {
    /// The modulus q ∈ Q[z], monic and square-free.
    pub modulus: Poly<Rational>,
    /// The weight, z mod q.
    pub weight: Poly<Rational>,
    /// The argument, a polynomial in z over Q(x)(t) reduced mod q.
    pub argument: Poly<FirstElement>,
    /// Its norm res_z(q, argument), in Q(x)(t).
    pub norm: FirstElement,
}

/// The residues of a residual.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FirstResidue {
    /// The monic resultant R(z) ∈ Q(x)[z].
    pub monic: Poly<QxElement>,
    /// The first coefficient of R with a nonzero derivative: a nonconstant residue.
    pub nonconstant: Option<usize>,
    /// For constant residues, R's square-free decomposition over Q.
    pub decomposition: Option<SquareFree<Rational>>,
    /// The log terms, group by group in TypeScript's order.
    pub terms: Vec<LogTerm>,
}

/// A polynomial in t over Q(x)[z].
pub type Elimination = Poly<Poly<QxElement>>;

/// Q(x)[z] and (Q(x)[z])[t], with z itself.
struct Rings {
    kz: PolyRing<Qx>,
    elimination: PolyRing<PolyRing<Qx>>,
    qz: PolyRing<RationalField>,
}

/// The residue variable: `z`, extended by `1` until it differs from the variables of Q(x)(t).
fn residue_variable(field: &FirstField) -> alloc::string::String {
    let names = [field.base().ring.variable.as_str(), field.ring().variable.as_str()];
    let mut z = alloc::string::String::from("z");
    while names.contains(&z.as_str()) {
        z.push('1');
    }
    z
}

/// The rings of the residue resultant for `field`.
fn rings(field: &FirstField) -> Res<Rings> {
    let z = residue_variable(field);
    let kz = PolyRing::new(field.base().clone(), &z)?;
    Ok(Rings {
        elimination: PolyRing::new(kz.clone(), &field.ring().variable)?,
        qz: PolyRing::new(RationalField, &z)?,
        kz,
    })
}

/// (Q(x)[z])[t], the ring of the residue resultant's inputs.
pub fn elimination_ring(field: &FirstField) -> Res<PolyRing<PolyRing<Qx>>> {
    Ok(rings(field)?.elimination)
}

/// The residue resultant's inputs for a residual A/D: D(t) and A(t) − z·D′(t) over Q(x)[z], with `dn` = D′ the
/// total derivative of D.
pub fn residue_inputs(
    ctx: &mut Ctx,
    field: &FirstField,
    residual: &FirstElement,
    dn: &Poly<QxElement>,
) -> Res<(Elimination, Elimination)> {
    inputs(ctx, &rings(field)?, residual, dn)
}

/// D(t) and A(t) − z·D′(t), both over Q(x)[z].
fn inputs(
    ctx: &mut Ctx,
    rings: &Rings,
    residual: &FirstElement,
    dn: &Poly<QxElement>,
) -> Res<(Elimination, Elimination)> {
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

/// A polynomial over Q(x) with constant coefficients, as a polynomial over Q.
fn descend(ctx: &mut Ctx, rings: &Rings, p: &Poly<QxElement>) -> Res<Poly<Rational>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let Some(v) = scalar_value(c) else {
            return fail(Code::VerificationFailed, "residue coefficient must descend to Q");
        };
        cs.push(v);
    }
    rings.qz.make(ctx, cs)
}

/// A polynomial over Q lifted to Q(x)[z].
fn lift(ctx: &mut Ctx, rings: &Rings, p: &Poly<Rational>) -> Res<Poly<QxElement>> {
    ctx.allocate(p.coefficients().len() as u64)?;
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        cs.push(rings.kz.base.from_coefficient(ctx, c.clone())?);
    }
    rings.kz.make(ctx, cs)
}

/// `input` with each coefficient reduced in `algebra`.
fn specialize(
    ctx: &mut Ctx,
    ring: &PolyRing<Quotient<Qx>>,
    input: &Poly<Poly<QxElement>>,
) -> Res<Poly<Poly<QxElement>>> {
    ctx.allocate(input.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(input.coefficients().len());
    for c in input.coefficients() {
        out.push(ring.base.make(ctx, c)?);
    }
    ring.make(ctx, out)
}

/// A polynomial in t over Q(x)[z]/(q) as a polynomial in z over Q(x)(t) (`selectionArgument`).
fn selection_argument(
    ctx: &mut Ctx,
    field: &FirstField,
    fz: &PolyRing<FirstField>,
    argument: &Poly<Poly<QxElement>>,
) -> Res<Poly<FirstElement>> {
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
        let cs: Vec<QxElement> = argument
            .coefficients()
            .iter()
            .map(|c| c.coefficient(j).cloned().unwrap_or_else(|| k.zero()))
            .collect();
        let p = field.ring().make(ctx, cs)?;
        out.push(field.fractions.from_poly(p));
    }
    fz.make(ctx, out)
}

/// The log term for modulus q, a weight in Q[z] and an argument in Q(x)(t)[z] (`makeFirstLevelLogTerm`).
pub(crate) fn log_term(
    ctx: &mut Ctx,
    field: &FirstField,
    qz: &PolyRing<RationalField>,
    modulus: &Poly<Rational>,
    weight: &Poly<Rational>,
    argument: &Poly<FirstElement>,
) -> Res<LogTerm> {
    Quotient::new(ctx, qz.clone(), modulus.clone())?;
    let fz = PolyRing::new(field.clone(), &qz.variable)?;
    let mut lifted = Vec::with_capacity(modulus.coefficients().len());
    for c in modulus.coefficients() {
        let e = field.base().from_coefficient(ctx, c.clone())?;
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
pub fn first_residues(ctx: &mut Ctx, field: &FirstField, residual: &FirstElement) -> Res<FirstResidue> {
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
