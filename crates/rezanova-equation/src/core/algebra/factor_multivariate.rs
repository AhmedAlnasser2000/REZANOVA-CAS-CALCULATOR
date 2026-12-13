// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Factoring in ℤ[x₁…xₙ] (W2c, `docs/architecture/equation/w2-spec.md` §6.2): contents in every variable, Yun's
//! square-free decomposition, one variable by W2a's `factor_q`, the exact shortcuts (deflation with a second
//! factoring step; linear in some variable; quadratic in some variable by an exact square root of the
//! discriminant), an irreducible univariate image, then the general methods: Lecerf 2010 or Wang's EEZ for two
//! variables, Lee's hybrid or Wang's EEZ for more (`Factoring.mv2`, `Factoring.mvn`, defaults set by measurement).
//!
//! Every factor is proven: the product is checked exactly before return, and each factor is irreducible by the
//! certificate of the step that produced it (a univariate factorization, a degree argument, an image of the same
//! degree, Lecerf's kernel, or the exhaustion of smaller subsets).

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_square_free_z;
use crate::core::algebra::multivariate::{
    coeff_var, content_in, deflate, deflation_exponents, degree_in, divide_or_none, eval_point, from_uni, is_constant,
    mul_var_pow, points, present, reorder, sqrt_exact, to_uni, total_degree,
};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::primitive_part;
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebra::recursive::{
    RPoly, add, base_leading, canonical, degree, derivative, divide, gcd, is_zero, key, multiply, positive, power,
    primitive, scale, subtract,
};
use crate::core::algebra::{hybrid, lecerf, wang_eez};
use crate::core::execution::{Code, Ctx, Res, demand};

/// How polynomials in two variables are factored (W2c, decision 22). Either is proven; the choice changes speed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bivariate {
    /// Lecerf 2010, modulo a word prime (§6.2.1).
    Lecerf,
    /// Wang's EEZ from a univariate image (§6.2.2).
    Eez,
}

/// How polynomials in three or more variables are factored (W2c, decision 26).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Several {
    /// Lee's hybrid: a bivariate image, Kaltofen's leading coefficients, multivariate lifting (§6.2.3).
    Hybrid,
    /// Wang's EEZ from a univariate image (§6.2.2).
    Eez,
}

/// `unit · ∏ factorᵢ^mᵢ`, the factors irreducible, primitive and with a positive base leading coefficient.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MvFactorization {
    /// The integer content with the sign.
    pub unit: BigInt,
    /// `(factor, multiplicity)` at the input's level, in a deterministic order.
    pub factors: Vec<(RPoly, u64)>,
}

/// Univariate images tried before a general method (speed only).
const IMAGE_TRIES: usize = 2;

/// Images tried for the square-free certificate before Yun (each costs one univariate gcd; Yun's subresultant gcd
/// in several variables can cost far more).
const SQUARE_FREE_TRIES: usize = 8;

/// Candidate points scanned for one image.
const POINT_CANDIDATES: usize = 64;

/// The complete factorization of `f ∈ ℤ[x₁…xₙ]` (level n), checked before return.
pub fn factor_zx(ctx: &mut Ctx, f: &RPoly, n: usize) -> Res<MvFactorization> {
    demand(!is_zero(f), Code::InvalidInput, "factorization of zero")?;
    let g = canonical(ctx, f, n)?;
    let unit = if is_constant(f, n) {
        crate::core::algebra::multivariate::constant_value(f, n)
    } else {
        let q = divide(ctx, f, &g, n)?;
        crate::core::algebra::multivariate::constant_value(&q, n)
    };
    let mut out: Vec<(RPoly, u64)> = Vec::new();
    if !is_constant(&g, n) {
        factor_rec(ctx, &g, n, 1, &mut out)?;
    }
    // Merge equal factors and order deterministically.
    let mut merged: Vec<(RPoly, u64)> = Vec::new();
    for (h, m) in out {
        if let Some(e) = merged.iter_mut().find(|(x, _)| *x == h) {
            e.1 += m;
        } else {
            merged.push((h, m));
        }
    }
    merged.sort_by(|a, b| {
        a.1.cmp(&b.1)
            .then(total_degree(&a.0, n).cmp(&total_degree(&b.0, n)))
            .then(key(&a.0).cmp(&key(&b.0)))
    });
    let result = MvFactorization { unit, factors: merged };
    verify(ctx, f, &result, n)?;
    Ok(result)
}

/// `factor_zx` under the cap `Factoring.mv_cap` (W2c's wiring points): `None` when the cap stops it, so that the
/// caller keeps today's path; a stop of the context's own budget is returned.
pub fn factor_capped(ctx: &mut Ctx, f: &RPoly, n: usize) -> Res<Option<MvFactorization>> {
    let cap = ctx.factoring().mv_cap;
    ctx.capped(cap, |c| factor_zx(c, f, n))
}

/// Checks `unit · ∏ factorᵢ^mᵢ = f` and that every factor is canonical and non-constant.
pub fn verify(ctx: &mut Ctx, f: &RPoly, r: &MvFactorization, n: usize) -> Res<()> {
    let mut prod = crate::core::algebra::recursive::constant(r.unit.clone(), n);
    for (h, m) in &r.factors {
        demand(
            !is_constant(h, n) && base_leading(h, n).is_positive(),
            Code::VerificationFailed,
            "a multivariate factor not canonical",
        )?;
        let pw = power(ctx, h, *m, n)?;
        prod = multiply(ctx, &prod, &pw, n)?;
    }
    demand(
        &prod == f,
        Code::VerificationFailed,
        "multivariate factorization reconstruction",
    )
}

/// Factors a canonical non-constant `g` with multiplicity `mult` into `out`.
fn factor_rec(ctx: &mut Ctx, g: &RPoly, n: usize, mult: u64, out: &mut Vec<(RPoly, u64)>) -> Res<()> {
    ctx.tick(1)?;
    let pres = present(g, n);
    // Split off the content with respect to every variable.
    for &j in &pres {
        let c = content_in(ctx, g, n, j)?;
        if !is_constant(&c, n) {
            let q = divide(ctx, g, &c, n)?;
            let c = canonical(ctx, &c, n)?;
            let q = canonical(ctx, &q, n)?;
            factor_rec(ctx, &c, n, mult, out)?;
            if !is_constant(&q, n) {
                factor_rec(ctx, &q, n, mult, out)?;
            }
            return Ok(());
        }
    }
    let v = *pres.last().expect("a non-constant polynomial");
    if square_free_image(ctx, g, n, v, &pres)? {
        return factor_square_free(ctx, g, n, mult, true, out);
    }
    for (h, i) in yun(ctx, g, n, v)? {
        factor_square_free(ctx, &h, n, mult * i, true, out)?;
    }
    Ok(())
}

/// Whether an image of `g` (primitive in xᵥ) in xᵥ, with deg_v kept, is square-free: then g is square-free, since a
/// repeated factor q² keeps its positive degree in the image (lc_v(q) divides lc_v(g), which does not vanish there).
/// A few images only; otherwise Yun decides.
fn square_free_image(ctx: &mut Ctx, g: &RPoly, n: usize, v: usize, pres: &[usize]) -> Res<bool> {
    let dv = degree_in(g, n, v) as usize;
    let others: Vec<usize> = pres.iter().copied().filter(|&j| j != v).collect();
    let mut tried = 0;
    for pt in points(&others, POINT_CANDIDATES) {
        let u = to_uni(&eval_point(ctx, g, n, &pt)?, n, v);
        if u.len() != dv + 1 {
            continue;
        }
        let du = poly::derivative::<ZZ>(ctx, &u)?;
        if poly::degree(&gcd_z(ctx, &u, &du)?) == 0 {
            return Ok(true);
        }
        tried += 1;
        if tried >= SQUARE_FREE_TRIES {
            break;
        }
    }
    Ok(false)
}

/// Yun's square-free decomposition of `g` (primitive with respect to xᵥ) in xᵥ: canonical pieces with their
/// multiplicities.
fn yun(ctx: &mut Ctx, g: &RPoly, n: usize, v: usize) -> Res<Vec<(RPoly, u64)>> {
    let order = crate::core::algebra::multivariate::swap_order(n, v);
    let a = reorder(ctx, g, n, &order, n)?;
    let b = derivative(ctx, &a, n)?;
    let c = gcd(ctx, &a, &b, n)?;
    let mut w = divide(ctx, &a, &c, n)?;
    let mut y = divide(ctx, &b, &c, n)?;
    let mut out = Vec::new();
    let mut i = 1u64;
    while degree(&w) > 0 {
        ctx.tick(1)?;
        let dw = derivative(ctx, &w, n)?;
        let z = subtract(ctx, &y, &dw, n)?;
        let h = gcd(ctx, &w, &z, n)?;
        if degree(&h) > 0 {
            let piece = primitive(ctx, &h, n)?;
            let piece = reorder(ctx, &piece, n, &order, n)?;
            out.push((canonical(ctx, &piece, n)?, i));
        }
        w = divide(ctx, &w, &h, n)?;
        y = divide(ctx, &z, &h, n)?;
        i += 1;
    }
    Ok(out)
}

/// Factors a canonical, square-free `h`, primitive with respect to each variable it depends on.
fn factor_square_free(
    ctx: &mut Ctx,
    h: &RPoly,
    n: usize,
    mult: u64,
    may_deflate: bool,
    out: &mut Vec<(RPoly, u64)>,
) -> Res<()> {
    ctx.tick(1)?;
    let pres = present(h, n);
    if pres.len() == 1 {
        let j = pres[0];
        for u in factor_square_free_z(ctx, &to_uni(h, n, j))? {
            out.push((from_uni(ctx, &u, n, j)?, mult));
        }
        return Ok(());
    }
    // Linear in some variable and primitive in it: irreducible.
    if pres.iter().any(|&j| degree_in(h, n, j) == 1) {
        out.push((h.clone(), mult));
        return Ok(());
    }
    // Deflation (decision 27): factor G with h = G(x^q), then each factor of G again after the substitution.
    if may_deflate {
        let q = deflation_exponents(ctx, h, n)?;
        if pres.iter().any(|&j| q[j - 1] > 1) {
            let g = deflate(ctx, h, n, &q, false)?;
            let mut inner = Vec::new();
            let g = canonical(ctx, &g, n)?;
            factor_rec(ctx, &g, n, 1, &mut inner)?;
            for (phi, m) in inner {
                let back = deflate(ctx, &phi, n, &q, true)?;
                let back = canonical(ctx, &back, n)?;
                factor_square_free(ctx, &back, n, mult * m, false, out)?;
            }
            return Ok(());
        }
    }
    // Quadratic in some variable: it factors exactly when the discriminant is a square.
    if let Some(&j) = pres.iter().find(|&&j| degree_in(h, n, j) == 2) {
        for f in quadratic_split(ctx, h, n, j)? {
            out.push((f, mult));
        }
        return Ok(());
    }
    // An irreducible univariate image proves h irreducible.
    if irreducible_image(ctx, h, n, &pres)? {
        out.push((h.clone(), mult));
        return Ok(());
    }
    let factors = if pres.len() == 2 {
        factor_bivariate(ctx, h, n, &pres)?
    } else {
        match ctx.factoring().mvn {
            Several::Hybrid => hybrid::factor(ctx, h, n, &pres)?,
            Several::Eez => wang_eez::factor(ctx, h, n, &pres)?,
        }
    };
    for f in factors {
        out.push((canonical(ctx, &f, n)?, mult));
    }
    Ok(())
}

/// h = a·xⱼ² + b·xⱼ + c, primitive in xⱼ: the primitive parts of 2a·xⱼ + b ∓ √Δ when Δ = b² − 4ac is a square in
/// ℤ[the others] (it must be, for h to factor), else h.
fn quadratic_split(ctx: &mut Ctx, h: &RPoly, n: usize, j: usize) -> Res<Vec<RPoly>> {
    let a = coeff_var(ctx, h, n, j, 2)?;
    let b = coeff_var(ctx, h, n, j, 1)?;
    let c = coeff_var(ctx, h, n, j, 0)?;
    let bb = multiply(ctx, &b, &b, n)?;
    let ac = multiply(ctx, &a, &c, n)?;
    let ac4 = scale(ctx, &ac, &BigInt::from(4), n)?;
    let disc = subtract(ctx, &bb, &ac4, n)?;
    // The square root works in the main variable; move a variable of the discriminant there.
    let Some(root) = sqrt_any(ctx, &disc, n)? else {
        return Ok(vec![h.clone()]);
    };
    let a2 = scale(ctx, &a, &BigInt::from(2), n)?;
    let lin = mul_var_pow(ctx, &a2, n, j, 1)?;
    let base = add(ctx, &lin, &b, n)?;
    let mut out = Vec::with_capacity(2);
    for sign in [-1i64, 1] {
        let s = scale(ctx, &root, &BigInt::from(sign), n)?;
        let f = add(ctx, &base, &s, n)?;
        let cont = content_in(ctx, &f, n, j)?;
        let pp = divide(ctx, &f, &cont, n)?;
        out.push(canonical(ctx, &pp, n)?);
    }
    Ok(out)
}

/// The exact square root of `a` (any variables), or `None`.
fn sqrt_any(ctx: &mut Ctx, a: &RPoly, n: usize) -> Res<Option<RPoly>> {
    let pres = present(a, n);
    let Some(&v) = pres.last() else {
        return sqrt_exact(ctx, a, n);
    };
    let order = crate::core::algebra::multivariate::swap_order(n, v);
    let s = reorder(ctx, a, n, &order, n)?;
    match sqrt_exact(ctx, &s, n)? {
        Some(r) => Ok(Some(reorder(ctx, &r, n, &order, n)?)),
        None => Ok(None),
    }
}

/// Whether a univariate image of `h` in its variable of least degree, with the degree kept and square-free, is
/// irreducible over ℚ (then h is irreducible: h is primitive in that variable).
fn irreducible_image(ctx: &mut Ctx, h: &RPoly, n: usize, pres: &[usize]) -> Res<bool> {
    let v = *pres
        .iter()
        .min_by_key(|&&j| (degree_in(h, n, j), std::cmp::Reverse(j)))
        .expect("variables");
    let dv = degree_in(h, n, v) as usize;
    let others: Vec<usize> = pres.iter().copied().filter(|&j| j != v).collect();
    let mut tried = 0;
    for pt in points(&others, POINT_CANDIDATES) {
        let img = eval_point(ctx, h, n, &pt)?;
        let u = to_uni(&img, n, v);
        if u.len() != dv + 1 {
            continue;
        }
        let du = poly::derivative::<ZZ>(ctx, &u)?;
        if poly::degree(&gcd_z(ctx, &u, &du)?) != 0 {
            continue;
        }
        let pp = primitive_part(ctx, &u)?;
        if factor_square_free_z(ctx, &pp)?.len() == 1 {
            return Ok(true);
        }
        tried += 1;
        if tried >= IMAGE_TRIES {
            break;
        }
    }
    Ok(false)
}

/// The irreducible factors of `h`, which depends on exactly two variables (`pres`), by `Factoring.mv2`.
pub fn factor_bivariate(ctx: &mut Ctx, h: &RPoly, n: usize, pres: &[usize]) -> Res<Vec<RPoly>> {
    // y, the main variable, is the one of smaller degree (Lecerf's d_y ≤ d_x).
    let (a, b) = (pres[0], pres[1]);
    let (x, y) = if degree_in(h, n, a) < degree_in(h, n, b) {
        (b, a)
    } else {
        (a, b)
    };
    let mut order = vec![0usize; n];
    order[x - 1] = 1;
    order[y - 1] = 2;
    let h2 = reorder(ctx, h, n, &order, 2)?;
    let h2 = positive(ctx, &h2, 2)?;
    let factors = match ctx.factoring().mv2 {
        Bivariate::Lecerf => lecerf::lecerf_factor(ctx, &h2)?,
        Bivariate::Eez => wang_eez::factor(ctx, &h2, 2, &[1, 2])?,
    };
    let mut back = vec![0usize; 2];
    back[0] = x;
    back[1] = y;
    let mut out = Vec::with_capacity(factors.len());
    for f in factors {
        let g = reorder(ctx, &f, 2, &back, n)?;
        out.push(canonical(ctx, &g, n)?);
    }
    Ok(out)
}

/// The factors of `f` proven by exact division: each candidate's primitive part in xₙ divides what is left, and the
/// quotients end at a constant. `None` when any division fails.
pub fn prove(ctx: &mut Ctx, f: &RPoly, candidates: &[RPoly], n: usize) -> Res<Option<Vec<RPoly>>> {
    let mut rest = f.clone();
    let mut out = Vec::with_capacity(candidates.len());
    for c in candidates {
        if degree(c) <= 0 {
            return Ok(None);
        }
        let pp = primitive(ctx, c, n)?;
        let Some(q) = divide_or_none(ctx, &rest, &pp, n)? else {
            return Ok(None);
        };
        rest = q;
        out.push(canonical(ctx, &pp, n)?);
    }
    Ok(is_constant(&rest, n).then_some(out))
}

#[cfg(test)]
#[path = "factor_multivariate_tests.rs"]
mod tests;
