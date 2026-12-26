// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: Lecerf's line reduction for several inner variables (PORT3 G1b; Lecerf 2007, J. Symb. Comput. 42, Alg. 2,
//! made deterministic by its certificate; owner's choice, 2026-12-05).
//!
//! After the change of variables z_i → z_i + a_i x_0 + b_i that reaches (H) (G monic up to a constant in x_0, of
//! degree its total degree d, G(x_0, 0) separable), G is restricted to a line z = c·t and the restriction H(x_0, t)
//! is factored over Q by Lecerf's bivariate recombination ([`crate::lecerf::bivariate`]), which groups the monic
//! irreducible factors of G(x_0, 0). On a good line (Bertini: the bad directions lie on a hypersurface, Lecerf 2007
//! Thm 6) the groups are those of G's factors over Q, and each factor G_i is recovered from the lifts of its group to
//! precision (z)^{deg G_i + 1} only, not (z)^{2d}. The lifts run over several word-size primes in parallel and are
//! combined by the Chinese remainder theorem past 2·|lc|·B (B = 2^{Σ partial degrees}·‖G‖₁ bounds every factor's
//! coefficients, by the multivariate Mahler measure), so the integer factors come out exactly; their product is
//! checked. A bad line fails that check, and the next direction is tried; after [`LINE_TRIES`] the caller uses the
//! (z)^{2d} recombination, which always succeeds.
//!
//! The certificate needs no multivariate lift: the line's bivariate certificate proves that H has exactly r
//! irreducible factors over Q, and every factorization of G restricts to one of H with as many factors (each factor of
//! G has a constant leading coefficient in x_0, so it keeps its degree), so r factors of G multiplying to G are
//! irreducible. Its rank witness (9A G2a, as PORT4 G15a gave the bivariate route) lets the checker multiply instead of
//! solving.
//!
//! A line whose restriction is free of t (G depends on the inner variables only through forms that vanish on the
//! direction, as y² + c₁ − c₂ on (−1, −1)) tells nothing beyond G(x_0, 0): it counts as a bad line, one of the tries,
//! and the checker refuses one (9A G2a; before, Lecerf's bivariate step stopped on it).

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, RationalField, Ring};
use crate::finite::{PrimeField, is_small_prime};
use crate::integer::{iadd, imul, ipow, isub};
use crate::lecerf::{RankWitness, Univariate, at_origin, bivariate, substitute, top_coefficient, verify_bivariate};
use crate::multivariate::{Mv, MvRing, Term};
use crate::poly::{Poly, PolyRing, gcd};
use crate::rational::Rational;
use crate::series::{hensel, mul_trunc};
use crate::sparse::{SpecializationPoints, integral, partial_degrees, specialize};

/// The number of lines tried before the (z)^{2d} recombination.
pub const LINE_TRIES: usize = 8;

/// The largest prime tried first; the primes then go down.
const PRIME_START: u64 = (1 << 31) - 1;

/// A factorization found on a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The slopes a_i of the change of variables.
    pub slopes: Vec<BigInt>,
    /// Its shifts b_i.
    pub shifts: Vec<BigInt>,
    /// The line's direction c.
    pub direction: Vec<BigInt>,
    /// The bivariate lifts of the line's restriction, for its certificate.
    pub lifted: Vec<Mv<Rational>>,
    /// rank D_H ≥ s − (the number of factors) for the line's restriction H (9A G2a).
    pub witness: RankWitness,
    /// The irreducible factors over Q, in the original variables.
    pub factors: Vec<Mv<Rational>>,
}

/// G(x_0, c_1 t, …, c_n t), made integral, primitive and with a positive leading term, in Q[x_0, t].
pub fn restrict(ctx: &mut Ctx, g: &Mv<Rational>, direction: &[BigInt]) -> Res<Mv<Rational>> {
    let line = MvRing::new(RationalField, 2);
    let mut terms = Vec::with_capacity(g.terms().len());
    for t in g.terms() {
        demand(
            t.powers.len() == direction.len() + 1,
            Code::InvalidInput,
            "line direction coordinates",
        )?;
        let mut c = t.coefficient.clone();
        for (e, a) in t.powers[1..].iter().zip(direction) {
            let power = ipow(ctx, a, *e)?;
            c = c.mul(ctx, &Rational::integer(power))?;
        }
        terms.push(Term {
            powers: vec![t.powers[0], t.powers[1..].iter().sum()],
            coefficient: c,
        });
    }
    let h = line.make(ctx, terms)?;
    Ok(integral(ctx, &line, &h)?.1)
}

/// The (H) change for `f`: the first point (a, b) in TypeScript's point order whose slopes keep the top coefficient
/// and whose transformed polynomial is separable at the origin; returns a, b, the integral transformed polynomial,
/// its (constant) leading coefficient and the integral image at the origin.
#[allow(clippy::type_complexity)]
fn reach(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
) -> Res<(Vec<BigInt>, Vec<BigInt>, Mv<Rational>, Rational, Vec<BigInt>)> {
    let n = ring.arity - 1;
    let q = PolyRing::new(RationalField, "y")?;
    let mut points = SpecializationPoints::new(2 * n);
    loop {
        let Some(point) = points.next(ctx)? else {
            return fail(Code::VerificationFailed, "no linear change reaches (H)");
        };
        let (slopes, shifts) = (point[..n].to_vec(), point[n..].to_vec());
        let (_, top) = top_coefficient(ctx, f, &slopes)?;
        if top.is_zero() {
            continue;
        }
        let g = substitute(ctx, ring, f, &slopes, &shifts)?;
        let image = at_origin(ctx, ring, &g)?;
        let derivative = q.derivative(ctx, &image)?;
        if gcd(ctx, &q, &image, &derivative)?.degree() != 0 {
            continue;
        }
        let cs = integral_image(ctx, &image)?;
        return Ok((slopes, shifts, g, top, cs));
    }
}

/// The primitive integer polynomial with a positive leading coefficient proportional to `p`.
pub fn integral_image(ctx: &mut Ctx, p: &Poly<Rational>) -> Res<Vec<BigInt>> {
    let one = MvRing::new(RationalField, 1);
    let terms = p
        .coefficients()
        .iter()
        .enumerate()
        .map(|(k, c)| Term {
            powers: vec![k as u64],
            coefficient: c.clone(),
        })
        .collect();
    let m = one.make(ctx, terms)?;
    let (_, w) = integral(ctx, &one, &m)?;
    specialize(ctx, &one, &w)
}

/// Factors an integral primitive polynomial, square-free in x_0, with at least one inner variable, on a line; `None`
/// when [`LINE_TRIES`] lines were all bad (a line whose restriction is free of t is one of them).
pub fn factor_line(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    factor: &mut Univariate<'_>,
) -> Res<Option<Line>> {
    let n = ring.arity - 1;
    demand(n >= 1, Code::InvalidInput, "line reduction arity")?;
    let (slopes, shifts, g, top, image) = reach(ctx, ring, f)?;
    let seeds = factor(ctx, &image)?;
    let line = MvRing::new(RationalField, 2);
    let mut directions = SpecializationPoints::new(n);
    directions.next(ctx)?;
    for _ in 0..LINE_TRIES {
        let Some(direction) = directions.next(ctx)? else { break };
        let h = restrict(ctx, &g, &direction)?;
        if !keeps_t(ctx, &h)? {
            continue;
        }
        let result = bivariate(ctx, &line, &h, &seeds)?;
        let groups: Vec<Vec<usize>> = result
            .basis
            .iter()
            .map(|mu| (0..mu.len()).filter(|&j| !mu[j].is_zero()).collect())
            .collect();
        let found = if groups.len() == 1 {
            Some(vec![f.clone()])
        } else {
            match recover(ctx, ring, &g, &top, &seeds, &groups)? {
                None => None,
                Some(parts) => {
                    let (minus_a, minus_b): (Vec<BigInt>, Vec<BigInt>) =
                        (slopes.iter().map(|a| -a).collect(), shifts.iter().map(|b| -b).collect());
                    let mut out = Vec::with_capacity(parts.len());
                    let mut product = ring.one();
                    for p in &parts {
                        let original = substitute(ctx, ring, p, &minus_a, &minus_b)?;
                        let (_, w) = integral(ctx, ring, &original)?;
                        product = ring.mul(ctx, &product, &w)?;
                        out.push(w);
                    }
                    demand(
                        product == *f,
                        Code::VerificationFailed,
                        "line factors reconstruct the input",
                    )?;
                    Some(out)
                }
            }
        };
        if let Some(factors) = found {
            return Ok(Some(Line {
                slopes,
                shifts,
                direction,
                lifted: result.lifted,
                witness: result.witness,
                factors,
            }));
        }
    }
    Ok(None)
}

/// Whether a line's restriction H(x_0, t) has positive degree in t (otherwise the line is degenerate).
fn keeps_t(ctx: &mut Ctx, h: &Mv<Rational>) -> Res<bool> {
    Ok(partial_degrees(ctx, 2, h)?[1] >= 1)
}

/// `n/d mod p` for a rational with a denominator prime to p; `None` otherwise.
fn residue(ctx: &mut Ctx, field: &PrimeField, q: &Rational) -> Res<Option<u64>> {
    let d = field.reduce(ctx, q.denominator())?;
    if d == 0 {
        return Ok(None);
    }
    let n = field.reduce(ctx, q.numerator())?;
    let inv = field.inverse(ctx, &d)?;
    Ok(Some(field.mul(ctx, &n, &inv)?))
}

/// The next prime below `p`.
fn previous_prime(ctx: &mut Ctx, mut p: u64) -> Res<u64> {
    loop {
        demand(p > 2, Code::Unsupported, "word-size primes exhausted")?;
        p -= 1;
        if is_small_prime(ctx, p)? {
            return Ok(p);
        }
    }
}

/// The integer factors of the integral G (leading coefficient `top` in x_0) whose images at the origin are the
/// products of the seeds' groups: the seeds are lifted modulo (z)^{deg + 1} over word-size primes, lc·Π of each
/// group is combined by the Chinese remainder theorem past 2·|lc|·B, and the primitive parts must multiply to G.
fn recover(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    g: &Mv<Rational>,
    top: &Rational,
    seeds: &[Poly<Rational>],
    groups: &[Vec<usize>],
) -> Res<Option<Vec<Mv<Rational>>>> {
    let degrees: Vec<u64> = groups
        .iter()
        .map(|s| s.iter().map(|&j| seeds[j].degree() as u64).sum())
        .collect();
    let sigma = degrees.iter().copied().max().unwrap_or(0) + 1;
    // 2·|lc|·2^{Σ partial degrees}·‖G‖₁.
    let partial = partial_degrees(ctx, ring.arity, g)?;
    let mut norm = BigInt::ZERO;
    for t in g.terms() {
        demand(t.coefficient.is_integer(), Code::InvalidInput, "integral line input")?;
        norm = iadd(ctx, &norm, &t.coefficient.numerator().abs())?;
    }
    let scale = ipow(ctx, &BigInt::from(2), partial.iter().sum())?;
    let bound = imul(ctx, &scale, &norm)?;
    let lc = top.numerator().clone();
    let target = imul(ctx, &bound, &lc.abs())?;
    let target = imul(ctx, &target, &BigInt::from(2))?;
    let mut modulus = BigInt::ONE;
    let mut images: Vec<BTreeMap<Vec<u64>, BigInt>> = vec![BTreeMap::new(); groups.len()];
    let mut p = PRIME_START + 1;
    while modulus <= target {
        p = previous_prime(ctx, p)?;
        let field = PrimeField::new(ctx, p)?;
        let Some(parts) = lift_mod(ctx, ring, &field, g, &lc, seeds, groups, &degrees, sigma)? else {
            continue;
        };
        // CRT: x ← x + M·((r − x)·M⁻¹ mod p).
        let m_inv = {
            let m = field.reduce(ctx, &modulus)?;
            field.inverse(ctx, &m)?
        };
        for (image, part) in images.iter_mut().zip(&parts) {
            let mut keys: Vec<Vec<u64>> = image.keys().cloned().collect();
            for t in part.terms() {
                if !image.contains_key(&t.powers) {
                    keys.push(t.powers.clone());
                }
            }
            let residues: BTreeMap<&[u64], u64> = part.terms().iter().map(|t| (&t.powers[..], t.coefficient)).collect();
            for key in keys {
                let r = residues.get(key.as_slice()).copied().unwrap_or(0);
                let x = image.get(&key).cloned().unwrap_or(BigInt::ZERO);
                let xp = field.reduce(ctx, &x)?;
                let diff = field.sub(ctx, &r, &xp)?;
                let step = field.mul(ctx, &diff, &m_inv)?;
                let lifted = imul(ctx, &modulus, &BigInt::from(step))?;
                image.insert(key, iadd(ctx, &x, &lifted)?);
            }
        }
        modulus = imul(ctx, &modulus, &BigInt::from(p))?;
    }
    let half = modulus.shr_floor(1);
    let mut factors = Vec::with_capacity(groups.len());
    let mut product = ring.one();
    for image in images {
        let mut terms = Vec::with_capacity(image.len());
        for (powers, x) in image {
            let x = if x > half { isub(ctx, &x, &modulus)? } else { x };
            if !x.is_zero() {
                terms.push(Term {
                    powers,
                    coefficient: Rational::integer(x),
                });
            }
        }
        let candidate = ring.make(ctx, terms)?;
        if candidate.is_zero() {
            return Ok(None);
        }
        let (_, w) = integral(ctx, ring, &candidate)?;
        product = ring.mul(ctx, &product, &w)?;
        factors.push(w);
    }
    let (_, normal) = integral(ctx, ring, g)?;
    Ok((product == normal).then_some(factors))
}

/// lc·Π_{group} of the seeds' lifts modulo p and (z)^{deg + 1}, for each group; `None` for a prime that divides the
/// leading coefficient or a seed's denominator, or that makes the seeds' product not square-free.
#[allow(clippy::too_many_arguments)]
fn lift_mod(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    field: &PrimeField,
    g: &Mv<Rational>,
    lc: &BigInt,
    seeds: &[Poly<Rational>],
    groups: &[Vec<usize>],
    degrees: &[u64],
    sigma: u64,
) -> Res<Option<Vec<Mv<u64>>>> {
    let lc_p = field.reduce(ctx, lc)?;
    if lc_p == 0 {
        return Ok(None);
    }
    let r = PolyRing::new(*field, "y")?;
    let mut seeds_p = Vec::with_capacity(seeds.len());
    let mut product = r.one();
    for s in seeds {
        let mut cs = Vec::with_capacity(s.coefficients().len());
        for c in s.coefficients() {
            let Some(v) = residue(ctx, field, c)? else {
                return Ok(None);
            };
            cs.push(v);
        }
        let sp = r.make(ctx, cs)?;
        product = r.mul(ctx, &product, &sp)?;
        seeds_p.push(sp);
    }
    let derivative = r.derivative(ctx, &product)?;
    if gcd(ctx, &r, &product, &derivative)?.degree() != 0 {
        return Ok(None);
    }
    let mvp = MvRing::new(*field, ring.arity);
    let inv = field.inverse(ctx, &lc_p)?;
    let mut terms = Vec::with_capacity(g.terms().len());
    for t in g.terms() {
        let v = field.reduce(ctx, t.coefficient.numerator())?;
        terms.push(Term {
            powers: t.powers.clone(),
            coefficient: field.mul(ctx, &v, &inv)?,
        });
    }
    let monic = mvp.make(ctx, terms)?;
    let lifts = hensel(ctx, &mvp, &monic, &seeds_p, sigma)?;
    let mut out = Vec::with_capacity(groups.len());
    for (group, &d) in groups.iter().zip(degrees) {
        let mut p = mvp.constant(ctx, lc_p)?;
        for &j in group {
            p = mul_trunc(ctx, &mvp, &p, &lifts[j], d + 1)?;
        }
        out.push(p);
    }
    Ok(Some(out))
}

/// Verifies that an integral primitive F, square-free in x_0, has exactly `count` irreducible factors over Q: the
/// change of variables reaches (H), the restriction to the line keeps t, and it has exactly `count` irreducible
/// factors by its bivariate certificate (`seeds` are the certified monic factors of the image at the origin, `lifted`
/// the line's lifts). Every factorization of F restricts to one of the line with as many factors, so F has at most
/// `count`; the caller checks that `count` factors multiply to F. With a rank witness nothing is solved; without one
/// (proofs written before 9A G2a) the kernel is computed, which needs a producer.
#[allow(clippy::too_many_arguments)]
pub fn verify_line(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    f: &Mv<Rational>,
    slopes: &[BigInt],
    shifts: &[BigInt],
    direction: &[BigInt],
    seeds: &[Poly<Rational>],
    lifted: &[Mv<Rational>],
    count: usize,
    witness: Option<&RankWitness>,
) -> Res<()> {
    let (d, top) = top_coefficient(ctx, f, slopes)?;
    demand(
        !top.is_zero(),
        Code::VerificationFailed,
        "the change of variables keeps the degree",
    )?;
    let g = substitute(ctx, ring, f, slopes, shifts)?;
    demand(
        ring.outer_degree(&g)? == d as i64,
        Code::VerificationFailed,
        "(H) degree",
    )?;
    let q = PolyRing::new(RationalField, "y")?;
    let image = at_origin(ctx, ring, &g)?;
    let derivative = q.derivative(ctx, &image)?;
    demand(
        gcd(ctx, &q, &image, &derivative)?.degree() == 0,
        Code::VerificationFailed,
        "(H) separable",
    )?;
    let h = restrict(ctx, &g, direction)?;
    demand(
        keeps_t(ctx, &h)?,
        Code::VerificationFailed,
        "a line whose restriction keeps t",
    )?;
    verify_bivariate(ctx, &MvRing::new(RationalField, 2), &h, seeds, lifted, count, witness)
}

#[cfg(test)]
mod tests;
