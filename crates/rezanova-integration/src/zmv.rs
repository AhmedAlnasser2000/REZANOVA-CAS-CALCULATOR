// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2 (PORT3 G3a): flat sparse polynomials over Z, and their GCD without native recursion (owner decisions,
//! 2026-12-05). Tower elements are fractions of these ([`crate::tower`]): the variables are x and the tower's
//! generators, which are algebraically independent over Q(x) for a certified transcendental tower, so Z[x, t1…tk] is a
//! UFD and a reduced fraction is unique once its denominator is primitive with a positive leading coefficient.
//!
//! Terms are kept in descending lexicographic order of exponents, the first coordinate outermost (as
//! [`crate::multivariate`]). The GCD is the method of [`crate::multivariate::mv_gcd`] (TypeScript's multivariate GCD),
//! over Z, run as an explicit frame machine so that no native recursion grows with the number of variables
//! (PORT-DESIGN1). Before the remainder sequence it strips monomial contents and probes one specialization: at a point
//! where both leading coefficients in the outer variable survive modulo a prime, a coprime image proves that the
//! primitive parts are coprime in that variable (an image never has lower degree than the GCD there). The remainder
//! sequence is the primitive PRS (contents removed at every step), TypeScript's method: on the GCDs PORT3's kernel tests
//! take over towers it was as fast as the subresultant PRS (3.32 ms against 3.48 ms over Q(x), equal above), so by the
//! owner's rule the faster was kept.

use alloc::boxed::Box;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::finite::PrimeField;
use crate::integer::{iadd, iexact, igcd, imul, ineg};
use crate::multivariate::Term;
use crate::poly::{PolyRing, gcd as poly_gcd};

/// A polynomial over Z: nonzero terms in descending lexicographic order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ZPoly {
    terms: Vec<Term<BigInt>>,
}

impl ZPoly {
    /// The terms, highest first.
    pub fn terms(&self) -> &[Term<BigInt>] {
        &self.terms
    }
    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.terms.is_empty()
    }
    /// The leading coefficient (zero for zero).
    pub fn leading(&self) -> BigInt {
        self.terms.first().map_or(BigInt::ZERO, |t| t.coefficient.clone())
    }
}

/// Z[y_1, …, y_arity].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZRing {
    /// The number of variables.
    pub arity: usize,
}

fn cmp_powers(a: &[u64], b: &[u64]) -> core::cmp::Ordering {
    b.cmp(a)
}

impl ZRing {
    /// Z[y_1, …, y_arity].
    pub fn new(arity: usize) -> ZRing {
        ZRing { arity }
    }
    /// The ring with the outer variable removed.
    pub fn lower(&self) -> Res<ZRing> {
        demand(self.arity > 0, Code::DomainMismatch, "integer polynomial recursion")?;
        Ok(ZRing::new(self.arity - 1))
    }
    /// Zero.
    pub fn zero(&self) -> ZPoly {
        ZPoly { terms: Vec::new() }
    }
    /// The constant c.
    pub fn constant(&self, c: BigInt) -> ZPoly {
        if c.is_zero() {
            return self.zero();
        }
        ZPoly {
            terms: vec![Term {
                powers: vec![0; self.arity],
                coefficient: c,
            }],
        }
    }
    /// One.
    pub fn one(&self) -> ZPoly {
        self.constant(BigInt::ONE)
    }
    /// The canonical polynomial with these terms: like terms combined, zeros dropped, sorted.
    pub fn make(&self, ctx: &mut Ctx, mut terms: Vec<Term<BigInt>>) -> Res<ZPoly> {
        ctx.allocate((terms.len() * (self.arity + 4) + 3) as u64)?;
        for t in &terms {
            demand(
                t.powers.len() == self.arity,
                Code::DomainMismatch,
                "integer polynomial arity",
            )?;
        }
        terms.sort_by(|a, b| cmp_powers(&a.powers, &b.powers));
        let mut out: Vec<Term<BigInt>> = Vec::with_capacity(terms.len());
        for t in terms {
            ctx.tick(1)?;
            match out.last_mut() {
                Some(last) if last.powers == t.powers => {
                    last.coefficient = iadd(ctx, &last.coefficient, &t.coefficient)?;
                }
                _ => out.push(t),
            }
        }
        out.retain(|t| !t.coefficient.is_zero());
        Ok(ZPoly { terms: out })
    }
    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
        ctx.allocate((a.terms.len() + b.terms.len()) as u64 * (self.arity as u64 + 2))?;
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::with_capacity(a.terms.len() + b.terms.len());
        while i < a.terms.len() || j < b.terms.len() {
            ctx.tick(1)?;
            let order = match (a.terms.get(i), b.terms.get(j)) {
                (Some(x), Some(y)) => cmp_powers(&x.powers, &y.powers),
                (Some(_), None) => core::cmp::Ordering::Less,
                _ => core::cmp::Ordering::Greater,
            };
            match order {
                core::cmp::Ordering::Less => {
                    out.push(a.terms[i].clone());
                    i += 1;
                }
                core::cmp::Ordering::Greater => {
                    out.push(b.terms[j].clone());
                    j += 1;
                }
                core::cmp::Ordering::Equal => {
                    let c = iadd(ctx, &a.terms[i].coefficient, &b.terms[j].coefficient)?;
                    if !c.is_zero() {
                        out.push(Term {
                            powers: a.terms[i].powers.clone(),
                            coefficient: c,
                        });
                    }
                    i += 1;
                    j += 1;
                }
            }
        }
        Ok(ZPoly { terms: out })
    }
    /// −a.
    pub fn neg(&self, ctx: &mut Ctx, a: &ZPoly) -> Res<ZPoly> {
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2))?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            terms.push(Term {
                powers: t.powers.clone(),
                coefficient: ineg(ctx, &t.coefficient)?,
            });
        }
        Ok(ZPoly { terms })
    }
    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }
    /// c·a.
    pub fn scale(&self, ctx: &mut Ctx, a: &ZPoly, c: &BigInt) -> Res<ZPoly> {
        if c.is_zero() {
            return Ok(self.zero());
        }
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2))?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            terms.push(Term {
                powers: t.powers.clone(),
                coefficient: imul(ctx, &t.coefficient, c)?,
            });
        }
        Ok(ZPoly { terms })
    }
    /// a / c for an integer c dividing every coefficient.
    pub fn exact_scale(&self, ctx: &mut Ctx, a: &ZPoly, c: &BigInt) -> Res<ZPoly> {
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2))?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            terms.push(Term {
                powers: t.powers.clone(),
                coefficient: iexact(ctx, &t.coefficient, c)?,
            });
        }
        Ok(ZPoly { terms })
    }
    /// a·b.
    pub fn mul(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
        if a.is_zero() || b.is_zero() {
            return Ok(self.zero());
        }
        ctx.allocate((a.terms.len() * b.terms.len()) as u64 * (self.arity as u64 + 2))?;
        let mut terms = Vec::with_capacity(a.terms.len() * b.terms.len());
        for x in &a.terms {
            for y in &b.terms {
                ctx.tick(1)?;
                let powers = x.powers.iter().zip(&y.powers).map(|(p, q)| p + q).collect();
                terms.push(Term {
                    powers,
                    coefficient: imul(ctx, &x.coefficient, &y.coefficient)?,
                });
            }
        }
        self.make(ctx, terms)
    }
    /// a^n.
    pub fn power(&self, ctx: &mut Ctx, a: &ZPoly, n: u64) -> Res<ZPoly> {
        let (mut out, mut base, mut k) = (self.one(), a.clone(), n);
        while k > 0 {
            ctx.tick(1)?;
            if k & 1 == 1 {
                out = self.mul(ctx, &out, &base)?;
            }
            k >>= 1;
            if k > 0 {
                base = self.mul(ctx, &base, &base)?;
            }
        }
        Ok(out)
    }
    /// The positive GCD of the coefficients (zero for zero).
    pub fn content(&self, ctx: &mut Ctx, a: &ZPoly) -> Res<BigInt> {
        let mut g = BigInt::ZERO;
        for t in &a.terms {
            g = igcd(ctx, &g, &t.coefficient)?;
            if g == BigInt::ONE {
                break;
            }
        }
        Ok(g)
    }
    /// a divided by its content, with a positive leading coefficient, and the signed content removed.
    pub fn primitive(&self, ctx: &mut Ctx, a: &ZPoly) -> Res<(BigInt, ZPoly)> {
        if a.is_zero() {
            return Ok((BigInt::ZERO, self.zero()));
        }
        let mut c = self.content(ctx, a)?;
        if a.leading().is_negative() {
            c = ineg(ctx, &c)?;
        }
        let p = self.exact_scale(ctx, a, &c)?;
        Ok((c, p))
    }
    /// The exponentwise minimum over the terms (zeros for zero).
    pub fn monomial_content(&self, a: &ZPoly) -> Vec<u64> {
        let mut m: Option<Vec<u64>> = None;
        for t in &a.terms {
            m = Some(match m {
                None => t.powers.clone(),
                Some(m) => m.iter().zip(&t.powers).map(|(x, y)| *x.min(y)).collect(),
            });
        }
        m.unwrap_or_else(|| vec![0; self.arity])
    }
    /// a times (or divided by, `down`) the monomial with exponents m.
    pub fn shift(&self, ctx: &mut Ctx, a: &ZPoly, m: &[u64], down: bool) -> Res<ZPoly> {
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2))?;
        let mut terms = Vec::with_capacity(a.terms.len());
        for t in &a.terms {
            let powers = t
                .powers
                .iter()
                .zip(m)
                .map(|(p, q)| if down { p - q } else { p + q })
                .collect();
            terms.push(Term {
                powers,
                coefficient: t.coefficient.clone(),
            });
        }
        Ok(ZPoly { terms })
    }
    /// The degree in the outer variable (−1 for zero).
    pub fn outer_degree(&self, a: &ZPoly) -> Res<i64> {
        demand(self.arity > 0, Code::DomainMismatch, "no outer variable")?;
        Ok(a.terms.first().map_or(-1, |t| t.powers[0] as i64))
    }
    /// The coefficients in the outer variable, lowest first, in the lower ring.
    pub fn coefficients(&self, ctx: &mut Ctx, a: &ZPoly) -> Res<Vec<ZPoly>> {
        let lower = self.lower()?;
        let degree = self.outer_degree(a)?;
        let mut buckets: Vec<Vec<Term<BigInt>>> = vec![Vec::new(); (degree + 1).max(0) as usize];
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2) + buckets.len() as u64)?;
        for t in &a.terms {
            buckets[t.powers[0] as usize].push(Term {
                powers: t.powers[1..].into(),
                coefficient: t.coefficient.clone(),
            });
        }
        // Terms stay sorted within a bucket, so no re-sort is needed.
        let _ = lower;
        Ok(buckets.into_iter().map(|terms| ZPoly { terms }).collect())
    }
    /// The outer leading coefficient, in the lower ring.
    pub fn outer_leading(&self, ctx: &mut Ctx, a: &ZPoly) -> Res<ZPoly> {
        let d = self.outer_degree(a)?;
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 1))?;
        let terms = a
            .terms
            .iter()
            .take_while(|t| t.powers[0] as i64 == d)
            .map(|t| Term {
                powers: t.powers[1..].into(),
                coefficient: t.coefficient.clone(),
            })
            .collect();
        Ok(ZPoly { terms })
    }
    /// a·y_1^power for a in the lower ring.
    pub fn lift(&self, ctx: &mut Ctx, a: &ZPoly, power: u64) -> Res<ZPoly> {
        demand(self.arity > 0, Code::DomainMismatch, "no coefficient ring")?;
        ctx.allocate(a.terms.len() as u64 * (self.arity as u64 + 2))?;
        let terms = a
            .terms
            .iter()
            .map(|t| {
                let mut powers = Vec::with_capacity(self.arity);
                powers.push(power);
                powers.extend_from_slice(&t.powers);
                Term {
                    powers,
                    coefficient: t.coefficient.clone(),
                }
            })
            .collect();
        Ok(ZPoly { terms })
    }
    /// a / b when b divides a exactly over Z, else `None` (division by leading terms).
    pub fn divide(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<Option<ZPoly>> {
        demand(!b.is_zero(), Code::DivisionByZero, "integer polynomial divisor")?;
        let lead = &b.terms[0];
        let (mut remainder, mut quotient) = (a.clone(), Vec::new());
        while let Some(t) = remainder.terms.first() {
            ctx.tick(1)?;
            if t.powers.iter().zip(&lead.powers).any(|(p, q)| p < q) {
                return Ok(None);
            }
            let (c, r) = t.coefficient.div_rem_trunc(&lead.coefficient);
            if !r.is_zero() {
                return Ok(None);
            }
            let powers: Vec<u64> = t.powers.iter().zip(&lead.powers).map(|(p, q)| p - q).collect();
            let term = ZPoly {
                terms: vec![Term {
                    powers: powers.clone(),
                    coefficient: c.clone(),
                }],
            };
            let product = self.mul(ctx, &term, b)?;
            remainder = self.sub(ctx, &remainder, &product)?;
            quotient.push(Term { powers, coefficient: c });
        }
        Ok(Some(self.make(ctx, quotient)?))
    }
    /// a / b, which must be exact.
    pub fn exact_divide(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
        match self.divide(ctx, a, b)? {
            Some(q) => Ok(q),
            None => fail(Code::VerificationFailed, "inexact integer polynomial division"),
        }
    }
    /// lc(b)^(deg a − deg b + 1)·a mod b in the outer variable.
    pub fn pseudo_remainder(&self, ctx: &mut Ctx, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
        let lower = self.lower()?;
        let degree = self.outer_degree(b)?;
        demand(degree >= 0, Code::DivisionByZero, "integer pseudo divisor")?;
        let lc = self.outer_leading(ctx, b)?;
        let lifted_lc = self.lift(ctx, &lc, 0)?;
        let exponent = (self.outer_degree(a)? - degree + 1).max(0);
        let (mut remainder, mut remaining) = (a.clone(), exponent);
        while !remainder.is_zero() && self.outer_degree(&remainder)? >= degree {
            ctx.tick(1)?;
            let lead = self.outer_leading(ctx, &remainder)?;
            let term = self.lift(ctx, &lead, (self.outer_degree(&remainder)? - degree) as u64)?;
            let scaled = self.mul(ctx, &lifted_lc, &remainder)?;
            let tb = self.mul(ctx, &term, b)?;
            remainder = self.sub(ctx, &scaled, &tb)?;
            remaining -= 1;
        }
        let tail = lower.power(ctx, &lc, remaining as u64)?;
        let tail = self.lift(ctx, &tail, 0)?;
        self.mul(ctx, &tail, &remainder)
    }
    /// The image in F_p[y_1] of a with y_2, …, y_arity set to `point` (`None` if a coefficient overflows u64).
    fn image(&self, ctx: &mut Ctx, field: &PrimeField, a: &ZPoly, point: &[u64]) -> Res<Vec<u64>> {
        let p = field.prime();
        let degree = self.outer_degree(a)?.max(0) as usize;
        ctx.allocate(degree as u64 + 1)?;
        let mut out = vec![0u64; degree + 1];
        for t in &a.terms {
            ctx.tick(t.powers.len() as u64)?;
            let mut v = field.reduce(ctx, &t.coefficient)? as u128;
            for (e, x) in t.powers[1..].iter().zip(point) {
                let mut acc: u128 = 1;
                let (mut base, mut k) = (*x as u128, *e);
                while k > 0 {
                    if k & 1 == 1 {
                        acc = acc * base % p as u128;
                    }
                    base = base * base % p as u128;
                    k >>= 1;
                }
                v = v * acc % p as u128;
            }
            let slot = &mut out[t.powers[0] as usize];
            *slot = ((*slot as u128 + v) % p as u128) as u64;
        }
        Ok(out)
    }
    /// Whether one specialization proves the primitive parts of a and b coprime in the outer variable: a point where
    /// both outer leading coefficients survive modulo a prime and the univariate images are coprime.
    fn coprime_probe(&self, ctx: &mut Ctx, field: PrimeField, a: &ZPoly, b: &ZPoly) -> Res<bool> {
        let point: Vec<u64> = (0..self.arity.saturating_sub(1))
            .map(|i| 1_009 + 7 * i as u64)
            .collect();
        let (ia, ib) = (self.image(ctx, &field, a, &point)?, self.image(ctx, &field, b, &point)?);
        let (da, db) = (self.outer_degree(a)? as usize, self.outer_degree(b)? as usize);
        if ia.get(da).is_none_or(|c| *c == 0) || ib.get(db).is_none_or(|c| *c == 0) {
            return Ok(false);
        }
        let ring = PolyRing::new(field, "y")?;
        let (pa, pb) = (ring.make(ctx, ia)?, ring.make(ctx, ib)?);
        let g = poly_gcd(ctx, &ring, &pa, &pb)?;
        Ok(g.degree() == 0)
    }
}

/// A pending GCD or content computation of the frame machine.
enum Frame {
    /// gcd(a, b) in Z[y_1, …, y_arity].
    Gcd { ring: ZRing, stage: Stage },
    /// The GCD of a list (the content of a polynomial in its outer variable), folding left to right.
    Content {
        ring: ZRing,
        items: Vec<ZPoly>,
        next: usize,
        acc: ZPoly,
    },
}

enum Stage {
    Start(ZPoly, ZPoly),
    /// Waiting for the content of `a` in the outer variable.
    ContentA {
        m: Vec<u64>,
        g: BigInt,
        a: ZPoly,
        b: ZPoly,
    },
    /// Waiting for the content of `b`.
    ContentB {
        m: Vec<u64>,
        g: BigInt,
        ca: ZPoly,
        a: ZPoly,
        b: ZPoly,
    },
    /// Waiting for gcd(ca, cb).
    Contents {
        m: Vec<u64>,
        g: BigInt,
        pa: ZPoly,
        pb: ZPoly,
    },
    /// Waiting for the content of a remainder, or of the last nonzero one (`done`).
    Strip {
        m: Vec<u64>,
        g: BigInt,
        cg: ZPoly,
        previous: ZPoly,
        remainder: ZPoly,
        done: bool,
    },
}

/// The finished GCD: the monomial content, the integer content and the polynomial parts multiplied, made primitive
/// with a positive leading coefficient.
fn assemble(ctx: &mut Ctx, ring: &ZRing, m: &[u64], g: &BigInt, cg: &ZPoly, last: &ZPoly) -> Res<ZPoly> {
    let lifted = if ring.arity == 0 {
        cg.clone()
    } else {
        ring.lift(ctx, cg, 0)?
    };
    let (_, pp) = ring.primitive(ctx, last)?;
    let product = ring.mul(ctx, &lifted, &pp)?;
    let (_, product) = ring.primitive(ctx, &product)?;
    let scaled = ring.scale(ctx, &product, g)?;
    ring.shift(ctx, &scaled, m, false)
}

/// The GCD of a and b over Z: the GCD of the integer contents times a primitive polynomial with a positive leading
/// coefficient (zero only for two zeros), computed with no native recursion.
pub fn zgcd(ctx: &mut Ctx, ring: &ZRing, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
    // The probe's prime: the largest below 2^16, so its residues multiply within a machine word.
    let field = PrimeField::new(ctx, 65_521)?;
    let mut stack = vec![Frame::Gcd {
        ring: *ring,
        stage: Stage::Start(a.clone(), b.clone()),
    }];
    let mut result: Option<ZPoly> = None;
    while let Some(frame) = stack.pop() {
        ctx.tick(1)?;
        match frame {
            Frame::Content {
                ring,
                items,
                mut next,
                acc,
            } => {
                let acc = result.take().unwrap_or(acc);
                if next == items.len() || acc == ring.one() {
                    result = Some(acc);
                    continue;
                }
                let item = items[next].clone();
                next += 1;
                stack.push(Frame::Content {
                    ring,
                    items,
                    next,
                    acc: acc.clone(),
                });
                stack.push(Frame::Gcd {
                    ring,
                    stage: Stage::Start(acc, item),
                });
            }
            Frame::Gcd { ring, stage } => {
                let step = gcd_step(ctx, &ring, field, stage, result.take())?;
                match step {
                    Step::Done(g) => result = Some(g),
                    Step::Wait(pending) => {
                        let (stage, child) = *pending;
                        stack.push(Frame::Gcd { ring, stage });
                        stack.push(child);
                    }
                }
            }
        }
    }
    result
        .ok_or(())
        .or_else(|_| fail(Code::VerificationFailed, "integer GCD frame machine"))
}

enum Step {
    Done(ZPoly),
    /// The stage to resume and the child frame to run first (boxed: the frames are large).
    Wait(Box<(Stage, Frame)>),
}

fn wait(stage: Stage, frame: Frame) -> Step {
    Step::Wait(Box::new((stage, frame)))
}

/// The content in the outer variable as a frame, or done when there is at most one coefficient.
fn content_frame(ctx: &mut Ctx, ring: &ZRing, a: &ZPoly) -> Res<Frame> {
    let lower = ring.lower()?;
    let items: Vec<ZPoly> = ring
        .coefficients(ctx, a)?
        .into_iter()
        .filter(|c| !c.is_zero())
        .collect();
    let acc = items.first().cloned().unwrap_or_else(|| lower.zero());
    Ok(Frame::Content {
        ring: lower,
        items,
        next: 1,
        acc,
    })
}

fn gcd_step(ctx: &mut Ctx, ring: &ZRing, field: PrimeField, stage: Stage, child: Option<ZPoly>) -> Res<Step> {
    match stage {
        Stage::Start(a, b) => {
            ctx.allocate(5)?;
            if a.is_zero() || b.is_zero() {
                let (_, p) = ring.primitive(ctx, if a.is_zero() { &b } else { &a })?;
                let c = ring.content(ctx, if a.is_zero() { &b } else { &a })?;
                return Ok(Step::Done(ring.scale(ctx, &p, &c)?));
            }
            let (ma, mb) = (ring.monomial_content(&a), ring.monomial_content(&b));
            let m: Vec<u64> = ma.iter().zip(&mb).map(|(x, y)| *x.min(y)).collect();
            let a = ring.shift(ctx, &a, &ma, true)?;
            let b = ring.shift(ctx, &b, &mb, true)?;
            let (ca, a) = ring.primitive(ctx, &a)?;
            let (cb, b) = ring.primitive(ctx, &b)?;
            let g = igcd(ctx, &ca, &cb)?;
            if ring.arity == 0 {
                return Ok(Step::Done(ring.constant(g)));
            }
            if a.terms.len() == 1 || b.terms.len() == 1 {
                // A monomial's only primitive divisors are monomials, already removed.
                return Ok(Step::Done(ring.shift(ctx, &ring.constant(g), &m, false)?));
            }
            let frame = content_frame(ctx, ring, &a)?;
            Ok(wait(Stage::ContentA { m, g, a, b }, frame))
        }
        Stage::ContentA { m, g, a, b } => {
            let ca = child.unwrap_or_else(|| ring.lower().map(|l| l.zero()).unwrap_or_else(|_| ring.zero()));
            let frame = content_frame(ctx, ring, &b)?;
            Ok(wait(Stage::ContentB { m, g, ca, a, b }, frame))
        }
        Stage::ContentB { m, g, ca, a, b } => {
            let cb = child.unwrap_or_else(|| ring.zero());
            let lower = ring.lower()?;
            let lca = ring.lift(ctx, &ca, 0)?;
            let lcb = ring.lift(ctx, &cb, 0)?;
            let pa = ring.exact_divide(ctx, &a, &lca)?;
            let pb = ring.exact_divide(ctx, &b, &lcb)?;
            Ok(wait(
                Stage::Contents { m, g, pa, pb },
                Frame::Gcd {
                    ring: lower,
                    stage: Stage::Start(ca, cb),
                },
            ))
        }
        Stage::Contents { m, g, pa, pb } => {
            let cg = child.unwrap_or_else(|| ring.zero());
            let degenerate = ring.outer_degree(&pa)? == 0 || ring.outer_degree(&pb)? == 0;
            if degenerate || ring.coprime_probe(ctx, field, &pa, &pb)? {
                return Ok(Step::Done(assemble(ctx, ring, &m, &g, &cg, &ring.one())?));
            }
            let (previous, current) = if ring.outer_degree(&pa)? >= ring.outer_degree(&pb)? {
                (pa, pb)
            } else {
                (pb, pa)
            };
            sequence(ctx, ring, m, g, cg, previous, current)
        }
        Stage::Strip {
            m,
            g,
            cg,
            previous,
            remainder,
            done,
        } => {
            let content = child.unwrap_or_else(|| ring.zero());
            let primitive = if content.is_zero() {
                remainder
            } else {
                let lifted = ring.lift(ctx, &content, 0)?;
                ring.exact_divide(ctx, &remainder, &lifted)?
            };
            if done {
                return Ok(Step::Done(assemble(ctx, ring, &m, &g, &cg, &primitive)?));
            }
            sequence(ctx, ring, m, g, cg, previous, primitive)
        }
    }
}

/// One remainder step, or the end (a content strip of the last nonzero remainder).
fn sequence(
    ctx: &mut Ctx,
    ring: &ZRing,
    m: Vec<u64>,
    g: BigInt,
    cg: ZPoly,
    previous: ZPoly,
    current: ZPoly,
) -> Res<Step> {
    if current.is_zero() {
        let frame = content_frame(ctx, ring, &previous)?;
        let stage = Stage::Strip {
            m,
            g,
            cg,
            previous: ring.zero(),
            remainder: previous,
            done: true,
        };
        return Ok(wait(stage, frame));
    }
    if ring.outer_degree(&current)? == 0 {
        // A primitive remainder free of the outer variable is a unit: the primitive parts are coprime.
        return Ok(Step::Done(assemble(ctx, ring, &m, &g, &cg, &ring.one())?));
    }
    let remainder = ring.pseudo_remainder(ctx, &previous, &current)?;
    if remainder.is_zero() {
        return sequence(ctx, ring, m, g, cg, current, remainder);
    }
    let frame = content_frame(ctx, ring, &remainder)?;
    let stage = Stage::Strip {
        m,
        g,
        cg,
        previous: current,
        remainder,
        done: false,
    };
    Ok(wait(stage, frame))
}

/// The GCD normalized for fractions: primitive, with a positive leading coefficient.
pub fn zgcd_primitive(ctx: &mut Ctx, ring: &ZRing, a: &ZPoly, b: &ZPoly) -> Res<ZPoly> {
    let g = zgcd(ctx, ring, a, b)?;
    Ok(ring.primitive(ctx, &g)?.1)
}

#[cfg(test)]
mod tests;
