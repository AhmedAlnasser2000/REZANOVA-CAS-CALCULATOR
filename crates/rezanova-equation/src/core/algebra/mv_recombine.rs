// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! What Wang's EEZ and Lee's hybrid share (W2c, `docs/architecture/equation/w2-spec.md` §6.2.2–§6.2.3): the prime
//! and the modulus for lifting, the lift of a set of images with known leading coefficients and its proof, and the
//! exhaustive fallback when the images and the true factors do not correspond.
//!
//! **The fallback** (Wang–Rothschild's imposed leading coefficient, decision 26): subsets S of the image factors by
//! increasing size; for each, the two-factor split F = G_S·G_T is lifted with lc_{xₙ}(F) imposed on both
//! (F times lc, images scaled to that leading coefficient). A true factor whose image is ∏_S lifts, by Hensel's
//! uniqueness; anything else fails the exact division. The first subset found for a factor is minimal, so the factor
//! is irreducible (a proper factor's image would be a smaller subset, found first), and what is left when no subset
//! of at most half the images works is irreducible.

use rezanova_bigint::BigInt;

use crate::core::algebra::factor_multivariate::prove;
use crate::core::algebra::finite_field::{fp_from_big, fp_is_square_free};
use crate::core::algebra::hensel::lift_exponent;
use crate::core::algebra::integer::iadd;
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::multivariate::{divide_or_none, divisor_bound, eval_point, to_uni};
use crate::core::algebra::mv_hensel::{Modulus, lift};
use crate::core::algebra::recursive::{RPoly, canonical, lc, multiply, primitive};
use crate::core::execution::{Code, Ctx, EqError, Res};

/// The first word prime p with p ∤ lc(u) and u square-free modulo p at full degree, for the univariate image u.
pub fn choose_prime(ctx: &mut Ctx, u: &[BigInt]) -> Res<u64> {
    let lead = u.last().cloned().unwrap_or(BigInt::ZERO);
    let mut idx = 0;
    loop {
        let Some(p) = word_prime(ctx, idx)? else {
            return Err(EqError {
                code: Code::VerificationFailed,
                reason: "multivariate lifting: the word primes ran out",
            });
        };
        idx += 1;
        if lead.rem_euclid_u64(p) == Some(0) {
            continue;
        }
        let up = fp_from_big(ctx, u, p)?;
        if up.len() == u.len() && fp_is_square_free(ctx, &up, p)? {
            return Ok(p);
        }
    }
}

/// The leading coefficient of `a` in xₙ as a level-n polynomial free of xₙ.
pub fn lc_n(a: &RPoly) -> RPoly {
    RPoly::List(vec![lc(a)])
}

/// The point where every variable of `vars` is 0.
pub fn zeros(vars: &[usize]) -> Vec<(usize, BigInt)> {
    vars.iter().map(|v| (*v, BigInt::ZERO)).collect()
}

/// Lifts `images` (factors of `f` with `lift_vars` at 0) with the leading coefficients `lcs`, modulo p^k above twice
/// the divisor bound of `bound_of`, and proves the result by exact division of `f`. `None` when the lifting or the
/// proof fails.
#[allow(clippy::too_many_arguments)]
pub fn lift_and_prove(
    ctx: &mut Ctx,
    f: &RPoly,
    n: usize,
    images: &[RPoly],
    lcs: &[RPoly],
    base_vars: &[usize],
    lift_vars: &[usize],
    bound_of: &RPoly,
    p: u64,
    prove_against: &RPoly,
) -> Res<Option<Vec<RPoly>>> {
    let all = zeros(&[base_vars, lift_vars].concat());
    let mut uni = Vec::with_capacity(images.len());
    for x in images {
        uni.push(eval_point(ctx, x, n, &all)?);
    }
    let bound = divisor_bound(ctx, bound_of, n)?;
    let twice = iadd(ctx, &bound, &bound)?;
    let k = lift_exponent(ctx, p, &twice)?;
    let md = Modulus::new(ctx, p, k, &uni, n)?;
    let Some(lifted) = lift(ctx, &md, f, images, lcs, base_vars, lift_vars)? else {
        return Ok(None);
    };
    prove(ctx, prove_against, &lifted, n)
}

/// The fallback: the irreducible factors of `g` from its `images` (factors of g with `lift_vars` at 0, possibly more
/// than the true factors), by subsets with the leading coefficient imposed. `None` when more than `limit` subsets
/// would be tried.
#[allow(clippy::too_many_arguments)]
pub fn subsets(
    ctx: &mut Ctx,
    g: &RPoly,
    n: usize,
    images: &[RPoly],
    base_vars: &[usize],
    lift_vars: &[usize],
    p: u64,
    limit: usize,
) -> Res<Option<Vec<RPoly>>> {
    let at0 = zeros(lift_vars);
    let mut rest = g.clone();
    let mut imgs: Vec<RPoly> = images.to_vec();
    let mut found: Vec<RPoly> = Vec::new();
    let mut tried = 0usize;
    let mut size = 1usize;
    'outer: while 2 * size <= imgs.len() {
        let mut combo: Vec<usize> = (0..size).collect();
        loop {
            ctx.tick(1)?;
            tried += 1;
            if tried > limit {
                return Ok(None);
            }
            if let Some(factor) = try_split(ctx, &rest, n, &imgs, &combo, base_vars, lift_vars, &at0, p)? {
                let q = divide_or_none(ctx, &rest, &factor, n)?.expect("a proven factor divides");
                rest = canonical(ctx, &q, n)?;
                found.push(factor);
                let mut keep = Vec::with_capacity(imgs.len() - size);
                for (i, x) in imgs.into_iter().enumerate() {
                    if !combo.contains(&i) {
                        keep.push(x);
                    }
                }
                imgs = keep;
                continue 'outer;
            }
            // The next combination of `size` indices in lexicographic order.
            let len = imgs.len();
            let mut i = size;
            while i > 0 && combo[i - 1] == len - size + i - 1 {
                i -= 1;
            }
            if i == 0 {
                break;
            }
            combo[i - 1] += 1;
            for j in i..size {
                combo[j] = combo[j - 1] + 1;
            }
        }
        size += 1;
    }
    found.push(rest);
    Ok(Some(found))
}

/// The factor of `g` whose image is the product of `imgs[combo]`, or `None`.
#[allow(clippy::too_many_arguments)]
fn try_split(
    ctx: &mut Ctx,
    g: &RPoly,
    n: usize,
    imgs: &[RPoly],
    combo: &[usize],
    base_vars: &[usize],
    lift_vars: &[usize],
    at0: &[(usize, BigInt)],
    p: u64,
) -> Res<Option<RPoly>> {
    let one = crate::core::algebra::multivariate::one(n);
    let (mut s, mut t) = (one.clone(), one);
    for (i, x) in imgs.iter().enumerate() {
        if combo.contains(&i) {
            s = multiply(ctx, &s, x, n)?;
        } else {
            t = multiply(ctx, &t, x, n)?;
        }
    }
    let l = lc_n(g);
    let l0 = eval_point(ctx, &l, n, at0)?;
    let mut scaled = Vec::with_capacity(2);
    for x in [&s, &t] {
        let Some(lambda) = divide_or_none(ctx, &l0, &lc_n(x), n)? else {
            return Ok(None);
        };
        scaled.push(multiply(ctx, x, &lambda, n)?);
    }
    let gl = multiply(ctx, g, &l, n)?;
    let gl0 = eval_point(ctx, &gl, n, at0)?;
    let prod = multiply(ctx, &scaled[0], &scaled[1], n)?;
    if prod != gl0 {
        return Ok(None);
    }
    let lcs = vec![l.clone(), l];
    let Some(lifted) = lift_and_prove(ctx, &gl, n, &scaled, &lcs, base_vars, lift_vars, &gl, p, g)? else {
        return Ok(None);
    };
    // `prove` divided g by the primitive parts: the first is the factor of this subset.
    let f = primitive(ctx, &lifted[0], n)?;
    Ok(Some(canonical(ctx, &f, n)?))
}

/// The univariate image of `f` (all of `vars` at 0) as integers in xₙ.
pub fn univariate_image(ctx: &mut Ctx, f: &RPoly, n: usize, vars: &[usize]) -> Res<Vec<BigInt>> {
    let at = zeros(vars);
    let u = eval_point(ctx, f, n, &at)?;
    Ok(to_uni(&u, n, n))
}
