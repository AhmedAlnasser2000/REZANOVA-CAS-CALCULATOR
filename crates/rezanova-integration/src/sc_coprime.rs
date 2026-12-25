// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2a, decision 20): the certificate of a GCD over K = Q(c₁, …, c_k)(α₁, …, α_r), replayed without producers,
//! and Yun's square-free decomposition over K[x] certified the same way.
//!
//! **The GCD certificate** ([`GcdWitness::Coprime`]): g is monic, g·q_a = a and g·q_b = b by exact multiplication over
//! K, and, when both cofactors have positive degree in x, one [`CoprimeWitness`] (p, values a of the constants, roots β
//! of the tower, values of the other variables, none here) with five preconditions the checker recomputes:
//! 1. p is prime (deterministic Miller–Rabin, exact below 2³²);
//! 2. every denominator of the cofactors' coordinates, and of the levels' coefficients, is nonzero at a modulo p (the
//!    levels are monic, so their leading coefficients survive);
//! 3. m̄_i(a, β₁, …, β_i) = 0 for every level (a level need not stay irreducible modulo p);
//! 4. both leading coefficients of the cofactors survive (Ansari and Monagan's Thm 12 would allow one; the checker asks
//!    for both, the review's precondition, at no cost to the producer);
//! 5. the images have GCD one in F_p[x].
//!
//! Why it is sound: let O ⊂ Q(c) be the fractions whose denominators survive at a modulo p. With 2, A = O[z]/⟨m⟩ is a
//! free O-module inside K holding the cofactors, and with 3, φ: c ↦ a, z ↦ β is a ring homomorphism A → F_p. With 4,
//! φ(res_x(q_a, q_b)) = res(φq_a, φq_b), nonzero by 5, so q_a and q_b share no factor over K and g is their GCD. A
//! witness exists for coprime cofactors: primes with a degree-one place have positive density (Chebotarev), and a
//! place fails only on the resultant's zeros. Q, Q(x) and number fields keep their own GCD and witnesses.
//!
//! **Square-free decomposition** ([`square_free_decomposition`]): Yun's algorithm (as Lecerf restates and proves it,
//! "Fast separable factorization and applications", AAECC 2008, Algorithm 1 at p = 0), its GCDs by the sparse modular
//! GCD and unproved inside. The output is certified by the exact product f = lc(f)·Π aₗ^l and **one** witness that
//! P = Π aₗ is coprime to P′ (Lecerf's Lemma 6: Res(E, E′) ≠ 0 exactly for the decomposition): P is then square-free,
//! so the parts are square-free and pairwise coprime, and with distinct multiplicities the list is the decomposition.
//! Phase B's [`crate::sparse::SquareFreeImage`] does not fit here: it specializes integer points over Q and has no
//! place of the tower; the witness is this module's own, the same data as the GCD's.

use alloc::vec;
use alloc::vec::Vec;

use crate::alg_factor::Witnessed;
use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::nf_prime::{Primes, Zp, is_word_prime};
use crate::nf_proof::{CoprimeWitness, GcdWitness};
use crate::poly::{Poly, PolyRing, exact_divide, gcd, monic};
use crate::sc_gcd::{Seeds, pdivmod, pgcd, pmul, psub, ptrim, sparse_gcd};
use crate::square_free::SquareFreeFactor;
use crate::symbolic_constants::SymbolicConstants;
use crate::tower::Element;

/// A field of a tower over the constants.
type K<'t> = AlgebraicField<'t, SymbolicConstants>;
/// A polynomial over it.
type P = Poly<Alg<Element>>;

/// Places tried before the witness search gives up.
const PLACES: usize = 32;

/// A place: the constants' values by coordinate and the generators' values, modulo p.
struct Place<'w> {
    zp: Zp,
    values: Vec<u64>,
    roots: &'w [u64],
}

/// φ(e) for e in Q(c); `None` when the denominator vanishes.
fn constant(ctx: &mut Ctx, place: &Place<'_>, e: &Element) -> Res<Option<u64>> {
    let zp = place.zp;
    let mut at = |terms: &[crate::multivariate::Term<rezanova_bigint::BigInt>]| -> Res<u64> {
        let mut out = 0;
        for t in terms {
            ctx.tick(t.powers.len() as u64 + 1)?;
            let mut v = zp.integer(ctx, &t.coefficient)?;
            for (&x, &power) in place.values.iter().zip(&t.powers) {
                v = zp.mul(v, zp.pow(x, power));
            }
            out = zp.add(out, v);
        }
        Ok(out)
    };
    let den = at(e.den.terms())?;
    let Some(inverse) = zp.inv(den) else {
        return Ok(None);
    };
    Ok(Some(zp.mul(at(e.num.terms())?, inverse)))
}

/// φ(a) for an element of height h; `None` when a denominator vanishes.
fn value(ctx: &mut Ctx, place: &Place<'_>, h: usize, a: &Alg<Element>) -> Res<Option<u64>> {
    match a {
        Alg::Base(e) if h == 0 => constant(ctx, place, e),
        Alg::Ext(p) if h > 0 && h <= place.roots.len() => {
            let (zp, beta) = (place.zp, place.roots[h - 1]);
            let mut out = 0;
            for c in p.coefficients().iter().rev() {
                let Some(v) = value(ctx, place, h - 1, c)? else {
                    return Ok(None);
                };
                out = zp.add(zp.mul(out, beta), v);
            }
            Ok(Some(out))
        }
        _ => fail(Code::DomainMismatch, "algebraic element owner"),
    }
}

/// φ of a polynomial over height h, coefficient by coefficient (not trimmed); `None` when a denominator vanishes.
fn image(ctx: &mut Ctx, place: &Place<'_>, h: usize, p: &P) -> Res<Option<Vec<u64>>> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let Some(v) = value(ctx, place, h, c)? else {
            return Ok(None);
        };
        out.push(v);
    }
    Ok(Some(out))
}

/// Level i's monic relation at the place, over F_p, with the roots below; `None` when a denominator vanishes.
fn level(ctx: &mut Ctx, field: &K<'_>, place: &Place<'_>, i: usize) -> Res<Option<Vec<u64>>> {
    image(ctx, place, i - 1, &field.tower.level(i)?.modulus)
}

/// Preconditions 4 and 5 for two images: both keep their degrees and their GCD is one.
pub(crate) fn coprime_images(zp: Zp, a: &[u64], b: &[u64]) -> bool {
    a.last().is_some_and(|&c| c != 0) && b.last().is_some_and(|&c| c != 0) && pgcd(zp, a, b) == [1]
}

/// (x^e) mod f over F_p for a monic f.
fn power_mod(zp: Zp, base: &[u64], mut e: u64, f: &[u64]) -> Vec<u64> {
    let reduce = |a: Vec<u64>| pdivmod(zp, &a, f).map_or_else(Vec::new, |(_, r)| r);
    let (mut out, mut b) = (vec![1u64], reduce(base.to_vec()));
    while e > 0 {
        if e & 1 == 1 {
            out = reduce(pmul(zp, &out, &b));
        }
        b = reduce(pmul(zp, &b, &b));
        e >>= 1;
    }
    out
}

/// A root in F_p of a monic polynomial, by Cantor and Zassenhaus (gcd with x^p − x, then random splitting); `None`
/// when it has none.
pub(crate) fn root(ctx: &mut Ctx, zp: Zp, f: &[u64], seeds: &mut Seeds) -> Res<Option<u64>> {
    let f = ptrim(f.to_vec());
    if f.len() < 2 {
        return Ok(None);
    }
    let d = (f.len() - 1) as u64;
    ctx.tick(64 * d * d)?;
    let x = [0u64, 1];
    let frobenius = power_mod(zp, &x, zp.prime(), &f);
    let mut g = pgcd(zp, &f, &psub(zp, &frobenius, &x));
    let mut tries = 0;
    while g.len() > 2 {
        tries += 1;
        if tries > 64 {
            return Ok(None);
        }
        ctx.tick(64 * d * d)?;
        let shift = [seeds.next() % zp.prime(), 1];
        let half = power_mod(zp, &shift, (zp.prime() - 1) / 2, &g);
        let c = pgcd(zp, &g, &psub(zp, &half, &[1]));
        if c.len() > 1 && c.len() < g.len() {
            g = if 2 * c.len() <= g.len() + 1 {
                c
            } else {
                pdivmod(zp, &g, &c).map_or(c, |(q, _)| q)
            };
        }
    }
    Ok((g.len() == 2).then(|| zp.neg(g[0])))
}

/// A place where two polynomials over K have surviving leading coefficients and coprime images (a producer).
pub(crate) fn find_witness(ctx: &mut Ctx, field: &K<'_>, a: &P, b: &P, seed: u64) -> Res<Option<CoprimeWitness>> {
    ctx.producer("coprime_witness")?;
    let (h, k) = (field.h, field.tower.base().symbols());
    let mut primes = Primes::new();
    let mut seeds = Seeds::new(seed);
    'places: for _ in 0..PLACES {
        let zp = Zp::new(primes.next_prime(ctx)?)?;
        let constants: Vec<u64> = (0..k).map(|_| seeds.nonzero(zp)).collect();
        let values: Vec<u64> = constants.iter().rev().copied().collect();
        let mut roots: Vec<u64> = Vec::with_capacity(h);
        for i in 1..=h {
            let place = Place {
                zp,
                values: values.clone(),
                roots: &roots,
            };
            let Some(m) = level(ctx, field, &place, i)? else {
                continue 'places;
            };
            let Some(beta) = root(ctx, zp, &m, &mut seeds)? else {
                continue 'places;
            };
            roots.push(beta);
        }
        let place = Place {
            zp,
            values,
            roots: &roots,
        };
        let (Some(x), Some(y)) = (image(ctx, &place, h, a)?, image(ctx, &place, h, b)?) else {
            continue;
        };
        if coprime_images(zp, &x, &y) {
            return Ok(Some(CoprimeWitness {
                prime: zp.prime(),
                constants,
                roots,
                others: Vec::new(),
            }));
        }
    }
    Ok(None)
}

/// Checks a coprimality witness for two polynomials over the field (no producers): its five preconditions.
pub fn check_coprime(ctx: &mut Ctx, field: &K<'_>, a: &P, b: &P, w: &CoprimeWitness) -> Res<()> {
    let (h, k) = (field.h, field.tower.base().symbols());
    demand(
        w.prime < 1 << 32 && is_word_prime(w.prime),
        Code::VerificationFailed,
        "coprimality witness prime",
    )?;
    let zp = Zp::new(w.prime)?;
    let canonical = w.constants.len() == k
        && w.roots.len() == h
        && w.others.is_empty()
        && w.constants.iter().chain(&w.roots).all(|&v| v < w.prime);
    demand(canonical, Code::VerificationFailed, "coprimality witness shape")?;
    let place = Place {
        zp,
        values: w.constants.iter().rev().copied().collect(),
        roots: &w.roots,
    };
    for i in 1..=h {
        let Some(m) = level(ctx, field, &place, i)? else {
            return fail(Code::VerificationFailed, "coprimality witness level denominators");
        };
        let at = m.iter().rev().fold(0, |acc, &c| zp.add(zp.mul(acc, w.roots[i - 1]), c));
        demand(at == 0, Code::VerificationFailed, "coprimality witness root")?;
    }
    let (Some(x), Some(y)) = (image(ctx, &place, h, a)?, image(ctx, &place, h, b)?) else {
        return fail(Code::VerificationFailed, "coprimality witness denominators");
    };
    ctx.tick((x.len() * y.len()) as u64)?;
    demand(
        coprime_images(zp, &x, &y),
        Code::VerificationFailed,
        "coprimality witness images",
    )
}

/// The seed of the witness search for a pair (any value is sound; this one keeps runs reproducible).
const WITNESS_SEED: u64 = 0x9A_2A_C0;

/// The monic GCD over K with its certificate (decision 20); `None` when the sparse modular GCD gives up or no witness
/// is found within the caps, and the caller's Euclidean GCD decides.
pub(crate) fn coprime_gcd(ctx: &mut Ctx, r: &PolyRing<K<'_>>, a: &P, b: &P) -> Res<Option<Witnessed<Alg<Element>>>> {
    let Some(found) = sparse_gcd(ctx, r, a, b)? else {
        return Ok(None);
    };
    let [quotient_a, quotient_b] = found.quotients;
    let witnesses = if quotient_a.degree() > 0 && quotient_b.degree() > 0 {
        match find_witness(ctx, &r.base, &quotient_a, &quotient_b, WITNESS_SEED)? {
            Some(w) => vec![w],
            None => return Ok(None),
        }
    } else {
        Vec::new()
    };
    Ok(Some((
        found.gcd,
        GcdWitness::Coprime {
            quotient_a,
            quotient_b,
            witnesses,
        },
    )))
}

/// Checks a coprime GCD certificate without producers: g monic, the exact products, and the witness when both
/// cofactors have positive degree (a constant cofactor makes g an input's monic associate, which divides the other).
pub(crate) fn check_coprime_gcd(
    ctx: &mut Ctx,
    r: &PolyRing<K<'_>>,
    a: &P,
    b: &P,
    g: &P,
    witness: &GcdWitness<Alg<Element>>,
) -> Res<()> {
    let GcdWitness::Coprime {
        quotient_a,
        quotient_b,
        witnesses,
    } = witness
    else {
        return fail(Code::VerificationFailed, "coprime GCD witness");
    };
    for c in g
        .coefficients()
        .iter()
        .chain(quotient_a.coefficients())
        .chain(quotient_b.coefficients())
    {
        r.base.check(c)?;
    }
    demand(
        !g.is_zero() && r.leading(g)? == r.base.one(),
        Code::VerificationFailed,
        "monic GCD witness",
    )?;
    let products = r.mul(ctx, g, quotient_a)? == *a && r.mul(ctx, g, quotient_b)? == *b;
    demand(products, Code::VerificationFailed, "GCD cofactor products")?;
    let (da, db) = (quotient_a.degree(), quotient_b.degree());
    if da < 0 || db < 0 {
        return demand(da == 0 || db == 0, Code::VerificationFailed, "GCD with a zero input");
    }
    if da == 0 || db == 0 {
        return demand(witnesses.is_empty(), Code::VerificationFailed, "constant cofactor");
    }
    let [w] = witnesses.as_slice() else {
        return fail(Code::VerificationFailed, "one coprimality witness");
    };
    check_coprime(ctx, &r.base, quotient_a, quotient_b, w)
}

/// The square-free decomposition over K[x] with its certificate: f = scalar · Π factor^multiplicity, the factors monic
/// and nonconstant in strictly increasing multiplicity, and `witness` that their product is coprime to its derivative
/// (`None` when that product has degree at most one).
#[derive(Clone, Debug, PartialEq)]
pub struct SquareFreeDecomposition {
    /// The leading coefficient of f.
    pub scalar: Alg<Element>,
    /// The parts.
    pub factors: Vec<SquareFreeFactor<Alg<Element>>>,
    /// The witness that Π factors is square-free.
    pub witness: Option<CoprimeWitness>,
}

/// gcd(a, b) with both quotients: the sparse modular GCD, or Euclid's when it gives up (unproved; the decomposition's
/// certificate decides).
fn gcd_quotients(ctx: &mut Ctx, r: &PolyRing<K<'_>>, a: &P, b: &P) -> Res<[P; 3]> {
    if let Some(found) = sparse_gcd(ctx, r, a, b)? {
        let [qa, qb] = found.quotients;
        return Ok([found.gcd, qa, qb]);
    }
    let g = gcd(ctx, r, a, b)?;
    let (qa, qb) = (exact_divide(ctx, r, a, &g)?, exact_divide(ctx, r, b, &g)?);
    Ok([g, qa, qb])
}

/// The product of the parts.
fn radical(ctx: &mut Ctx, r: &PolyRing<K<'_>>, factors: &[SquareFreeFactor<Alg<Element>>]) -> Res<P> {
    let mut p = r.one();
    for f in factors {
        p = r.mul(ctx, &p, &f.factor)?;
    }
    Ok(p)
}

/// Yun's square-free decomposition of a nonzero polynomial over K, with its certificate.
pub fn square_free_decomposition(ctx: &mut Ctx, r: &PolyRing<K<'_>>, f: &P) -> Res<SquareFreeDecomposition> {
    ctx.producer("square_free_decomposition")?;
    demand(!f.is_zero(), Code::InvalidInput, "square-free decomposition of zero")?;
    let scalar = r.leading(f)?;
    let big = monic(ctx, r, f)?;
    let mut factors = Vec::new();
    if big.degree() > 0 {
        let derivative = r.derivative(ctx, &big)?;
        let [_, mut v, mut w] = gcd_quotients(ctx, r, &big, &derivative)?;
        let mut multiplicity = 1;
        while v.degree() >= 1 {
            ctx.tick(1)?;
            let dv = r.derivative(ctx, &v)?;
            let y = r.sub(ctx, &w, &dv)?;
            let h = if y.is_zero() {
                let h = core::mem::replace(&mut v, r.one());
                w = y;
                h
            } else {
                let [h, nv, nw] = gcd_quotients(ctx, r, &v, &y)?;
                (v, w) = (nv, nw);
                h
            };
            if h.degree() >= 1 {
                factors.push(SquareFreeFactor {
                    factor: h,
                    multiplicity,
                });
            }
            multiplicity += 1;
        }
    }
    let p = radical(ctx, r, &factors)?;
    let witness = if p.degree() >= 2 {
        let dp = r.derivative(ctx, &p)?;
        match find_witness(ctx, &r.base, &p, &dp, WITNESS_SEED)? {
            Some(w) => Some(w),
            None => return fail(Code::VerificationFailed, "square-free witness"),
        }
    } else {
        None
    };
    Ok(SquareFreeDecomposition {
        scalar,
        factors,
        witness,
    })
}

/// Checks a square-free decomposition without producers: the product, the parts' shape, and the one witness.
pub fn verify_square_free_decomposition(
    ctx: &mut Ctx,
    r: &PolyRing<K<'_>>,
    f: &P,
    d: &SquareFreeDecomposition,
) -> Res<()> {
    demand(
        !f.is_zero() && r.leading(f)? == d.scalar,
        Code::VerificationFailed,
        "square-free scalar",
    )?;
    let mut product = r.constant(ctx, d.scalar.clone())?;
    let mut last = 0;
    for part in &d.factors {
        for c in part.factor.coefficients() {
            r.base.check(c)?;
        }
        demand(
            part.factor.degree() >= 1 && r.leading(&part.factor)? == r.base.one() && part.multiplicity > last,
            Code::VerificationFailed,
            "square-free parts",
        )?;
        last = part.multiplicity;
        let power = r.power(ctx, &part.factor, part.multiplicity)?;
        product = r.mul(ctx, &product, &power)?;
    }
    demand(product == *f, Code::VerificationFailed, "square-free product")?;
    let p = radical(ctx, r, &d.factors)?;
    match &d.witness {
        None => demand(
            p.degree() <= 1,
            Code::VerificationFailed,
            "square-free witness coverage",
        ),
        Some(w) => {
            demand(
                p.degree() >= 2,
                Code::VerificationFailed,
                "square-free witness coverage",
            )?;
            let dp = r.derivative(ctx, &p)?;
            check_coprime(ctx, &r.base, &p, &dp, w)
        }
    }
}

#[cfg(test)]
mod tests;
