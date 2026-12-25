// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (9A G2c, decision 29): a level's separability, proved by one place where its relation and the relation's
//! derivative have coprime images.
//!
//! A monic m over K_{h−1} is separable when its discriminant is nonzero. A place is a prime p, a point of the base (its
//! residue map, [`AlgebraicBase::residue`]) and roots β₁, …, β_{h−1} of the lower levels' relations modulo p (a lower
//! level need not stay irreducible modulo p). The map φ: base ↦ the point, α_l ↦ β_l is then a ring homomorphism on the
//! elements whose denominators survive. m is monic and p > deg m, so both m's and m′'s leading coefficients survive and
//! φ(Res(m, m′)) = Res(φm, φm′), which is nonzero when the images are coprime; so Res(m, m′) = ±disc m ≠ 0. This is
//! G2a's coprimality witness (9A decision 20) for a relation and its derivative; the checker recomputes every image.
//!
//! It replaces the symbolic Bézout identity s·m + t·m′ = 1. For K's presented level over three constants that identity
//! took 0.78 s to build and 2.0 s to check, and the replay checked it again. In characteristic 0 a certified
//! irreducible relation is separable anyway; the witness also covers a relation that is only square-free.

use alloc::vec;
use alloc::vec::Vec;

use crate::algebraic::{Alg, AlgebraicBase, AlgebraicTower};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::finite::{PrimeField, is_small_prime, power_mod};
use crate::poly::{Poly, PolyRing, divide, exact_divide, gcd};

/// The place where a level's relation and its derivative have coprime images.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SeparableWitness {
    /// The prime.
    pub prime: u64,
    /// The base's point ([`AlgebraicBase::residue`]).
    pub point: u64,
    /// The lower levels' roots modulo the prime, bottom level first.
    pub roots: Vec<u64>,
}

/// The primes tried, downward from here.
const FIRST_PRIME: u64 = 1_048_573;
/// Places tried before the search gives up.
const PLACES: u64 = 64;

/// φ(a) for an element of height h; `None` when a denominator vanishes.
fn value<B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    fp: &PrimeField,
    point: u64,
    roots: &[u64],
    h: usize,
    a: &Alg<B::E>,
) -> Res<Option<u64>> {
    match a {
        Alg::Base(e) if h == 0 => tower.base().residue(ctx, e, fp, point),
        Alg::Ext(p) if h > 0 && h <= roots.len() => {
            let mut out = 0;
            for c in p.coefficients().iter().rev() {
                let Some(v) = value(ctx, tower, fp, point, roots, h - 1, c)? else {
                    return Ok(None);
                };
                let t = fp.mul(ctx, &out, &roots[h - 1])?;
                out = fp.add(ctx, &t, &v)?;
            }
            Ok(Some(out))
        }
        _ => fail(Code::DomainMismatch, "algebraic element owner"),
    }
}

/// φ of a polynomial over height h; `None` when a denominator vanishes.
#[allow(clippy::too_many_arguments)]
fn image<B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    r: &PolyRing<PrimeField>,
    point: u64,
    roots: &[u64],
    h: usize,
    p: &Poly<Alg<B::E>>,
) -> Res<Option<Poly<u64>>> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let Some(v) = value(ctx, tower, &r.base, point, roots, h, c)? else {
            return Ok(None);
        };
        out.push(v);
    }
    Ok(Some(r.make(ctx, out)?))
}

/// A root in F_p of a monic polynomial, by Cantor and Zassenhaus (the GCD with x^p − x, then splitting with
/// (x + s)^((p−1)/2) − 1); `None` when it has none.
pub(crate) fn root(ctx: &mut Ctx, r: &PolyRing<PrimeField>, f: &Poly<u64>, mut seed: u64) -> Res<Option<u64>> {
    if f.degree() < 1 {
        return Ok(None);
    }
    let p = r.base.prime();
    let x = r.make(ctx, vec![0, 1])?;
    let frobenius = power_mod(ctx, r, &x, p, f)?;
    let difference = r.sub(ctx, &frobenius, &x)?;
    let mut g = gcd(ctx, r, f, &difference)?;
    for _ in 0..64 {
        if g.degree() <= 1 {
            break;
        }
        seed = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = seed;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        let shifted = r.make(ctx, vec![(z ^ (z >> 31)) % p, 1])?;
        let half = power_mod(ctx, r, &shifted, (p - 1) / 2, &g)?;
        let one = r.one();
        let less = r.sub(ctx, &half, &one)?;
        let c = gcd(ctx, r, &g, &less)?;
        if c.degree() >= 1 && c.degree() < g.degree() {
            let other = exact_divide(ctx, r, &g, &c)?;
            g = if c.degree() <= other.degree() { c } else { other };
        }
    }
    if g.degree() != 1 {
        return Ok(None);
    }
    let constant = g.coefficients()[0];
    Ok(Some(r.base.neg(ctx, &constant)?))
}

/// Whether the image of m keeps its degree and is coprime to its derivative.
fn coprime_to_derivative(ctx: &mut Ctx, r: &PolyRing<PrimeField>, m: &Poly<u64>, degree: isize) -> Res<bool> {
    if m.degree() != degree {
        return Ok(false);
    }
    let derivative = r.derivative(ctx, m)?;
    if derivative.degree() != degree - 1 {
        return Ok(false);
    }
    Ok(gcd(ctx, r, m, &derivative)? == r.one())
}

/// A place proving the monic `modulus` over the top field of `tower` separable (a producer).
pub fn find_separable<B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    modulus: &Poly<Alg<B::E>>,
) -> Res<SeparableWitness> {
    let h = tower.height();
    let degree = modulus.degree();
    let mut candidate = FIRST_PRIME;
    for attempt in 0..PLACES {
        let p = loop {
            demand(candidate > 2, Code::VerificationFailed, "separability witness primes")?;
            let c = candidate;
            candidate -= 2;
            if is_small_prime(ctx, c)? {
                break c;
            }
        };
        if p <= degree.max(1) as u64 {
            break;
        }
        let r = PolyRing::new(PrimeField::proven(p), "x")?;
        let mut roots = Vec::with_capacity(h);
        let mut usable = true;
        for l in 1..=h {
            let level = &tower.level(l)?.modulus;
            let Some(m) = image(ctx, tower, &r, attempt, &roots, l - 1, level)? else {
                usable = false;
                break;
            };
            let Some(beta) = root(ctx, &r, &m, attempt.wrapping_mul(31).wrapping_add(l as u64))? else {
                usable = false;
                break;
            };
            roots.push(beta);
        }
        if !usable {
            continue;
        }
        let Some(m) = image(ctx, tower, &r, attempt, &roots, h, modulus)? else {
            continue;
        };
        if coprime_to_derivative(ctx, &r, &m, degree)? {
            return Ok(SeparableWitness {
                prime: p,
                point: attempt,
                roots,
            });
        }
    }
    fail(Code::VerificationFailed, "algebraic separability witness")
}

/// Checks a separability witness for the monic `modulus` over the field of height h of `tower` (no producers): p prime
/// above deg m, every lower relation defined at the place and vanishing at its root, m's image of full degree and
/// coprime to its derivative.
pub fn check_separable<B: AlgebraicBase>(
    ctx: &mut Ctx,
    tower: &AlgebraicTower<B>,
    h: usize,
    modulus: &Poly<Alg<B::E>>,
    w: &SeparableWitness,
) -> Res<()> {
    let degree = modulus.degree();
    demand(
        w.prime > degree.max(1) as u64 && is_small_prime(ctx, w.prime)?,
        Code::VerificationFailed,
        "separability witness prime",
    )?;
    demand(
        w.roots.len() == h && w.roots.iter().all(|&b| b < w.prime),
        Code::VerificationFailed,
        "separability witness shape",
    )?;
    let r = PolyRing::new(PrimeField::proven(w.prime), "x")?;
    for l in 1..=h {
        let level = &tower.level(l)?.modulus;
        let Some(m) = image(ctx, tower, &r, w.point, &w.roots[..l - 1], l - 1, level)? else {
            return fail(Code::VerificationFailed, "separability witness level denominators");
        };
        let beta = r.make(ctx, vec![w.roots[l - 1]])?;
        let x = r.make(ctx, vec![0, 1])?;
        let linear = r.sub(ctx, &x, &beta)?;
        demand(
            divide(ctx, &r, &m, &linear)?.remainder.is_zero(),
            Code::VerificationFailed,
            "separability witness root",
        )?;
    }
    let Some(m) = image(ctx, tower, &r, w.point, &w.roots, h, modulus)? else {
        return fail(Code::VerificationFailed, "separability witness denominators");
    };
    demand(
        coprime_to_derivative(ctx, &r, &m, degree)?,
        Code::VerificationFailed,
        "separability witness images",
    )
}

#[cfg(test)]
mod tests;
