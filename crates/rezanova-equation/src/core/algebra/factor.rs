//! Complete factorization over ℚ (port of `algebra/factor.ts`): square-free parts (`square_free.rs`), then
//! Cantor–Zassenhaus modulo a chosen word prime, Hensel lifting and
//! Zassenhaus recombination. Every result is reconstructed exactly before return. (TypeScript also keeps a
//! per-context cache of factorizations; it never hits within one spike run and is left to W0C.)

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::finite_field::{
    fp_distinct_degree, fp_factor_square_free, fp_from_big, fp_is_square_free, fp_monic,
};
use crate::core::algebra::hensel::{hensel_lift, lift_modulus};
use crate::core::algebra::integer::{iadd, imul, ipow, irem, isqrt};
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{
    exact_quotient, integer_content, primitive_part, rational_to_primitive,
};
use crate::core::algebra::rational::{Rational, r_multiply, rational};
use crate::core::algebra::square_free::square_free;
use crate::core::execution::{Code, Ctx, Res, demand};

/// Suitable primes compared when choosing the one with the fewest modular factors (affects only speed).
const PRIME_CHOICE_SAMPLES: usize = 3;

/// Mignotte-type bound: every factor g of f satisfies `|coeff(g)| ≤ 2^deg(f) · ‖f‖₂`.
fn factor_coefficient_bound(ctx: &mut Ctx, f: &[BigInt]) -> Res<BigInt> {
    let mut norm2 = BigInt::ZERO;
    for c in f {
        let sq = imul(ctx, c, c)?;
        norm2 = iadd(ctx, &norm2, &sq)?;
    }
    let p2 = ipow(ctx, &BigInt::from(2), (f.len() - 1) as u64)?;
    let root = &isqrt(ctx, &norm2)? + &BigInt::ONE;
    imul(ctx, &p2, &root)
}

fn symmetric_rep(ctx: &mut Ctx, c: &BigInt, m: &BigInt) -> Res<BigInt> {
    let r = irem(ctx, c, m)?;
    let r = if r.is_negative() { &r + m } else { r };
    Ok(if &r.shl(1) > m { &r - m } else { r })
}

/// Factors a primitive, square-free `f ∈ ℤ[x]` of degree ≥ 1 into irreducibles.
pub fn factor_square_free_z(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<Vec<BigInt>>> {
    #[cfg(feature = "profile")]
    let start = {
        crate::core::profile::factor_begin(poly::degree(f) as usize);
        ctx.usage().0
    };
    let out = factor_square_free_z_inner(ctx, f);
    #[cfg(feature = "profile")]
    crate::core::profile::factor_end(ctx.usage().0 - start, out.is_ok());
    out
}

fn factor_square_free_z_inner(ctx: &mut Ctx, f: &[BigInt]) -> Res<Vec<Vec<BigInt>>> {
    let n = poly::degree(f);
    demand(n >= 1, Code::InvalidInput, "factor needs degree at least one")?;
    if n == 1 {
        return Ok(vec![f.to_vec()]);
    }
    let lc = f[n as usize].clone();
    // A good prime: p ∤ lc, f square-free mod p, fewest modular factors.
    let mut best: Option<(u64, usize)> = None;
    let mut seen = 0;
    let mut index = 0;
    while seen < PRIME_CHOICE_SAMPLES {
        let Some(p) = word_prime(ctx, index)? else { break };
        index += 1;
        if irem(ctx, &lc, &BigInt::from(p))?.is_zero() {
            continue;
        }
        let raw = fp_from_big(ctx, f, p)?;
        let fp = fp_monic(ctx, &raw, p)?;
        if fp.len() as isize - 1 != n || !fp_is_square_free(ctx, &fp, p)? {
            continue;
        }
        let count: usize = fp_distinct_degree(ctx, &fp, p)?
            .iter()
            .map(|(poly, d)| (poly.len() - 1) / d)
            .sum();
        seen += 1;
        if best.is_none_or(|(_, c)| count < c) {
            best = Some((p, count));
        }
        if count == 1 {
            break;
        }
    }
    let (p, count) = best.ok_or(crate::core::execution::EqError {
        code: Code::VerificationFailed,
        reason: "no suitable prime",
    })?;
    #[cfg(feature = "profile")]
    crate::core::profile::factor_modular(count);
    if count == 1 {
        return Ok(vec![f.to_vec()]);
    }
    let raw = fp_from_big(ctx, f, p)?;
    let fp = fp_monic(ctx, &raw, p)?;
    let modular = fp_factor_square_free(ctx, &fp, p)?;
    let bound_f = factor_coefficient_bound(ctx, f)?;
    let two_lc = imul(ctx, &BigInt::from(2), &lc.abs())?;
    let bound = imul(ctx, &two_lc, &bound_f)?;
    let big_m = lift_modulus(ctx, p, &bound)?;
    let lifted = hensel_lift(ctx, f, &modular, p, &big_m)?;
    recombine(ctx, f, lifted, &big_m)
}

/// Zassenhaus recombination over subsets of increasing size, with lc adjustment and trial division.
fn recombine(ctx: &mut Ctx, f: &[BigInt], lifted: Vec<Vec<BigInt>>, m: &BigInt) -> Res<Vec<Vec<BigInt>>> {
    let mut found = Vec::new();
    let mut rest = f.to_vec();
    let mut pool = lifted;
    let mut size = 1;
    while 2 * size <= pool.len() {
        let mut progressed = false;
        let mut idx: Vec<usize> = (0..size).collect();
        'subsets: loop {
            ctx.tick(1)?;
            #[cfg(feature = "profile")]
            crate::core::profile::factor_subset();
            let lc_rest = poly::leading(&rest)?;
            let mut candidate = vec![lc_rest.clone()];
            for &i in &idx {
                candidate = multiply_mod_m(ctx, &candidate, &pool[i], m)?;
            }
            let mut sym = Vec::with_capacity(candidate.len());
            for c in &candidate {
                sym.push(symmetric_rep(ctx, c, m)?);
            }
            let g = poly::make::<ZZ>(ctx, sym)?;
            // Cheap filter: the adjusted constant term must divide lc·rest(0).
            let g0 = g.first().cloned().unwrap_or(BigInt::ZERO);
            let rest0 = rest.first().cloned().unwrap_or(BigInt::ZERO);
            let r0 = imul(ctx, &lc_rest, &rest0)?;
            let skip = if g0.is_zero() {
                !r0.is_zero()
            } else {
                !irem(ctx, &r0, &g0)?.is_zero()
            };
            if !skip {
                let pp = primitive_part(ctx, &g)?;
                match exact_quotient::<ZZ>(ctx, &rest, &pp) {
                    Ok(quotient) => {
                        found.push(pp);
                        rest = quotient;
                        pool = pool
                            .into_iter()
                            .enumerate()
                            .filter(|(i, _)| !idx.contains(i))
                            .map(|(_, x)| x)
                            .collect();
                        progressed = true;
                        break 'subsets;
                    }
                    Err(e) if e.code == Code::NonexactDivision => {}
                    Err(e) => return Err(e),
                }
            }
            // Next subset of {0..n} of this size, in lexicographic order.
            let n = pool.len();
            let mut i = size as isize - 1;
            while i >= 0 && idx[i as usize] == n - size + i as usize {
                i -= 1;
            }
            if i < 0 {
                break;
            }
            let i = i as usize;
            idx[i] += 1;
            for j in i + 1..size {
                idx[j] = idx[j - 1] + 1;
            }
        }
        if !progressed {
            size += 1;
        }
    }
    if poly::degree(&rest) > 0 {
        found.push(primitive_part(ctx, &rest)?);
    }
    Ok(found)
}

fn multiply_mod_m(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Vec<BigInt>> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for i in 0..a.len() {
        for j in 0..b.len() {
            let p = imul(ctx, &a[i], &b[j])?;
            out[i + j] = irem(ctx, &(&out[i + j] + &p), m)?;
        }
    }
    Ok(out)
}

/// A complete factorization: `a = unit · ∏ factorᵢ^mᵢ` with primitive irreducible `factorᵢ ∈ ℤ[x]` of positive
/// leading coefficient, sorted by multiplicity, then degree (stable).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factorization {
    /// The rational unit.
    pub unit: Rational,
    /// `(factor, multiplicity)`.
    pub factors: Vec<(Vec<BigInt>, u64)>,
}

/// The complete factorization over ℚ, reconstructed exactly before return.
pub fn factor_q(ctx: &mut Ctx, a: &[Rational]) -> Res<Factorization> {
    demand(!a.is_empty(), Code::InvalidInput, "factorization of zero")?;
    let sf = square_free(ctx, a)?;
    let mut unit = sf.unit.clone();
    let mut factors = Vec::new();
    for (factor, multiplicity) in &sf.factors {
        let (content, primitive) = rational_to_primitive(ctx, factor)?;
        for _ in 0..*multiplicity {
            unit = r_multiply(ctx, &unit, &content)?;
        }
        for g in factor_square_free_z(ctx, &primitive)? {
            factors.push((g, *multiplicity));
        }
    }
    factors.sort_by(|x, y| x.1.cmp(&y.1).then(poly::degree(&x.0).cmp(&poly::degree(&y.0))));
    let result = Factorization { unit, factors };
    verify_factorization(ctx, a, &result)?;
    Ok(result)
}

/// Factors a ℤ[x] polynomial; the unit carries the integer content and sign.
pub fn factor_z(ctx: &mut Ctx, a: &[BigInt]) -> Res<Factorization> {
    let mut q = Vec::with_capacity(a.len());
    for c in a {
        q.push(rational(ctx, c.clone(), BigInt::ONE)?);
    }
    let q = poly::make::<QQ>(ctx, q)?;
    factor_q(ctx, &q)
}

/// Checks the factorization by multiplying it back.
pub fn verify_factorization(ctx: &mut Ctx, a: &[Rational], r: &Factorization) -> Res<()> {
    let mut product = poly::make::<QQ>(ctx, vec![r.unit.clone()])?;
    for (factor, m) in &r.factors {
        let lead = poly::leading(factor)?;
        let content = integer_content(ctx, factor)?;
        demand(
            poly::degree(factor) > 0 && lead.is_positive() && content.is_one(),
            Code::VerificationFailed,
            "factor not primitive",
        )?;
        let mut fq = Vec::with_capacity(factor.len());
        for c in factor {
            fq.push(rational(ctx, c.clone(), BigInt::ONE)?);
        }
        let fq = poly::make::<QQ>(ctx, fq)?;
        let pw = poly::power::<QQ>(ctx, &fq, *m)?;
        product = poly::mul::<QQ>(ctx, &product, &pw)?;
    }
    demand(
        poly::equal::<QQ>(ctx, &product, a)?,
        Code::VerificationFailed,
        "factorization reconstruction",
    )
}
