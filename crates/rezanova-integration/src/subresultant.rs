// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: Brown's subresultant PRS with its actual scaling (port of `core/subresultant.ts`).
//!
//! These values are not unique up to normalization the way a monic GCD is: the Lazard–Rioboo–Trager step reads the
//! indexed subresultants directly, so the scaling, the swapped-order signs and the indexing are ported exactly.
//! Reference: Brown (1978), as documented by SymPy 1.14 `euclidtools`.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Ctx, Res};
use crate::field::{IntegralDomain, Ring, ring_power};
use crate::poly::{Poly, PolyRing, PseudoDivision, pseudo_divide};

/// One remainder step of the PRS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubresultantStep<E> {
    /// The pseudo-division of the current pair.
    pub pseudo: PseudoDivision<E>,
    /// Brown's normalization divisor for this step.
    pub divisor: E,
    /// The next remainder, `pseudo.remainder / divisor`.
    pub next: Poly<E>,
    /// Brown's negative principal scalar for `next`; `None` at termination.
    pub negative_principal: Option<E>,
}

/// Whether an indexed subresultant is the highest boundary (`j = min(deg a, deg b)`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IndexKind {
    /// `j < n`.
    Ordinary,
    /// `j = n`.
    HighestBoundary,
}

/// The `j`-th subresultant, in the caller's input order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IndexedSubresultant<E> {
    /// `j`.
    pub index: usize,
    /// Ordinary or highest boundary.
    pub kind: IndexKind,
    /// The subresultant polynomial (zero when it vanishes).
    pub polynomial: Poly<E>,
    /// Its degree (−1 for zero).
    pub degree: isize,
    /// Its coefficient of degree `j` (the principal subresultant coefficient).
    pub principal: E,
}

/// The complete PRS and its indexed subresultants and resultant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Subresultants<E> {
    /// `(deg a, deg b)` as given.
    pub input_degrees: (isize, isize),
    /// Whether the inputs were swapped internally (`deg a < deg b`).
    pub swapped: bool,
    /// The remainder steps.
    pub steps: Vec<SubresultantStep<E>>,
    /// Subresultants `0 … n−1`, plus `n` when the degrees differ.
    pub indexed: Vec<IndexedSubresultant<E>>,
    /// The scalar resultant.
    pub resultant: E,
}

fn sign<D: Ring>(ctx: &mut Ctx, d: &D, odd: bool) -> Res<D::E> {
    d.of_integer(ctx, &if odd { BigInt::from(-1) } else { BigInt::ONE })
}

fn coefficient_divide<D: IntegralDomain>(ctx: &mut Ctx, r: &PolyRing<D>, a: &Poly<D::E>, b: &D::E) -> Res<Poly<D::E>> {
    ctx.allocate(a.coefficients().len() as u64)?;
    let mut out = Vec::with_capacity(a.coefficients().len());
    for c in a.coefficients() {
        out.push(r.base.exact_divide(ctx, c, b)?);
    }
    r.make(ctx, out)
}

/// Brown's subresultant PRS of `a` and `b` over an integral domain.
pub fn subresultants<D: IntegralDomain>(
    ctx: &mut Ctx,
    r: &PolyRing<D>,
    a: &Poly<D::E>,
    b: &Poly<D::E>,
) -> Res<Subresultants<D::E>> {
    let d = &r.base;
    let (da, db) = (a.degree(), b.degree());
    let swapped = da < db;
    let (mut f, mut g) = if swapped {
        (b.clone(), a.clone())
    } else {
        (a.clone(), b.clone())
    };
    let (m, n) = (da.max(db), da.min(db));
    ctx.allocate(((n + 1).max(0) * 2 + 4) as u64)?;
    let mut steps = Vec::new();
    let mut values: BTreeMap<isize, Poly<D::E>> = BTreeMap::new();
    let mut resultant = d.zero();
    if n >= 0 {
        let lg = r.leading(&g)?;
        let p = ring_power(ctx, d, &lg, (m - n) as u64)?;
        let mut c = d.neg(ctx, &p)?;
        let mut divisor = sign(ctx, d, (m - n + 1) % 2 == 1)?;
        if m > n {
            let s = ring_power(ctx, d, &lg, (m - n - 1) as u64)?;
            values.insert(n, r.scale(ctx, &g, &s)?);
        }
        if n == 0 {
            resultant = ring_power(ctx, d, &lg, m as u64)?;
        } else {
            loop {
                ctx.tick(1)?;
                let pseudo = pseudo_divide(ctx, r, &f, &g)?;
                let next = coefficient_divide(ctx, r, &pseudo.remainder, &divisor)?;
                let (degree, previous) = (next.degree(), g.degree());
                if degree < 0 {
                    ctx.allocate(4)?;
                    steps.push(SubresultantStep {
                        pseudo,
                        divisor,
                        next,
                        negative_principal: None,
                    });
                    break;
                }
                let drop = previous - degree;
                let ln = r.leading(&next)?;
                let negative_lc = d.neg(ctx, &ln)?;
                let next_c = if drop == 1 {
                    negative_lc
                } else {
                    let num = ring_power(ctx, d, &negative_lc, drop as u64)?;
                    let den = ring_power(ctx, d, &c, (drop - 1) as u64)?;
                    d.exact_divide(ctx, &num, &den)?
                };
                ctx.allocate(4)?;
                values.insert(previous - 1, next.clone());
                let minus_c = d.neg(ctx, &next_c)?;
                let scaled = r.scale(ctx, &next, &minus_c)?;
                values.insert(degree, coefficient_divide(ctx, r, &scaled, &ln)?);
                if degree == 0 {
                    resultant = d.neg(ctx, &next_c)?;
                }
                let lg = r.leading(&g)?;
                let cd = ring_power(ctx, d, &c, drop as u64)?;
                let t = d.mul(ctx, &lg, &cd)?;
                let next_divisor = d.neg(ctx, &t)?;
                steps.push(SubresultantStep {
                    pseudo,
                    divisor: core::mem::replace(&mut divisor, next_divisor),
                    next: next.clone(),
                    negative_principal: Some(next_c.clone()),
                });
                c = next_c;
                f = core::mem::replace(&mut g, next);
            }
        }
    }
    let count = if n < 0 { 0 } else { n + isize::from(m > n) };
    let mut indexed = Vec::with_capacity(count.max(0) as usize);
    for j in 0..count {
        ctx.tick(1)?;
        let value = values.get(&j).cloned().unwrap_or_else(|| r.zero());
        let polynomial = if swapped {
            let s = sign(ctx, d, ((da - j) * (db - j)) % 2 != 0)?;
            r.scale(ctx, &value, &s)?
        } else {
            value
        };
        ctx.allocate(5)?;
        let principal = polynomial.coefficient(j as usize).cloned().unwrap_or_else(|| d.zero());
        indexed.push(IndexedSubresultant {
            index: j as usize,
            kind: if j == n {
                IndexKind::HighestBoundary
            } else {
                IndexKind::Ordinary
            },
            degree: polynomial.degree(),
            polynomial,
            principal,
        });
    }
    if swapped {
        let s = sign(ctx, d, (da * db) % 2 != 0)?;
        resultant = d.mul(ctx, &resultant, &s)?;
    }
    Ok(Subresultants {
        input_degrees: (da, db),
        swapped,
        steps,
        indexed,
        resultant,
    })
}

/// The scalar resultant of `a` and `b`.
pub fn resultant<D: IntegralDomain>(ctx: &mut Ctx, r: &PolyRing<D>, a: &Poly<D::E>, b: &Poly<D::E>) -> Res<D::E> {
    Ok(subresultants(ctx, r, a, b)?.resultant)
}

#[cfg(test)]
mod tests;
