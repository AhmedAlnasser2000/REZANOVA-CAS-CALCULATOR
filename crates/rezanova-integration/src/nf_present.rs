// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L9 (PORT4 G4): primitive presentations of a tower's field (ports of `core/number-field-presentation.ts` and the
//! presentation half of `core/algebraic-presentation.ts`).
//!
//! TypeScript's route fixes the answer: seeds s = 0, 1, 2, … over Q (1, 2, … over Q(x)), θ = Σ sⁱ·gᵢ over the
//! generators bottom first (0⁰ = 1), the first θ whose powers 1, θ, …, θⁿ⁻¹ are independent, the inverse of the matrix
//! A whose column i holds θⁱ's tensor coordinates, and the new field base[T]/(m) with m θ's minimal polynomial.
//! Rust reaches the same θ without a matrix per seed (owner decision, 2026-12-10, from Rouillier 1998 and
//! Poteaux–Schost 2013): θ's characteristic polynomial χ over the base comes from its power sums Tr(θʲ) by Newton's
//! identities, and the powers are independent exactly when χ is square-free (the Hankel matrix of power sums is
//! A·Q·Aᵀ for the basis's nondegenerate trace form Q, with determinant disc χ). Square-freeness is certified by one
//! prime image (a square-free reduction modulo p > n, defined at the point for Q(x), proves disc χ ≠ 0); only when no
//! image is square-free does the exact GCD decide, so a rejection is always exact. The seeds are Rouillier's family
//! of separating forms, so a primitive one is at most (s − 1)·n(n − 1)/2 past the first; passing that bound is an
//! internal error. Only the accepted seed's matrix is inverted, and χ is the new field's relation, admitted by
//! construction ([`crate::algebraic::Presented`]): nothing is factored.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_embed::Embedding;
use crate::alg_factor::{TragerBase, check_level};
use crate::alg_matrix::{Matrix, invert_once};
use crate::algebraic::{Alg, AlgebraicField, AlgebraicTower, Presented, RationalFunctions};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::nf_prime::{Primes, Zp};
use crate::poly::{Poly, PolyRing, gcd};
use crate::rational::Rational;
use crate::tower::Element;

/// What a presentation needs from its base besides Trager's factorization.
pub trait PresentBase: TragerBase {
    /// TypeScript's name for the presentation's generator.
    const VARIABLE: &'static str;
    /// TypeScript's first seed.
    const FIRST_SEED: u64;
    /// `e` modulo p (at x = `point` over Q(x)), or `None` where its denominator vanishes.
    fn residue(&self, ctx: &mut Ctx, e: &Self::E, zp: &Zp, point: u64) -> Res<Option<u64>>;
}

impl PresentBase for RationalField {
    const VARIABLE: &'static str = "constant";
    const FIRST_SEED: u64 = 0;
    fn residue(&self, ctx: &mut Ctx, e: &Rational, zp: &Zp, _: u64) -> Res<Option<u64>> {
        zp.rational(ctx, e)
    }
}

impl PresentBase for RationalFunctions {
    const VARIABLE: &'static str = "theta";
    const FIRST_SEED: u64 = 1;
    fn residue(&self, ctx: &mut Ctx, e: &Element, zp: &Zp, point: u64) -> Res<Option<u64>> {
        let at = |ctx: &mut Ctx, p: &crate::zmv::ZPoly| -> Res<u64> {
            let mut out = 0;
            for t in p.terms() {
                let c = zp.integer(ctx, &t.coefficient)?;
                let x = zp.pow(point % zp.prime(), t.powers.first().copied().unwrap_or(0));
                out = zp.add(out, zp.mul(c, x));
            }
            Ok(out)
        };
        let d = at(ctx, &e.den)?;
        let Some(inverse) = zp.inv(d) else {
            return Ok(None);
        };
        Ok(Some(zp.mul(at(ctx, &e.num)?, inverse)))
    }
}

/// A primitive presentation of the field K of height h of a tower: θ, its powers, A and A⁻¹, and the field
/// base[T]/(m) (a tower of height one) with m θ's minimal polynomial.
#[derive(Clone, Debug)]
pub struct Presentation<B: PresentBase> {
    /// The combination: one coefficient per generator, bottom first.
    pub combination: Vec<BigInt>,
    /// θ.
    pub primitive: Alg<B::E>,
    /// θ⁰, …, θⁿ⁻¹.
    pub powers: Vec<Alg<B::E>>,
    /// A: column i holds θⁱ's tensor coordinates.
    pub matrix: Matrix<B::E>,
    /// A⁻¹.
    pub inverse: Matrix<B::E>,
    /// base[T]/(m), m monic (TypeScript's `field` over Q, `auxiliary` over Q(x)).
    pub field: AlgebraicTower<B>,
    /// The seeds tried, the accepted one last (Rust's count; TypeScript's matrices per seed are not made).
    pub seeds: u64,
}

/// The power sums s₀, …, s_{d−1} of level l's monic relation, in the field below (Newton's identities).
fn level_sums<B: PresentBase>(ctx: &mut Ctx, tower: &AlgebraicTower<B>, l: usize) -> Res<Vec<Alg<B::E>>> {
    let below = tower.field(l - 1)?;
    let m = &tower.level(l)?.modulus;
    let d = usize::try_from(m.degree()).unwrap_or(0);
    let zero = below.zero();
    let coefficient = |i: usize| m.coefficient(i).unwrap_or(&zero).clone();
    let mut sums = Vec::with_capacity(d);
    sums.push(below.of_integer(ctx, &BigInt::from(d as u64))?);
    for k in 1..d {
        let kk = below.of_integer(ctx, &BigInt::from(k as u64))?;
        let mut sum = below.mul(ctx, &kk, &coefficient(d - k))?;
        for j in 1..k {
            let t = below.mul(ctx, &coefficient(d - j), &sums[k - j])?;
            sum = below.add(ctx, &sum, &t)?;
        }
        sums.push(below.neg(ctx, &sum)?);
    }
    Ok(sums)
}

/// Tr_{K_h/base}(a), by the level power sums (Tr of αₗⁱ over K_{l−1} is s_i), level by level.
fn trace<B: PresentBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    sums: &[Vec<Alg<B::E>>],
    a: &Alg<B::E>,
) -> Res<B::E> {
    let mut value = a.clone();
    for l in (1..=h).rev() {
        let k = tower.field(l)?;
        let below = tower.field(l - 1)?;
        let mut t = below.zero();
        for (c, s) in k.representative(&value)?.coefficients().iter().zip(&sums[l - 1]) {
            ctx.tick(1)?;
            let term = below.mul(ctx, c, s)?;
            t = below.add(ctx, &t, &term)?;
        }
        value = t;
    }
    match value {
        Alg::Base(v) => Ok(v),
        Alg::Ext(_) => fail(Code::DomainMismatch, "algebraic element owner"),
    }
}

/// The monic polynomial with power sums p₁, …, pₙ (Newton's identities over a field of characteristic 0), low
/// degree first.
fn newton<F: Field>(ctx: &mut Ctx, f: &F, p: &[F::E]) -> Res<Vec<F::E>> {
    let n = p.len();
    let mut e = Vec::with_capacity(n + 1);
    e.push(f.one());
    for k in 1..=n {
        let mut sum = f.zero();
        for i in 1..=k {
            let t = f.mul(ctx, &e[k - i], &p[i - 1])?;
            sum = if i % 2 == 1 {
                f.add(ctx, &sum, &t)?
            } else {
                f.sub(ctx, &sum, &t)?
            };
        }
        let kk = f.of_integer(ctx, &BigInt::from(k as u64))?;
        e.push(f.exact_divide(ctx, &sum, &kk)?);
    }
    let mut chi = vec![f.zero(); n + 1];
    for (k, ek) in e.into_iter().enumerate() {
        chi[n - k] = if k % 2 == 1 { f.neg(ctx, &ek)? } else { ek };
    }
    Ok(chi)
}

/// The characteristic polynomial over the base field of an element of the field of height h (low degree first): its
/// power sums Tr(aᵏ), k = 1, …, n, by the level power sums, then Newton's identities (PORT4 G4b1: the norm of x − a).
pub fn characteristic_polynomial<B: PresentBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    a: &Alg<B::E>,
) -> Res<Vec<B::E>> {
    let k = tower.field(h)?;
    let n = k.dimension()?;
    let sums = (1..=h).map(|l| level_sums(ctx, tower, l)).collect::<Res<Vec<_>>>()?;
    let (mut power, mut p) = (k.one(), Vec::with_capacity(n));
    for _ in 0..n {
        power = k.mul(ctx, &power, a)?;
        p.push(trace(ctx, tower, h, &sums, &power)?);
    }
    newton(ctx, tower.base(), &p)
}

/// The degree of the monic GCD of a and b over F_p (low degree first, trailing zeros allowed).
fn gcd_degree(zp: &Zp, a: &[u64], b: &[u64]) -> usize {
    let trim = |v: &mut Vec<u64>| {
        while v.last() == Some(&0) {
            v.pop();
        }
    };
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    trim(&mut x);
    trim(&mut y);
    while !y.is_empty() {
        let inverse = zp.inv(*y.last().unwrap_or(&1)).unwrap_or(0);
        while x.len() >= y.len() {
            let q = zp.mul(*x.last().unwrap_or(&0), inverse);
            let shift = x.len() - y.len();
            for (i, c) in y.iter().enumerate() {
                x[shift + i] = zp.sub(x[shift + i], zp.mul(q, *c));
            }
            trim(&mut x);
        }
        core::mem::swap(&mut x, &mut y);
    }
    x.len().saturating_sub(1)
}

/// Whether a monic χ of degree n is square-free: one prime image certifies yes (at most three tried); otherwise the
/// exact GCD of χ and χ′ decides.
pub fn square_free<B: PresentBase>(ctx: &mut Ctx, base: &B, chi: &[B::E]) -> Res<bool> {
    let mut primes = Primes::new();
    'images: for point in 0..3u64 {
        let zp = Zp::new(primes.next_prime(ctx)?)?;
        let mut image = Vec::with_capacity(chi.len());
        for c in chi {
            match base.residue(ctx, c, &zp, point)? {
                Some(r) => image.push(r),
                None => continue 'images,
            }
        }
        let derivative: Vec<u64> = image
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, c)| zp.mul(i as u64 % zp.prime(), *c))
            .collect();
        ctx.tick((chi.len() * chi.len()) as u64)?;
        if gcd_degree(&zp, &image, &derivative) == 0 {
            return Ok(true);
        }
    }
    let r = PolyRing::new(base.clone(), "T")?;
    let f = r.make(ctx, chi.to_vec())?;
    let d = r.derivative(ctx, &f)?;
    Ok(gcd(ctx, &r, &f, &d)? == r.one())
}

/// The presentation of the field of height h (TypeScript's `constructNumberFieldPresentationWithin` over Q and
/// `algebraicPrimitivePresentationWithin` over Q(x)).
pub fn present<B: PresentBase>(ctx: &mut Ctx, tower: &AlgebraicTower<B>, h: usize) -> Res<Presentation<B>> {
    ctx.producer("present")?;
    let k = tower.field(h)?;
    let n = k.dimension()?;
    let generators = k.generators(ctx)?;
    let pairs = (n as u128) * (n as u128).saturating_sub(1) / 2;
    let bound = (generators.len() as u128).saturating_sub(1) * pairs + B::FIRST_SEED as u128;
    let sums = (1..=h).map(|l| level_sums(ctx, tower, l)).collect::<Res<Vec<_>>>()?;
    let base = tower.base();
    for seed in B::FIRST_SEED.. {
        demand(seed as u128 <= bound, Code::VerificationFailed, "primitive seed bound")?;
        ctx.allocate((n + generators.len() + 8) as u64)?;
        let (mut combination, mut coefficient, mut theta) = (Vec::new(), BigInt::from(1u64), k.zero());
        for g in &generators {
            combination.push(coefficient.clone());
            let c = k.of_integer(ctx, &coefficient)?;
            let term = k.mul(ctx, &c, g)?;
            theta = k.add(ctx, &theta, &term)?;
            coefficient = &coefficient * &BigInt::from(seed);
        }
        let (mut powers, mut power, mut traces) = (Vec::with_capacity(n), k.one(), Vec::with_capacity(n));
        for _ in 0..n {
            powers.push(power.clone());
            power = k.mul(ctx, &power, &theta)?;
            traces.push(trace(ctx, tower, h, &sums, &power)?);
        }
        let chi = newton(ctx, base, &traces)?;
        if !square_free(ctx, base, &chi)? {
            continue;
        }
        let mut matrix = vec![Vec::with_capacity(n); n];
        for p in &powers {
            for (row, c) in matrix.iter_mut().zip(k.coordinates(ctx, p)?) {
                row.push(c);
            }
        }
        let Some(inverse) = invert_once(ctx, base, &matrix)? else {
            return fail(Code::VerificationFailed, "primitive power matrix with a square-free χ");
        };
        let mut field = AlgebraicTower::new(base.clone());
        let relation =
            PolyRing::new(field.field(0)?, B::VARIABLE)?.make(ctx, chi.into_iter().map(Alg::Base).collect())?;
        if n == 1 {
            field.extend(ctx, B::VARIABLE, relation)?;
        } else {
            let presented = Presented {
                source: tower.levels()[..h].to_vec(),
                combination: combination.clone(),
                inverse: inverse.clone(),
            };
            field.extend_presented(ctx, B::VARIABLE, relation, presented, &mut check_level)?;
        }
        return Ok(Presentation {
            combination,
            primitive: theta,
            powers,
            matrix,
            inverse,
            field,
            seeds: seed - B::FIRST_SEED + 1,
        });
    }
    fail(Code::VerificationFailed, "primitive seed bound")
}

/// A⁻¹ applied to a value's tensor coordinates: its coefficients in θ's powers (TypeScript's
/// `polynomialCoordinates`/`primitiveCoordinates`).
pub fn power_coordinates<B: PresentBase>(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, B>,
    p: &Presentation<B>,
    value: &Alg<B::E>,
) -> Res<Vec<B::E>> {
    let vector = k.coordinates(ctx, value)?;
    let f = k.tower.base();
    let mut out = Vec::with_capacity(p.inverse.len());
    for row in &p.inverse {
        let mut sum = f.zero();
        for (a, b) in row.iter().zip(&vector) {
            ctx.tick(1)?;
            let t = f.mul(ctx, a, b)?;
            sum = f.add(ctx, &sum, &t)?;
        }
        out.push(sum);
    }
    Ok(out)
}

/// A value of K as an element of the presentation's field (TypeScript's `numberFieldPresentationValueWithin`).
pub fn presented_value<B: PresentBase>(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, B>,
    p: &Presentation<B>,
    value: &Alg<B::E>,
) -> Res<Alg<B::E>> {
    let cs = power_coordinates(ctx, k, p, value)?;
    let top = p.field.top();
    let ring = PolyRing::new(p.field.field(0)?, B::VARIABLE)?;
    let poly: Poly<Alg<B::E>> = ring.make(ctx, cs.into_iter().map(Alg::Base).collect())?;
    if top.h == 0 {
        return fail(Code::DomainMismatch, "presentation field");
    }
    top.make(ctx, poly)
}

/// The presentation's field into K: θ's image (TypeScript's `AlgebraicEmbedding.extension(field, owner,
/// rationals(owner), primitive)`).
pub fn presentation_embedding<B: PresentBase>(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, B>,
    p: &Presentation<B>,
) -> Res<Embedding<B::E>> {
    let parent = Embedding::rationals(ctx, k.h)?;
    Embedding::extension(ctx, &p.field.top(), k, parent, p.primitive.clone())
}

/// The generators' coefficients in θ's powers (the Q(x) presentation's `generatorCoordinates`).
pub fn generator_coordinates<B: PresentBase>(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, B>,
    p: &Presentation<B>,
) -> Res<Vec<Vec<B::E>>> {
    let generators = k.generators(ctx)?;
    generators.iter().map(|g| power_coordinates(ctx, k, p, g)).collect()
}

#[cfg(test)]
mod tests;
