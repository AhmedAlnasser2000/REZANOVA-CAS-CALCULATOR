// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Wang's EEZ from a univariate image (W2c, `docs/architecture/equation/w2-spec.md` §6.2.2; Wang, *Math. Comp.* 32
//! (1978) §§3–6).
//!
//! The main variable is the present variable whose leading coefficient has the fewest terms. Its leading coefficient
//! l = Ω·∏ Fᵢ^eᵢ is factored (by `factor_zx`). A point a, zero coordinates first, must keep every degree the lifting
//! needs, give a square-free image U₀ of content δ = 1, and satisfy Wang's condition (2), tested with integer gcds
//! only: every Fᵢ(a) has a prime divisor dividing no earlier Fⱼ(a) nor Ω (Javadi and Monagan's Algorithm 4). The
//! image's factors uⱼ then receive their true leading coefficients Cⱼ = (lc(uⱼ)/Dⱼ(a))·Dⱼ, with Dⱼ the Fᵢ
//! distributed in reverse order, one copy of Fᵢ(a) divided out per assignment (Wang's Lemma). The uⱼ are lifted with
//! the Cⱼ imposed (`mv_hensel`), modulo p^k above twice the Mahler bound of F, and every factor is divided exactly.
//! A point whose distribution or lifting fails is replaced (up to a fixed count); then the exhaustive fallback runs
//! (`mv_recombine::subsets`), and past its limit Lecerf 2007's Algorithm 1 (decision 26).

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_square_free_z;
use crate::core::algebra::factor_multivariate::factor_zx;
use crate::core::algebra::integer::{iabs, idivmod, iexact, igcd};
use crate::core::algebra::lecerf2007;
use crate::core::algebra::multivariate::{
    Point, coeff_var, constant_value, degree_in, eval_point, from_uni, one, points, present, reorder, shift_var,
    swap_order, term_count, to_uni,
};
use crate::core::algebra::mv_recombine::{choose_prime, lc_n, lift_and_prove, subsets};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{integer_content, primitive_part};
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebra::recursive::{RPoly, canonical, multiply, negate, scale};
use crate::core::execution::{Ctx, Res};

/// Points whose distribution or lifting is attempted before the fallback.
const POINT_ATTEMPTS: usize = 4;

/// Candidate points scanned.
const POINT_CANDIDATES: usize = 256;

/// Subsets tried by the fallback before Lecerf 2007.
pub const SUBSET_LIMIT: usize = 4096;

/// Wang's condition (2) with gcds only: divisors dᵢ | Fᵢ(a), pairwise coprime and coprime to Ω, each > 1
/// (Javadi and Monagan's Algorithm 4 with Ω first). `false` when some Fᵢ(a) has no such divisor.
fn distinct_divisors(ctx: &mut Ctx, omega: &BigInt, values: &[BigInt]) -> Res<bool> {
    let mut ds: Vec<BigInt> = vec![iabs(omega)];
    for v in values {
        let mut q = iabs(v);
        if q.is_zero() || q.is_one() {
            return Ok(false);
        }
        for d in &ds {
            let mut r = d.clone();
            loop {
                r = igcd(ctx, &r, &q)?;
                if r.is_one() {
                    break;
                }
                q = iexact(ctx, &q, &r)?;
            }
            if q.is_one() {
                return Ok(false);
            }
        }
        ds.push(q);
    }
    Ok(true)
}

/// Whether `a` keeps deg_{xₙ} and, stage by stage in `order`, every lifted variable's degree.
pub fn keeps_degrees(ctx: &mut Ctx, h: &RPoly, n: usize, order: &[usize], pt: &[(usize, BigInt)]) -> Res<bool> {
    let full = eval_point(ctx, h, n, pt)?;
    if degree_in(&full, n, n) != degree_in(h, n, n) {
        return Ok(false);
    }
    for (s, v) in order.iter().enumerate() {
        let later: Vec<(usize, BigInt)> = pt.iter().filter(|(j, _)| order[s + 1..].contains(j)).cloned().collect();
        let partial = eval_point(ctx, h, n, &later)?;
        if degree_in(&partial, n, *v) != degree_in(h, n, *v) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Terms of the leading coefficient, degree, and the reversed index.
type MainKey = (usize, isize, std::cmp::Reverse<usize>);

/// The main variable: the present variable whose leading coefficient has the fewest terms, then the smaller
/// degree, then the larger index (speed only).
pub fn main_variable(ctx: &mut Ctx, h: &RPoly, n: usize, pres: &[usize]) -> Res<usize> {
    let mut best: Option<(MainKey, usize)> = None;
    for &j in pres {
        let d = degree_in(h, n, j);
        let l = coeff_var(ctx, h, n, j, d.max(0) as usize)?;
        let key = (term_count(&l), d, std::cmp::Reverse(j));
        if best.as_ref().is_none_or(|(k, _)| key < *k) {
            best = Some((key, j));
        }
    }
    Ok(best.expect("variables").1)
}

/// The irreducible factors of `h` (canonical, square-free, primitive in each present variable, ≥ 2 present).
pub fn factor(ctx: &mut Ctx, h: &RPoly, n: usize, pres: &[usize]) -> Res<Vec<RPoly>> {
    let main = main_variable(ctx, h, n, pres)?;
    let order = swap_order(n, main);
    let g = reorder(ctx, h, n, &order, n)?;
    let g = canonical(ctx, &g, n)?;
    let factors = factor_main(ctx, &g, n)?;
    let mut out = Vec::with_capacity(factors.len());
    for f in factors {
        let b = reorder(ctx, &f, n, &order, n)?;
        out.push(canonical(ctx, &b, n)?);
    }
    Ok(out)
}

/// `factor` with the main variable xₙ.
fn factor_main(ctx: &mut Ctx, g: &RPoly, n: usize) -> Res<Vec<RPoly>> {
    let mut lift_vars: Vec<usize> = present(g, n).into_iter().filter(|&j| j != n).collect();
    lift_vars.sort_by_key(|&j| (std::cmp::Reverse(degree_in(g, n, j)), j));
    let l = lc_n(g);
    let lf = factor_zx(ctx, &l, n)?;
    let omega = lf.unit.clone();
    let mut fallback: Option<(Point, Vec<RPoly>)> = None;
    let mut attempts = 0;
    for pt in points(&lift_vars, POINT_CANDIDATES) {
        ctx.tick(1)?;
        if !keeps_degrees(ctx, g, n, &lift_vars, &pt)? {
            continue;
        }
        let img = eval_point(ctx, g, n, &pt)?;
        let u0 = to_uni(&img, n, n);
        let du = poly::derivative::<ZZ>(ctx, &u0)?;
        if poly::degree(&gcd_z(ctx, &u0, &du)?) != 0 {
            continue;
        }
        let delta = integer_content(ctx, &u0)?;
        let pp = primitive_part(ctx, &u0)?;
        let us = factor_square_free_z(ctx, &pp)?;
        if us.len() == 1 {
            return Ok(vec![g.clone()]);
        }
        let mut images = Vec::with_capacity(us.len());
        for u in &us {
            images.push(from_uni(ctx, u, n, n)?);
        }
        if fallback.is_none() {
            fallback = Some((pt.clone(), images.clone()));
        }
        if !delta.is_one() {
            continue;
        }
        let mut values = Vec::with_capacity(lf.factors.len());
        for (fi, _) in &lf.factors {
            let v = eval_point(ctx, fi, n, &pt)?;
            values.push(constant_value(&v, n));
        }
        if !distinct_divisors(ctx, &omega, &values)? {
            continue;
        }
        attempts += 1;
        if let Some(found) = attempt(ctx, g, n, &lift_vars, &pt, &lf.factors, &values, &us, &u0)? {
            return Ok(found);
        }
        if attempts >= POINT_ATTEMPTS {
            break;
        }
    }
    let Some((pt, images)) = fallback else {
        // No point keeps the degrees within the candidates scanned: Lecerf 2007 needs no point of this kind.
        return lecerf2007::factor(ctx, g, n);
    };
    let shifted = shift_all(ctx, g, n, &pt)?;
    let u0 = to_uni(&eval_point(ctx, g, n, &pt)?, n, n);
    let p = choose_prime(ctx, &u0)?;
    match subsets(ctx, &shifted, n, &images, &[], &lift_vars, p, SUBSET_LIMIT)? {
        Some(found) => unshift(ctx, &found, n, &pt),
        None => lecerf2007::factor(ctx, g, n),
    }
}

/// g with every xⱼ of `pt` replaced by xⱼ + aⱼ, so that the point becomes 0.
pub fn shift_all(ctx: &mut Ctx, g: &RPoly, n: usize, pt: &[(usize, BigInt)]) -> Res<RPoly> {
    let mut out = g.clone();
    for (j, a) in pt {
        out = shift_var(ctx, &out, n, *j, a)?;
    }
    Ok(out)
}

/// The factors of the shifted polynomial moved back to the original point, canonical.
pub fn unshift(ctx: &mut Ctx, fs: &[RPoly], n: usize, pt: &[(usize, BigInt)]) -> Res<Vec<RPoly>> {
    let mut out = Vec::with_capacity(fs.len());
    for f in fs {
        let mut b = f.clone();
        for (j, a) in pt {
            b = shift_var(ctx, &b, n, *j, &-a.clone())?;
        }
        out.push(canonical(ctx, &b, n)?);
    }
    Ok(out)
}

/// Wang's distribution at `pt`, then the lifting; `None` when either fails.
#[allow(clippy::too_many_arguments)]
fn attempt(
    ctx: &mut Ctx,
    g: &RPoly,
    n: usize,
    lift_vars: &[usize],
    pt: &[(usize, BigInt)],
    lfactors: &[(RPoly, u64)],
    values: &[BigInt],
    us: &[Vec<BigInt>],
    u0: &[BigInt],
) -> Res<Option<Vec<RPoly>>> {
    // Distribute the Fᵢ in reverse order, one copy of Fᵢ(a) divided out of lc(uⱼ) per assignment.
    let r = us.len();
    let mut rem: Vec<BigInt> = us.iter().map(|u| u[u.len() - 1].clone()).collect();
    let mut d: Vec<RPoly> = vec![one(n); r];
    for (i, (fi, e)) in lfactors.iter().enumerate().rev() {
        let vi = &values[i];
        let mut count = 0u64;
        for j in 0..r {
            while !iabs(vi).is_one() {
                let (q, r) = idivmod(ctx, &rem[j], vi)?;
                if !r.is_zero() {
                    break;
                }
                rem[j] = q;
                d[j] = multiply(ctx, &d[j], fi, n)?;
                count += 1;
            }
        }
        if count != *e {
            return Ok(None);
        }
    }
    // Cⱼ = remⱼ·Dⱼ, and the images with the matching sign.
    let mut images = Vec::with_capacity(r);
    let mut lcs = Vec::with_capacity(r);
    for j in 0..r {
        images.push(from_uni(ctx, &us[j], n, n)?);
        lcs.push(scale(ctx, &d[j], &rem[j], n)?);
    }
    // The sign of ∏ lc(uⱼ) against lc(U₀) (δ = 1, so they agree up to sign).
    let negatives = us.iter().filter(|u| u[u.len() - 1].is_negative()).count();
    if (negatives % 2 == 1) != u0[u0.len() - 1].is_negative() {
        images[0] = negate(ctx, &images[0], n)?;
        lcs[0] = negate(ctx, &lcs[0], n)?;
    }
    let mut lprod = one(n);
    for c in &lcs {
        lprod = multiply(ctx, &lprod, c, n)?;
    }
    if lprod != lc_n(g) {
        return Ok(None);
    }
    let shifted = shift_all(ctx, g, n, pt)?;
    let mut lcs_s = Vec::with_capacity(r);
    for c in &lcs {
        lcs_s.push(shift_all(ctx, c, n, pt)?);
    }
    let p = choose_prime(ctx, u0)?;
    match lift_and_prove(ctx, &shifted, n, &images, &lcs_s, &[], lift_vars, &shifted, p, &shifted)? {
        Some(found) => Ok(Some(unshift(ctx, &found, n, pt)?)),
        None => Ok(None),
    }
}
