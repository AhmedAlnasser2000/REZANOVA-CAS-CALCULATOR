// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomials in ℚ[p][x] for the one-parameter cells (port of `core/parameters/bivariate.ts`, W0C-1 PORT4): ascending
//! coefficients in x, each a polynomial in p over ℚ. Trimmed: the last coefficient is nonzero; zero is empty.
//!
//! Contents and primitive parts are taken over ℚ[p], gcds in x by the primitive pseudo-remainder sequence (Gauss's
//! lemma), resultants in p by evaluation at integer points and exact interpolation under the degree bound
//! deg_p res(A, B) ≤ deg_x B·deg_p A + deg_x A·deg_p B.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::exact_quotient;
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, r_divide, r_multiply, r_subtract, rational};
use crate::core::algebra::subresultant::resultant_q;
use crate::core::execution::{Code, Ctx, Res, demand};
use crate::core::parameters::mpoly::{MPoly, coefficients_in, degree_in, exps};
use crate::core::representation::expression::{ExprId, ExpressionStore};

/// A polynomial in p over ℚ (ascending).
pub type P = Vec<Rational>;
/// A polynomial in x over ℚ[p] (ascending).
pub type BPoly = Vec<P>;

/// `QX.isZero`: the ring's check is one unit of work.
fn is_zero_p(ctx: &mut Ctx, a: &[Rational]) -> Res<bool> {
    ctx.tick(1)?;
    Ok(a.is_empty())
}

fn trim(ctx: &mut Ctx, mut c: BPoly) -> Res<BPoly> {
    while let Some(last) = c.last() {
        if is_zero_p(ctx, last)? {
            c.pop();
        } else {
            break;
        }
    }
    Ok(c)
}

fn zero_p(ctx: &mut Ctx) -> Res<P> {
    poly::zero::<QQ>(ctx)
}

/// Degree in x (−1 for zero).
pub fn deg_x(a: &[P]) -> isize {
    a.len() as isize - 1
}

/// Leading coefficient in x.
pub fn lc_x(a: &[P]) -> &P {
    &a[a.len() - 1]
}

/// Degree in p (−1 for zero).
pub fn deg_p(ctx: &mut Ctx, a: &[P]) -> Res<isize> {
    let mut d = -1;
    for c in a {
        ctx.tick(1)?;
        d = d.max(poly::degree(c));
    }
    Ok(d)
}

/// From a sparse polynomial in the variables [x, p] (positions `xi` and `pi`) (`fromMPoly`).
pub fn from_mpoly(ctx: &mut Ctx, a: &MPoly, xi: usize, pi: usize) -> Res<BPoly> {
    let mut out = Vec::new();
    for c in coefficients_in(a, xi) {
        let len = (degree_in(&c, pi) + 1).max(0) as usize;
        let mut v = Vec::with_capacity(len);
        for _ in 0..len {
            v.push(rational(ctx, BigInt::ZERO, BigInt::ONE)?);
        }
        for (k, value) in c.terms.iter() {
            v[exps(k)[pi] as usize] = value.clone();
        }
        out.push(poly::make::<QQ>(ctx, v)?);
    }
    trim(ctx, out)
}

fn sub(ctx: &mut Ctx, a: &[P], b: &[P]) -> Res<BPoly> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let x = match a.get(i) {
            Some(x) => x.clone(),
            None => zero_p(ctx)?,
        };
        let y = match b.get(i) {
            Some(y) => y.clone(),
            None => zero_p(ctx)?,
        };
        out.push(poly::sub::<QQ>(ctx, &x, &y)?);
    }
    trim(ctx, out)
}

fn scale(ctx: &mut Ctx, a: &[P], c: &P) -> Res<BPoly> {
    let mut out = Vec::with_capacity(a.len());
    for v in a {
        out.push(poly::mul::<QQ>(ctx, v, c)?);
    }
    trim(ctx, out)
}

fn shift(ctx: &mut Ctx, a: &[P], k: usize) -> Res<BPoly> {
    let mut out = Vec::with_capacity(k + a.len());
    for _ in 0..k {
        out.push(zero_p(ctx)?);
    }
    out.extend_from_slice(a);
    trim(ctx, out)
}

/// ∂a/∂x (`derivX`).
pub fn deriv_x(ctx: &mut Ctx, a: &[P]) -> Res<BPoly> {
    let mut out = Vec::with_capacity(a.len().saturating_sub(1));
    for (i, c) in a.iter().enumerate().skip(1) {
        let k = rational(ctx, BigInt::from(i as u64), BigInt::ONE)?;
        out.push(poly::scale::<QQ>(ctx, c, &k)?);
    }
    trim(ctx, out)
}

/// Pseudo-remainder in x: lc(b)^k·a mod b.
fn prem(ctx: &mut Ctx, a: &[P], b: &[P]) -> Res<BPoly> {
    let mut r = a.to_vec();
    let lb = lc_x(b).clone();
    while !r.is_empty() && deg_x(&r) >= deg_x(b) {
        ctx.tick(1)?;
        let x = scale(ctx, &r, &lb)?;
        let s = shift(ctx, b, (deg_x(&r) - deg_x(b)) as usize)?;
        let lr = lc_x(&r).clone();
        let y = scale(ctx, &s, &lr)?;
        r = sub(ctx, &x, &y)?;
    }
    Ok(r)
}

/// Monic gcd over ℚ of the coefficients (the content in ℚ[p]).
pub fn content(ctx: &mut Ctx, a: &[P]) -> Res<P> {
    let mut g = zero_p(ctx)?;
    for c in a {
        g = gcd_q(ctx, &g, c)?;
    }
    Ok(g)
}

/// Primitive part, scaled to integer coefficients with gcd 1 and a positive leading term (highest power of x, then of
/// p): a canonical representative.
pub fn primitive(ctx: &mut Ctx, a: &[P]) -> Res<BPoly> {
    if a.is_empty() {
        return Ok(Vec::new());
    }
    let c = content(ctx, a)?;
    let mut pp = Vec::with_capacity(a.len());
    for v in a {
        pp.push(exact_quotient::<QQ>(ctx, v, &c)?);
    }
    let mut den = BigInt::ONE;
    let mut num = BigInt::ZERO;
    for v in &pp {
        for q in v {
            let m = imul(ctx, &den, &q.den)?;
            let g = igcd(ctx, &den, &q.den)?;
            den = iquot(ctx, &m, &g)?;
            num = igcd(ctx, &num, &q.num)?;
        }
    }
    ctx.tick(1)?;
    let top = poly::leading(&pp[pp.len() - 1])?;
    let factor = rational(
        ctx,
        if top.num.is_negative() { -&den } else { den },
        if num.is_negative() { -&num } else { num },
    )?;
    let mut out = Vec::with_capacity(pp.len());
    for v in &pp {
        out.push(poly::scale::<QQ>(ctx, v, &factor)?);
    }
    trim(ctx, out)
}

/// Primitive gcd in x (deg ≥ 0) of nonzero a, b, by the primitive PRS (`gcdX`).
pub fn gcd_x(ctx: &mut Ctx, a: &[P], b: &[P]) -> Res<BPoly> {
    let mut x = primitive(ctx, a)?;
    let mut y = primitive(ctx, b)?;
    if deg_x(&x) < deg_x(&y) {
        std::mem::swap(&mut x, &mut y);
    }
    while !y.is_empty() {
        ctx.tick(1)?;
        let r = prem(ctx, &x, &y)?;
        x = y;
        y = if r.is_empty() { r } else { primitive(ctx, &r)? };
    }
    primitive(ctx, &x)
}

/// Exact quotient a / b in ℚ[p][x] for a primitive b that divides a (`divideX`).
pub fn divide_x(ctx: &mut Ctx, a: &[P], b: &[P]) -> Res<BPoly> {
    let mut r = a.to_vec();
    let db = deg_x(b);
    let lb = lc_x(b).clone();
    let len = (r.len() as isize - db).max(0) as usize;
    let mut q = Vec::with_capacity(len);
    for _ in 0..len {
        q.push(zero_p(ctx)?);
    }
    let mut k = r.len() as isize - 1;
    while k >= db {
        ctx.tick(1)?;
        let ku = k as usize;
        if !is_zero_p(ctx, &r[ku])? {
            let c = exact_quotient::<QQ>(ctx, &r[ku], &lb)?;
            let base = (k - db) as usize;
            q[base] = c.clone();
            for (j, bj) in b.iter().enumerate() {
                let m = poly::mul::<QQ>(ctx, &c, bj)?;
                r[base + j] = poly::sub::<QQ>(ctx, &r[base + j], &m)?;
            }
        }
        k -= 1;
    }
    let mut exact = true;
    for c in &r {
        if !is_zero_p(ctx, c)? {
            exact = false;
            break;
        }
    }
    demand(exact, Code::NonexactDivision, "bivariate exact division")?;
    trim(ctx, q)
}

/// Square-free part in x of a primitive polynomial of positive degree (`squareFreeX`).
pub fn square_free_x(ctx: &mut Ctx, a: &[P]) -> Res<BPoly> {
    let d = deriv_x(ctx, a)?;
    let g = gcd_x(ctx, a, &d)?;
    let q = divide_x(ctx, a, &g)?;
    primitive(ctx, &q)
}

/// A coprime square-free basis: primitive polynomials of positive x-degree, pairwise coprime over ℚ(p), whose products
/// give the square-free parts of the inputs (`coprimeBasis`).
pub fn coprime_basis(ctx: &mut Ctx, inputs: &[BPoly]) -> Res<Vec<BPoly>> {
    let mut basis: Vec<BPoly> = Vec::new();
    for input in inputs {
        let mut f = square_free_x(ctx, input)?;
        let mut i = 0;
        while i < basis.len() && deg_x(&f) > 0 {
            ctx.tick(1)?;
            let g = gcd_x(ctx, &f, &basis[i])?;
            if deg_x(&g) == 0 {
                i += 1;
                continue;
            }
            let q = divide_x(ctx, &basis[i], &g)?;
            let rest = primitive(ctx, &q)?;
            let more = deg_x(&rest) > 0;
            let q = divide_x(ctx, &f, &g)?;
            if more {
                basis.splice(i..=i, [g, rest]);
            } else {
                basis[i] = g;
            }
            f = primitive(ctx, &q)?;
            i += if more { 1 } else { 0 };
            i += 1;
        }
        if deg_x(&f) > 0 {
            basis.push(f);
        }
    }
    Ok(basis)
}

/// a(x, t) for a rational t: a polynomial in x (`specialize`).
pub fn specialize(ctx: &mut Ctx, a: &[P], t: &Rational) -> Res<P> {
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        out.push(poly::evaluate::<QQ>(ctx, c, t)?);
    }
    poly::make::<QQ>(ctx, out)
}

/// res_x(a, b) as a polynomial in p, by evaluation at integers and Newton interpolation (`resultantX`).
pub fn resultant_x(ctx: &mut Ctx, a: &[P], b: &[P]) -> Res<P> {
    let bound = deg_x(b) * deg_p(ctx, a)? + deg_x(a) * deg_p(ctx, b)?;
    let mut xs: Vec<Rational> = Vec::new();
    let mut ys: Vec<Rational> = Vec::new();
    let mut n: i64 = 0;
    while xs.len() as isize <= bound {
        ctx.tick(1)?;
        let v = if n % 2 == 1 { (n + 1) / 2 } else { -n / 2 };
        n += 1;
        let t = rational(ctx, BigInt::from(v), BigInt::ONE)?;
        if poly::evaluate::<QQ>(ctx, lc_x(a), &t)?.num.is_zero()
            || poly::evaluate::<QQ>(ctx, lc_x(b), &t)?.num.is_zero()
        {
            continue;
        }
        let sa = specialize(ctx, a, &t)?;
        let sb = specialize(ctx, b, &t)?;
        xs.push(t);
        ys.push(resultant_q(ctx, &sa, &sb)?);
    }
    interpolate(ctx, &xs, &ys)
}

fn interpolate(ctx: &mut Ctx, xs: &[Rational], ys: &[Rational]) -> Res<P> {
    let mut c = ys.to_vec();
    for j in 1..xs.len() {
        for i in (j..xs.len()).rev() {
            ctx.tick(1)?;
            let num = r_subtract(ctx, &c[i], &c[i - 1])?;
            let den = r_subtract(ctx, &xs[i], &xs[i - j])?;
            c[i] = r_divide(ctx, &num, &den)?;
        }
    }
    let mut out = poly::constant::<QQ>(ctx, c[c.len() - 1].clone())?;
    for i in (0..c.len().saturating_sub(1)).rev() {
        let m1 = rational(ctx, BigInt::from(-1i64), BigInt::ONE)?;
        let lo = r_multiply(ctx, &xs[i], &m1)?;
        let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
        let linear = poly::make::<QQ>(ctx, vec![lo, one])?;
        let m = poly::mul::<QQ>(ctx, &out, &linear)?;
        let k = poly::constant::<QQ>(ctx, c[i].clone())?;
        out = poly::add::<QQ>(ctx, &m, &k)?;
    }
    Ok(out)
}

/// Σ cⱼ·pʲ as an expression (`pExpression`).
pub fn p_expression(store: &mut ExpressionStore, c: &[Rational], p: &str) -> Res<ExprId> {
    let s = store.symbol(p)?;
    let mut parts = vec![store.integer(BigInt::ZERO)?];
    for (j, v) in c.iter().enumerate() {
        let n = store.number(v.clone())?;
        parts.push(if j == 0 {
            n
        } else {
            let e = store.integer(BigInt::from(j as u64))?;
            let pw = store.pow(s, e)?;
            store.mul(&[n, pw])?
        });
    }
    store.add(&parts)
}

/// Σ cᵢ(p)·xⁱ as an expression (`bExpression`).
pub fn b_expression(store: &mut ExpressionStore, a: &[P], x: &str, p: &str) -> Res<ExprId> {
    let s = store.symbol(x)?;
    let mut parts = vec![store.integer(BigInt::ZERO)?];
    for (i, c) in a.iter().enumerate() {
        let e = p_expression(store, c, p)?;
        parts.push(if i == 0 {
            e
        } else {
            let k = store.integer(BigInt::from(i as u64))?;
            let pw = store.pow(s, k)?;
            store.mul(&[e, pw])?
        });
    }
    store.add(&parts)
}
