// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: multivariate factorization over Q (PORT3 G1; port of `core/factorization-multivariate.ts`).
//!
//! The factors are found by Lecerf's deterministic recombination ([`crate::lecerf`]) and returned in TypeScript's
//! order. TypeScript's `factorMultivariatePolynomial` chooses a point, a prime and the modular factors (`choose`, G1a),
//! then tries the subsets of the lifted factors by increasing bit mask and splits at the first that divides. That
//! first subset is always the set of modular factors of one true irreducible factor, the one whose mask is smallest:
//! every true factor is recovered from its own subset, a recovered divisor's image modulo the prime is its subset's
//! product (the leading coefficient is a unit there), and a union of disjoint masks is larger than each. TypeScript
//! keeps that factor as its tree's left leaf and factors the quotient again from a new choice, so Rust replays the
//! order node by node: choose, compute each remaining factor's mask, take the smallest, divide.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{IntegralDomain, RationalField, Ring};
use crate::finite::{PrimeField, berlekamp, is_small_prime};
use crate::lecerf::{bivariate, multivariate};
use crate::line::factor_line;
use crate::multivariate::{Mv, MvRing, Term};
use crate::poly::{Poly, PolyRing, divide, gcd, monic};
use crate::rational::Rational;
use crate::sparse::{SpecializationPoints, integral, partial_degrees, primitive_integer, shift, specialize};
use crate::univariate::{Certified, factor_certified};

/// TypeScript's choice for a primitive integral polynomial of outer degree at least two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactorChoice {
    /// The point `(a_1, …, a_n)` of the inner variables.
    pub point: Vec<BigInt>,
    /// The input shifted by the point.
    pub shifted: Mv<Rational>,
    /// The specialization at the origin of the shifted input, before the primitive part is taken (its leading
    /// coefficient is the input's leading coefficient at the point).
    pub raw: Vec<BigInt>,
    /// The primitive part of `raw`: of the input's outer degree and square-free over Q.
    pub image: Vec<BigInt>,
    /// The smallest prime that keeps the image's degree and square-freeness and does not divide `raw`'s leading
    /// coefficient.
    pub prime: u64,
    /// The monic irreducible factors of the image modulo the prime, in TypeScript's order: by degree, then by
    /// coefficients compared from the top down.
    pub modular: Vec<Poly<u64>>,
}

/// TypeScript's `choose`: the first specialization point (in [`SpecializationPoints`]' order) where the primitive
/// specialization keeps the outer degree and is square-free over Q (one prime image proves it, else the exact GCD),
/// then the first prime that keeps its degree and
/// square-freeness and does not divide the leading coefficient of the specialization itself, and the image's
/// factorization modulo that prime (Berlekamp; the monic irreducible factors are unique, so sorting them gives
/// TypeScript's list).
pub fn choose(ctx: &mut Ctx, ring: &MvRing<RationalField>, input: &Mv<Rational>) -> Res<FactorChoice> {
    let degree = ring.outer_degree(input)?;
    demand(degree >= 1, Code::InvalidInput, "factor choice outer degree")?;
    let q = PolyRing::new(RationalField, "z")?;
    let mut points = SpecializationPoints::new(ring.arity - 1);
    while let Some(point) = points.next(ctx)? {
        let shifted = shift(ctx, ring, input, &point)?;
        let raw = specialize(ctx, ring, &shifted)?;
        let image = primitive_integer(ctx, &raw)?;
        if image.len() as i64 != degree + 1 {
            continue;
        }
        let native = q.make(ctx, image.iter().cloned().map(Rational::integer).collect())?;
        // One prime image proves square-freeness (PORT4 G4b1); the exact GCD over Q decides only when none does.
        let made_monic = monic(ctx, &q, &native)?;
        let proved = crate::square_free::image_square_free(ctx, &made_monic)?;
        if !proved {
            let derivative = q.derivative(ctx, &native)?;
            if gcd(ctx, &q, &native, &derivative)?.degree() != 0 {
                continue;
            }
        }
        let (prime, modular) = choose_prime(ctx, &raw, &image)?;
        return Ok(FactorChoice {
            point,
            shifted,
            raw,
            image,
            prime,
            modular,
        });
    }
    fail(Code::VerificationFailed, "unreachable specialization enumeration")
}

/// The first prime for a square-free image (TypeScript's inner loop of `choose`), and the image's factors there.
fn choose_prime(ctx: &mut Ctx, raw: &[BigInt], image: &[BigInt]) -> Res<(u64, Vec<Poly<u64>>)> {
    let lc = raw.last().cloned().unwrap_or(BigInt::ZERO);
    let mut p = 2u64;
    loop {
        ctx.tick(1)?;
        if is_small_prime(ctx, p)? {
            let r = PolyRing::new(PrimeField::new(ctx, p)?, "z")?;
            let residues = image.iter().map(|c| r.base.reduce(ctx, c)).collect::<Res<Vec<u64>>>()?;
            let v = r.make(ctx, residues)?;
            if v.coefficients().len() == image.len() {
                let dv = r.derivative(ctx, &v)?;
                if gcd(ctx, &r, &v, &dv)?.degree() == 0 && r.base.reduce(ctx, &lc)? != 0 {
                    let f = monic(ctx, &r, &v)?;
                    let mut modular = berlekamp(ctx, &r, &f)?;
                    ctx.tick((modular.len() * image.len()) as u64)?;
                    modular.sort_by(|a, b| {
                        let (a, b) = (a.coefficients(), b.coefficients());
                        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
                    });
                    return Ok((p, modular));
                }
            }
        }
        p = p.checked_add(1).ok_or(crate::execution::Error {
            code: Code::InvalidInput,
            reason: "no prime".into(),
        })?;
    }
}

/// The inner variables that occur, and `p` in the ring of the outer variable and those (the others are dropped).
fn compress(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    p: &Mv<Rational>,
) -> Res<(Vec<usize>, MvRing<RationalField>, Mv<Rational>)> {
    let degrees = partial_degrees(ctx, ring.arity, p)?;
    let used: Vec<usize> = (0..ring.arity).filter(|&i| i == 0 || degrees[i] > 0).collect();
    let small = MvRing::new(RationalField, used.len());
    let terms = p
        .terms()
        .iter()
        .map(|t| Term {
            powers: used.iter().map(|&i| t.powers[i]).collect(),
            coefficient: t.coefficient.clone(),
        })
        .collect();
    let q = small.make(ctx, terms)?;
    Ok((used, small, q))
}

/// `p` back in the full ring.
fn expand(ctx: &mut Ctx, ring: &MvRing<RationalField>, used: &[usize], p: &Mv<Rational>) -> Res<Mv<Rational>> {
    let terms = p
        .terms()
        .iter()
        .map(|t| {
            let mut powers = vec![0; ring.arity];
            for (k, &i) in used.iter().enumerate() {
                powers[i] = t.powers[k];
            }
            Term {
                powers,
                coefficient: t.coefficient.clone(),
            }
        })
        .collect();
    ring.make(ctx, terms)
}

fn to_mv(ctx: &mut Ctx, ring: &MvRing<RationalField>, cs: &[BigInt]) -> Res<Mv<Rational>> {
    let terms = cs
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let mut powers = vec![0; ring.arity];
            powers[0] = k as u64;
            Term {
                powers,
                coefficient: Rational::integer(c.clone()),
            }
        })
        .collect();
    ring.make(ctx, terms)
}

/// How the irreducible factors of a polynomial are certified.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    /// Outer degree one: irreducible.
    Linear,
    /// No inner variable occurs: the certified univariate factorization.
    Univariate(Certified),
    /// One inner variable occurs: Lecerf 2010 at the point (TypeScript's choice for the compressed polynomial), with
    /// the certified factorization of the image there and the lifts of its factors.
    Bivariate {
        /// The point of the inner variable.
        point: Vec<BigInt>,
        /// The image's certified factorization.
        image: Certified,
        /// The lifted factors modulo z^(d_z + 1).
        lifted: Vec<Mv<Rational>>,
        /// rank D_F ≥ s − (the number of factors), so the checker solves nothing (PORT4 G15a).
        witness: crate::lecerf::RankWitness,
    },
    /// Several inner variables occur: Lecerf 2007's line reduction (Alg. 2) after the change of variables
    /// z_i → z_i + a_i x_0 + b_i, certified by the line's bivariate certificate.
    Line {
        /// The slopes a_i.
        slopes: Vec<BigInt>,
        /// The shifts b_i.
        shifts: Vec<BigInt>,
        /// The line's direction c.
        direction: Vec<BigInt>,
        /// The certified factorization of the transformed polynomial at the origin, made integral.
        image: Certified,
        /// The line's lifted factors modulo t^(d_t + 1).
        lifted: Vec<Mv<Rational>>,
        /// rank D_H ≥ s − (the number of factors) for the line's restriction H (9A G2a); `None` only in proofs
        /// written before it, whose check computes the kernel (a producer).
        witness: Option<crate::lecerf::RankWitness>,
    },
    /// Several inner variables occur and no tried line was good: Lecerf 2007's (z)^{2d} recombination after the change
    /// of variables z_i → z_i + a_i x_0 + b_i.
    Multivariate {
        /// The slopes a_i.
        slopes: Vec<BigInt>,
        /// The shifts b_i.
        shifts: Vec<BigInt>,
        /// The certified factorization of the transformed polynomial at the origin, made integral.
        image: Certified,
        /// The lifted factors modulo (z)^(2d).
        lifted: Vec<Mv<Rational>>,
        /// rank D_σ ≥ s − (the number of factors) (9A G2a); `None` only in proofs written before it, whose check
        /// computes the solution space (a producer).
        witness: Option<crate::lecerf::RankWitness>,
    },
}

/// The irreducible factors of a polynomial, in TypeScript's order, with their evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factored {
    /// The factors, each integral and primitive with a positive leading term.
    pub factors: Vec<Mv<Rational>>,
    /// The certificate that they are irreducible.
    pub evidence: Evidence,
}

/// The monic factors over Q of a certified univariate factorization.
fn seeds(ctx: &mut Ctx, certified: &Certified) -> Res<Vec<Poly<Rational>>> {
    let q = PolyRing::new(RationalField, "y")?;
    let mut out = Vec::with_capacity(certified.factors.len());
    for f in &certified.factors {
        let g = q.make(ctx, f.iter().cloned().map(Rational::integer).collect())?;
        out.push(crate::poly::monic(ctx, &q, &g)?);
    }
    Ok(out)
}

/// The irreducible factors of an integral primitive polynomial of positive outer degree, square-free in x_0, in no
/// particular order, with their evidence: univariate by the certified univariate factorization, bivariate by
/// Lecerf's 2010 recombination at a point where (N) holds (TypeScript's own choice provides one), and with more inner
/// variables by Lecerf's 2007 line reduction ([`crate::line`]), or his (z)^{2d} recombination when no tried line is
/// good. Inner variables that do not occur are dropped first.
pub fn irreducible_factors(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    input: &Mv<Rational>,
) -> Res<(Vec<Mv<Rational>>, Evidence)> {
    if ring.outer_degree(input)? == 1 {
        return Ok((vec![input.clone()], Evidence::Linear));
    }
    let (used, small, p) = compress(ctx, ring, input)?;
    let (found, evidence) = match small.arity {
        1 => {
            let cs = specialize(ctx, &small, &p)?;
            let factored = factor_certified(ctx, &cs)?;
            let found = factored
                .factors
                .iter()
                .map(|f| to_mv(ctx, &small, f))
                .collect::<Res<Vec<_>>>()?;
            (found, Evidence::Univariate(factored))
        }
        2 => {
            let choice = choose(ctx, &small, &p)?;
            let image = factor_certified(ctx, &choice.image)?;
            let seeds = seeds(ctx, &image)?;
            let result = bivariate(ctx, &small, &choice.shifted, &seeds)?;
            let back: Vec<BigInt> = choice.point.iter().map(|a| -a).collect();
            let mut out = Vec::with_capacity(result.factors.len());
            for g in &result.factors {
                let unshifted = shift(ctx, &small, g, &back)?;
                out.push(integral(ctx, &small, &unshifted)?.1);
            }
            (
                out,
                Evidence::Bivariate {
                    point: choice.point,
                    image,
                    lifted: result.lifted,
                    witness: result.witness,
                },
            )
        }
        _ => {
            let mut stash = None;
            let mut univariate = |ctx: &mut Ctx, cs: &[BigInt]| -> Res<Vec<Poly<Rational>>> {
                let certified = factor_certified(ctx, cs)?;
                let out = seeds(ctx, &certified)?;
                stash = Some(certified);
                Ok(out)
            };
            let found = match factor_line(ctx, &small, &p, &mut univariate)? {
                Some(line) => Ok(line),
                None => Err(multivariate(ctx, &small, &p, &mut univariate)?),
            };
            let Some(image) = stash else {
                return fail(Code::VerificationFailed, "multivariate image factorization");
            };
            match found {
                Ok(l) => {
                    let evidence = Evidence::Line {
                        slopes: l.slopes,
                        shifts: l.shifts,
                        direction: l.direction,
                        image,
                        lifted: l.lifted,
                        witness: Some(l.witness),
                    };
                    (l.factors, evidence)
                }
                Err(m) => {
                    let evidence = Evidence::Multivariate {
                        slopes: m.slopes,
                        shifts: m.shifts,
                        image,
                        lifted: m.lifted,
                        witness: Some(m.witness),
                    };
                    (m.factors, evidence)
                }
            }
        }
    };
    let found = found
        .iter()
        .map(|g| expand(ctx, ring, &used, g))
        .collect::<Res<Vec<_>>>()?;
    Ok((found, evidence))
}

/// The bits of `g`'s set of modular factors at TypeScript's choice, highest index first (so that comparing them
/// compares the masks as numbers).
fn mask(ctx: &mut Ctx, ring: &MvRing<RationalField>, choice: &FactorChoice, g: &Mv<Rational>) -> Res<Vec<bool>> {
    let shifted = shift(ctx, ring, g, &choice.point)?;
    let cs = specialize(ctx, ring, &shifted)?;
    let r = PolyRing::new(PrimeField::new(ctx, choice.prime)?, "z")?;
    let residues = cs.iter().map(|c| r.base.reduce(ctx, c)).collect::<Res<Vec<u64>>>()?;
    let image = r.make(ctx, residues)?;
    demand(
        image.coefficients().len() == cs.len(),
        Code::VerificationFailed,
        "factor image keeps its degree",
    )?;
    let image = monic(ctx, &r, &image)?;
    let mut bits = vec![false; choice.modular.len()];
    let mut product = r.one();
    for (i, m) in choice.modular.iter().enumerate() {
        if divide(ctx, &r, &image, m)?.remainder.is_zero() {
            bits[i] = true;
            product = r.mul(ctx, &product, m)?;
        }
    }
    demand(
        product == image,
        Code::VerificationFailed,
        "factor image is a product of modular factors",
    )?;
    bits.reverse();
    Ok(bits)
}

/// Orders the irreducible factors of `input` as TypeScript's factorizer returns them (its tree's leaves, left
/// first): at each node the factor with the smallest mask at that node's choice, then the quotient's factors.
pub fn typescript_order(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    input: &Mv<Rational>,
    mut factors: Vec<Mv<Rational>>,
) -> Res<Vec<Mv<Rational>>> {
    let mut current = input.clone();
    let mut leaves = Vec::with_capacity(factors.len());
    while factors.len() > 1 {
        ctx.tick(1)?;
        let choice = choose(ctx, ring, &current)?;
        let mut best: Option<(usize, Vec<bool>)> = None;
        for (k, g) in factors.iter().enumerate() {
            let bits = mask(ctx, ring, &choice, g)?;
            if best.as_ref().is_none_or(|(_, b)| bits < *b) {
                best = Some((k, bits));
            }
        }
        let Some((k, _)) = best else {
            return fail(Code::VerificationFailed, "factor masks");
        };
        let left = factors.remove(k);
        current = ring.exact_divide(ctx, &current, &left)?;
        leaves.push(left);
    }
    demand(
        factors.len() == 1 && factors[0] == current,
        Code::VerificationFailed,
        "factors reconstruct the input",
    )?;
    leaves.push(current);
    Ok(leaves)
}

/// TypeScript's order of the known irreducible factors of an integral primitive univariate polynomial (each integral and
/// primitive with a positive leading coefficient): the leaves `factor_rational_evidence` returns for them.
pub fn rational_leaf_order(ctx: &mut Ctx, input: &[BigInt], factors: &[Vec<BigInt>]) -> Res<Vec<Vec<BigInt>>> {
    let one = MvRing::new(RationalField, 1);
    let p = to_mv(ctx, &one, input)?;
    let found = factors.iter().map(|f| to_mv(ctx, &one, f)).collect::<Res<Vec<_>>>()?;
    let leaves = typescript_order(ctx, &one, &p, found)?;
    leaves.iter().map(|leaf| specialize(ctx, &one, leaf)).collect()
}

/// The irreducible factors of an integral primitive polynomial of positive outer degree, square-free in x_0, in
/// TypeScript's order, each integral and primitive with a positive leading term (the leaves of TypeScript's
/// `factorMultivariatePolynomial`).
pub fn factor_multivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    input: &Mv<Rational>,
) -> Res<Vec<Mv<Rational>>> {
    Ok(factor_certified_multivariate(ctx, ring, input)?.factors)
}

/// [`factor_multivariate`] with the evidence that the factors are irreducible.
pub fn factor_certified_multivariate(
    ctx: &mut Ctx,
    ring: &MvRing<RationalField>,
    input: &Mv<Rational>,
) -> Res<Factored> {
    ctx.producer("factor_certified_multivariate")?;
    let (factors, evidence) = irreducible_factors(ctx, ring, input)?;
    let factors = typescript_order(ctx, ring, input, factors)?;
    Ok(Factored { factors, evidence })
}

/// The number of variables `irreducible_factors` keeps for a polynomial of `arity` variables: x_0 and the inner
/// variables that occur. Multivariate lifts live in that ring; bivariate and line lifts in a ring of two.
pub fn compressed_arity(ctx: &mut Ctx, arity: usize, p: &Mv<Rational>) -> Res<usize> {
    let degrees = partial_degrees(ctx, arity, p)?;
    Ok((0..arity).filter(|&i| i == 0 || degrees[i] > 0).count())
}

/// Fails unless every lift has `arity` variables (9A G2a: a lift of another ring never reaches the arithmetic).
fn lift_arity(lifted: &[Mv<Rational>], arity: usize, what: &str) -> Res<()> {
    let fits = lifted.iter().all(|l| l.terms().iter().all(|t| t.powers.len() == arity));
    demand(fits, Code::VerificationFailed, what)
}

/// Checks a factorization without searching: the input is integral and primitive, the factors are integral,
/// primitive, of positive outer degree and multiply to it, and the evidence proves that the input has exactly as
/// many irreducible factors as are claimed, so each is irreducible. The lifts must live in the ring the producer
/// keeps them in (two variables for bivariate and line evidence, the compressed ring for multivariate evidence).
pub fn verify_factored(ctx: &mut Ctx, ring: &MvRing<RationalField>, input: &Mv<Rational>, claim: &Factored) -> Res<()> {
    let bad = |reason: &str| fail::<()>(Code::VerificationFailed, reason);
    let degree = ring.outer_degree(input)?;
    demand(
        degree >= 1 && integral(ctx, ring, input)?.1 == *input,
        Code::VerificationFailed,
        "integral input",
    )?;
    demand(
        crate::multivariate::mv_content(ctx, ring, input)?.0 == ring.lower()?.one(),
        Code::VerificationFailed,
        "primitive input",
    )?;
    let mut product = ring.one();
    for f in &claim.factors {
        demand(
            ring.outer_degree(f)? >= 1 && integral(ctx, ring, f)?.1 == *f,
            Code::VerificationFailed,
            "factor form",
        )?;
        product = ring.mul(ctx, &product, f)?;
    }
    demand(product == *input, Code::VerificationFailed, "factors' product")?;
    let count = claim.factors.len();
    let (_, small, p) = compress(ctx, ring, input)?;
    match &claim.evidence {
        Evidence::Linear => demand(degree == 1 && count == 1, Code::VerificationFailed, "linear factor"),
        Evidence::Univariate(certified) => {
            demand(small.arity == 1, Code::VerificationFailed, "univariate evidence")?;
            let cs = specialize(ctx, &small, &p)?;
            crate::univariate::verify_certified(ctx, &cs, certified)?;
            demand(
                certified.factors.len() == count,
                Code::VerificationFailed,
                "univariate factor count",
            )
        }
        Evidence::Bivariate {
            point,
            image,
            lifted,
            witness,
        } => {
            demand(small.arity == 2, Code::VerificationFailed, "bivariate evidence")?;
            lift_arity(lifted, 2, "bivariate lift arity")?;
            let shifted = shift(ctx, &small, &p, point)?;
            let raw = specialize(ctx, &small, &shifted)?;
            let cs = primitive_integer(ctx, &raw)?;
            if cs.len() as i64 != degree + 1 {
                return bad("(N) degree");
            }
            crate::univariate::verify_certified(ctx, &cs, image)?;
            let seeds = seeds(ctx, image)?;
            crate::lecerf::verify_bivariate(ctx, &small, &shifted, &seeds, lifted, count, Some(witness))
        }
        Evidence::Line {
            slopes,
            shifts,
            direction,
            image,
            lifted,
            witness,
        } => {
            demand(small.arity >= 3, Code::VerificationFailed, "line evidence")?;
            lift_arity(lifted, 2, "line lift arity")?;
            let g = crate::lecerf::substitute(ctx, &small, &p, slopes, shifts)?;
            let at_zero = crate::lecerf::at_origin(ctx, &small, &g)?;
            let cs = crate::line::integral_image(ctx, &at_zero)?;
            crate::univariate::verify_certified(ctx, &cs, image)?;
            let seeds = seeds(ctx, image)?;
            let w = witness.as_ref();
            crate::line::verify_line(ctx, &small, &p, slopes, shifts, direction, &seeds, lifted, count, w)
        }
        Evidence::Multivariate {
            slopes,
            shifts,
            image,
            lifted,
            witness,
        } => {
            demand(small.arity >= 3, Code::VerificationFailed, "multivariate evidence")?;
            lift_arity(lifted, small.arity, "multivariate lift arity")?;
            let (_, g) = crate::lecerf::transformed(ctx, &small, &p, slopes, shifts)?;
            let at_zero = crate::lecerf::at_origin(ctx, &small, &g)?;
            let one = MvRing::new(RationalField, 1);
            let terms = at_zero
                .coefficients()
                .iter()
                .enumerate()
                .map(|(k, c)| Term {
                    powers: vec![k as u64],
                    coefficient: c.clone(),
                })
                .collect();
            let at_zero = one.make(ctx, terms)?;
            let (_, w) = integral(ctx, &one, &at_zero)?;
            let cs = specialize(ctx, &one, &w)?;
            crate::univariate::verify_certified(ctx, &cs, image)?;
            let seeds = seeds(ctx, image)?;
            let w = witness.as_ref();
            crate::lecerf::verify_multivariate(ctx, &small, &p, slopes, shifts, &seeds, lifted, count, w)
        }
    }
}

/// The complete factorization of a nonzero polynomial over Q in TypeScript's order (`factorRationalPolynomial`, PORT3
/// G2a): the square-free components by increasing multiplicity, and within each the leaves of TypeScript's integer
/// factor tree, left first, made monic. The leaves are found by the certified univariate factorization and ordered by
/// [`typescript_order`] in one variable, whose choice is then TypeScript's `selectFinite`: for a primitive input, a
/// prime that keeps the degree also keeps the leading coefficient a unit. PORT1's [`crate::factor::factor_rational`]
/// gives the same factors in another order and stays unchanged.
pub fn factor_rational_ordered(
    ctx: &mut Ctx,
    ring: &PolyRing<RationalField>,
    input: &Poly<Rational>,
) -> Res<Option<crate::factor::Factorization>> {
    Ok(factor_rational_evidence(ctx, ring, input)?.map(|e| e.factorization))
}

/// One square-free part of a rational factorization: its integral coefficients, multiplicity and certified factors
/// (PORT3 G5a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalPart {
    /// The part's primitive integral coefficients.
    pub integral: Vec<BigInt>,
    /// Its multiplicity.
    pub multiplicity: u64,
    /// Its irreducible factors with their certificate.
    pub certified: Certified,
}

/// [`factor_rational_ordered`]'s factorization with its evidence: each square-free part's certificate. The factors
/// are the parts' leaves made monic, in TypeScript's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RationalFactorEvidence {
    /// The factorization.
    pub factorization: crate::factor::Factorization,
    /// The parts, in order.
    pub parts: Vec<RationalPart>,
}

/// The ordered factorization with its evidence; `None` for zero.
pub fn factor_rational_evidence(
    ctx: &mut Ctx,
    ring: &PolyRing<RationalField>,
    input: &Poly<Rational>,
) -> Res<Option<RationalFactorEvidence>> {
    ctx.producer("factor_rational_evidence")?;
    if input.is_zero() {
        return Ok(None);
    }
    let decomposition = crate::square_free::square_free_rational(ctx, ring, input)?;
    let one = MvRing::new(RationalField, 1);
    let (mut factors, mut parts) = (Vec::new(), Vec::new());
    for part in &decomposition.factors {
        let cs = crate::factor::integral(ctx, &part.factor)?;
        let p = to_mv(ctx, &one, &cs)?;
        let certified = factor_certified(ctx, &cs)?;
        let found = certified
            .factors
            .iter()
            .map(|f| to_mv(ctx, &one, f))
            .collect::<Res<Vec<_>>>()?;
        for leaf in typescript_order(ctx, &one, &p, found)? {
            let values = specialize(ctx, &one, &leaf)?;
            let g = ring.make(ctx, values.into_iter().map(Rational::integer).collect())?;
            factors.push((crate::poly::monic(ctx, ring, &g)?, part.multiplicity));
        }
        parts.push(RationalPart {
            integral: cs,
            multiplicity: part.multiplicity,
            certified,
        });
    }
    Ok(Some(RationalFactorEvidence {
        factorization: crate::factor::Factorization {
            unit: decomposition.scalar,
            factors,
        },
        parts,
    }))
}

/// Checks an ordered rational factorization without factoring: each part's certificate, each factor among its
/// part's leaves (made monic) with the part's multiplicity, the factors distinct, and the unit times their powers is
/// the input. By unique factorization that is the factorization; the order is the evidence's.
pub fn verify_rational_factorization(
    ctx: &mut Ctx,
    ring: &PolyRing<RationalField>,
    input: &Poly<Rational>,
    e: &RationalFactorEvidence,
) -> Res<()> {
    let f = &e.factorization;
    demand(
        !input.is_zero() && ring.leading(input)? == f.unit,
        Code::VerificationFailed,
        "rational factorization unit",
    )?;
    let mut next = 0usize;
    for part in &e.parts {
        let degree = part.integral.len().saturating_sub(1);
        if degree >= 1 {
            crate::univariate::verify_certified(ctx, &part.integral, &part.certified)?;
        }
        let mut leaves = Vec::with_capacity(part.certified.factors.len());
        for leaf in &part.certified.factors {
            let g = ring.make(ctx, leaf.iter().cloned().map(Rational::integer).collect())?;
            leaves.push(monic(ctx, ring, &g)?);
        }
        let count = part.certified.factors.len();
        demand(
            next + count <= f.factors.len(),
            Code::VerificationFailed,
            "rational factor coverage",
        )?;
        for (g, m) in &f.factors[next..next + count] {
            demand(
                *m == part.multiplicity && leaves.contains(g),
                Code::VerificationFailed,
                "rational factor correspondence",
            )?;
        }
        next += count;
    }
    demand(
        next == f.factors.len(),
        Code::VerificationFailed,
        "extra rational factors",
    )?;
    let mut product = ring.make(ctx, vec![f.unit.clone()])?;
    for (i, (g, m)) in f.factors.iter().enumerate() {
        demand(
            *m > 0 && g.degree() > 0 && ring.leading(g)? == Rational::one(),
            Code::VerificationFailed,
            "rational monic factor",
        )?;
        demand(
            f.factors[..i].iter().all(|(other, _)| other != g),
            Code::VerificationFailed,
            "duplicate rational factor",
        )?;
        for _ in 0..*m {
            product = ring.mul(ctx, &product, g)?;
        }
    }
    demand(
        product == *input,
        Code::VerificationFailed,
        "rational complete reconstruction",
    )
}

#[cfg(test)]
mod tests;
