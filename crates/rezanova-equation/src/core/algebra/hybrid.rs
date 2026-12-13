// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lee's hybrid for three or more variables (W2c, `docs/architecture/equation/w2-spec.md` §6.2.3, decision 26; Lee
//! 2013, Algorithm 9.2, with Kaltofen's leading coefficients, his Algorithm 6.11).
//!
//! The main variable x is the one whose leading coefficient l has the fewest terms; the partner y is a variable l
//! depends on and is primitive in, else the one of largest degree; the others z are lifted, largest degree first. A
//! point (a_y, a_z), zero coordinates first, must keep deg_x, deg_y and every z's degree stage by stage, give a
//! bivariate image B = F(x, y, a_z) primitive in x, and a univariate image F(x, a_y, a_z) square-free of full degree
//! (then B is square-free too). After the shift to 0, B is factored (`factor_zx`, Lecerf 2010 or EEZ by
//! `Factoring.mv2`); one factor proves F irreducible, since F is primitive in x and the degree is kept.
//!
//! **The leading coefficients** (Kaltofen): the square-free part s of l, when s(y, 0) is square-free and primitive
//! with deg_y kept and lc_y(s) an integer, is Hensel-lifted from the GCD-free basis {b′ⱼ} of the square-free parts of
//! the lc_x(fᵢ) to factors bⱼ of s, proven by exact division. Then pᵢ = ∏ bⱼ^mᵢⱼ divides lc_x(Fᵢ) (mᵢⱼ is the
//! multiplicity of b′ⱼ in lc_x(fᵢ)), and m = l/∏pᵢ. Otherwise m = l and pᵢ = 1. Every factor gets the leading
//! coefficient m·pᵢ, a multiple of its own, and F is multiplied by m^(r − 1).
//!
//! **The lifting** of z (`mv_hensel`, base variable y) modulo p^k above twice the divisor bound of m·F, then exact
//! division of F by the primitive parts. On failure: further points (a fixed count), the exhaustive subsets
//! (`mv_recombine::subsets`), then Lecerf 2007's Algorithm 1.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor_multivariate::factor_zx;
use crate::core::algebra::lecerf2007;
use crate::core::algebra::multivariate::{
    content_in, degree_in, divide_or_none, eval_point, eval_var, from_uni, is_constant, one, points, present, product,
    reorder, swap_main, swap_order, to_uni,
};
use crate::core::algebra::mv_recombine::{choose_prime, lc_n, lift_and_prove, subsets, zeros};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::integer_content;
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebra::recursive::{
    RPoly, canonical, coprime_basis, derivative_in, divide, gcd, multiply, negate, power, primitive,
};
use crate::core::algebra::wang_eez::{keeps_degrees, main_variable, shift_all, unshift};
use crate::core::execution::{Ctx, Res};

/// Points whose leading coefficients and lifting are attempted before the fallback.
const POINT_ATTEMPTS: usize = 3;

/// Candidate points scanned.
const POINT_CANDIDATES: usize = 256;

/// Subsets tried by the fallback before Lecerf 2007.
pub const SUBSET_LIMIT: usize = 4096;

/// A usable point: the shifted polynomial, the bivariate image's factors, the prime.
struct Image {
    pt: Vec<(usize, BigInt)>,
    shifted: RPoly,
    factors: Vec<RPoly>,
    p: u64,
}

/// The irreducible factors of `h` (canonical, square-free, primitive in each present variable, ≥ 3 present).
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
    let l = lc_n(g);
    let mut others: Vec<usize> = present(g, n).into_iter().filter(|&j| j != n).collect();
    others.sort_by_key(|&j| (std::cmp::Reverse(degree_in(g, n, j)), j));
    let mut partner = others[0];
    for &j in &others {
        if degree_in(&l, n, j) > 0 && is_constant(&content_in(ctx, &l, n, j)?, n) {
            partner = j;
            break;
        }
    }
    let lift_vars: Vec<usize> = others.iter().copied().filter(|&j| j != partner).collect();
    let mut nonmain = vec![partner];
    nonmain.extend(&lift_vars);
    let mut first: Option<Image> = None;
    let mut attempts = 0;
    for pt in points(&nonmain, POINT_CANDIDATES) {
        ctx.tick(1)?;
        let Some(img) = image(ctx, g, n, partner, &lift_vars, pt)? else {
            continue;
        };
        if img.factors.len() == 1 {
            return Ok(vec![g.clone()]);
        }
        attempts += 1;
        if let Some(found) = attempt(ctx, n, partner, &lift_vars, &img)? {
            return unshift(ctx, &found, n, &img.pt);
        }
        if first.is_none() {
            first = Some(img);
        }
        if attempts >= POINT_ATTEMPTS {
            break;
        }
    }
    let Some(img) = first else {
        return lecerf2007::factor(ctx, g, n);
    };
    match subsets(
        ctx,
        &img.shifted,
        n,
        &img.factors,
        &[partner],
        &lift_vars,
        img.p,
        SUBSET_LIMIT,
    )? {
        Some(found) => unshift(ctx, &found, n, &img.pt),
        None => lecerf2007::factor(ctx, g, n),
    }
}

/// The image at `pt` under Lee's conditions, factored, or `None` when the point is unlucky.
fn image(
    ctx: &mut Ctx,
    g: &RPoly,
    n: usize,
    y: usize,
    lift_vars: &[usize],
    pt: Vec<(usize, BigInt)>,
) -> Res<Option<Image>> {
    let pz: Vec<(usize, BigInt)> = pt.iter().filter(|(j, _)| *j != y).cloned().collect();
    let ay = pt
        .iter()
        .find(|(j, _)| *j == y)
        .map(|(_, a)| a.clone())
        .expect("the partner's coordinate");
    let b = eval_point(ctx, g, n, &pz)?;
    if degree_in(&b, n, n) != degree_in(g, n, n) || degree_in(&b, n, y) != degree_in(g, n, y) {
        return Ok(None);
    }
    if !keeps_degrees(ctx, g, n, lift_vars, &pz)? {
        return Ok(None);
    }
    let u = to_uni(&eval_var(ctx, &b, n, y, &ay)?, n, n);
    if u.len() as isize - 1 != degree_in(g, n, n) {
        return Ok(None);
    }
    let du = poly::derivative::<ZZ>(ctx, &u)?;
    if poly::degree(&gcd_z(ctx, &u, &du)?) != 0 {
        return Ok(None);
    }
    if !is_constant(&content_in(ctx, &b, n, n)?, n) {
        return Ok(None);
    }
    let shifted = shift_all(ctx, g, n, &pt)?;
    let b0 = eval_point(ctx, &shifted, n, &zeros(lift_vars))?;
    let fz = factor_zx(ctx, &b0, n)?;
    let factors: Vec<RPoly> = fz.factors.into_iter().map(|(f, _)| f).collect();
    let p = choose_prime(ctx, &u)?;
    Ok(Some(Image {
        pt,
        shifted,
        factors,
        p,
    }))
}

/// Kaltofen's leading coefficients, the lifting and the proof at one point; `None` when any of them fails.
fn attempt(ctx: &mut Ctx, n: usize, y: usize, lift_vars: &[usize], img: &Image) -> Res<Option<Vec<RPoly>>> {
    let g = &img.shifted;
    let l = lc_n(g);
    let r = img.factors.len();
    let (m, ps) = kaltofen(ctx, &l, n, y, lift_vars, &img.factors)?;
    let at0 = zeros(lift_vars);
    let mut images = Vec::with_capacity(r);
    let mut lcs = Vec::with_capacity(r);
    for (f, pi) in img.factors.iter().zip(&ps) {
        let li = multiply(ctx, &m, pi, n)?;
        let li0 = eval_point(ctx, &li, n, &at0)?;
        let Some(lambda) = divide_or_none(ctx, &li0, &lc_n(f), n)? else {
            return Ok(None);
        };
        images.push(multiply(ctx, f, &lambda, n)?);
        lcs.push(li);
    }
    let mpow = power(ctx, &m, (r - 1) as u64, n)?;
    let ft = multiply(ctx, &mpow, g, n)?;
    let ft0 = eval_point(ctx, &ft, n, &at0)?;
    if product(ctx, &images, n)? != ft0 {
        return Ok(None);
    }
    let bound_of = multiply(ctx, &m, g, n)?;
    lift_and_prove(ctx, &ft, n, &images, &lcs, &[y], lift_vars, &bound_of, img.p, g)
}

/// (m, pᵢ) with m·pᵢ a multiple of lc_x(Fᵢ) and ∏(m·pᵢ) = m^(r − 1)·l; (l, 1) when Kaltofen's step does not apply.
pub(crate) fn kaltofen(
    ctx: &mut Ctx,
    l: &RPoly,
    n: usize,
    y: usize,
    lift_vars: &[usize],
    factors: &[RPoly],
) -> Res<(RPoly, Vec<RPoly>)> {
    let r = factors.len();
    let trivial = (l.clone(), vec![one(n); r]);
    // The square-free parts of the leading coefficients of the bivariate factors, in y alone.
    let mut lcs1 = Vec::new();
    for f in factors {
        let c = to_uni(&lc_n(f), n, y);
        if c.len() > 1 {
            let c1 = from_uni(ctx, &c, 1, 1)?;
            lcs1.push(primitive(ctx, &c1, 1)?);
        }
    }
    if lcs1.is_empty() {
        return Ok(trivial);
    }
    let basis = coprime_basis(ctx, &lcs1, 1)?;
    // s = l / gcd(l, ∂l/∂v for every v): the square-free part of l.
    let mut gd = l.clone();
    for v in present(l, n) {
        let d = derivative_in(ctx, l, n, v)?;
        gd = gcd(ctx, &gd, &d, n)?;
    }
    let s = divide(ctx, l, &gd, n)?;
    let s = canonical(ctx, &s, n)?;
    // Kaltofen's condition: s(y, 0) square-free and primitive with deg_y kept, lc_y(s) an integer.
    let at0 = zeros(lift_vars);
    let s0 = to_uni(&eval_point(ctx, &s, n, &at0)?, n, y);
    if s0.len() as isize - 1 != degree_in(&s, n, y) || s0.len() < 2 {
        return Ok(trivial);
    }
    let sy = swap_main(ctx, &s, n, y)?;
    if !is_constant(&lc_n(&sy), n) || !integer_content(ctx, &s0)?.is_one() {
        return Ok(trivial);
    }
    let ds0 = poly::derivative::<ZZ>(ctx, &s0)?;
    if poly::degree(&gcd_z(ctx, &s0, &ds0)?) != 0 {
        return Ok(trivial);
    }
    // The basis must multiply to ±s(y, 0); the images, with the sign on the first, then lift to factors of s.
    let mut images = Vec::with_capacity(basis.len());
    for b in &basis {
        images.push(from_uni(ctx, &to_uni(b, 1, 1), n, n)?);
    }
    let prod = product(ctx, &images, n)?;
    let target = from_uni(ctx, &s0, n, n)?;
    if prod != target {
        let neg = negate(ctx, &prod, n)?;
        if neg != target {
            return Ok(trivial);
        }
        images[0] = negate(ctx, &images[0], n)?;
    }
    let bs: Vec<RPoly> = if images.len() == 1 {
        vec![s.clone()]
    } else {
        let mut lcs = Vec::with_capacity(images.len());
        for x in &images {
            lcs.push(lc_n(x));
        }
        let p = choose_prime(ctx, &s0)?;
        let Some(lifted) = lift_and_prove(ctx, &sy, n, &images, &lcs, &[], lift_vars, &sy, p, &sy)? else {
            return Ok(trivial);
        };
        let order = swap_order(n, y);
        let mut back = Vec::with_capacity(lifted.len());
        for b in lifted {
            back.push(reorder(ctx, &b, n, &order, n)?);
        }
        back
    };
    // pᵢ = ∏ bⱼ^mᵢⱼ, with mᵢⱼ the multiplicity of b′ⱼ in lc_x(fᵢ).
    let mut ps = Vec::with_capacity(r);
    for f in factors {
        let c = to_uni(&lc_n(f), n, y);
        let mut c1 = from_uni(ctx, &c, 1, 1)?;
        let mut pi = one(n);
        for (bj, bprime) in bs.iter().zip(&basis) {
            while let Some(q) = divide_or_none(ctx, &c1, bprime, 1)? {
                c1 = q;
                pi = multiply(ctx, &pi, bj, n)?;
            }
        }
        ps.push(pi);
    }
    let all = product(ctx, &ps, n)?;
    match divide_or_none(ctx, l, &all, n)? {
        Some(m) => Ok((m, ps)),
        None => Ok(trivial),
    }
}
