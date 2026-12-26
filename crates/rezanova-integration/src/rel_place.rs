// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b): the degree-one places of Z[θ] = Z[Y]/(H) where an integral input F reduces well, and the
//! degree-pattern certificate of irreducibility over Q(θ) (decision 23's first route).
//!
//! A place is a prime p and a simple root r of H modulo p (H′(r) ≢ 0). Then Z[θ] localized at 𝔭 = (p, θ − r) is a
//! discrete valuation ring with residue field F_p, index divisors of Z[θ] notwithstanding: H = (Y − r̂)·q over Z_p with
//! the two factors coprime, and Z_p is integrally closed. The outside review of G2b's plan showed the condition is
//! needed: over Y² − 20 the place (2, 0) has H′(0) ≡ 0, and the reducible X² − X − 1 reduces to the irreducible
//! X² + X + 1.
//!
//! **Degree patterns.** With lc(F)(r) ≢ 0, any factorization F = u·w over Q(θ) can be scaled into the valuation ring
//! with unit leading coefficients, so deg u is a sum of degrees of the irreducible factors of F̄ = F(r) mod p (the
//! reduction is a homomorphism and F_p[X] factors uniquely; square-freeness is not needed, though the producer keeps
//! it). When the degrees achievable at every listed place meet only in {0, n}, F is irreducible. Degree patterns
//! cannot prove every irreducible input: Φ₂₄(X − ∛2) has Galois group C₂³ over Q(∛2), so it splits into factors of
//! degree at most two at every place.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::finite::{PrimeField, berlekamp, is_small_prime, power_mod};
use crate::irreducible::irreducible_mod_p;
use crate::nf_prime::is_word_prime;
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rel_ring::{Element, derivative_element, evaluate};

/// A degree-one place: p and a simple root r of H modulo p.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    /// The prime p.
    pub prime: u64,
    /// The root r < p.
    pub root: u64,
}

/// The monic irreducible factors of F(r) modulo p at one place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalFactorization {
    /// The place.
    pub place: Place,
    /// The monic irreducible factors of F̄/lc(F̄).
    pub factors: Vec<Poly<u64>>,
}

/// The degree-pattern certificate: places whose achievable degrees meet only in {0, n}. The checker recomputes each
/// place's factor degrees by distinct-degree factorization, a deterministic check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patterns {
    /// The places.
    pub places: Vec<Place>,
}

/// A sampled place with its factor degrees (with multiplicity).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SampledPlace {
    /// The place.
    pub place: Place,
    /// The degrees of F̄'s irreducible factors.
    pub degrees: Vec<usize>,
}

/// An integer polynomial (lowest first) modulo p.
fn reduce(ctx: &mut Ctx, ring: &PolyRing<PrimeField>, cs: &[BigInt]) -> Res<Poly<u64>> {
    let mut out = Vec::with_capacity(cs.len());
    for c in cs {
        out.push(ring.base.reduce(ctx, c)?);
    }
    ring.make(ctx, out)
}

/// F(r) modulo p, coefficient by coefficient.
fn image_mod(ctx: &mut Ctx, ring: &PolyRing<PrimeField>, f: &[Element], r: u64) -> Res<Poly<u64>> {
    let (p, r) = (BigInt::from(ring.base.prime()), BigInt::from(r));
    let mut cs = Vec::with_capacity(f.len());
    for c in f {
        cs.push(evaluate(ctx, c, &r, &p)?);
    }
    reduce(ctx, ring, &cs)
}

/// Whether a nonzero polynomial over F_p is square-free.
fn square_free(ctx: &mut Ctx, ring: &PolyRing<PrimeField>, a: &Poly<u64>) -> Res<bool> {
    let d = ring.derivative(ctx, a)?;
    if d.is_zero() {
        return Ok(a.degree() == 0);
    }
    Ok(gcd(ctx, ring, a, &d)?.degree() == 0)
}

/// The checks every place's evidence needs: p a word prime, H(r) ≡ 0 and H′(r) ≢ 0, and lc(F)(r) ≢ 0. Returns F_p[X]
/// and the monic F̄.
pub fn check_place(ctx: &mut Ctx, h: &[BigInt], f: &[Element], place: Place) -> Res<(PolyRing<PrimeField>, Poly<u64>)> {
    let Place { prime: p, root: r } = place;
    demand(
        p < 1 << 32 && is_word_prime(p) && r < p,
        Code::VerificationFailed,
        "place prime and root",
    )?;
    let ring = PolyRing::new(PrimeField::new(ctx, p)?, "x")?;
    let (pb, rb) = (BigInt::from(p), BigInt::from(r));
    demand(
        evaluate(ctx, h, &rb, &pb)?.is_zero(),
        Code::VerificationFailed,
        "place root of the relation",
    )?;
    let dh = derivative_element(ctx, h)?;
    demand(
        !evaluate(ctx, &dh, &rb, &pb)?.is_zero(),
        Code::VerificationFailed,
        "place root simple",
    )?;
    let image = image_mod(ctx, &ring, f, r)?;
    demand(
        image.degree() == (f.len() - 1) as isize,
        Code::VerificationFailed,
        "leading coefficient at the place",
    )?;
    let image = monic(ctx, &ring, &image)?;
    Ok((ring, image))
}

/// The local factorization's checks: monic irreducible factors whose product is F̄.
fn check_local(
    ctx: &mut Ctx,
    h: &[BigInt],
    f: &[Element],
    local: &LocalFactorization,
) -> Res<(PolyRing<PrimeField>, Poly<u64>)> {
    let (ring, image) = check_place(ctx, h, f, local.place)?;
    let mut product = ring.one();
    for g in &local.factors {
        demand(
            irreducible_mod_p(ctx, &ring, g)?,
            Code::VerificationFailed,
            "local factor irreducible",
        )?;
        product = ring.mul(ctx, &product, g)?;
    }
    demand(product == image, Code::VerificationFailed, "local factors' product")?;
    Ok((ring, image))
}

/// The degrees of the irreducible factors of a monic square-free g over F_p, with multiplicity, by distinct-degree
/// factorization: gcd(g, x^{p^i} − x) collects the factors of degree i.
pub fn factor_degrees(ctx: &mut Ctx, ring: &PolyRing<PrimeField>, g: &Poly<u64>) -> Res<Vec<usize>> {
    let p = ring.base.prime();
    let x = ring.x(ctx)?;
    let mut rest = g.clone();
    let mut power = crate::poly::divide(ctx, ring, &x, &rest)?.remainder;
    let (mut out, mut i) = (Vec::new(), 0usize);
    while rest.degree() >= 2 * (i as isize + 1) {
        i += 1;
        power = power_mod(ctx, ring, &power, p, &rest)?;
        let diff = ring.sub(ctx, &power, &x)?;
        let common = gcd(ctx, ring, &rest, &diff)?;
        if common.degree() > 0 {
            out.extend(core::iter::repeat_n(i, common.degree() as usize / i));
            rest = crate::poly::divide(ctx, ring, &rest, &common)?.quotient;
            power = crate::poly::divide(ctx, ring, &power, &rest)?.remainder;
        }
    }
    if rest.degree() > 0 {
        out.push(rest.degree() as usize);
    }
    Ok(out)
}

/// The degrees 0..=n reachable as sums of a sub-multiset of `degrees`.
pub fn achievable(degrees: &[usize], n: usize) -> Vec<bool> {
    let mut out = vec![false; n + 1];
    out[0] = true;
    for &e in degrees {
        for s in (e..=n).rev() {
            if out[s - e] {
                out[s] = true;
            }
        }
    }
    out
}

/// Checks a degree-pattern certificate of F's irreducibility (no producers).
pub fn check_patterns(ctx: &mut Ctx, h: &[BigInt], f: &[Element], patterns: &Patterns) -> Res<()> {
    let n = f.len() - 1;
    demand(!patterns.places.is_empty(), Code::VerificationFailed, "pattern places")?;
    let mut common = vec![true; n + 1];
    for &place in &patterns.places {
        let (ring, image) = check_place(ctx, h, f, place)?;
        demand(
            square_free(ctx, &ring, &image)?,
            Code::VerificationFailed,
            "square-free at the place",
        )?;
        let degrees = factor_degrees(ctx, &ring, &image)?;
        ctx.tick((degrees.len() * (n + 1)) as u64)?;
        let reach = achievable(&degrees, n);
        for (c, r) in common.iter_mut().zip(reach) {
            *c = *c && r;
        }
    }
    let only_ends = common.iter().enumerate().all(|(s, &c)| c == (s == 0 || s == n));
    demand(only_ends, Code::VerificationFailed, "degree patterns")
}

/// Checks a local factorization used by the lattice certificate: the place, F̄ square-free, and the factors.
pub fn check_square_free_local(
    ctx: &mut Ctx,
    h: &[BigInt],
    f: &[Element],
    local: &LocalFactorization,
) -> Res<PolyRing<PrimeField>> {
    let (ring, image) = check_local(ctx, h, f, local)?;
    demand(
        square_free(ctx, &ring, &image)?,
        Code::VerificationFailed,
        "square-free at the place",
    )?;
    Ok(ring)
}

/// The producer's places: every square-free degree-one place of the first `wanted` primes that have one, from at most
/// `tries` primes (smallest first), each with its factor degrees by distinct-degree factorization, stopping early once
/// the degrees already meet only in {0, n}. Distinct primes vary the degree patterns: in a Galois field the roots of one
/// prime are conjugate and share theirs.
pub fn find_places(ctx: &mut Ctx, h: &[BigInt], f: &[Element], wanted: usize, tries: usize) -> Res<Vec<SampledPlace>> {
    ctx.producer("relative_places")?;
    let n = f.len() - 1;
    let mut out = Vec::new();
    let mut common = vec![true; n + 1];
    let (mut p, mut tried, mut primes) = (1u64, 0usize, 0usize);
    while tried < tries && primes < wanted {
        if common.iter().enumerate().all(|(s, &c)| c == (s == 0 || s == n)) {
            break;
        }
        p += 1;
        if !is_small_prime(ctx, p)? {
            continue;
        }
        tried += 1;
        let ring = PolyRing::new(PrimeField::new(ctx, p)?, "y")?;
        let hbar = reduce(ctx, &ring, h)?;
        if !square_free(ctx, &ring, &hbar)? {
            continue;
        }
        let roots: Vec<u64> = berlekamp(ctx, &ring, &hbar)?
            .iter()
            .filter(|g| g.degree() == 1)
            .map(|g| (p - g.coefficients()[0]) % p)
            .collect();
        let before = out.len();
        for r in roots {
            let image = image_mod(ctx, &ring, f, r)?;
            if image.degree() != n as isize {
                continue;
            }
            let image = monic(ctx, &ring, &image)?;
            if !square_free(ctx, &ring, &image)? {
                continue;
            }
            let degrees = factor_degrees(ctx, &ring, &image)?;
            for (c, r) in common.iter_mut().zip(achievable(&degrees, n)) {
                *c = *c && r;
            }
            out.push(SampledPlace {
                place: Place { prime: p, root: r },
                degrees,
            });
        }
        if out.len() > before {
            primes += 1;
        }
    }
    Ok(out)
}

/// The full local factorization at a sampled place (Berlekamp), sorted by degree.
pub fn local_factorization(ctx: &mut Ctx, f: &[Element], place: Place) -> Res<LocalFactorization> {
    let ring = PolyRing::new(PrimeField::new(ctx, place.prime)?, "x")?;
    let image = image_mod(ctx, &ring, f, place.root)?;
    let image = monic(ctx, &ring, &image)?;
    let mut factors = berlekamp(ctx, &ring, &image)?;
    factors.sort_by(|a, b| {
        let (a, b) = (a.coefficients(), b.coefficients());
        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
    });
    Ok(LocalFactorization { place, factors })
}

/// The degree-pattern certificate among the producer's places, when their achievable degrees meet only in {0, n}:
/// the shortest prefix of places that proves it.
pub fn patterns_among(places: &[SampledPlace], n: usize) -> Option<Patterns> {
    let mut common = vec![true; n + 1];
    for (i, sampled) in places.iter().enumerate() {
        let reach = achievable(&sampled.degrees, n);
        for (c, r) in common.iter_mut().zip(reach) {
            *c = *c && r;
        }
        if common.iter().enumerate().all(|(s, &c)| c == (s == 0 || s == n)) {
            return Some(Patterns {
                places: places[..=i].iter().map(|s| s.place).collect(),
            });
        }
    }
    None
}
