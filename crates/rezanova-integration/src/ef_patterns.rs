// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, certificate (b) of spec §13): degree patterns at degree-one places of K′ = Q(c)[T]/χ.
//!
//! A place is an integer point c₀, a prime p and a root r of χ(c₀, T) modulo p. φ: c ↦ c₀ mod p, θ ↦ r is a ring
//! homomorphism on the elements whose denominators survive. It qualifies when:
//! - the denominators of χ's coefficients, of f′'s leading coefficient ℓ and of the tested polynomial's coordinates
//!   survive;
//! - χ_T(c₀, r) ≢ 0 (the Jacobian condition);
//! - ℓ(c₀, r) ≢ 0;
//! - the image of the tested polynomial g keeps its degree and is square-free over F_p.
//!
//! Why the degrees are a certificate:
//! - By the Jacobian criterion A = Z[c][T]/χ is regular at the maximal ideal (p, c − c₀, T − r), hence integrally
//!   closed there, so the integral closure B̄ lies in that local ring.
//! - Every monic factor h of f′ has ℓ·h ∈ B̄[x] (Gauss's lemma, P1 of spec §13), and ℓ is a unit there, so h
//!   specializes with its degree.
//! - So a factorization g = h₁·h₂ over K′ maps to ḡ = h̄₁·h̄₂. With ḡ square-free, deg h₁ is a sum of a sub-multiset of
//!   ḡ's irreducible factor degrees over F_p.
//! - A good point's G2b factorization of g's image over L gives the same kind of set (the good-point theorem, P2).
//! - If no degree in 1..deg g − 1 is reachable at every place and point used, g is irreducible.
//!
//! Only degree-one places are used, with ḡ square-free there, so the degree rule for places of higher degree
//! (non-square-free norms) is not needed. The checker recomputes every condition and every degree.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_separable::root;
use crate::execution::{Ctx, Res};
use crate::field::{Field, Ring};
use crate::finite::{PrimeField, is_small_prime};
use crate::poly::{Poly, PolyRing, gcd};
use crate::rel_place::{achievable, factor_degrees};
use crate::tower::Element;
use crate::zmv::ZPoly;

/// A degree-one place of K′: an integer point, a prime and a root of χ(c₀, T) modulo the prime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaceEvidence {
    /// c₀ (exponent index j is c_j).
    pub point: Vec<BigInt>,
    /// p.
    pub prime: u64,
    /// r.
    pub root: u64,
}

/// The first prime tried.
const FIRST_PRIME: u64 = 101;

/// e at the point modulo p; `None` when its denominator vanishes there.
fn residue(ctx: &mut Ctx, fp: &PrimeField, e: &Element, point: &[BigInt]) -> Res<Option<u64>> {
    let values = point.iter().map(|v| fp.reduce(ctx, v)).collect::<Res<Vec<u64>>>()?;
    let at = |ctx: &mut Ctx, p: &ZPoly| -> Res<u64> {
        let mut out = 0;
        for t in p.terms() {
            let mut v = fp.reduce(ctx, &t.coefficient)?;
            for (x, &n) in values.iter().zip(&t.powers) {
                for _ in 0..n {
                    v = fp.mul(ctx, &v, x)?;
                }
            }
            out = fp.add(ctx, &out, &v)?;
        }
        Ok(out)
    };
    let den = at(ctx, &e.den)?;
    if den == 0 {
        return Ok(None);
    }
    let inverse = fp.inverse(ctx, &den)?;
    let num = at(ctx, &e.num)?;
    Ok(Some(fp.mul(ctx, &num, &inverse)?))
}

/// Σ_t coordinates[t](c₀)·r^t modulo p; `None` when a denominator vanishes.
fn value(ctx: &mut Ctx, fp: &PrimeField, coordinates: &[Element], place: &PlaceEvidence) -> Res<Option<u64>> {
    let mut out = 0;
    for e in coordinates.iter().rev() {
        let Some(v) = residue(ctx, fp, e, &place.point)? else {
            return Ok(None);
        };
        let t = fp.mul(ctx, &out, &place.root)?;
        out = fp.add(ctx, &t, &v)?;
    }
    Ok(Some(out))
}

/// χ(c₀, T) modulo p; `None` when a denominator vanishes.
fn chi_at(ctx: &mut Ctx, r: &PolyRing<PrimeField>, chi: &[Element], point: &[BigInt]) -> Res<Option<Poly<u64>>> {
    let mut cs = Vec::with_capacity(chi.len());
    for e in chi {
        let Some(v) = residue(ctx, &r.base, e, point)? else {
            return Ok(None);
        };
        cs.push(v);
    }
    Ok(Some(r.make(ctx, cs)?))
}

/// The degrees of the irreducible factors over F_p of the image of g (θ-coordinates over Q(c), lowest x-degree first)
/// at the place, or `None` when the place does not qualify (module docs). `lead` is f′'s leading coefficient.
pub fn place_degrees(
    ctx: &mut Ctx,
    chi: &[Element],
    lead: &[Element],
    coordinates: &[Vec<Element>],
    place: &PlaceEvidence,
) -> Res<Option<Vec<usize>>> {
    let degree = coordinates.len() as isize - 1;
    if degree < 1 || place.prime <= degree as u64 || place.root >= place.prime || !is_small_prime(ctx, place.prime)? {
        return Ok(None);
    }
    let r = PolyRing::new(PrimeField::proven(place.prime), "x")?;
    let fp = &r.base;
    let Some(chi_bar) = chi_at(ctx, &r, chi, &place.point)? else {
        return Ok(None);
    };
    let at = |ctx: &mut Ctx, p: &Poly<u64>| -> Res<u64> {
        let mut out = 0;
        for c in p.coefficients().iter().rev() {
            let t = fp.mul(ctx, &out, &place.root)?;
            out = fp.add(ctx, &t, c)?;
        }
        Ok(out)
    };
    let derivative = r.derivative(ctx, &chi_bar)?;
    if at(ctx, &chi_bar)? != 0 || at(ctx, &derivative)? == 0 {
        return Ok(None);
    }
    match value(ctx, fp, lead, place)? {
        Some(v) if v != 0 => {}
        _ => return Ok(None),
    }
    let mut cs = Vec::with_capacity(coordinates.len());
    for row in coordinates {
        let Some(v) = value(ctx, fp, row, place)? else {
            return Ok(None);
        };
        cs.push(v);
    }
    let image = r.make(ctx, cs)?;
    if image.degree() != degree {
        return Ok(None);
    }
    let lead_bar = image.coefficients()[degree as usize];
    let inverse = fp.inverse(ctx, &lead_bar)?;
    let scale = r.make(ctx, vec![inverse])?;
    let monic = r.mul(ctx, &image, &scale)?;
    let d = r.derivative(ctx, &monic)?;
    if gcd(ctx, &r, &monic, &d)? != r.one() {
        return Ok(None);
    }
    Ok(Some(factor_degrees(ctx, &r, &monic)?))
}

/// Up to `wanted` qualifying places for g, among `tries` (a producer): the points as G2c's sampler varies them, primes
/// upward from 101, the first root of χ(c₀, T) modulo each. Each comes with its degrees.
pub fn find_places(
    ctx: &mut Ctx,
    chi: &[Element],
    lead: &[Element],
    coordinates: &[Vec<Element>],
    constants: usize,
    wanted: usize,
    tries: usize,
) -> Res<Vec<(PlaceEvidence, Vec<usize>)>> {
    let mut out = Vec::new();
    let mut candidate = FIRST_PRIME;
    for i in 0..tries {
        if out.len() >= wanted {
            break;
        }
        ctx.tick(1)?;
        let prime = loop {
            let c = candidate;
            candidate += 2;
            if is_small_prime(ctx, c)? {
                break c;
            }
        };
        let point = crate::ef_point::candidate(i % crate::ef_point::POINT_TRIES, constants);
        let r = PolyRing::new(PrimeField::proven(prime), "x")?;
        let Some(chi_bar) = chi_at(ctx, &r, chi, &point)? else {
            continue;
        };
        let Some(beta) = root(ctx, &r, &chi_bar, i as u64)? else {
            continue;
        };
        let place = PlaceEvidence {
            point,
            prime,
            root: beta,
        };
        if let Some(degrees) = place_degrees(ctx, chi, lead, coordinates, &place)? {
            out.push((place, degrees));
        }
    }
    Ok(out)
}

/// Whether the degree multisets leave no degree in 1..n − 1 reachable in all of them (g irreducible).
pub fn excludes_every_proper_degree(patterns: &[Vec<usize>], n: usize) -> bool {
    let mut possible = vec![true; n + 1];
    for degrees in patterns {
        for (p, a) in possible.iter_mut().zip(achievable(degrees, n)) {
            *p = *p && a;
        }
    }
    (1..n).all(|d| !possible[d])
}
