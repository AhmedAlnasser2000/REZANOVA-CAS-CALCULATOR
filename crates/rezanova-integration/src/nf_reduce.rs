// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L9 (PORT4 G4): number fields modulo a prime, the row unit of the modular GCD's evidence, and a value's trace and
//! norm (ports of `core/algebraic-number-reduction.ts`, `core/number-field-row-content.ts` and
//! `core/algebraic-invariants.ts`).
//!
//! A number field Q(α) reduces modulo p through its integral presentation: the scale s (the denominators' least
//! common multiple) makes sⁿ⁻ⁱ·mᵢ integral, so s·α is an algebraic integer; the scaled relation is factored over F_p by
//! G3's factorization (TypeScript's order), each factor of multiplicity one gives a residue field F_p[β]/(f), and α
//! reduces to β/s. A prime dividing s, or a repeated factor, is a rejected good-reduction hypothesis
//! ([`Code::Rejected`]), as in TypeScript.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_factor::TragerBase;
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_factor::{FqFactorization, factor_fq};
use crate::integer::{iexact, igcd, imul, ipow, iquot, irem};
use crate::linear::{LinearSolution, LinearSystem, RowOperation, solve_linear_system};
use crate::nf_norm::produce_norm;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

/// The integral presentation of Q(α): the scale s and the integers sⁿ⁻ⁱ·mᵢ (TypeScript's
/// `integralConstantPresentation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Integral {
    /// s.
    pub scale: BigInt,
    /// sⁿ⁻ⁱ·mᵢ, low degree first.
    pub integral: Vec<BigInt>,
}

/// The integral presentation of the number field of height one.
pub fn integral_presentation(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>) -> Res<Integral> {
    demand(k.h == 1, Code::DomainMismatch, "primitive number-field presentation")?;
    let m = k.modulus()?;
    let rational = |c: &Alg<Rational>| match c {
        Alg::Base(q) => Ok(q.clone()),
        Alg::Ext(_) => fail(Code::DomainMismatch, "algebraic element owner"),
    };
    let mut scale = BigInt::from(1u64);
    for c in m.coefficients() {
        let d = rational(c)?.denominator().clone();
        let g = igcd(ctx, &scale, &d)?;
        let q = iquot(ctx, &scale, &g)?;
        scale = imul(ctx, &q, &d)?;
    }
    let n = m.degree() as u64;
    ctx.allocate(n + 1)?;
    let zero = Alg::Base(Rational::integer(BigInt::from(0u64)));
    let mut integral = Vec::with_capacity(n as usize + 1);
    for i in 0..=n {
        let c = rational(m.coefficient(i as usize).unwrap_or(&zero))?;
        let power = ipow(ctx, &scale, n - i)?;
        let numerator = imul(ctx, c.numerator(), &power)?;
        demand(
            irem(ctx, &numerator, c.denominator())? == BigInt::from(0u64),
            Code::VerificationFailed,
            "scaled integral constant relation",
        )?;
        integral.push(iexact(ctx, &numerator, c.denominator())?);
    }
    Ok(Integral { scale, integral })
}

/// q modulo p (TypeScript's `reduceRationalConstant`); a denominator divisible by p is rejected.
pub fn reduce_rational(ctx: &mut Ctx, fp: &Fq, q: &Rational) -> Res<FqE> {
    let d = fp.of_integer(ctx, q.denominator())?;
    if fp.is_zero(&d) {
        return fail(Code::Rejected, "rational coefficient denominator at prime");
    }
    let n = fp.of_integer(ctx, q.numerator())?;
    fp.exact_divide(ctx, &n, &d)
}

/// One residue field of Q(α) modulo p (TypeScript's `AlgebraicNumberReduction`).
#[derive(Clone, Debug)]
pub struct NumberReduction {
    /// The integral presentation.
    pub integral: Integral,
    /// F_p.
    pub prime: Fq,
    /// The scaled relation's factorization over F_p.
    pub factors: FqFactorization,
    /// This residue field's factor.
    pub index: usize,
    /// F_p[β]/(f).
    pub residue: Fq,
}

/// Q(α)'s residue fields modulo p, one per factor (TypeScript's `constructAlgebraicNumberReductions`).
pub fn number_reductions(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    p: &BigInt,
) -> Res<Vec<NumberReduction>> {
    ctx.producer("number_reductions")?;
    let integral = integral_presentation(ctx, k)?;
    let prime = Fq::prime(ctx, p)?;
    let ring = PolyRing::new(prime.clone(), "beta")?;
    if irem(ctx, &integral.scale, p)? == BigInt::from(0u64) {
        return fail(Code::Rejected, "constant scaling denominator");
    }
    let values = integral
        .integral
        .iter()
        .map(|c| prime.of_integer(ctx, c))
        .collect::<Res<Vec<_>>>()?;
    let input = ring.make(ctx, values)?;
    let factors = factor_fq(ctx, &ring, &input)?;
    let FqFactorization::Factors { factors: list, .. } = &factors else {
        return fail(Code::VerificationFailed, "nonzero integral constants");
    };
    if list.iter().any(|f| f.multiplicity != 1) {
        return fail(Code::Rejected, "constant-field discriminant reduction");
    }
    let mut out = Vec::with_capacity(list.len());
    for (index, f) in list.iter().enumerate() {
        let residue = Fq::extension(ctx, &prime, "beta", &f.polynomial, f.irreducibility.clone())?;
        let r = NumberReduction {
            integral: integral.clone(),
            prime: prime.clone(),
            factors: factors.clone(),
            index,
            residue,
        };
        // The relation vanishes at α's image (TypeScript's final check).
        let generator = k.generator(ctx)?;
        let alpha = reduce_constant(ctx, &r, k, &generator)?;
        let mut value = r.residue.zero();
        let zero = Alg::Base(Rational::integer(BigInt::from(0u64)));
        let m = k.modulus()?;
        for i in (0..=m.degree() as usize).rev() {
            let Alg::Base(c) = m.coefficient(i).unwrap_or(&zero) else {
                return fail(Code::DomainMismatch, "algebraic element owner");
            };
            let c = reduce_rational(ctx, &r.prime, c)?;
            let c = r.residue.embed(ctx, &c)?;
            value = r.residue.mul(ctx, &value, &alpha)?;
            value = r.residue.add(ctx, &value, &c)?;
        }
        demand(
            r.residue.is_zero(&value),
            Code::VerificationFailed,
            "exact number-field reduction relation",
        )?;
        out.push(r);
    }
    Ok(out)
}

/// A value of Q(α) in a residue field: α ↦ β/s (TypeScript's `reduceAlgebraicConstant`).
pub fn reduce_constant(
    ctx: &mut Ctx,
    r: &NumberReduction,
    k: &AlgebraicField<'_, RationalField>,
    v: &Alg<Rational>,
) -> Res<FqE> {
    k.check(v)?;
    let scale = r.prime.of_integer(ctx, &r.integral.scale)?;
    let inverse = r.prime.inverse(ctx, &scale)?;
    let beta = r.residue.generator(ctx)?;
    let inverse = r.residue.embed(ctx, &inverse)?;
    let alpha = r.residue.mul(ctx, &beta, &inverse)?;
    let mut out = r.residue.zero();
    let p = k.representative(v)?;
    for c in p.coefficients().iter().rev() {
        let Alg::Base(q) = c else {
            return fail(Code::DomainMismatch, "algebraic element owner");
        };
        let c = reduce_rational(ctx, &r.prime, q)?;
        let c = r.residue.embed(ctx, &c)?;
        out = r.residue.mul(ctx, &out, &alpha)?;
        out = r.residue.add(ctx, &out, &c)?;
    }
    Ok(out)
}

/// The constant clearing a row's rational denominators and content (TypeScript's `numberFieldRowUnit`, inside the
/// rational GCD's evidence scope): over Q or a number field of height one.
pub fn row_unit(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    row: &[Poly<Alg<Rational>>],
) -> Res<Alg<Rational>> {
    demand(k.h <= 1, Code::DomainMismatch, "row unit field")?;
    let mut coordinates: Vec<Rational> = Vec::new();
    for p in row {
        for c in p.coefficients() {
            k.check(c)?;
            match c {
                Alg::Base(q) => coordinates.push(q.clone()),
                Alg::Ext(r) => {
                    ctx.allocate(r.coefficients().len() as u64)?;
                    for x in r.coefficients() {
                        let Alg::Base(q) = x else {
                            return fail(Code::DomainMismatch, "algebraic element owner");
                        };
                        coordinates.push(q.clone());
                    }
                }
            }
        }
    }
    let mut denominator = BigInt::from(1u64);
    for c in &coordinates {
        let g = igcd(ctx, &denominator, c.denominator())?;
        let q = iquot(ctx, &denominator, &g)?;
        denominator = imul(ctx, &q, c.denominator())?;
    }
    let mut content = BigInt::from(0u64);
    for c in &coordinates {
        let scaled = iquot(ctx, &denominator, c.denominator())?;
        let v = imul(ctx, c.numerator(), &scaled)?;
        content = igcd(ctx, &content, &v)?;
    }
    if content == BigInt::from(0u64) {
        return Ok(k.one());
    }
    let q = Rational::new(ctx, &denominator, &content)?;
    let n = k.of_integer(ctx, q.numerator())?;
    let d = k.of_integer(ctx, q.denominator())?;
    let unit = k.exact_divide(ctx, &n, &d)?;
    demand(!k.is_zero(&unit), Code::VerificationFailed, "nonzero row content unit")?;
    Ok(unit)
}

/// A value's trace and norm over the field below (TypeScript's `AlgebraicInvariants`).
#[derive(Clone, Debug, PartialEq)]
pub struct Invariants<E> {
    /// The representatives of v·αⁱ, i < n.
    pub columns: Vec<Poly<Alg<E>>>,
    /// The trace (the multiplication matrix's diagonal).
    pub trace: Alg<E>,
    /// The norm (a resultant, Trager's norm of the constant polynomial v).
    pub norm: Alg<E>,
    /// The multiplication matrix's elimination (TypeScript's determinant record).
    pub determinant: LinearSolution<Alg<E>>,
}

/// v's trace and norm in the field of height h over the field below (TypeScript's `algebraicInvariantsWithin`).
pub fn invariants<B: TragerBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    v: &Alg<B::E>,
) -> Res<Invariants<B::E>> {
    let k = tower.field(h)?;
    let d = tower.field(h - 1)?;
    k.check(v)?;
    let n = k.degree()?;
    ctx.allocate((2 * n + 5) as u64)?;
    let (alpha, zero) = (k.generator(ctx)?, d.zero());
    let (mut column, mut trace, mut columns) = (v.clone(), d.zero(), Vec::with_capacity(n));
    for i in 0..n {
        let p = k.representative(&column)?.clone();
        trace = d.add(ctx, &trace, p.coefficient(i).unwrap_or(&zero))?;
        columns.push(p);
        column = k.mul(ctx, &column, &alpha)?;
    }
    let ring = tower.ring(h, "norm")?;
    let constant = ring.constant(ctx, v.clone())?;
    let norm = produce_norm(ctx, tower, h, &constant, &mut |c, r, a, b| B::resultant(c, r, a, b))?;
    demand(norm.value.degree() <= 0, Code::VerificationFailed, "scalar norm")?;
    let value = norm.value.coefficient(0).cloned().unwrap_or_else(|| d.zero());
    let system = LinearSystem {
        columns: n,
        matrix: (0..n)
            .map(|i| {
                columns
                    .iter()
                    .map(|p| p.coefficient(i).unwrap_or(&zero).clone())
                    .collect()
            })
            .collect(),
        rhs: (0..n).map(|_| d.zero()).collect(),
    };
    let determinant = solve_linear_system(ctx, &d, &system)?;
    // The determinant from the record equals the norm (TypeScript's independent check).
    let mut det = if determinant.pivots.len() == n {
        d.one()
    } else {
        d.zero()
    };
    if determinant.pivots.len() == n {
        for op in &determinant.operations {
            match op {
                RowOperation::Swap { .. } => det = d.neg(ctx, &det)?,
                RowOperation::Scale { factor, .. } => det = d.exact_divide(ctx, &det, factor)?,
                RowOperation::Add { .. } => {}
            }
        }
    }
    demand(det == value, Code::VerificationFailed, "independent determinant norm")?;
    Ok(Invariants {
        columns,
        trace,
        norm: value,
        determinant,
    })
}
