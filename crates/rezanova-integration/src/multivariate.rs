// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: sparse multivariate polynomials over a field and their GCD (port of `core/multivariate-polynomial.ts` and
//! `core/multivariate-gcd.ts`).
//!
//! Terms are kept in descending lexicographic order of exponents, the first coordinate outermost. The GCD is the
//! recursive primitive PRS of the TypeScript kernel, normalized to a leading coefficient of one; that normalization
//! makes it unique, so the cofactors `a / gcd` and `b / gcd` are unique too. The TypeScript proof records (content
//! chains, pseudo-divisions, Bézout witnesses) are not rebuilt: Rust carries its own proofs (PORT1 G3). Recursion
//! depth is bounded by twice the number of variables.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring, ring_power};

/// One term: exponents (one per variable) and a nonzero coefficient.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Term<E> {
    /// The exponents, outermost variable first.
    pub powers: Vec<u64>,
    /// The coefficient.
    pub coefficient: E,
}

/// A multivariate polynomial: nonzero terms in descending lexicographic order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mv<E> {
    terms: Vec<Term<E>>,
}

impl<E> Mv<E> {
    /// The terms, highest first.
    pub fn terms(&self) -> &[Term<E>] {
        &self.terms
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }
}

/// K[y_1, …, y_n] for a field K.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MvRing<F> {
    /// K.
    pub field: F,
    /// The number of variables.
    pub arity: usize,
}

impl<F: Field + Clone> MvRing<F> {
    /// K[y_1, …, y_arity].
    pub fn new(field: F, arity: usize) -> MvRing<F> {
        MvRing { field, arity }
    }

    /// The coefficient ring K[y_2, …, y_n]; fails for arity zero.
    pub fn lower(&self) -> Res<MvRing<F>> {
        demand(self.arity > 0, Code::DomainMismatch, "multivariate recursion")?;
        Ok(MvRing {
            field: self.field.clone(),
            arity: self.arity - 1,
        })
    }

    /// The canonical polynomial with these terms: like terms combined, zeros dropped, sorted.
    pub fn make(&self, ctx: &mut Ctx, terms: Vec<Term<F::E>>) -> Res<Mv<F::E>> {
        ctx.allocate((terms.len() * (self.arity + 4) + 3) as u64)?;
        let mut map: BTreeMap<Vec<u64>, F::E> = BTreeMap::new();
        for term in terms {
            ctx.tick(1)?;
            demand(
                term.powers.len() == self.arity,
                Code::InvalidInput,
                "multivariate exponents",
            )?;
            let sum = match map.remove(&term.powers) {
                Some(previous) => self.field.add(ctx, &previous, &term.coefficient)?,
                None => term.coefficient,
            };
            if !self.field.is_zero(&sum) {
                map.insert(term.powers, sum);
            }
        }
        ctx.tick((map.len() as u64) * (self.arity as u64 + 1))?;
        let terms = map
            .into_iter()
            .rev()
            .map(|(powers, coefficient)| Term { powers, coefficient })
            .collect();
        Ok(Mv { terms })
    }

    /// The constant `v`.
    pub fn constant(&self, ctx: &mut Ctx, v: F::E) -> Res<Mv<F::E>> {
        ctx.allocate(self.arity as u64 + 1)?;
        self.make(
            ctx,
            [Term {
                powers: alloc::vec![0; self.arity],
                coefficient: v,
            }]
            .into(),
        )
    }

    /// `a · v` for a scalar `v`.
    pub fn scale(&self, ctx: &mut Ctx, a: &Mv<F::E>, v: &F::E) -> Res<Mv<F::E>> {
        ctx.allocate(a.terms.len() as u64 * 2)?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            terms.push(Term {
                powers: t.powers.clone(),
                coefficient: self.field.mul(ctx, &t.coefficient, v)?,
            });
        }
        self.make(ctx, terms)
    }

    /// `a` divided by its leading coefficient (zero stays zero).
    pub fn monic(&self, ctx: &mut Ctx, a: &Mv<F::E>) -> Res<Mv<F::E>> {
        match a.terms.first() {
            Some(t) => {
                let inv = self.field.inverse(ctx, &t.coefficient)?;
                self.scale(ctx, a, &inv)
            }
            None => Ok(a.clone()),
        }
    }

    /// The coefficients in the outermost variable, from degree zero up, in the lower ring.
    pub fn coefficients(&self, ctx: &mut Ctx, a: &Mv<F::E>) -> Res<Vec<Mv<F::E>>> {
        let lower = self.lower()?;
        let size = a.terms.first().map_or(0, |t| t.powers[0] as usize + 1);
        ctx.allocate((size + a.terms.len() * (self.arity + 2)) as u64)?;
        let mut buckets: Vec<Vec<Term<F::E>>> = (0..size).map(|_| Vec::new()).collect();
        for t in &a.terms {
            ctx.tick(1)?;
            buckets[t.powers[0] as usize].push(Term {
                powers: t.powers[1..].into(),
                coefficient: t.coefficient.clone(),
            });
        }
        buckets.into_iter().map(|terms| lower.make(ctx, terms)).collect()
    }

    /// `a · y_1^power` for `a` in the lower ring.
    pub fn lift(&self, ctx: &mut Ctx, a: &Mv<F::E>, power: u64) -> Res<Mv<F::E>> {
        demand(self.arity > 0, Code::DomainMismatch, "no coefficient ring")?;
        ctx.allocate((a.terms.len() * (self.arity + 2)) as u64)?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            let mut powers = Vec::with_capacity(self.arity);
            powers.push(power);
            powers.extend_from_slice(&t.powers);
            terms.push(Term {
                powers,
                coefficient: t.coefficient.clone(),
            });
        }
        self.make(ctx, terms)
    }

    /// The degree in the outermost variable (−1 for zero).
    pub fn outer_degree(&self, a: &Mv<F::E>) -> Res<i64> {
        demand(self.arity > 0, Code::DomainMismatch, "no outer variable")?;
        Ok(a.terms.first().map_or(-1, |t| t.powers[0] as i64))
    }

    /// The leading coefficient in the outermost variable; fails for zero.
    pub fn outer_leading(&self, ctx: &mut Ctx, a: &Mv<F::E>) -> Res<Mv<F::E>> {
        match self.coefficients(ctx, a)?.pop() {
            Some(c) => Ok(c),
            None => fail(Code::InvalidInput, "zero leading coefficient"),
        }
    }
}

impl<F: Field + Clone> Ring for MvRing<F> {
    type E = Mv<F::E>;
    fn zero(&self) -> Mv<F::E> {
        Mv { terms: Vec::new() }
    }
    fn one(&self) -> Mv<F::E> {
        Mv {
            terms: [Term {
                powers: alloc::vec![0; self.arity],
                coefficient: self.field.one(),
            }]
            .into(),
        }
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Mv<F::E>> {
        let v = self.field.of_integer(ctx, n)?;
        self.constant(ctx, v)
    }
    fn add(&self, ctx: &mut Ctx, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<Mv<F::E>> {
        ctx.allocate((a.terms.len() + b.terms.len()) as u64)?;
        self.make(ctx, a.terms.iter().chain(&b.terms).cloned().collect())
    }
    fn sub(&self, ctx: &mut Ctx, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<Mv<F::E>> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Mv<F::E>) -> Res<Mv<F::E>> {
        let m = self.field.of_integer(ctx, &BigInt::from(-1))?;
        self.scale(ctx, a, &m)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<Mv<F::E>> {
        ctx.allocate((a.terms.len() * b.terms.len() * (self.arity + 3)) as u64)?;
        let mut terms = Vec::with_capacity(a.terms.len() * b.terms.len());
        for s in &a.terms {
            for t in &b.terms {
                ctx.tick(self.arity as u64 + 1)?;
                let powers = s.powers.iter().zip(&t.powers).map(|(m, n)| m + n).collect();
                terms.push(Term {
                    powers,
                    coefficient: self.field.mul(ctx, &s.coefficient, &t.coefficient)?,
                });
            }
        }
        self.make(ctx, terms)
    }
    fn is_zero(&self, a: &Mv<F::E>) -> bool {
        a.terms.is_empty()
    }
}

impl<F: Field + Clone> IntegralDomain for MvRing<F> {
    /// Exact division by leading terms; a nonexact-division failure when `b` does not divide `a`.
    fn exact_divide(&self, ctx: &mut Ctx, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<Mv<F::E>> {
        let Some(divisor) = b.terms.first() else {
            return fail(Code::DivisionByZero, "multivariate divisor");
        };
        let (mut remainder, mut quotient) = (a.clone(), self.zero());
        while let Some(lead) = remainder.terms.first() {
            ctx.tick(1)?;
            ctx.allocate(self.arity as u64 + 2)?;
            let mut powers = Vec::with_capacity(self.arity);
            for (m, n) in lead.powers.iter().zip(&divisor.powers) {
                demand(m >= n, Code::NonexactDivision, "multivariate leading monomial")?;
                powers.push(m - n);
            }
            let coefficient = self.field.exact_divide(ctx, &lead.coefficient, &divisor.coefficient)?;
            let term = self.make(ctx, [Term { powers, coefficient }].into())?;
            quotient = self.add(ctx, &quotient, &term)?;
            let tb = self.mul(ctx, &term, b)?;
            remainder = self.sub(ctx, &remainder, &tb)?;
        }
        Ok(quotient)
    }
}

/// A GCD with both cofactors: `a = gcd · left`, `b = gcd · right`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MvGcd<E> {
    /// The GCD, with leading coefficient one (zero only when both inputs are zero).
    pub gcd: Mv<E>,
    /// `a / gcd` (zero when the GCD is zero).
    pub left: Mv<E>,
    /// `b / gcd` (zero when the GCD is zero).
    pub right: Mv<E>,
}

/// A content and its primitive part.
pub type Content<E> = (Mv<E>, Mv<E>);

/// The content in the outermost variable and the primitive part. A nonzero scalar coefficient is a unit and
/// proves the content is one without any GCD.
fn content<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, a: &Mv<F::E>) -> Res<Content<F::E>> {
    let lower = ring.lower()?;
    let cs = ring.coefficients(ctx, a)?;
    for c in cs.iter().rev() {
        ctx.tick(lower.arity as u64 + 1)?;
        if c.terms.len() == 1 && c.terms[0].powers.iter().all(|&n| n == 0) {
            ctx.allocate(4)?;
            return Ok((lower.one(), a.clone()));
        }
    }
    let mut g = lower.zero();
    ctx.allocate(cs.len() as u64 + 3)?;
    for c in &cs {
        ctx.tick(1)?;
        g = compute(ctx, &lower, &g, c)?.gcd;
    }
    let primitive = if a.is_zero() {
        a.clone()
    } else {
        let lifted = ring.lift(ctx, &g, 0)?;
        ring.exact_divide(ctx, a, &lifted)?
    };
    Ok((g, primitive))
}

/// Pseudo-division in the outermost variable: `lc(b)^e · a = q·b + r` with `e = max(deg a − deg b + 1, 0)`.
fn pseudo_remainder<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<Mv<F::E>> {
    let lower = ring.lower()?;
    let degree = ring.outer_degree(b)?;
    demand(degree >= 0, Code::DivisionByZero, "multivariate pseudo divisor")?;
    let lc = ring.outer_leading(ctx, b)?;
    let lifted_lc = ring.lift(ctx, &lc, 0)?;
    let exponent = (ring.outer_degree(a)? - degree + 1).max(0);
    let (mut remainder, mut remaining) = (a.clone(), exponent);
    while !remainder.is_zero() && ring.outer_degree(&remainder)? >= degree {
        ctx.tick(1)?;
        let lead = ring.outer_leading(ctx, &remainder)?;
        let term = ring.lift(ctx, &lead, (ring.outer_degree(&remainder)? - degree) as u64)?;
        let scaled = ring.mul(ctx, &lifted_lc, &remainder)?;
        let tb = ring.mul(ctx, &term, b)?;
        remainder = ring.sub(ctx, &scaled, &tb)?;
        remaining -= 1;
    }
    let tail = ring_power(ctx, &lower, &lc, remaining as u64)?;
    let tail = ring.lift(ctx, &tail, 0)?;
    ring.mul(ctx, &tail, &remainder)
}

fn compute<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<MvGcd<F::E>> {
    ctx.allocate(5)?;
    if a.is_zero() || b.is_zero() {
        let g = ring.monic(ctx, if a.is_zero() { b } else { a })?;
        if g.is_zero() {
            return Ok(MvGcd {
                gcd: g,
                left: ring.zero(),
                right: ring.zero(),
            });
        }
        let (left, right) = (ring.exact_divide(ctx, a, &g)?, ring.exact_divide(ctx, b, &g)?);
        return Ok(MvGcd { gcd: g, left, right });
    }
    if ring.arity == 0 {
        return Ok(MvGcd {
            gcd: ring.one(),
            left: a.clone(),
            right: b.clone(),
        });
    }
    let lower = ring.lower()?;
    let (ac, ap) = content(ctx, ring, a)?;
    let (bc, bp) = content(ctx, ring, b)?;
    let cg = compute(ctx, &lower, &ac, &bc)?.gcd;
    let (mut previous, mut current) = (ap, bp);
    while !current.is_zero() {
        ctx.tick(1)?;
        let remainder = pseudo_remainder(ctx, ring, &previous, &current)?;
        let (_, primitive) = content(ctx, ring, &remainder)?;
        previous = core::mem::replace(&mut current, primitive);
    }
    let lifted = ring.lift(ctx, &cg, 0)?;
    let product = ring.mul(ctx, &lifted, &previous)?;
    let g = ring.monic(ctx, &product)?;
    let (left, right) = (ring.exact_divide(ctx, a, &g)?, ring.exact_divide(ctx, b, &g)?);
    Ok(MvGcd { gcd: g, left, right })
}

/// The GCD of `a` and `b` with its cofactors.
pub fn mv_gcd<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, a: &Mv<F::E>, b: &Mv<F::E>) -> Res<MvGcd<F::E>> {
    compute(ctx, ring, a, b)
}

/// The content of `a` in the outermost variable (a polynomial in the inner variables with leading coefficient one,
/// zero only for zero) and the primitive part `a / content` (the TypeScript `multivariateContent`; PORT3 G1a).
pub fn mv_content<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, a: &Mv<F::E>) -> Res<Content<F::E>> {
    content(ctx, ring, a)
}

#[cfg(test)]
mod tests;
