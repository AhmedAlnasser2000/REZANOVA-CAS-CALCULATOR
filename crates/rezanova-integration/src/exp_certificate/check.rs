// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The identity checks of a non-elementarity certificate. This file is the whole replay path's mathematics for
//! non-elementary results: it never runs Hermite reduction, a resultant, a GCD, a Risch solver, a linear solver or a
//! unit analysis (a test reads this source to keep it that way). Every gcd, resultant and decomposition is proved by
//! the identities its certificate supplies; derivatives, products, exact-division checks by monic divisors, the
//! Hasse derivatives, the degree bound and the coefficient system are recomputed from the stated values.

use rezanova_bigint::BigInt;

use crate::admission::{FirstElement, FirstField, Qx, QxElement};
use crate::differential::Differential;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::execution_input::ExponentialInput;
use crate::exp_verify::check_log_term;
use crate::field::{RationalField, Ring};
use crate::first_hermite::special_power;
use crate::first_primitive::conditions;
use crate::first_residue::{elimination_ring, residue_inputs};
use crate::poly::{Poly, PolyRing, divide};
use crate::rational::Rational;
use crate::rde::{columns, degree_bound, hasse, multiply_factor, rde_matrix};

use super::{ChainStep, LaurentCertificate, NonElementaryProof, Obstruction, RdeCertificate, ResidueCertificate};

const FAIL: Code = Code::VerificationFailed;

/// `a^n` in K[z].
fn power<F: crate::field::Field>(ctx: &mut Ctx, d: &PolyRing<F>, a: &Poly<F::E>, n: isize) -> Res<Poly<F::E>> {
    let mut out = d.one();
    for _ in 0..n.max(0) {
        out = d.mul(ctx, &out, a)?;
    }
    Ok(out)
}

/// Whether a denominator in t is a power of t.
fn special(field: &FirstField, d: &Poly<QxElement>) -> bool {
    special_power(d, |c| field.base().is_zero(c)) as isize == d.degree()
}

/// Hermite's field part is proper in t with a denominator that t does not divide (or zero). This makes it unique:
/// two such parts leaving Laurent remainders differ by one whose derivative is Laurent, which has no normal pole, so
/// is zero. Without it an added constant, or an added Laurent term with a solvable coefficient, would give another
/// valid certificate.
fn hermite_shaped(field: &FirstField, f: &FirstElement) -> bool {
    let (n, d) = (f.numerator(), f.denominator());
    n.is_zero() || (n.degree() < d.degree() && d.coefficient(0).is_some_and(|v| !field.base().is_zero(v)))
}

/// The resultant of `a` and `b` over Q(x)[z], from Brown's chain: every pseudo-division identity, Brown's divisors
/// and principal coefficients, and the degree transitions (TypeScript's `verifySubresultants`, for the resultant).
pub(crate) fn chain_resultant<F: crate::field::Field>(
    ctx: &mut Ctx,
    r: &PolyRing<PolyRing<F>>,
    a: &Poly<Poly<F::E>>,
    b: &Poly<Poly<F::E>>,
    steps: &[ChainStep<F::E>],
) -> Res<Poly<F::E>> {
    let d = &r.base;
    let (da, db) = (a.degree(), b.degree());
    let swapped = da < db;
    let (mut f, mut g) = if swapped {
        (b.clone(), a.clone())
    } else {
        (a.clone(), b.clone())
    };
    let (m, n) = (da.max(db), da.min(db));
    demand(n >= 0, FAIL, "zero resultant input")?;
    let lg = r.leading(&g)?;
    let lead = power(ctx, d, &lg, m - n)?;
    let mut c = d.neg(ctx, &lead)?;
    let minus = d.neg(ctx, &d.one())?;
    let mut divisor = if (m - n + 1) % 2 == 1 { minus.clone() } else { d.one() };
    let mut resultant = d.zero();
    if n == 0 {
        demand(steps.is_empty(), FAIL, "PRS step count")?;
        resultant = power(ctx, d, &lg, m)?;
    } else {
        let mut at = 0;
        loop {
            ctx.tick(1)?;
            let Some(step) = steps.get(at) else {
                return fail(FAIL, "PRS chain ends early");
            };
            at += 1;
            let lg = r.leading(&g)?;
            let multiplier = power(ctx, d, &lg, (f.degree() - g.degree() + 1).max(0))?;
            let left = r.scale(ctx, &f, &multiplier)?;
            let qg = r.mul(ctx, &step.quotient, &g)?;
            let scaled = r.scale(ctx, &step.next, &divisor)?;
            let right = r.add(ctx, &qg, &scaled)?;
            let reduced = step.next.degree() < g.degree();
            demand(left == right && reduced, FAIL, "PRS pseudo-division identity")?;
            if step.next.degree() < 0 {
                demand(step.principal.is_none() && at == steps.len(), FAIL, "PRS termination")?;
                break;
            }
            let drop = g.degree() - step.next.degree();
            let Some(principal) = &step.principal else {
                return fail(FAIL, "PRS principal coefficient");
            };
            let ln = r.leading(&step.next)?;
            let negative = d.neg(ctx, &ln)?;
            let cd = power(ctx, d, &c, drop - 1)?;
            let left = d.mul(ctx, principal, &cd)?;
            demand(
                left == power(ctx, d, &negative, drop)?,
                FAIL,
                "PRS principal coefficient",
            )?;
            if step.next.degree() == 0 {
                resultant = d.neg(ctx, principal)?;
            }
            let cd = power(ctx, d, &c, drop)?;
            let t = d.mul(ctx, &lg, &cd)?;
            divisor = d.neg(ctx, &t)?;
            c = principal.clone();
            f = core::mem::replace(&mut g, step.next.clone());
        }
    }
    if swapped && (da * db) % 2 != 0 {
        resultant = d.mul(ctx, &resultant, &minus)?;
    }
    Ok(resultant)
}

/// A nonconstant residue: Hermite's identity, the residual's normality, the chain's resultant and the witness.
fn check_residue(ctx: &mut Ctx, e: &ExponentialInput, c: &ResidueCertificate) -> Res<()> {
    let (field, k) = (&e.field, e.field.base());
    demand(hermite_shaped(field, &c.field_part), FAIL, "Hermite field part shape")?;
    let df = field.derive(ctx, &c.field_part)?;
    let sum = field.add(ctx, &df, &c.laurent)?;
    let sum = field.add(ctx, &sum, &c.residual)?;
    demand(sum == e.input, FAIL, "Hermite identity")?;
    demand(
        special(field, c.laurent.denominator()),
        FAIL,
        "Laurent part denominator",
    )?;
    let (a, d) = (c.residual.numerator(), c.residual.denominator());
    let normal_part = !a.is_zero() && a.degree() < d.degree() && d.coefficient(0).is_some_and(|v| !k.is_zero(v));
    demand(normal_part, FAIL, "proper normal residual")?;
    let r = field.ring();
    let dn = field.total_derivative(ctx, d)?;
    let sd = r.mul(ctx, &c.normal.0, d)?;
    let ud = r.mul(ctx, &c.normal.1, &dn)?;
    demand(r.add(ctx, &sd, &ud)? == r.one(), FAIL, "residual normality")?;
    let (den, res) = residue_inputs(ctx, field, &c.residual, &dn)?;
    let elimination = elimination_ring(field)?;
    let resultant = chain_resultant(ctx, &elimination, &den, &res, &c.chain)?;
    let kz = &elimination.base;
    demand(resultant.degree() == d.degree(), FAIL, "residue resultant degree")?;
    let monic = !k.is_zero(&c.scalar) && kz.leading(&c.monic)? == k.one();
    demand(
        monic && kz.scale(ctx, &c.monic, &c.scalar)? == resultant,
        FAIL,
        "normalized residue resultant",
    )?;
    demand(
        c.witness < c.monic.coefficients().len(),
        FAIL,
        "nonconstant residue witness",
    )?;
    for (i, coefficient) in c.monic.coefficients().iter().enumerate().take(c.witness + 1) {
        let constant = k.is_zero(&k.derive(ctx, coefficient)?);
        demand(constant == (i < c.witness), FAIL, "nonconstant residue witness")?;
    }
    Ok(())
}

/// No solution of y′ + a·y = b in Q(x): the cleared equation, the denominator bound from the certified square-free
/// decomposition and valuation splits, the polynomial equation, the degree bound and the inconsistency witness.
pub(crate) fn check_no_solution(ctx: &mut Ctx, k: &Qx, a: &QxElement, b: &QxElement, c: &RdeCertificate) -> Res<()> {
    let r: &PolyRing<RationalField> = &k.ring;
    let t = &c.cleared;
    let ba = r.mul(ctx, &t.b, a.denominator())?;
    let aa = r.mul(ctx, &t.a, a.numerator())?;
    let cb = r.mul(ctx, &t.c, b.denominator())?;
    let ab = r.mul(ctx, &t.a, b.numerator())?;
    demand(!t.a.is_zero() && ba == aa && cb == ab, FAIL, "cleared equation")?;
    let sf = &c.decomposition;
    demand(!sf.scalar.is_zero(), FAIL, "square-free scalar")?;
    let (mut product, mut all, mut previous) = (r.constant(ctx, sf.scalar.clone())?, r.one(), 0);
    for f in &sf.factors {
        let ordered = f.multiplicity > previous && f.factor.degree() > 0 && r.leading(&f.factor)? == Rational::one();
        demand(ordered, FAIL, "square-free factor order")?;
        previous = f.multiplicity;
        let p = r.power(ctx, &f.factor, f.multiplicity)?;
        product = r.mul(ctx, &product, &p)?;
        all = r.mul(ctx, &all, &f.factor)?;
    }
    demand(product == t.a, FAIL, "square-free product")?;
    let dall = r.derivative(ctx, &all)?;
    let u = r.mul(ctx, &c.square_free.0, &all)?;
    let v = r.mul(ctx, &c.square_free.1, &dall)?;
    demand(r.add(ctx, &u, &v)? == r.one(), FAIL, "square-free factors")?;
    let largest = sf.factors.last().map_or(0, |f| f.multiplicity) as usize;
    let hb = hasse(ctx, r, &t.b, largest)?;
    demand(c.splits.len() == sf.factors.len(), FAIL, "valuation coverage")?;
    let mut bound = r.one();
    for (block, splits) in sf.factors.iter().zip(&c.splits) {
        let s = block.multiplicity as usize;
        demand(splits.len() == s, FAIL, "valuation coverage")?;
        let mut remaining = block.factor.clone();
        for (j, (split, h)) in splits.iter().zip(&hb).enumerate() {
            let g = &split.gcd;
            demand(
                g.degree() >= 0 && r.leading(g)? == Rational::one(),
                FAIL,
                "valuation split",
            )?;
            let sr = r.mul(ctx, &split.s, &remaining)?;
            let th = r.mul(ctx, &split.t, h)?;
            demand(r.add(ctx, &sr, &th)? == *g, FAIL, "valuation split Bezout identity")?;
            let component = divide(ctx, r, &remaining, g)?;
            let divides = component.remainder.is_zero() && divide(ctx, r, h, g)?.remainder.is_zero();
            demand(divides, FAIL, "valuation split divides")?;
            remaining = g.clone();
            if j + 1 < s {
                bound = multiply_factor(ctx, r, &bound, &component.quotient, j as u64)?;
            } else if component.quotient.degree() > 0 {
                return fail(FAIL, "RDE resonance");
            }
        }
        bound = multiply_factor(ctx, r, &bound, &remaining, s as u64 - 1)?;
    }
    let ax = r.mul(ctx, &t.a, &bound)?;
    let bu = r.mul(ctx, &t.b, &bound)?;
    let du = r.derivative(ctx, &bound)?;
    let adu = r.mul(ctx, &t.a, &du)?;
    let bx = r.sub(ctx, &bu, &adu)?;
    let uu = r.mul(ctx, &bound, &bound)?;
    let cx = r.mul(ctx, &t.c, &uu)?;
    let p = &c.polynomial;
    let (pb, bp) = (r.mul(ctx, &p.a, &bx)?, r.mul(ctx, &p.b, &ax)?);
    let (pc, cp) = (r.mul(ctx, &p.a, &cx)?, r.mul(ctx, &p.c, &ax)?);
    demand(!p.a.is_zero() && pb == bp && pc == cp, FAIL, "polynomial equation")?;
    let degree = degree_bound(ctx, r, p)?;
    let n = columns(ctx, &degree)?;
    let system = rde_matrix(ctx, r, p, n)?;
    demand(
        c.witness.len() == system.matrix.len(),
        FAIL,
        "inconsistency witness length",
    )?;
    let q = &r.base;
    for j in 0..n {
        let mut sum = q.zero();
        for (w, row) in c.witness.iter().zip(&system.matrix) {
            let term = q.mul(ctx, w, &row[j])?;
            sum = q.add(ctx, &sum, &term)?;
        }
        demand(sum.is_zero(), FAIL, "inconsistency witness column")?;
    }
    let mut sum = q.zero();
    for (w, v) in c.witness.iter().zip(&system.rhs) {
        let term = q.mul(ctx, w, v)?;
        sum = q.add(ctx, &sum, &term)?;
    }
    demand(sum == Rational::one(), FAIL, "inconsistency witness right-hand side")
}

/// A Laurent obstruction: f = D(F) + Σ log derivatives + R with R a Laurent polynomial in t whose coefficient at k
/// has a Risch equation y′ + k·g′·y = c_k with no rational solution.
fn check_laurent(ctx: &mut Ctx, e: &ExponentialInput, c: &LaurentCertificate) -> Res<()> {
    let (field, k) = (&e.field, e.field.base());
    demand(c.logs.len() == c.certificates.len(), FAIL, "certificate term coverage")?;
    demand(hermite_shaped(field, &c.field_part), FAIL, "Hermite field part shape")?;
    let mut sum = field.derive(ctx, &c.field_part)?;
    for (t, certificate) in c.logs.iter().zip(&c.certificates) {
        ctx.tick(1)?;
        check_log_term(ctx, field, t, certificate)?;
        sum = field.add(ctx, &sum, &certificate.trace)?;
    }
    let remainder = field.sub(ctx, &e.input, &sum)?;
    let den = remainder.denominator();
    demand(special(field, den), FAIL, "Laurent remainder denominator")?;
    let offset = BigInt::from(den.degree() as u64);
    let index = (&c.power + &offset).to_u64();
    let coefficient = index.and_then(|i| remainder.numerator().coefficient(i as usize));
    let Some(coefficient) = coefficient.filter(|v| !c.power.is_zero() && !k.is_zero(v)) else {
        return fail(FAIL, "Laurent coefficient");
    };
    let scale = k.of_integer(ctx, &c.power)?;
    let a = k.mul(ctx, &scale, field.rate()?)?;
    check_no_solution(ctx, k, &a, coefficient, &c.rde)
}

/// Checks `proof` against the separately supplied integrand `e`: the binding, the conditions, and the certificate.
pub fn check_nonelementary(ctx: &mut Ctx, e: &ExponentialInput, proof: &NonElementaryProof) -> Res<()> {
    let bound =
        proof.argument == e.admission.argument && proof.arguments == e.admission.arguments && proof.input == e.input;
    demand(bound, FAIL, "the proof belongs to another integrand")?;
    demand(conditions(ctx, e, None)? == proof.conditions, FAIL, "conditions")?;
    match &proof.obstruction {
        Obstruction::Residue(c) => check_residue(ctx, e, c),
        Obstruction::Laurent(c) => check_laurent(ctx, e, c),
    }
}
