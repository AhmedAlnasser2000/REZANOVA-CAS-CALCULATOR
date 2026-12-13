// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT4 G3): maximality of a reduced curve's chart order (TypeScript's `core/reduced-normality.ts` decides it
//! prime by prime; owner decision, 2026-12-09: Rust proves it by Trager's corollary).
//!
//! Trager (Integration of Algebraic Functions, 1984, Theorem 1 and Corollary 2; Abelard, CASC 2020, §3, Propositions
//! 3–4): an order O over a principal ring R in characteristic 0 or greater than n is integrally closed iff the
//! idealizer of the radical of Q·O equals O, for Q the product of the primes whose square divides disc(O); and that
//! radical is the Q-trace radical J_Q = {u ∈ O : G·u ∈ Q·Rⁿ}, G the Gram matrix of the trace form. Primes dividing
//! the discriminant once need no test (disc O = [O_max : O]²·disc O_max). TypeScript factors the discriminant and
//! tests every prime with its residue field; the verdict is the same, as both are exact criteria. TypeScript tests
//! the whole discriminant on both charts (the infinity chart's order is over F_q[u], not localized at u = 0), so Q
//! takes every repeated prime on both.
//!
//! The evidence (the outside review's guardrails): the discriminant's square-free decomposition (p-th roots where the
//! derivative vanishes) with one Bezout identity gcd(Q_all, Q_all′) = 1 for the product Q_all of its parts, which
//! over a perfect field proves every part square-free and the parts pairwise coprime; J_Q as the kernel rows of the
//! Hermite form of [G; Q·I] ([`crate::poly_module`], whose transformation is unimodular by construction, so the
//! kernel rows span every relation); J_Q checked to be an ideal; and its idealizer as TypeScript computes it, which is
//! integral iff the order is maximal. A non-integral idealizer is TypeScript's rejection.

use alloc::vec::Vec;

use crate::alg_matrix::Matrix;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_lattice::{FqFraction, FqPreimage, coordinates, preimage, verify_preimage};
use crate::fq_poly::{positive_bezout, verify_positive_bezout};
use crate::poly::{Bezout, Poly, PolyRing, exact_divide, gcd};
use crate::poly_module::{ModuleHermite, module_hermite, verify_module_hermite};
use crate::reduced_curve::{
    CurveAlgebra, CurveIdeal, CurveOrder, construct_ideal, ideal_contains, reconstruct_ideal, unit_vector,
    vector_product,
};

/// A square-free decomposition unit · ∏ part^multiplicity with its certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquareFree {
    /// The leading coefficient.
    pub unit: FqE,
    /// Monic parts with distinct multiplicities.
    pub parts: Vec<(Poly<FqE>, u64)>,
    /// gcd(Q_all, Q_all′) = 1 for Q_all the product of the parts.
    pub coprime: Bezout<FqE>,
}

fn sqf_monic(ctx: &mut Ctx, r: &PolyRing<Fq>, f: &Poly<FqE>, scale: u64, out: &mut Vec<(Poly<FqE>, u64)>) -> Res<()> {
    ctx.tick(1)?;
    if f.degree() <= 0 {
        return Ok(());
    }
    let p = r.base.characteristic();
    let derivative = r.derivative(ctx, f)?;
    let mut rest = if derivative.is_zero() {
        f.clone()
    } else {
        let mut c = gcd(ctx, r, f, &derivative)?;
        let mut w = exact_divide(ctx, r, f, &c)?;
        let mut i = 1u64;
        while w.degree() > 0 {
            let y = gcd(ctx, r, &w, &c)?;
            let z = exact_divide(ctx, r, &w, &y)?;
            if z.degree() > 0 {
                out.push((z, i * scale));
            }
            i += 1;
            c = exact_divide(ctx, r, &c, &y)?;
            w = y;
        }
        c
    };
    if rest.degree() > 0 {
        // A p-th power: take p-th roots of its coefficients.
        let mut root = Vec::new();
        for (k, c) in rest.coefficients().iter().enumerate() {
            if !(k as u64).is_multiple_of(p) {
                demand(
                    r.base.is_zero(c),
                    Code::VerificationFailed,
                    "inseparable coefficient coverage",
                )?;
            } else {
                root.push(r.base.inverse_frobenius(ctx, c)?);
            }
        }
        rest = r.make(ctx, root)?;
        sqf_monic(ctx, r, &rest, scale * p, out)?;
    }
    Ok(())
}

/// The square-free decomposition of a nonzero polynomial over F_q, checked.
pub fn square_free(ctx: &mut Ctx, r: &PolyRing<Fq>, d: &Poly<FqE>) -> Res<SquareFree> {
    demand(!d.is_zero(), Code::VerificationFailed, "nonzero reduced discriminant")?;
    let unit = r.leading(d)?;
    let inverse = r.base.inverse(ctx, &unit)?;
    let monic = r.scale(ctx, d, &inverse)?;
    let mut parts = Vec::new();
    sqf_monic(ctx, r, &monic, 1, &mut parts)?;
    let all = product_of(ctx, r, parts.iter().map(|(q, _)| q))?;
    let derivative = r.derivative(ctx, &all)?;
    let coprime = positive_bezout(ctx, r, &all, &derivative)?;
    let proof = SquareFree { unit, parts, coprime };
    verify_square_free(ctx, r, d, &proof)?;
    Ok(proof)
}

fn product_of<'a>(ctx: &mut Ctx, r: &PolyRing<Fq>, items: impl Iterator<Item = &'a Poly<FqE>>) -> Res<Poly<FqE>> {
    let mut out = r.one();
    for q in items {
        out = r.mul(ctx, &out, q)?;
    }
    Ok(out)
}

/// The decomposition's check: unit · ∏ part^m = d, monic parts of positive degree with distinct multiplicities,
/// and gcd(Q_all, Q_all′) = 1.
pub fn verify_square_free(ctx: &mut Ctx, r: &PolyRing<Fq>, d: &Poly<FqE>, proof: &SquareFree) -> Res<()> {
    let mut value = r.constant(ctx, proof.unit.clone())?;
    for (i, (q, m)) in proof.parts.iter().enumerate() {
        demand(
            q.degree() > 0 && r.leading(q)? == r.base.one() && *m > 0 && proof.parts[..i].iter().all(|(_, n)| n != m),
            Code::VerificationFailed,
            "square-free part shape",
        )?;
        for _ in 0..*m {
            value = r.mul(ctx, &value, q)?;
        }
    }
    demand(value == *d, Code::VerificationFailed, "square-free reconstruction")?;
    let all = product_of(ctx, r, proof.parts.iter().map(|(q, _)| q))?;
    let derivative = r.derivative(ctx, &all)?;
    verify_positive_bezout(ctx, r, &all, &derivative, &proof.coprime)?;
    demand(
        proof.coprime.gcd == r.one(),
        Code::VerificationFailed,
        "square-free coprime parts",
    )
}

/// Rust's maximality evidence for one chart order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Maximality {
    /// The discriminant's square-free decomposition.
    pub discriminant: SquareFree,
    /// Q, the product of the repeated parts (1 when none).
    pub q: Poly<FqE>,
    /// The test when Q ≠ 1.
    pub radical: Option<RadicalTest>,
}

/// The Q-trace radical and its idealizer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadicalTest {
    /// The Hermite form of [G; Q·I]; its kernel rows give J_Q.
    pub hermite: ModuleHermite<FqE>,
    /// J_Q as an ideal of the order.
    pub radical: CurveIdeal,
    /// The idealizer of J_Q.
    pub idealizer: FqPreimage,
}

fn relation_rows(ctx: &mut Ctx, order: &CurveOrder, q: &Poly<FqE>, n: usize) -> Res<Matrix<Poly<FqE>>> {
    let r = &order.field.ring;
    let mut rows = Vec::with_capacity(2 * n);
    for row in &order.gram {
        let mut out = Vec::with_capacity(n);
        for v in row {
            demand(
                v.denominator().degree() == 0,
                Code::VerificationFailed,
                "integral reduced trace",
            )?;
            out.push(v.numerator().clone());
        }
        rows.push(out);
    }
    for i in 0..n {
        rows.push((0..n).map(|j| if i == j { q.clone() } else { r.zero() }).collect());
    }
    ctx.allocate((2 * n * n) as u64)?;
    Ok(rows)
}

fn radical_rows(ctx: &mut Ctx, order: &CurveOrder, hermite: &ModuleHermite<FqE>, n: usize) -> Res<Matrix<FqFraction>> {
    let f = &order.field;
    let one = f.ring.one();
    demand(
        hermite.pivots.len() == n && hermite.transformation.len() == 2 * n,
        Code::VerificationFailed,
        "complete trace radical relations",
    )?;
    let mut rows = Vec::with_capacity(n);
    for row in &hermite.transformation[n..] {
        let mut out = Vec::with_capacity(n);
        for p in &row[..n] {
            out.push(f.make(ctx, p, &one)?);
        }
        rows.push(out);
    }
    Ok(rows)
}

fn idealizer_constraints(ctx: &mut Ctx, order: &CurveOrder, radical: &CurveIdeal) -> Res<Matrix<FqFraction>> {
    let n = radical.lattice.dimension;
    ctx.allocate((n * n * n) as u64)?;
    let mut out = Vec::with_capacity(n * n);
    for row in &radical.lattice.basis {
        let mut columns = Vec::with_capacity(n);
        for j in 0..n {
            let unit = unit_vector(order, j);
            let product = vector_product(ctx, order, row, &unit)?;
            columns.push(coordinates(ctx, &order.field, &radical.lattice, &product)?);
        }
        for i in 0..n {
            out.push(columns.iter().map(|c| c[i].clone()).collect());
        }
    }
    Ok(out)
}

/// Proves a chart order maximal (TypeScript's `certifyReducedOrderMaximality`, by Trager's corollary), or rejects
/// the reduction as TypeScript does.
pub fn certify_maximality(ctx: &mut Ctx, algebra: &CurveAlgebra, order: &CurveOrder) -> Res<Maximality> {
    demand(
        algebra.characteristic() > algebra.dimension as u64,
        Code::InvalidInput,
        "tame reduced characteristic",
    )?;
    let r = &order.field.ring;
    let n = algebra.dimension;
    let discriminant = square_free(ctx, r, &order.discriminant)?;
    let q = product_of(
        ctx,
        r,
        discriminant.parts.iter().filter(|(_, m)| *m >= 2).map(|(p, _)| p),
    )?;
    let radical = if q.degree() <= 0 {
        None
    } else {
        let rows = relation_rows(ctx, order, &q, n)?;
        let hermite = module_hermite(ctx, r, &rows, n, None)?;
        let input = radical_rows(ctx, order, &hermite, n)?;
        let radical = construct_ideal(ctx, algebra, order, &input)?;
        let constraints = idealizer_constraints(ctx, order, &radical)?;
        let idealizer = preimage(ctx, &order.field, &constraints, n)?;
        let integral = idealizer
            .result
            .basis
            .iter()
            .all(|row| row.iter().all(|v| v.denominator().degree() == 0));
        if !integral {
            return fail(Code::Rejected, "reduced order not locally maximal");
        }
        Some(RadicalTest {
            hermite,
            radical,
            idealizer,
        })
    };
    let proof = Maximality {
        discriminant,
        q,
        radical,
    };
    verify_maximality(ctx, algebra, order, &proof)?;
    Ok(proof)
}

/// The check: tameness, the decomposition of the order's discriminant, Q from its repeated parts, and when Q ≠ 1
/// the relations' Hermite form, J_Q as an ideal (G·J_Q ⊂ Q·Rⁿ by the kernel rows, Q·O ⊂ J_Q), and an integral
/// idealizer containing O.
pub fn verify_maximality(ctx: &mut Ctx, algebra: &CurveAlgebra, order: &CurveOrder, proof: &Maximality) -> Res<()> {
    demand(
        algebra.characteristic() > algebra.dimension as u64,
        Code::VerificationFailed,
        "tame maximality hypotheses",
    )?;
    let r = &order.field.ring;
    let n = algebra.dimension;
    verify_square_free(ctx, r, &order.discriminant, &proof.discriminant)?;
    let q = product_of(
        ctx,
        r,
        proof.discriminant.parts.iter().filter(|(_, m)| *m >= 2).map(|(p, _)| p),
    )?;
    demand(q == proof.q, Code::VerificationFailed, "maximality repeated primes")?;
    let Some(test) = &proof.radical else {
        return demand(q.degree() <= 0, Code::VerificationFailed, "maximality radical coverage");
    };
    let rows = relation_rows(ctx, order, &q, n)?;
    verify_module_hermite(ctx, r, &rows, n, &test.hermite)?;
    let input = radical_rows(ctx, order, &test.hermite, n)?;
    reconstruct_ideal(ctx, algebra, order, &input, &test.radical.lattice)?;
    let f = &order.field;
    let qf = f.make(ctx, &q, &r.one())?;
    for j in 0..n {
        let mut unit = unit_vector(order, j);
        unit[j] = qf.clone();
        demand(
            ideal_contains(ctx, order, &test.radical.lattice, &unit)?,
            Code::VerificationFailed,
            "trace radical contains Q·O",
        )?;
    }
    let constraints = idealizer_constraints(ctx, order, &test.radical)?;
    verify_preimage(ctx, f, &constraints, n, &test.idealizer)?;
    demand(
        test.idealizer
            .result
            .basis
            .iter()
            .all(|row| row.iter().all(|v| v.denominator().degree() == 0)),
        Code::VerificationFailed,
        "reduced order not locally maximal",
    )?;
    for j in 0..n {
        let unit = unit_vector(order, j);
        demand(
            ideal_contains(ctx, order, &test.idealizer.result, &unit)?,
            Code::VerificationFailed,
            "reduced idealizer complete unit containment",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
