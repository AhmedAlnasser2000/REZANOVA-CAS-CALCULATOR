// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: certified factorization over Q of a primitive, square-free integer polynomial (PORT3 G1b): the univariate
//! images whose irreducible factors Lecerf's recombination lifts. As FLINT does (Hart, van Hoeij and Novocin, ISSAC
//! 2011): Zassenhaus's search up to 10 modular factors, with every excluded subset as evidence, and van Hoeij's
//! knapsack recombination above ([`crate::lattice`]), with the reduced lattice as evidence.
//!
//! The certificate holds the prime, the monic irreducible factors modulo it, their Hensel lifts modulo p^a, and each
//! true factor's set of modular factors. For Zassenhaus's search the lifts go past twice the square of the factor
//! bound B = 2^n·‖f‖₁, and the verifier checks, without searching, that no proper subset of a factor's modular factors
//! recovers a divisor (a nontrivial divisor u of a factor h would be recovered from its own subset, since
//! lc(h)/lc(u)·u has coefficients below B², Mignotte). For the knapsack the precision is whatever solved it, and the
//! evidence is the gradual chain of lattice steps (PORT4 G4b1, [`crate::knapsack`]).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::{divide_integral, hensel, next_subset, primitive, product_mod, residue, select_prime, to_finite};
use crate::field::Ring;
use crate::finite::{PrimeField, is_small_prime, power_mod};
use crate::integer::{iadd, imul, ipow, isub};
use crate::knapsack::{Chain, recombine, verify_chain};
use crate::poly::{Poly, PolyRing, gcd, monic};

/// The largest number of modular factors Zassenhaus's search is used for.
pub const ZASSENHAUS_LIMIT: usize = 10;

/// The certificate of a univariate factorization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certificate {
    /// The prime p.
    pub prime: u64,
    /// The monic irreducible factors of f modulo p.
    pub modular: Vec<Poly<u64>>,
    /// p^a: past 2B² for Zassenhaus's search; the precision that solved it for the knapsack.
    pub modulus: BigInt,
    /// The monic Hensel lifts of the modular factors modulo p^a (canonical residues).
    pub lifted: Vec<Vec<BigInt>>,
    /// For each true factor, the indices of its modular factors.
    pub subsets: Vec<Vec<usize>>,
    /// The knapsack's chain of lattice steps; `None` for Zassenhaus's search, whose evidence is every excluded subset.
    pub lattice: Option<Chain>,
}

/// `f = Π factors`, each factor primitive with a positive leading coefficient and irreducible over Q.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Certified {
    /// The irreducible factors, in the order found.
    pub factors: Vec<Vec<BigInt>>,
    /// The evidence; `None` for a linear input.
    pub certificate: Option<Certificate>,
}

/// The factor bound's recovery threshold 2B², B = 2^n·‖f‖₁ (as `factorRecoveryThreshold`).
fn threshold(ctx: &mut Ctx, f: &[BigInt]) -> Res<BigInt> {
    let mut norm = BigInt::ZERO;
    for c in f {
        norm = iadd(ctx, &norm, &c.abs())?;
    }
    let scale = ipow(ctx, &BigInt::from(2), (f.len() - 1) as u64)?;
    let bound = imul(ctx, &scale, &norm)?;
    let square = imul(ctx, &bound, &bound)?;
    imul(ctx, &BigInt::from(2), &square)
}

/// The primitive part of lc·Π_{subset} lifted, with symmetric residues modulo m.
pub(crate) fn candidate(
    ctx: &mut Ctx,
    lifted: &[Vec<BigInt>],
    subset: &[usize],
    lc: &BigInt,
    m: &BigInt,
) -> Res<Vec<BigInt>> {
    let chosen: Vec<&Vec<BigInt>> = subset.iter().map(|&i| &lifted[i]).collect();
    let product = product_mod(ctx, &chosen, m)?;
    let half = m.shr_floor(1);
    let mut out = Vec::with_capacity(product.len());
    for c in &product {
        let t = imul(ctx, c, lc)?;
        let t = residue(ctx, &t, m)?;
        out.push(if t > half { isub(ctx, &t, m)? } else { t });
    }
    primitive(ctx, out)
}

/// Factors a primitive, square-free integer polynomial (positive leading coefficient, degree at least one) with its
/// certificate. Up to 10 modular factors only: above that the lattice recombination is needed.
pub fn factor_certified(ctx: &mut Ctx, f: &[BigInt]) -> Res<Certified> {
    ctx.producer("factor_certified")?;
    demand(f.len() >= 2, Code::InvalidInput, "factorization of a constant")?;
    if f.len() == 2 {
        return Ok(Certified {
            factors: vec![f.to_vec()],
            certificate: None,
        });
    }
    let r = select_prime(ctx, f)?;
    let image = to_finite(ctx, &r, f)?;
    let image = monic(ctx, &r, &image)?;
    let mut modular = crate::finite::berlekamp(ctx, &r, &image)?;
    ctx.tick((modular.len() * f.len()) as u64)?;
    modular.sort_by(|a, b| {
        let (a, b) = (a.coefficients(), b.coefficients());
        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
    });
    if modular.len() > ZASSENHAUS_LIMIT {
        return recombine(ctx, f, &r, modular);
    }
    let limit = threshold(ctx, f)?;
    let (modulus, lifted) = hensel(ctx, &r, f, &modular, &limit)?;
    let (mut rest, mut remaining) = (f.to_vec(), (0..lifted.len()).collect::<Vec<usize>>());
    let (mut factors, mut subsets, mut size) = (Vec::new(), Vec::new(), 1usize);
    while 2 * size <= remaining.len() {
        let mut found = None;
        let mut positions: Vec<usize> = (0..size).collect();
        loop {
            ctx.tick(1)?;
            let subset: Vec<usize> = positions.iter().map(|&k| remaining[k]).collect();
            let lc = rest.last().cloned().unwrap_or(BigInt::ONE);
            let c = candidate(ctx, &lifted, &subset, &lc, &modulus)?;
            if let Some(quotient) = divide_integral(ctx, &rest, &c)? {
                found = Some((positions.clone(), subset, c, quotient));
                break;
            }
            if !next_subset(&mut positions, remaining.len()) {
                break;
            }
        }
        match found {
            Some((positions, subset, c, quotient)) => {
                factors.push(c);
                subsets.push(subset);
                rest = quotient;
                for &k in positions.iter().rev() {
                    remaining.remove(k);
                }
            }
            None => size += 1,
        }
    }
    factors.push(primitive(ctx, rest)?);
    subsets.push(remaining);
    let certificate = Certificate {
        prime: r.base.prime(),
        modular,
        modulus,
        lifted,
        subsets,
        lattice: None,
    };
    Ok(Certified {
        factors,
        certificate: Some(certificate),
    })
}

/// Rabin's test: a monic `g` of degree n is irreducible over F_p iff x^(p^n) ≡ x (mod g) and
/// gcd(x^(p^(n/q)) − x, g) = 1 for every prime q dividing n.
pub fn irreducible_mod_p(ctx: &mut Ctx, r: &PolyRing<PrimeField>, g: &Poly<u64>) -> Res<bool> {
    let n = g.degree();
    if n <= 0 || r.leading(g)? != 1 {
        return Ok(false);
    }
    let n = n as usize;
    let x = r.x(ctx)?;
    let x = crate::poly::divide(ctx, r, &x, g)?.remainder;
    let mut powers = vec![x.clone()];
    for _ in 0..n {
        let next = power_mod(ctx, r, powers.last().unwrap_or(&x), r.base.prime(), g)?;
        powers.push(next);
    }
    if powers[n] != x {
        return Ok(false);
    }
    let mut m = n;
    let mut q = 2;
    while m > 1 {
        ctx.tick(1)?;
        if m.is_multiple_of(q) {
            let difference = r.sub(ctx, &powers[n / q], &x)?;
            if gcd(ctx, r, &difference, g)?.degree() != 0 {
                return Ok(false);
            }
            while m.is_multiple_of(q) {
                m /= q;
            }
        }
        q += 1;
    }
    Ok(true)
}

/// Checks a certified factorization of `f` without searching.
pub fn verify_certified(ctx: &mut Ctx, f: &[BigInt], result: &Certified) -> Res<()> {
    let fail = |reason: &str| crate::execution::fail::<()>(Code::VerificationFailed, reason);
    demand(f.len() >= 2, Code::VerificationFailed, "certified factorization input")?;
    let Some(z) = &result.certificate else {
        demand(
            f.len() == 2 && result.factors == [f.to_vec()],
            Code::VerificationFailed,
            "linear factor",
        )?;
        return Ok(());
    };
    demand(
        is_small_prime(ctx, z.prime)?,
        Code::VerificationFailed,
        "certificate prime",
    )?;
    let r = PolyRing::new(PrimeField::new(ctx, z.prime)?, "z")?;
    let image = to_finite(ctx, &r, f)?;
    demand(
        image.coefficients().len() == f.len(),
        Code::VerificationFailed,
        "degree kept modulo p",
    )?;
    let image = monic(ctx, &r, &image)?;
    let mut product = r.one();
    for g in &z.modular {
        demand(
            irreducible_mod_p(ctx, &r, g)?,
            Code::VerificationFailed,
            "modular factor irreducible",
        )?;
        product = r.mul(ctx, &product, g)?;
    }
    demand(product == image, Code::VerificationFailed, "modular factors' product")?;
    let derivative = r.derivative(ctx, &image)?;
    demand(
        gcd(ctx, &r, &image, &derivative)?.degree() == 0,
        Code::VerificationFailed,
        "square-free modulo p",
    )?;
    // The lifts: canonical, monic, congruent to the modular factors, with the right product, past 2B².
    let p = BigInt::from(z.prime);
    let mut power = p.clone();
    while power < z.modulus {
        power = imul(ctx, &power, &p)?;
    }
    demand(power == z.modulus, Code::VerificationFailed, "lifting modulus")?;
    if z.lattice.is_none() {
        demand(
            z.modulus > threshold(ctx, f)?,
            Code::VerificationFailed,
            "lifting modulus",
        )?;
    }
    demand(
        z.lifted.len() == z.modular.len(),
        Code::VerificationFailed,
        "lift coverage",
    )?;
    for (g, lift) in z.modular.iter().zip(&z.lifted) {
        demand(
            lift.len() == g.coefficients().len(),
            Code::VerificationFailed,
            "lift degree",
        )?;
        demand(
            lift.last() == Some(&BigInt::ONE),
            Code::VerificationFailed,
            "lift monic",
        )?;
        for c in lift {
            demand(
                !c.is_negative() && *c < z.modulus,
                Code::VerificationFailed,
                "canonical lift",
            )?;
        }
        demand(
            to_finite(ctx, &r, lift)? == *g,
            Code::VerificationFailed,
            "lift congruence",
        )?;
    }
    let all: Vec<&Vec<BigInt>> = z.lifted.iter().collect();
    let lifted_product = product_mod(ctx, &all, &z.modulus)?;
    let lc = f.last().cloned().unwrap_or(BigInt::ONE);
    let mut scaled = Vec::with_capacity(lifted_product.len());
    for c in &lifted_product {
        let t = imul(ctx, c, &lc)?;
        scaled.push(residue(ctx, &t, &z.modulus)?);
    }
    let mut target = Vec::with_capacity(f.len());
    for c in f {
        target.push(residue(ctx, c, &z.modulus)?);
    }
    demand(scaled == target, Code::VerificationFailed, "lifted product")?;
    // The factors: a partition of the modular factors, each recovered from its subset, multiplying to f.
    demand(
        z.subsets.len() == result.factors.len(),
        Code::VerificationFailed,
        "factor coverage",
    )?;
    let mut seen = vec![false; z.modular.len()];
    for subset in &z.subsets {
        demand(!subset.is_empty(), Code::VerificationFailed, "empty factor subset")?;
        for &i in subset {
            demand(
                i < seen.len() && !seen[i],
                Code::VerificationFailed,
                "factor subsets partition",
            )?;
            seen[i] = true;
        }
    }
    demand(
        seen.iter().all(|&b| b),
        Code::VerificationFailed,
        "factor subsets partition",
    )?;
    // With lattice evidence one factor may be the quotient of the others (below the recovery precision).
    let (mut rest, mut quotients) = (f.to_vec(), usize::from(z.lattice.is_some()));
    for (factor, subset) in result.factors.iter().zip(&z.subsets) {
        let lc = factor.last().cloned().unwrap_or(BigInt::ONE);
        if candidate(ctx, &z.lifted, subset, &lc, &z.modulus)? != *factor {
            demand(quotients > 0, Code::VerificationFailed, "factor recovery")?;
            quotients -= 1;
        }
        match divide_integral(ctx, &rest, factor)? {
            Some(q) => rest = q,
            None => return fail("factor divides"),
        }
        if z.lattice.is_some() {
            continue;
        }
        // Irreducibility: no proper nonempty subset recovers a divisor of the factor.
        for size in 1..subset.len() {
            let mut positions: Vec<usize> = (0..size).collect();
            loop {
                ctx.tick(1)?;
                let part: Vec<usize> = positions.iter().map(|&k| subset[k]).collect();
                let c = candidate(ctx, &z.lifted, &part, &lc, &z.modulus)?;
                if c.len() >= 2 && divide_integral(ctx, factor, &c)?.is_some() {
                    return fail("excluded subset divides");
                }
                if !next_subset(&mut positions, subset.len()) {
                    break;
                }
            }
        }
    }
    demand(rest == [BigInt::ONE], Code::VerificationFailed, "factors' product")?;
    match &z.lattice {
        None => Ok(()),
        Some(chain) => verify_chain(ctx, f, z, chain),
    }
}

#[cfg(test)]
mod tests;
