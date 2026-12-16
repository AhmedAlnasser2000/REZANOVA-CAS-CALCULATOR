// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L55 (PORT4 G15e): the Frobenius matrix on H¹_dR(X) and its correction functions (Cai–Keller, arXiv 2610.33970,
//! Alg. 6.17), the producer's side: F_σ*ωᵢ = dfᵢ + Σⱼ (A_σ)ᵢⱼωⱼ for the 2g basis forms, and A_q = σ^(f−1)(A_σ)⋯A_σ.
//!
//! The model and the basis (exact over the constant field) are mapped into the p-adic field of L53; each basis
//! vector is scaled by a power of p to be integral and primitive (so its pullback is integral). The lift (L52) runs in
//! GR(p^N); each pullback Tⱼ = r·p·x^(p−1)·α·Σᵢ wᵢ^σ(x^p)·F(ηᵢ)ⱼ (F(ηᵢ) = Σₖ F(W⁰ᵢₖ)βᵏ, rewritten in η by Y) is a
//! finite sum, read into the p-adic field and reduced (L54). The coordinates beyond 2g must vanish (the second kind
//! is kept by F, CK Remark 5.7); they are returned so the caller can check them at its precision.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman_model::Model;
use crate::alg_dagger::{Algebra, Dagger, GP, Lift, NewtonData, Series, lift, twist};
use crate::alg_de_rham::DeRham;
use crate::alg_padic::{Pa, PaField, inverse};
use crate::alg_reduce::{Reducer, Sum};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::gr::{Frobenius, Gr, GrE};
use crate::poly::{Poly, PolyRing};
use crate::rational_function::Fraction;

const FAIL: Code = Code::VerificationFailed;

/// A map from the constant field into the p-adic field.
pub type Embed<'a, E> = &'a dyn Fn(&mut Ctx, &E) -> Res<Pa>;

fn map_poly<E>(ctx: &mut Ctx, x: &PolyRing<PaField>, p: &Poly<E>, map: Embed<'_, E>) -> Res<Poly<Pa>> {
    let cs = p.coefficients().iter().map(|c| map(ctx, c)).collect::<Res<Vec<_>>>()?;
    x.make(ctx, cs)
}

/// The model in the p-adic field (W⁰ is not needed there and is left empty).
pub fn map_model<E>(ctx: &mut Ctx, f: &PaField, m: &Model<E>, map: Embed<'_, E>) -> Res<Model<Pa>> {
    let x = PolyRing::new(f.clone(), "x")?;
    let polys = |ctx: &mut Ctx, v: &[Poly<E>]| v.iter().map(|p| map_poly(ctx, &x, p, map)).collect::<Res<Vec<_>>>();
    let mut powers = Vec::with_capacity(m.powers.len());
    for row in &m.powers {
        powers.push(polys(ctx, row)?);
    }
    let mut m0 = Vec::with_capacity(m.n);
    for row in &m.m0 {
        m0.push(polys(ctx, row)?);
    }
    let mut ginf = Vec::with_capacity(m.n);
    for row in &m.ginf {
        ginf.push(row.iter().map(|c| map(ctx, c)).collect::<Res<Vec<_>>>()?);
    }
    Ok(Model {
        n: m.n,
        weights: m.weights.clone(),
        genus: m.genus,
        one: m.one,
        y: m.y.iter().map(|c| map(ctx, c)).collect::<Res<Vec<_>>>()?,
        powers,
        q: polys(ctx, &m.q)?,
        w0: Vec::<Vec<Fraction<Pa>>>::new(),
        disc: map_poly(ctx, &x, &m.disc, map)?,
        r: map_poly(ctx, &x, &m.r, map)?,
        m0,
        ginf,
    })
}

/// The basis in the p-adic field, each vector scaled by p^(−v) (v its least valuation) to be integral and primitive;
/// the inverse's rows are scaled back. Returns the basis and the scales v.
pub fn map_de_rham<E>(ctx: &mut Ctx, f: &PaField, d: &DeRham<E>, map: Embed<'_, E>) -> Res<(DeRham<Pa>, Vec<i64>)> {
    let mut basis = Vec::with_capacity(d.basis.len());
    let mut scales = Vec::with_capacity(d.basis.len());
    for v in &d.basis {
        let mapped = v.iter().map(|c| map(ctx, c)).collect::<Res<Vec<_>>>()?;
        let low = mapped.iter().filter_map(|c| f.valuation(c)).min().unwrap_or(0);
        let shift = Pa { e: -low, u: f.gr.one() };
        let scaled = mapped.iter().map(|c| f.mul(ctx, c, &shift)).collect::<Res<Vec<_>>>()?;
        basis.push(scaled);
        scales.push(low);
    }
    let mut inv = Vec::with_capacity(d.inverse.len());
    for (row, &low) in d.inverse.iter().zip(&scales) {
        let back = Pa { e: low, u: f.gr.one() };
        let mapped = row.iter().map(|c| map(ctx, c)).collect::<Res<Vec<_>>>()?;
        inv.push(mapped.iter().map(|c| f.mul(ctx, c, &back)).collect::<Res<Vec<_>>>()?);
    }
    Ok((
        DeRham {
            degr: d.degr,
            dmax: d.dmax,
            monomials: d.monomials.clone(),
            functions: d.functions.clone(),
            g: d.g,
            m: d.m,
            basis,
            inverse: inv,
        },
        scales,
    ))
}

/// GR(p^W) → GR(p^N) by reducing coordinates (the same φ̃ modulo p^N).
pub fn down(ctx: &mut Ctx, low: &Gr, a: &GrE) -> Res<GrE> {
    low.from_poly(ctx, &a.0)
}

/// GR(p^N) → the p-adic field (coordinates read as integers).
pub fn up(ctx: &mut Ctx, f: &PaField, a: &GrE) -> Res<Pa> {
    let u = f.gr.from_poly(ctx, &a.0)?;
    f.of_gr(ctx, &u)
}

fn integral_poly(ctx: &mut Ctx, f: &PaField, low: &PolyRing<Gr>, p: &Poly<Pa>) -> Res<GP> {
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let g = f.to_gr(ctx, c)?;
        cs.push(down(ctx, &low.base, &g)?);
    }
    low.make(ctx, cs)
}

/// The Frobenius data (module docs).
#[derive(Clone, Debug)]
pub struct FrobeniusData {
    /// A_σ (2g × 2g).
    pub a_sigma: Vec<Vec<Pa>>,
    /// The coordinates beyond 2g of each pullback (zero up to precision).
    pub third: Vec<Vec<Pa>>,
    /// The correction functions fᵢ (η-coordinates by pole order).
    pub f: Vec<Sum<Pa>>,
    /// The lift.
    pub lift: Lift,
}

/// The inputs at the prime: the model and basis over the p-adic field, and the integral data for the lift.
pub struct AtPrime<'a> {
    /// The p-adic field (GR(p^W)).
    pub f: &'a PaField,
    /// GR(p^N) for the lift.
    pub low: &'a Gr,
    /// σ on GR(p^N).
    pub frob: &'a Frobenius,
    /// σ on GR(p^W).
    pub frob_high: &'a Frobenius,
    /// The model.
    pub model: &'a Model<Pa>,
    /// The basis.
    pub de_rham: &'a DeRham<Pa>,
    /// W⁰ over r: (numerator, exponent).
    pub w0: &'a [Vec<(Poly<Pa>, u64)>],
    /// Newton's s, g, m.
    pub newton: (&'a [Poly<Pa>], &'a Poly<Pa>, u64),
}

/// The lift and the pullbacks F_σ*ωᵢ (i < 2g) as forms over GR(p^N): `out[i][l][j]` is the coefficient of
/// ηⱼ·dx/r^(l+1) (module docs).
#[allow(clippy::type_complexity)]
pub fn pullbacks(ctx: &mut Ctx, at: &AtPrime<'_>) -> Res<(Lift, Vec<Vec<Vec<GP>>>)> {
    let f = at.f;
    let m = at.model;
    let n = m.n;
    let p = f.gr.p();
    let level = at.low.level();
    let lx = PolyRing::new(at.low.clone(), "x")?;
    let r = integral_poly(ctx, f, &lx, &m.r)?;
    let s = Dagger::new(ctx, lx.clone(), r.clone())?;
    let q =
        m.q.iter()
            .map(|c| integral_poly(ctx, f, &lx, c))
            .collect::<Res<Vec<_>>>()?;
    let alg = Algebra { s: s.clone(), q };
    let nd = NewtonData {
        s: at
            .newton
            .0
            .iter()
            .map(|c| integral_poly(ctx, f, &lx, c))
            .collect::<Res<_>>()?,
        g: integral_poly(ctx, f, &lx, at.newton.1)?,
        m: at.newton.2,
    };
    let l = lift(ctx, &alg, at.frob, &nd, p, level)?;
    // β^k and F(ηᵢ) in η's coordinates.
    let mut betak = vec![alg.constant(s.poly(lx.one()))];
    for _ in 1..n {
        let last = betak.last().expect("a power");
        let next = alg.mul(ctx, last, &l.beta)?;
        betak.push(next);
    }
    let ypow: Vec<Vec<GP>> = m.powers[..n]
        .iter()
        .map(|row| {
            row.iter()
                .map(|c| integral_poly(ctx, f, &lx, c))
                .collect::<Res<Vec<_>>>()
        })
        .collect::<Res<_>>()?;
    let max_a = at.w0.iter().flatten().map(|(_, a)| *a).max().unwrap_or(0);
    let mut alpha_pow = vec![s.poly(lx.one())];
    for _ in 0..max_a.max(1) + 1 {
        let last = alpha_pow.last().expect("a power");
        let next = s.mul(ctx, last, &l.alpha)?;
        alpha_pow.push(next);
    }
    let mut feta: Vec<Vec<Series>> = Vec::with_capacity(n);
    for i in 0..n {
        // In y's powers first.
        let mut ycoords = vec![Series::default(); n];
        for k in 0..n {
            let (num, a) = &at.w0[i][k];
            if num.is_zero() {
                continue;
            }
            let num = integral_poly(ctx, f, &lx, num)?;
            let tw = twist(ctx, &lx, at.frob, &num, 1, p)?;
            let coefficient = s.times_poly(ctx, &alpha_pow[*a as usize], &tw)?;
            for (lidx, b) in betak[k].iter().enumerate() {
                let t = s.mul(ctx, &coefficient, b)?;
                ycoords[lidx] = s.add(ctx, &ycoords[lidx], &t)?;
            }
        }
        let mut eta = vec![Series::default(); n];
        for (lidx, yc) in ycoords.iter().enumerate() {
            if yc.c.is_empty() {
                continue;
            }
            for (j, e) in eta.iter_mut().enumerate() {
                let t = s.times_poly(ctx, yc, &ypow[lidx][j])?;
                *e = s.add(ctx, e, &t)?;
            }
        }
        feta.push(eta);
    }
    // p·x^(p−1)·r·α.
    let mut cs = vec![lx.base.zero(); p as usize];
    cs[p as usize - 1] = lx.base.of_integer(ctx, &BigInt::from(p))?;
    let pxp = lx.make(ctx, cs)?;
    let pr = lx.mul(ctx, &pxp, &r)?;
    let factor = s.times_poly(ctx, &l.alpha, &pr)?;
    let g2 = 2 * at.de_rham.g;
    let mut out = Vec::with_capacity(g2);
    for i in 0..g2 {
        // wᵢ in GR(p^N) from the (integral) basis vector.
        let mut w = vec![lx.zero(); n];
        for (t, &(k, j)) in at.de_rham.monomials.iter().enumerate() {
            let c = &at.de_rham.basis[i][t];
            if f.is_zero(c) {
                continue;
            }
            let g = f.to_gr(ctx, c)?;
            let g = down(ctx, at.low, &g)?;
            let mono = lx.monomial(ctx, g, j)?;
            w[k] = lx.add(ctx, &w[k], &mono)?;
        }
        let mut tj = vec![Series::default(); n];
        for k in 0..n {
            if w[k].is_zero() {
                continue;
            }
            let wt = twist(ctx, &lx, at.frob, &w[k], 1, p)?;
            for j in 0..n {
                let t = s.times_poly(ctx, &feta[k][j], &wt)?;
                tj[j] = s.add(ctx, &tj[j], &t)?;
            }
        }
        let mut form: Vec<Vec<GP>> = Vec::new();
        for (j, t) in tj.iter().enumerate() {
            let t = s.mul(ctx, t, &factor)?;
            for (lv, c) in t.c.iter().enumerate() {
                if form.len() <= lv {
                    form.resize(lv + 1, vec![lx.zero(); n]);
                }
                form[lv][j] = c.clone();
            }
        }
        if form.is_empty() {
            form.push(vec![lx.zero(); n]);
        }
        out.push(form);
    }
    Ok((l, out))
}

/// A_σ, the correction functions and the lift (module docs).
pub fn frobenius_data(ctx: &mut Ctx, at: &AtPrime<'_>) -> Res<FrobeniusData> {
    let f = at.f;
    let m = at.model;
    let n = m.n;
    let (l, forms) = pullbacks(ctx, at)?;
    let x = PolyRing::new(f.clone(), "x")?;
    let mut red = Reducer::new(ctx, f, m, at.de_rham)?;
    let invert = |ctx: &mut Ctx, a: &[Vec<Pa>]| inverse(ctx, f, a);
    let g2 = 2 * at.de_rham.g;
    let mut a_sigma = Vec::with_capacity(g2);
    let mut third = Vec::with_capacity(g2);
    let mut fs = Vec::with_capacity(g2);
    for gform in &forms {
        let mut form: Sum<Pa> = vec![vec![x.zero(); n]; gform.len()];
        for (lv, row) in gform.iter().enumerate() {
            for (j, c) in row.iter().enumerate() {
                let cs = c
                    .coefficients()
                    .iter()
                    .map(|v| up(ctx, f, v))
                    .collect::<Res<Vec<_>>>()?;
                form[lv][j] = x.make(ctx, cs)?;
            }
        }
        let out = red.reduce(ctx, &form, &invert)?;
        demand(out.a.len() >= at.de_rham.m, FAIL, "the reduction's coordinates")?;
        a_sigma.push(out.a[..g2].to_vec());
        third.push(out.a[g2..at.de_rham.m].to_vec());
        fs.push(out.f);
    }
    Ok(FrobeniusData {
        a_sigma,
        third,
        f: fs,
        lift: l,
    })
}

/// A_q = σ^(f−1)(A_σ)⋯σ(A_σ)·A_σ (CK eq. (7)).
pub fn a_q(ctx: &mut Ctx, f: &PaField, frob: &Frobenius, a: &[Vec<Pa>], fdeg: usize) -> Res<Vec<Vec<Pa>>> {
    let n = a.len();
    let mut b = a.to_vec();
    for k in 1..fdeg {
        let mut s = Vec::with_capacity(n);
        for row in a {
            s.push(row.iter().map(|v| f.sigma(ctx, frob, v, k)).collect::<Res<Vec<_>>>()?);
        }
        let mut next = vec![vec![f.zero(); n]; n];
        for i in 0..n {
            for kk in 0..n {
                for j in 0..n {
                    let t = f.mul(ctx, &s[i][kk], &b[kk][j])?;
                    next[i][j] = f.add(ctx, &next[i][j], &t)?;
                }
            }
        }
        b = next;
    }
    Ok(b)
}

/// The characteristic polynomial det(T − A) (Faddeev–LeVerrier; n < p so the divisions are by units), low first.
pub fn characteristic(ctx: &mut Ctx, f: &PaField, a: &[Vec<Pa>]) -> Res<Vec<Pa>> {
    let n = a.len();
    let mut coefficients = vec![f.zero(); n + 1];
    coefficients[n] = f.one();
    let mut mk = vec![vec![f.zero(); n]; n];
    let mut ck = f.one();
    for k in 1..=n {
        let mut next = vec![vec![f.zero(); n]; n];
        for i in 0..n {
            for kk in 0..n {
                for j in 0..n {
                    let t = f.mul(ctx, &a[i][kk], &mk[kk][j])?;
                    next[i][j] = f.add(ctx, &next[i][j], &t)?;
                }
            }
            next[i][i] = f.add(ctx, &next[i][i], &ck)?;
        }
        let mut tr = f.zero();
        for i in 0..n {
            for kk in 0..n {
                let t = f.mul(ctx, &a[i][kk], &next[kk][i])?;
                tr = f.add(ctx, &tr, &t)?;
            }
        }
        let kinv = f.of_integer(ctx, &BigInt::from(k as u64))?;
        let kinv = f.inverse(ctx, &kinv)?;
        let t = f.mul(ctx, &tr, &kinv)?;
        ck = f.neg(ctx, &t)?;
        coefficients[n - k] = ck.clone();
        mk = next;
    }
    Ok(coefficients)
}

#[cfg(test)]
mod tests;
