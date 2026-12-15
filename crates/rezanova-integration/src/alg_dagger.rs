// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L52 (PORT4 G15e): S† = K°⟨x, 1/r⟩† and R† = S†\[y\]/(Q) modulo p^N over GR(p^N, f), and the σ-semilinear Frobenius
//! lift of Cai–Keller (arXiv 2610.33970, Prop. 4.3; Tuitman 2017 Thm 2.6) with x ↦ x^p, computed exactly.
//!
//! **Finite sums.** Modulo p^N an overconvergent element has finitely many nonzero terms, so S†/p^N is the ring of
//! finite sums Σⱼ cⱼ(x)/rʲ with deg cⱼ < deg r for j ≥ 1 (c₀ any polynomial); r has a unit leading coefficient, so
//! Euclid's division by r is exact over GR and normalizes products from the highest pole order down. No pole order is
//! ever truncated: a term disappears only when its coefficients vanish modulo p^N. R† adds y with Q(x, y) = 0.
//!
//! **The lift.** σ is GR's Frobenius automorphism (L46). F(x) = x^p, F(1/r) = α with r^σ(x^p)·α = 1, and F(y) = β
//! with Q^σ(x^p, β) = 0, β ≡ y^p: Newton's steps α ← α(2 − r^σ(x^p)α), β ← β − Q^σ(x^p, β)·s^σ(x^p, β)·g^σ(x^p)·α^m,
//! where s·∂Q/∂y ≡ Δ (mod Q) and r^m = g·Δ (CK Lemma 3.1); each step doubles the precision, and both equations are
//! checked exactly at the end, so the lift is certified by its identities alone. F is σ-semilinear: a coefficient c
//! becomes σ(c).
//!
//! **Pullbacks** (CK Alg. 4.14 and eq. (3)): F*(Σ wᵢηᵢ·dx/r) = Σⱼ Tⱼ·ηⱼ·dx/r with
//! Tⱼ = r·p·x^(p−1)·α·Σᵢ wᵢ^σ(x^p)·F(ηᵢ)ⱼ, F(ηᵢ) = Σₖ F(W⁰ᵢₖ)·βᵏ rewritten in η through Y.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Ring;
use crate::gr::{Frobenius, Gr, GrE};
use crate::poly::{Poly, PolyRing};

const FAIL: Code = Code::VerificationFailed;

/// A polynomial over GR.
pub type GP = Poly<GrE>;

/// An element of S†/p^N: `c[j]` is the coefficient of 1/rʲ.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Series {
    /// The coefficients by pole order (trailing zeros trimmed).
    pub c: Vec<GP>,
}

/// S†/p^N for one r.
#[derive(Clone, Debug)]
pub struct Dagger {
    /// GR\[x\].
    pub x: PolyRing<Gr>,
    /// r over GR.
    pub r: GP,
    lc_inverse: GrE,
}

impl Dagger {
    /// S†/p^N for r (a unit leading coefficient required).
    pub fn new(ctx: &mut Ctx, x: PolyRing<Gr>, r: GP) -> Res<Dagger> {
        demand(r.degree() >= 1, FAIL, "deg r ≥ 1")?;
        let lc = x.leading(&r)?;
        demand(x.base.is_unit(&lc), FAIL, "lc(r) a unit at 𝔭")?;
        let lc_inverse = x.base.inverse(ctx, &lc)?;
        Ok(Dagger { x, r, lc_inverse })
    }

    /// GR.
    pub fn gr(&self) -> &Gr {
        &self.x.base
    }

    /// deg r.
    pub fn d(&self) -> usize {
        self.r.degree() as usize
    }

    /// a = q·r + rem with deg rem < deg r.
    pub fn divide(&self, ctx: &mut Ctx, a: &GP) -> Res<(GP, GP)> {
        divide_unit(ctx, &self.x, a, &self.r, &self.lc_inverse)
    }

    /// The finite-sum normal form (module docs).
    pub fn norm(&self, ctx: &mut Ctx, mut s: Series) -> Res<Series> {
        let d = self.d() as isize;
        for j in (1..s.c.len()).rev() {
            if s.c[j].degree() < d {
                continue;
            }
            let (q, rem) = self.divide(ctx, &s.c[j])?;
            s.c[j] = rem;
            s.c[j - 1] = self.x.add(ctx, &s.c[j - 1], &q)?;
        }
        while s.c.last().is_some_and(Poly::is_zero) {
            s.c.pop();
        }
        Ok(s)
    }

    /// A polynomial as a series.
    pub fn poly(&self, p: GP) -> Series {
        if p.is_zero() {
            return Series::default();
        }
        Series { c: vec![p] }
    }

    /// 1/r^k.
    pub fn pole(&self, k: usize) -> Series {
        let mut c = vec![self.x.zero(); k + 1];
        c[k] = self.x.one();
        Series { c }
    }

    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, a: &Series, b: &Series) -> Res<Series> {
        let n = a.c.len().max(b.c.len());
        let mut c = Vec::with_capacity(n);
        for j in 0..n {
            let z = self.x.zero();
            let u = a.c.get(j).unwrap_or(&z);
            let v = b.c.get(j).unwrap_or(&z);
            c.push(self.x.add(ctx, u, v)?);
        }
        self.norm(ctx, Series { c })
    }

    /// −a.
    pub fn neg(&self, ctx: &mut Ctx, a: &Series) -> Res<Series> {
        let c = a.c.iter().map(|p| self.x.neg(ctx, p)).collect::<Res<Vec<_>>>()?;
        Ok(Series { c })
    }

    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, a: &Series, b: &Series) -> Res<Series> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }

    /// a·b.
    pub fn mul(&self, ctx: &mut Ctx, a: &Series, b: &Series) -> Res<Series> {
        if a.c.is_empty() || b.c.is_empty() {
            return Ok(Series::default());
        }
        let mut c = vec![self.x.zero(); a.c.len() + b.c.len() - 1];
        for (i, u) in a.c.iter().enumerate() {
            if u.is_zero() {
                continue;
            }
            for (j, v) in b.c.iter().enumerate() {
                if v.is_zero() {
                    continue;
                }
                let t = self.x.mul(ctx, u, v)?;
                c[i + j] = self.x.add(ctx, &c[i + j], &t)?;
            }
        }
        self.norm(ctx, Series { c })
    }

    /// a·p for a polynomial p.
    pub fn times_poly(&self, ctx: &mut Ctx, a: &Series, p: &GP) -> Res<Series> {
        let s = self.poly(p.clone());
        self.mul(ctx, a, &s)
    }

    /// a^e.
    pub fn power(&self, ctx: &mut Ctx, a: &Series, e: u64) -> Res<Series> {
        let mut out = self.poly(self.x.one());
        for _ in 0..e {
            out = self.mul(ctx, &out, a)?;
        }
        Ok(out)
    }
}

/// A quotient and a remainder.
pub type QuotientRemainder<E> = (Poly<E>, Poly<E>);

/// a = q·b + rem over a ring, b with a unit leading coefficient whose inverse is `lc_inverse`.
pub fn divide_unit<R: Ring>(
    ctx: &mut Ctx,
    x: &PolyRing<R>,
    a: &Poly<R::E>,
    b: &Poly<R::E>,
    lc_inverse: &R::E,
) -> Res<QuotientRemainder<R::E>> {
    let db = b.degree();
    demand(db >= 0, FAIL, "a nonzero divisor")?;
    let db = db as usize;
    let mut r: Vec<R::E> = a.coefficients().to_vec();
    if r.len() <= db {
        return Ok((x.zero(), a.clone()));
    }
    let mut q = vec![x.base.zero(); r.len() - db];
    for i in (db..r.len()).rev() {
        if x.base.is_zero(&r[i]) {
            continue;
        }
        let c = x.base.mul(ctx, &r[i], lc_inverse)?;
        for (k, bk) in b.coefficients().iter().enumerate() {
            let t = x.base.mul(ctx, &c, bk)?;
            r[i - db + k] = x.base.sub(ctx, &r[i - db + k], &t)?;
        }
        q[i - db] = c;
    }
    r.truncate(db);
    Ok((x.make(ctx, q)?, x.make(ctx, r)?))
}

/// σ^k(p)(x^e): the coefficients through σ^k, then x ↦ x^e.
pub fn twist(ctx: &mut Ctx, x: &PolyRing<Gr>, frob: &Frobenius, p: &GP, k: usize, e: u64) -> Res<GP> {
    let gr = &x.base;
    let mut c = vec![gr.zero(); (p.coefficients().len().max(1) - 1) * e as usize + 1];
    for (i, v) in p.coefficients().iter().enumerate() {
        c[i * e as usize] = frob.apply(ctx, gr, v, k)?;
    }
    x.make(ctx, c)
}

/// R†/p^N: Q = Yⁿ + Σ qₖYᵏ over GR\[x\].
#[derive(Clone, Debug)]
pub struct Algebra {
    /// S†.
    pub s: Dagger,
    /// qₖ.
    pub q: Vec<GP>,
}

impl Algebra {
    /// n.
    pub fn n(&self) -> usize {
        self.q.len()
    }

    /// 0.
    pub fn zero(&self) -> Vec<Series> {
        vec![Series::default(); self.n()]
    }

    /// A series as an element.
    pub fn constant(&self, a: Series) -> Vec<Series> {
        let mut out = self.zero();
        out[0] = a;
        out
    }

    /// y.
    pub fn y(&self) -> Vec<Series> {
        let mut out = self.zero();
        out[1] = self.s.poly(self.s.x.one());
        out
    }

    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, a: &[Series], b: &[Series]) -> Res<Vec<Series>> {
        a.iter().zip(b).map(|(u, v)| self.s.add(ctx, u, v)).collect()
    }

    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, a: &[Series], b: &[Series]) -> Res<Vec<Series>> {
        a.iter().zip(b).map(|(u, v)| self.s.sub(ctx, u, v)).collect()
    }

    /// s·a for a series s.
    pub fn scale(&self, ctx: &mut Ctx, s: &Series, a: &[Series]) -> Res<Vec<Series>> {
        a.iter().map(|u| self.s.mul(ctx, s, u)).collect()
    }

    /// a·b modulo Q.
    pub fn mul(&self, ctx: &mut Ctx, a: &[Series], b: &[Series]) -> Res<Vec<Series>> {
        let n = self.n();
        let mut prod = vec![Series::default(); 2 * n - 1];
        for i in 0..n {
            if a[i].c.is_empty() {
                continue;
            }
            for j in 0..n {
                if b[j].c.is_empty() {
                    continue;
                }
                let t = self.s.mul(ctx, &a[i], &b[j])?;
                prod[i + j] = self.s.add(ctx, &prod[i + j], &t)?;
            }
        }
        for k in (n..2 * n - 1).rev() {
            let c = core::mem::take(&mut prod[k]);
            if c.c.is_empty() {
                continue;
            }
            for (i, qi) in self.q.iter().enumerate() {
                if qi.is_zero() {
                    continue;
                }
                let t = self.s.times_poly(ctx, &c, qi)?;
                prod[k - n + i] = self.s.sub(ctx, &prod[k - n + i], &t)?;
            }
        }
        prod.truncate(n);
        Ok(prod)
    }

    /// a^e by squaring.
    pub fn power(&self, ctx: &mut Ctx, a: &[Series], e: u64) -> Res<Vec<Series>> {
        let mut out = self.constant(self.s.poly(self.s.x.one()));
        let mut base = a.to_vec();
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                out = self.mul(ctx, &out, &base)?;
            }
            e >>= 1;
            if e > 0 {
                base = self.mul(ctx, &base, &base)?;
            }
        }
        Ok(out)
    }
}

/// F(1/r) and F(y) (module docs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lift {
    /// α = F(1/r).
    pub alpha: Series,
    /// β = F(y), in y's powers.
    pub beta: Vec<Series>,
}

/// Newton's data for β: s (in y's powers), g and m (module docs), over GR.
#[derive(Clone, Debug)]
pub struct NewtonData {
    /// s = Σ sₖyᵏ.
    pub s: Vec<GP>,
    /// g.
    pub g: GP,
    /// m.
    pub m: u64,
}

/// Q^σ(x^p, b) for b in R†.
fn q_at(ctx: &mut Ctx, a: &Algebra, qs: &[GP], b: &[Series]) -> Res<Vec<Series>> {
    let n = a.n();
    let mut out = a.power(ctx, b, n as u64)?;
    let mut bk = a.constant(a.s.poly(a.s.x.one()));
    for q in qs {
        let t = a.scale(ctx, &a.s.poly(q.clone()), &bk)?;
        out = a.add(ctx, &out, &t)?;
        bk = a.mul(ctx, &bk, b)?;
    }
    Ok(out)
}

/// The lift modulo p^N (module docs), checked.
pub fn lift(ctx: &mut Ctx, a: &Algebra, frob: &Frobenius, newton: &NewtonData, p: u64, level: u32) -> Res<Lift> {
    let s = &a.s;
    let x = &s.x;
    let n = a.n();
    let r_sigma = twist(ctx, x, frob, &s.r, 1, p)?;
    let rs = s.poly(r_sigma);
    let q_sigma: Vec<GP> = a.q.iter().map(|q| twist(ctx, x, frob, q, 1, p)).collect::<Res<_>>()?;
    let s_sigma: Vec<GP> = newton
        .s
        .iter()
        .map(|q| twist(ctx, x, frob, q, 1, p))
        .collect::<Res<_>>()?;
    let g_sigma = s.poly(twist(ctx, x, frob, &newton.g, 1, p)?);
    let mut alpha = s.pole(p as usize);
    let mut beta = a.power(ctx, &a.y(), p)?;
    let two_e = x.base.of_integer(ctx, &BigInt::from(2u64))?;
    let two = s.poly(x.constant(ctx, two_e)?);
    let mut precision = 1u32;
    let mut steps = 0;
    while precision < level {
        precision = precision.saturating_mul(2);
        steps += 1;
    }
    for _ in 0..=steps {
        let qb = q_at(ctx, a, &q_sigma, &beta)?;
        let mut sb = a.zero();
        let mut bk = a.constant(s.poly(x.one()));
        for sk in &s_sigma {
            let t = a.scale(ctx, &s.poly(sk.clone()), &bk)?;
            sb = a.add(ctx, &sb, &t)?;
            bk = a.mul(ctx, &bk, &beta)?;
        }
        let am = s.power(ctx, &alpha, newton.m)?;
        let ga = s.mul(ctx, &g_sigma, &am)?;
        let corr = a.mul(ctx, &qb, &sb)?;
        let corr = a.scale(ctx, &ga, &corr)?;
        beta = a.sub(ctx, &beta, &corr)?;
        let ra = s.mul(ctx, &rs, &alpha)?;
        let t = s.sub(ctx, &two, &ra)?;
        alpha = s.mul(ctx, &alpha, &t)?;
    }
    let check = s.mul(ctx, &rs, &alpha)?;
    demand(check == s.poly(x.one()), FAIL, "r^σ(x^p)·F(1/r) = 1")?;
    let qb = q_at(ctx, a, &q_sigma, &beta)?;
    demand(qb.iter().all(|c| c.c.is_empty()), FAIL, "Q^σ(x^p, F(y)) = 0")?;
    let _ = n;
    Ok(Lift { alpha, beta })
}

#[cfg(test)]
mod tests;
