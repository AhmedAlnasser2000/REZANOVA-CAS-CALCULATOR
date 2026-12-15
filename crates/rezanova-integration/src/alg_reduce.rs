// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L54 (PORT4 G15e): the reduction of a form to the de Rham basis (Cai–Keller, arXiv 2610.33970, Alg. 5.11 with
//! Prop. 5.1) over any field (exact over Q in tests, p-adic in the producer), and the exact differential of a
//! function given as a finite sum, which replay uses to check F*ωᵢ = dfᵢ + Σ Aᵢⱼωⱼ.
//!
//! A form is Σ_l Σᵢ e\[l\]\[i\]·ηᵢ·dx/r^(l+1) (deg < deg r for l ≥ 1); a function is Σ_l Σᵢ v\[l\]\[i\]·ηᵢ/r^l.
//! d(v·ηᵢ/r^l) contributes \[r·v′ + (M⁰ − l·r′)·v\]·η·dx/r^(l+1) (Prop. 5.1 (1)).
//!
//! **Finite reduction** (l from the top down to 1): v solves (M⁰ − l·r′)·v ≡ w (mod r) with deg v < deg r (the map on
//! (F\[x\]/(r))ⁿ inverted once per l, Remark 5.13), and u = (w − (M⁰ − l·r′)·v − r·v′)/r joins level l − 1.
//! **Infinite reduction** (L51) on x^δ·w₀ down to the box of E₀ ∩ E∞, then back by x^(−δ). **Final**: the
//! coordinates in the basis by its inverse; the exact part's coefficients give f_end. The sum f = f₀ + f∞ + f_end and
//! the coefficients a with ω = df + Σ_(i≤m) aᵢωᵢ are returned.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman_model::Model;
use crate::alg_dagger::divide_unit;
use crate::alg_de_rham::{DeRham, Laurent, at, reduce_infinity, top};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Poly, PolyRing};

const FAIL: Code = Code::VerificationFailed;

/// A form or a function as a finite sum by pole order (module docs).
pub type Sum<E> = Vec<Vec<Poly<E>>>;

/// The reduction's output (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Reduction<E> {
    /// The basis coordinates of the remainder (the first m are the cohomology coordinates).
    pub a: Vec<E>,
    /// f by pole order (f\[0\] polynomial: f∞ + f_end; f\[l\] the finite part over r^l).
    pub f: Sum<E>,
}

/// A matrix inverse (exact or p-adic, the caller's choice).
pub type Inverter<'a, F> = &'a dyn Fn(&mut Ctx, &[Vec<<F as Ring>::E>]) -> Res<Vec<Vec<<F as Ring>::E>>>;

/// The context: the model and basis over F, and r′.
pub struct Reducer<'a, F: Field> {
    /// F.
    pub f: &'a F,
    /// F\[x\].
    pub x: PolyRing<F>,
    /// The model over F.
    pub model: &'a Model<F::E>,
    /// The basis over F.
    pub de_rham: &'a DeRham<F::E>,
    /// r′.
    pub dr: Poly<F::E>,
    /// 1/lc(r).
    pub lc_inverse: F::E,
    /// The inverses of v ↦ (M⁰ − l·r′)·v mod r, by l (built on demand).
    pub tables: Vec<Option<Vec<Vec<F::E>>>>,
}

impl<'a, F: Field + Clone> Reducer<'a, F> {
    /// The context for a model and basis over F.
    pub fn new(ctx: &mut Ctx, f: &'a F, model: &'a Model<F::E>, de_rham: &'a DeRham<F::E>) -> Res<Self> {
        let x = PolyRing::new(f.clone(), "x")?;
        let dr = x.derivative(ctx, &model.r)?;
        let lc = x.leading(&model.r)?;
        let lc_inverse = f.inverse(ctx, &lc)?;
        Ok(Reducer {
            f,
            x,
            model,
            de_rham,
            dr,
            lc_inverse,
            tables: Vec::new(),
        })
    }

    fn rem(&self, ctx: &mut Ctx, a: &Poly<F::E>) -> Res<Poly<F::E>> {
        Ok(divide_unit(ctx, &self.x, a, &self.model.r, &self.lc_inverse)?.1)
    }

    /// (M⁰ − l·r′)·v, not reduced.
    fn apply(&self, ctx: &mut Ctx, l: u64, v: &[Poly<F::E>]) -> Res<Vec<Poly<F::E>>> {
        let n = self.model.n;
        let le = self.f.of_integer(ctx, &BigInt::from(l))?;
        let ldr = self.x.scale(ctx, &self.dr, &le)?;
        let mut out = vec![self.x.zero(); n];
        for a in 0..n {
            for (i, vi) in v.iter().enumerate() {
                if vi.is_zero() {
                    continue;
                }
                let mut coefficient = self.model.m0[a][i].clone();
                if a == i {
                    coefficient = self.x.sub(ctx, &coefficient, &ldr)?;
                }
                let t = self.x.mul(ctx, &coefficient, vi)?;
                out[a] = self.x.add(ctx, &out[a], &t)?;
            }
        }
        Ok(out)
    }

    fn table(&mut self, ctx: &mut Ctx, l: u64, invert: Inverter<'_, F>) -> Res<Vec<Vec<F::E>>> {
        let li = l as usize;
        if self.tables.len() <= li {
            self.tables.resize(li + 1, None);
        }
        if let Some(t) = &self.tables[li] {
            return Ok(t.clone());
        }
        let n = self.model.n;
        let d = self.de_rham.degr;
        let mut columns = Vec::with_capacity(n * d);
        for i in 0..n {
            for t in 0..d {
                let mut v = vec![self.x.zero(); n];
                v[i] = self.x.monomial(ctx, self.f.one(), t)?;
                let image = self.apply(ctx, l, &v)?;
                let mut col = Vec::with_capacity(n * d);
                for p in &image {
                    let r = self.rem(ctx, p)?;
                    for s in 0..d {
                        col.push(r.coefficient(s).cloned().unwrap_or_else(|| self.f.zero()));
                    }
                }
                columns.push(col);
            }
        }
        let m: Vec<Vec<F::E>> = (0..n * d)
            .map(|r| columns.iter().map(|c| c[r].clone()).collect())
            .collect();
        let inv = invert(ctx, &m)?;
        self.tables[li] = Some(inv.clone());
        Ok(inv)
    }

    /// Reduces a form (module docs).
    pub fn reduce(&mut self, ctx: &mut Ctx, form: &Sum<F::E>, invert: Inverter<'_, F>) -> Res<Reduction<F::E>> {
        let n = self.model.n;
        let d = self.de_rham.degr;
        let mut e: Sum<F::E> = form.clone();
        if e.is_empty() {
            e.push(vec![self.x.zero(); n]);
        }
        let top_l = e.len() - 1;
        let mut f: Sum<F::E> = vec![vec![self.x.zero(); n]; top_l + 1];
        for l in (1..=top_l).rev() {
            let w = e[l].clone();
            if w.iter().all(Poly::is_zero) {
                continue;
            }
            let inv = self.table(ctx, l as u64, invert)?;
            let mut flat = Vec::with_capacity(n * d);
            for p in &w {
                let r = self.rem(ctx, p)?;
                for s in 0..d {
                    flat.push(r.coefficient(s).cloned().unwrap_or_else(|| self.f.zero()));
                }
            }
            let mut v = Vec::with_capacity(n);
            for i in 0..n {
                let mut cs = Vec::with_capacity(d);
                for s in 0..d {
                    let mut acc = self.f.zero();
                    for (k, fk) in flat.iter().enumerate() {
                        let t = self.f.mul(ctx, &inv[i * d + s][k], fk)?;
                        acc = self.f.add(ctx, &acc, &t)?;
                    }
                    cs.push(acc);
                }
                v.push(self.x.make(ctx, cs)?);
            }
            let image = self.apply(ctx, l as u64, &v)?;
            for i in 0..n {
                let dv = self.x.derivative(ctx, &v[i])?;
                let rdv = self.x.mul(ctx, &self.model.r, &dv)?;
                let num = self.x.sub(ctx, &w[i], &image[i])?;
                let num = self.x.sub(ctx, &num, &rdv)?;
                let (q, rem) = divide_unit(ctx, &self.x, &num, &self.model.r, &self.lc_inverse)?;
                demand(rem.is_zero(), FAIL, "the finite reduction divides by r")?;
                e[l - 1][i] = self.x.add(ctx, &e[l - 1][i], &q)?;
            }
            f[l] = v;
        }
        // Infinite reduction on x^δ·w₀.
        let m = self.model;
        let mut w: Vec<Laurent<F::E>> = (0..n)
            .map(|i| Laurent {
                low: m.weights[i] as isize,
                c: e[0][i].coefficients().to_vec(),
            })
            .collect();
        let stop = d as isize - 2 + self.de_rham.dmax as isize;
        let fun = reduce_infinity(ctx, self.f, m, &mut w, stop)?;
        for i in 0..n {
            if fun[i].c.is_empty() {
                continue;
            }
            demand(fun[i].low >= 0, FAIL, "f∞ polynomial")?;
            let mut cs = vec![self.f.zero(); fun[i].low as usize];
            cs.extend(fun[i].c.iter().cloned());
            let p = self.x.make(ctx, cs)?;
            f[0][i] = self.x.add(ctx, &f[0][i], &p)?;
        }
        // Back to b⁰ and the monomial coordinates.
        let ne = self.de_rham.monomials.len();
        let mut coords = vec![self.f.zero(); ne];
        for i in 0..n {
            if w[i].c.is_empty() {
                continue;
            }
            let lo = w[i].low - m.weights[i] as isize;
            demand(lo >= 0, FAIL, "the remainder lies in E₀")?;
            for k in lo..=(top(&w[i]) - m.weights[i] as isize) {
                let c = at(self.f, &w[i], k + m.weights[i] as isize);
                if self.f.is_zero(&c) {
                    continue;
                }
                let Some(pos) = self
                    .de_rham
                    .monomials
                    .iter()
                    .position(|&(a, b)| a == i && b as isize == k)
                else {
                    return crate::execution::fail(FAIL, "the remainder lies in E₀ ∩ E∞");
                };
                coords[pos] = c;
            }
        }
        let mut a = Vec::with_capacity(ne);
        for row in &self.de_rham.inverse {
            let mut acc = self.f.zero();
            for (cij, c) in row.iter().zip(&coords) {
                let t = self.f.mul(ctx, cij, c)?;
                acc = self.f.add(ctx, &acc, &t)?;
            }
            a.push(acc);
        }
        for (k, &(i, j)) in self.de_rham.functions.iter().enumerate() {
            let coefficient = &a[self.de_rham.m + k];
            if self.f.is_zero(coefficient) {
                continue;
            }
            let g = self.x.monomial(ctx, coefficient.clone(), j)?;
            f[0][i] = self.x.add(ctx, &f[0][i], &g)?;
        }
        Ok(Reduction { a, f })
    }
}

/// d(f) for a function Σ_l v\[l\]·η/r^l, as a form (module docs); exact over any ring with r's leading coefficient a
/// unit (its inverse given), normalized so deg < deg r above level 0.
pub fn differential<R: Ring>(
    ctx: &mut Ctx,
    x: &PolyRing<R>,
    model: &Model<R::E>,
    lc_inverse: &R::E,
    f: &Sum<R::E>,
) -> Res<Sum<R::E>> {
    let n = model.n;
    let dr = x.derivative(ctx, &model.r)?;
    let mut out: Sum<R::E> = vec![vec![x.zero(); n]; f.len() + 1];
    for (l, v) in f.iter().enumerate() {
        let le = x.base.of_integer(ctx, &BigInt::from(l as u64))?;
        let ldr = x.scale(ctx, &dr, &le)?;
        for i in 0..n {
            if v[i].is_zero() {
                continue;
            }
            let dv = x.derivative(ctx, &v[i])?;
            let rdv = x.mul(ctx, &model.r, &dv)?;
            out[l][i] = x.add(ctx, &out[l][i], &rdv)?;
            for a in 0..n {
                let mut coefficient = model.m0[a][i].clone();
                if a == i {
                    coefficient = x.sub(ctx, &coefficient, &ldr)?;
                }
                let t = x.mul(ctx, &coefficient, &v[i])?;
                out[l][a] = x.add(ctx, &out[l][a], &t)?;
            }
        }
    }
    normalize(ctx, x, &model.r, lc_inverse, out)
}

/// The normal form of a finite-sum form: deg < deg r above level 0, carried down; trailing zero levels dropped.
pub fn normalize<R: Ring>(
    ctx: &mut Ctx,
    x: &PolyRing<R>,
    r: &Poly<R::E>,
    lc_inverse: &R::E,
    mut s: Sum<R::E>,
) -> Res<Sum<R::E>> {
    let d = r.degree();
    for l in (1..s.len()).rev() {
        for i in 0..s[l].len() {
            if s[l][i].degree() < d {
                continue;
            }
            let (q, rem) = divide_unit(ctx, x, &s[l][i], r, lc_inverse)?;
            s[l][i] = rem;
            s[l - 1][i] = x.add(ctx, &s[l - 1][i], &q)?;
        }
    }
    while s.len() > 1 && s.last().is_some_and(|v| v.iter().all(Poly::is_zero)) {
        s.pop();
    }
    Ok(s)
}

#[cfg(test)]
mod tests;
