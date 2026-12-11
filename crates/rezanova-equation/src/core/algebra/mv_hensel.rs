// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Multivariate Hensel lifting with known leading coefficients, modulo p^k (W2c, `docs/architecture/equation/
//! w2-spec.md` §6.2.2 step 5 and §6.2.3 step 3): Geddes, Czapor and Labahn's Algorithm 6.4 with its recursive
//! Diophantine solver (their Algorithm 6.2), as Lee 2013 uses them (his Algorithms 6.7 and 6.8).
//!
//! Every evaluation point has been shifted to 0 by the caller, so "modulo xⱼ − aⱼ" is "modulo xⱼ". The main variable
//! is xₙ. One variable at a time, the known leading coefficients are imposed, and the error's coefficient of v^m
//! (m = 1 … deg_v F) is removed by the corrections σᵢ with Σ σᵢ·∏_{j≠i} Uⱼ ≡ c, deg_{xₙ} σᵢ < deg_{xₙ} Uᵢ. The result
//! is returned only when the lifted product equals F modulo p^k; the caller proves every factor by exact division
//! over ℤ, so a wrong leading coefficient or an extraneous image factor can only make the lifting fail.

use rezanova_bigint::BigInt;

use crate::core::algebra::bivariate_series::{ModP, u_inverse_mod};
use crate::core::algebra::finite_field::{Fp, fp_from_big, fp_mul, fp_rem};
use crate::core::algebra::integer::{iexact, imul, ipow};
use crate::core::algebra::multivariate::{
    coeff_var, degree_in, eval_var, from_uni, mul_var_pow, reduce_mod, to_uni, truncate_var,
};
use crate::core::algebra::recursive::{RPoly, add, is_zero, multiply, subtract, zero};
use crate::core::execution::{Code, Ctx, Res};

/// The modulus p^k and the solver of the univariate equations Σ σᵢ·∏_{j≠i} uⱼ ≡ c (mod p^k).
pub struct Modulus {
    /// The word prime.
    pub p: u64,
    /// The exponent.
    pub k: u64,
    /// p^k.
    pub m: BigInt,
    /// The univariate images uᵢ (integers, as RPoly at level n in xₙ only).
    uni: Vec<RPoly>,
    /// The uᵢ mod p.
    uni_p: Vec<Fp>,
    /// sᵢ with Σ sᵢ·∏_{j≠i} uⱼ ≡ 1 (mod p), deg sᵢ < deg uᵢ.
    cofactors: Vec<Fp>,
    /// ∏_{j≠i} uⱼ over ℤ.
    others: Vec<RPoly>,
    n: usize,
}

impl Modulus {
    /// The solver for univariate images `uni` (pairwise coprime mod p, leading coefficients units mod p).
    pub fn new(ctx: &mut Ctx, p: u64, k: u64, uni: &[RPoly], n: usize) -> Res<Modulus> {
        let m = ipow(ctx, &BigInt::from(p), k)?;
        let kf = ModP(p);
        let mut uni_p = Vec::with_capacity(uni.len());
        for u in uni {
            uni_p.push(fp_from_big(ctx, &to_uni(u, n, n), p)?);
        }
        let mut cofactors = Vec::with_capacity(uni.len());
        for i in 0..uni.len() {
            let mut others: Fp = vec![1];
            for (j, u) in uni_p.iter().enumerate() {
                if j != i {
                    others = fp_mul(ctx, &others, u, p)?;
                }
            }
            cofactors.push(u_inverse_mod(&kf, ctx, &others, &uni_p[i])?);
        }
        let others = products_except(ctx, uni, n)?;
        Ok(Modulus {
            p,
            k,
            m,
            uni: uni.to_vec(),
            others,
            uni_p,
            cofactors,
            n,
        })
    }

    /// Σ σᵢ·∏_{j≠i} uⱼ ≡ c (mod p^k) for a univariate `c` with deg c < Σ deg uᵢ.
    fn solve_uni(&self, ctx: &mut Ctx, c: &RPoly) -> Res<Vec<RPoly>> {
        let n = self.n;
        let r = self.uni.len();
        let others = &self.others;
        let mut sigma = vec![zero(n); r];
        let mut scale = BigInt::ONE;
        let pb = BigInt::from(self.p);
        for _ in 0..self.k {
            let mut resid = c.clone();
            for i in 0..r {
                let t = multiply(ctx, &sigma[i], &others[i], n)?;
                resid = subtract(ctx, &resid, &t, n)?;
            }
            let resid = reduce_mod(ctx, &resid, n, &self.m)?;
            if is_zero(&resid) {
                break;
            }
            // The residual is divisible by `scale` = p^t; its next p-adic digit is solved mod p.
            let ints = to_uni(&resid, n, n);
            let mut digit = Vec::with_capacity(ints.len());
            for v in &ints {
                digit.push(iexact(ctx, v, &scale)?);
            }
            let dp = fp_from_big(ctx, &digit, self.p)?;
            for i in 0..r {
                let t = fp_mul(ctx, &dp, &self.cofactors[i], self.p)?;
                let delta = fp_rem(ctx, &t, &self.uni_p[i], self.p)?;
                let ints: Vec<BigInt> = delta.iter().map(|v| BigInt::from(*v)).collect();
                let mut d = from_uni(ctx, &ints, n, n)?;
                d = crate::core::algebra::recursive::scale(ctx, &d, &scale, n)?;
                sigma[i] = add(ctx, &sigma[i], &d, n)?;
            }
            scale = imul(ctx, &scale, &pb)?;
        }
        let mut out = Vec::with_capacity(r);
        for s in sigma {
            out.push(reduce_mod(ctx, &s, n, &self.m)?);
        }
        Ok(out)
    }
}

/// ∏_{j≠i} aⱼ for each i.
fn products_except(ctx: &mut Ctx, a: &[RPoly], n: usize) -> Res<Vec<RPoly>> {
    let mut out = Vec::with_capacity(a.len());
    for i in 0..a.len() {
        let mut p = crate::core::algebra::multivariate::one(n);
        for (j, x) in a.iter().enumerate() {
            if j != i {
                p = multiply(ctx, &p, x, n)?;
            }
        }
        out.push(p);
    }
    Ok(out)
}

/// `a` truncated in every variable of `vars` to its bound.
fn truncate_all(ctx: &mut Ctx, a: &RPoly, n: usize, vars: &[usize], bounds: &[usize]) -> Res<RPoly> {
    let mut out = a.clone();
    for v in vars {
        out = truncate_var(ctx, &out, n, *v, bounds[*v - 1] + 1)?;
    }
    Ok(out)
}

/// Σ σᵢ·∏_{j≠i} aᵢ ≡ c modulo p^k and modulo x_v^(bound_v + 1) for every v in `vars`, with deg_{xₙ} σᵢ < deg_{xₙ} aᵢ;
/// the aᵢ depend on `vars` and xₙ only (Geddes, Czapor and Labahn's Algorithm 6.2).
fn diophantine(
    ctx: &mut Ctx,
    md: &Modulus,
    a: &[RPoly],
    c: &RPoly,
    vars: &[usize],
    bounds: &[usize],
) -> Res<Vec<RPoly>> {
    let n = md.n;
    ctx.tick(1)?;
    let Some((&v, rest)) = vars.split_last() else {
        return md.solve_uni(ctx, c);
    };
    let mut a0 = Vec::with_capacity(a.len());
    for x in a {
        a0.push(eval_var(ctx, x, n, v, &BigInt::ZERO)?);
    }
    let c0 = eval_var(ctx, c, n, v, &BigInt::ZERO)?;
    let mut sigma = diophantine(ctx, md, &a0, &c0, rest, bounds)?;
    let others = products_except(ctx, a, n)?;
    let residual = |ctx: &mut Ctx, sigma: &[RPoly]| -> Res<RPoly> {
        let mut e = c.clone();
        for (s, b) in sigma.iter().zip(&others) {
            let t = multiply(ctx, s, b, n)?;
            e = subtract(ctx, &e, &t, n)?;
        }
        let e = reduce_mod(ctx, &e, n, &md.m)?;
        truncate_all(ctx, &e, n, vars, bounds)
    };
    let mut e = residual(ctx, &sigma)?;
    for m in 1..=bounds[v - 1] {
        if is_zero(&e) {
            break;
        }
        let cm = coeff_var(ctx, &e, n, v, m)?;
        if is_zero(&cm) {
            continue;
        }
        let ds = diophantine(ctx, md, &a0, &cm, rest, bounds)?;
        for (s, d) in sigma.iter_mut().zip(&ds) {
            let shifted = mul_var_pow(ctx, d, n, v, m)?;
            let t = add(ctx, s, &shifted, n)?;
            *s = reduce_mod(ctx, &t, n, &md.m)?;
        }
        e = residual(ctx, &sigma)?;
    }
    Ok(sigma)
}

/// `u` with its leading coefficient in xₙ replaced by `l` (free of xₙ).
fn impose_lc(ctx: &mut Ctx, u: &RPoly, l: &RPoly, n: usize) -> Res<RPoly> {
    ctx.tick(1)?;
    let mut list = u.list().to_vec();
    let d = list.len() - 1;
    // `l` is level n and free of xₙ: its single coefficient is the level-(n − 1) value.
    list[d] = l.list().first().cloned().unwrap_or_else(|| zero(n - 1));
    Ok(RPoly::List(list))
}

/// Lifts `images`, factors of F with every variable of `lift_vars` at 0 (they may depend on `base_vars` and xₙ), to
/// factors of F modulo p^k, with the leading coefficients `lcs` (free of xₙ) imposed. Returns the lifted factors
/// (symmetric residues) when their product equals F modulo p^k, else `None`.
pub fn lift(
    ctx: &mut Ctx,
    md: &Modulus,
    f: &RPoly,
    images: &[RPoly],
    lcs: &[RPoly],
    base_vars: &[usize],
    lift_vars: &[usize],
) -> Res<Option<Vec<RPoly>>> {
    // An unsolvable equation (a wrong leading coefficient, an extraneous image factor) shows as an inexact p-adic
    // digit: the lifting has failed, which is not an error.
    match lift_inner(ctx, md, f, images, lcs, base_vars, lift_vars) {
        Err(e) if e.code == Code::NonexactDivision => Ok(None),
        other => other,
    }
}

fn lift_inner(
    ctx: &mut Ctx,
    md: &Modulus,
    f: &RPoly,
    images: &[RPoly],
    lcs: &[RPoly],
    base_vars: &[usize],
    lift_vars: &[usize],
) -> Res<Option<Vec<RPoly>>> {
    let n = md.n;
    let bounds: Vec<usize> = (1..=n).map(|j| degree_in(f, n, j).max(0) as usize).collect();
    let mut u: Vec<RPoly> = Vec::with_capacity(images.len());
    for x in images {
        u.push(reduce_mod(ctx, x, n, &md.m)?);
    }
    let mut lifted: Vec<usize> = base_vars.to_vec();
    for (s, &v) in lift_vars.iter().enumerate() {
        ctx.tick(1)?;
        let later = &lift_vars[s + 1..];
        let mut fv = f.clone();
        for w in later {
            fv = eval_var(ctx, &fv, n, *w, &BigInt::ZERO)?;
        }
        let fv = reduce_mod(ctx, &fv, n, &md.m)?;
        let a0 = u.clone();
        for (ui, li) in u.iter_mut().zip(lcs) {
            let mut l = li.clone();
            for w in later {
                l = eval_var(ctx, &l, n, *w, &BigInt::ZERO)?;
            }
            let l = reduce_mod(ctx, &l, n, &md.m)?;
            *ui = impose_lc(ctx, ui, &l, n)?;
        }
        let residual = |ctx: &mut Ctx, u: &[RPoly]| -> Res<RPoly> {
            let mut prod = crate::core::algebra::multivariate::one(n);
            for x in u {
                prod = multiply(ctx, &prod, x, n)?;
                prod = reduce_mod(ctx, &prod, n, &md.m)?;
            }
            let e = subtract(ctx, &fv, &prod, n)?;
            reduce_mod(ctx, &e, n, &md.m)
        };
        let mut e = residual(ctx, &u)?;
        for m in 1..=bounds[v - 1] {
            if is_zero(&e) {
                break;
            }
            let c = coeff_var(ctx, &e, n, v, m)?;
            if is_zero(&c) {
                continue;
            }
            let ds = diophantine(ctx, md, &a0, &c, &lifted, &bounds)?;
            for (ui, d) in u.iter_mut().zip(&ds) {
                let shifted = mul_var_pow(ctx, d, n, v, m)?;
                let t = add(ctx, ui, &shifted, n)?;
                *ui = reduce_mod(ctx, &t, n, &md.m)?;
            }
            e = residual(ctx, &u)?;
        }
        lifted.push(v);
    }
    // The lifted product must be F modulo p^k.
    let mut prod = crate::core::algebra::multivariate::one(n);
    for x in &u {
        prod = multiply(ctx, &prod, x, n)?;
    }
    let e = subtract(ctx, f, &prod, n)?;
    let e = reduce_mod(ctx, &e, n, &md.m)?;
    Ok(is_zero(&e).then_some(u))
}

#[cfg(test)]
#[path = "mv_hensel_tests.rs"]
mod tests;
