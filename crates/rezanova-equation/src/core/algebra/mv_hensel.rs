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

/// The coefficients of `a` in x_v of degrees 0 … `bound` (each free of x_v, level n).
fn coeffs_in(ctx: &mut Ctx, a: &RPoly, n: usize, v: usize, bound: usize) -> Res<Vec<RPoly>> {
    let mut out = Vec::with_capacity(bound + 1);
    for k in 0..=bound {
        out.push(coeff_var(ctx, a, n, v, k)?);
    }
    Ok(out)
}

/// Σ_k c[k]·x_vᵏ.
fn from_coeffs(ctx: &mut Ctx, c: &[RPoly], n: usize, v: usize) -> Res<RPoly> {
    let mut out = zero(n);
    for (k, ck) in c.iter().enumerate() {
        if !is_zero(ck) {
            let t = mul_var_pow(ctx, ck, n, v, k)?;
            out = add(ctx, &out, &t, n)?;
        }
    }
    Ok(out)
}

/// The Diophantine equations Σ σᵢ·∏_{j≠i} aⱼ ≡ c modulo p^k and modulo x_w^(bound_w + 1) for every lifted variable w,
/// with deg_{xₙ} σᵢ < deg_{xₙ} aᵢ (Geddes, Czapor and Labahn's Algorithm 6.2). The data of every level (the aᵢ with
/// the later variables at 0, and the coefficients of ∏_{j≠i} aⱼ in the level's variable) is computed once per lifting
/// stage, and each degree's residual is the coefficient of x_vᵐ alone, a convolution of coefficients (speed only;
/// the equations are GCL's).
struct Dio<'a> {
    md: &'a Modulus,
    vars: Vec<usize>,
    bounds: Vec<usize>,
    /// `levels[j]`: the coefficients in `vars[j]` of ∏_{l≠i} aₗ for each i, the aₗ with `vars[j + 1..]` at 0.
    levels: Vec<Vec<Vec<RPoly>>>,
}

impl<'a> Dio<'a> {
    fn new(ctx: &mut Ctx, md: &'a Modulus, a: &[RPoly], vars: &[usize], bounds: &[usize]) -> Res<Dio<'a>> {
        let n = md.n;
        let mut levels: Vec<Vec<Vec<RPoly>>> = vec![Vec::new(); vars.len()];
        let mut cur = a.to_vec();
        for j in (0..vars.len()).rev() {
            let v = vars[j];
            let others = products_except(ctx, &cur, n)?;
            let mut per = Vec::with_capacity(others.len());
            for b in &others {
                let b = reduce_mod(ctx, b, n, &md.m)?;
                per.push(coeffs_in(ctx, &b, n, v, bounds[v - 1])?);
            }
            levels[j] = per;
            let mut next = Vec::with_capacity(cur.len());
            for x in &cur {
                next.push(eval_var(ctx, x, n, v, &BigInt::ZERO)?);
            }
            cur = next;
        }
        Ok(Dio {
            md,
            vars: vars.to_vec(),
            bounds: bounds.to_vec(),
            levels,
        })
    }

    /// The σᵢ for `c` with the first `j` variables of `vars`.
    fn solve(&self, ctx: &mut Ctx, c: &RPoly, j: usize) -> Res<Vec<RPoly>> {
        ctx.tick(1)?;
        let n = self.md.n;
        if j == 0 {
            return self.md.solve_uni(ctx, c);
        }
        let v = self.vars[j - 1];
        let bound = self.bounds[v - 1];
        let rest = &self.vars[..j - 1];
        let bc = &self.levels[j - 1];
        let r = bc.len();
        let cc = coeffs_in(ctx, c, n, v, bound)?;
        let mut sc: Vec<Vec<RPoly>> = vec![vec![zero(n); bound + 1]; r];
        let s0 = self.solve(ctx, &cc[0], j - 1)?;
        for (i, s) in s0.into_iter().enumerate() {
            sc[i][0] = s;
        }
        for m in 1..=bound {
            // The residual's coefficient of x_vᵐ: c[m] − Σᵢ Σ_{k<m} σᵢ[k]·bᵢ[m − k].
            let mut e = cc[m].clone();
            for i in 0..r {
                for k in 0..m {
                    if is_zero(&sc[i][k]) || is_zero(&bc[i][m - k]) {
                        continue;
                    }
                    let t = multiply(ctx, &sc[i][k], &bc[i][m - k], n)?;
                    e = subtract(ctx, &e, &t, n)?;
                }
            }
            let e = reduce_mod(ctx, &e, n, &self.md.m)?;
            let e = truncate_all(ctx, &e, n, rest, &self.bounds)?;
            if is_zero(&e) {
                continue;
            }
            let ds = self.solve(ctx, &e, j - 1)?;
            for (i, d) in ds.into_iter().enumerate() {
                sc[i][m] = d;
            }
        }
        let mut out = Vec::with_capacity(r);
        for s in &sc {
            let x = from_coeffs(ctx, s, n, v)?;
            out.push(reduce_mod(ctx, &x, n, &self.md.m)?);
        }
        Ok(out)
    }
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

/// Coefficient `m` (in the stage's variable) of every prefix product U₀⋯Uᵢ, from the factors' coefficients.
fn prefix_at(ctx: &mut Ctx, md: &Modulus, uc: &[Vec<RPoly>], pre: &mut [Vec<RPoly>], m: usize) -> Res<()> {
    let n = md.n;
    pre[0][m] = uc[0][m].clone();
    for i in 1..uc.len() {
        let mut acc = zero(n);
        for k in 0..=m {
            if is_zero(&pre[i - 1][k]) || is_zero(&uc[i][m - k]) {
                continue;
            }
            let t = multiply(ctx, &pre[i - 1][k], &uc[i][m - k], n)?;
            acc = add(ctx, &acc, &t, n)?;
        }
        pre[i][m] = reduce_mod(ctx, &acc, n, &md.m)?;
    }
    Ok(())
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
        let dio = Dio::new(ctx, md, &u, &lifted, &bounds)?;
        let bound = bounds[v - 1];
        let fc = coeffs_in(ctx, &fv, n, v, bound)?;
        // The factors' coefficients in v, with the known leading coefficients (which may depend on v) imposed.
        let mut uc: Vec<Vec<RPoly>> = Vec::with_capacity(u.len());
        for (ui, li) in u.iter().zip(lcs) {
            let mut l = li.clone();
            for w in later {
                l = eval_var(ctx, &l, n, *w, &BigInt::ZERO)?;
            }
            let l = reduce_mod(ctx, &l, n, &md.m)?;
            let with_lc = impose_lc(ctx, ui, &l, n)?;
            uc.push(coeffs_in(ctx, &with_lc, n, v, bound)?);
        }
        let r = uc.len();
        let mut pre: Vec<Vec<RPoly>> = vec![vec![zero(n); bound + 1]; r];
        prefix_at(ctx, md, &uc, &mut pre, 0)?;
        for m in 1..=bound {
            prefix_at(ctx, md, &uc, &mut pre, m)?;
            let e = subtract(ctx, &fc[m], &pre[r - 1][m], n)?;
            let c = reduce_mod(ctx, &e, n, &md.m)?;
            if is_zero(&c) {
                continue;
            }
            let ds = dio.solve(ctx, &c, lifted.len())?;
            for (ui, d) in uc.iter_mut().zip(&ds) {
                let t = add(ctx, &ui[m], d, n)?;
                ui[m] = reduce_mod(ctx, &t, n, &md.m)?;
            }
            prefix_at(ctx, md, &uc, &mut pre, m)?;
        }
        let mut next = Vec::with_capacity(r);
        for ui in &uc {
            let x = from_coeffs(ctx, ui, n, v)?;
            next.push(reduce_mod(ctx, &x, n, &md.m)?);
        }
        u = next;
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
