// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L56 (PORT4 G15e): Coleman integrals of a degree-zero divisor supported in good residue discs over unramified
//! extensions of K = Q_p (a degree-one prime of C′), the producer's side (Cai–Keller, arXiv 2610.33970, §6.3;
//! Balakrishnan–Tuitman, Math. Comp. 89 (2020), Alg. 3.7; the outside review's orbit formula, decision 40).
//!
//! **One solve.** D = Σ_O n_O·O over Galois orbits O of points P_O ∈ X(Q_(p^k)), with Σ n_O·k_O = 0. Frobenius
//! equivariance (∫_(FR)^(FP) ω = ∫_R^P F*ω = A·∫_R^P ω + f(P) − f(R)) summed over an orbit, with Galois equivariance
//! (∫_R^(σⁱP) ω = σⁱ∫_R^P ω for ω, R over K) and F(σⁱP) = σⁱF(P), gives
//! (I − A)·Tr ∫_R^P ω = Tr f(P) − k·f(R) − Tr ∫_(σP)^(F P) ω − k·∫_(F R)^R ω. Summed with the multiplicities, every
//! base-point term carries Σ n_O·k_O = 0, so ∫_D ω = (I − A)⁻¹·Σ_O n_O·Tr(f(P_O) − ∫_(σP_O)^(F P_O) ω), one solve
//! per divisor. F(P) = (x^p, the root of Q(x^p, Y) ≡ y^p) and σP lie in the same disc, so the last integral is tiny.
//!
//! **Tiny integrals** (CK Alg. 6.10, Prop. 7.3): t = x − x(σP) is a local parameter at a good point; y(t) solves
//! Q(x₀ + t, y) = 0 by Newton's iteration in power series; each ωᵢ = Σ wᵢₖηₖ·dx/r becomes a series in t, integrated
//! termwise and evaluated at t₁ = x(F P) − x(σP) (valuation ≥ 1).

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman_model::Model;
use crate::alg_de_rham::DeRham;
use crate::alg_padic::{Pa, PaField, solve};
use crate::alg_reduce::Sum;
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::gr::{Frobenius, GrE};
use crate::poly::{Poly, PolyRing};

const FAIL: Code = Code::VerificationFailed;

/// A point over Q_(p^k): x and the model's y.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Point {
    /// x(P).
    pub x: Pa,
    /// y(P).
    pub y: Pa,
}

/// A Galois orbit with its multiplicity: the field Q_(p^k) (over GR(p^W, k)) and one point.
#[derive(Clone, Debug)]
pub struct Orbit {
    /// n_O.
    pub multiplicity: i64,
    /// Q_(p^k).
    pub field: PaField,
    /// σ on GR(p^W, k).
    pub frob: Frobenius,
    /// k.
    pub k: usize,
    /// P_O.
    pub point: Point,
}

/// The data the integrals need, over K = Q_p.
pub struct Integrator<'a> {
    /// K.
    pub base: &'a PaField,
    /// The model over K.
    pub model: &'a Model<Pa>,
    /// The (scaled) basis over K.
    pub de_rham: &'a DeRham<Pa>,
    /// W⁰ over r.
    pub w0: &'a [Vec<(Poly<Pa>, u64)>],
    /// A_p (2g × 2g).
    pub a: &'a [Vec<Pa>],
    /// The correction functions.
    pub f: &'a [Sum<Pa>],
    /// p.
    pub p: u64,
    /// Power-series length for tiny integrals.
    pub terms: usize,
}

/// K → Q_(p^k): the same exponent, the unit as a constant.
pub fn embed(ctx: &mut Ctx, k: &PaField, a: &Pa) -> Res<Pa> {
    if a.u.0.iter().all(BigInt::is_zero) {
        return Ok(k.zero());
    }
    let u = k.gr.from_poly(ctx, &a.u.0[..1])?;
    Ok(Pa { e: a.e, u })
}

fn eval(ctx: &mut Ctx, k: &PaField, p: &Poly<Pa>, v: &Pa) -> Res<Pa> {
    let mut out = k.zero();
    for c in p.coefficients().iter().rev() {
        out = k.mul(ctx, &out, v)?;
        let c = embed(ctx, k, c)?;
        out = k.add(ctx, &out, &c)?;
    }
    Ok(out)
}

fn power(ctx: &mut Ctx, k: &PaField, v: &Pa, e: u64) -> Res<Pa> {
    let mut out = k.one();
    for _ in 0..e {
        out = k.mul(ctx, &out, v)?;
    }
    Ok(out)
}

/// A truncated power series in t over a p-adic field.
type Series = Vec<Pa>;

fn ser_mul(ctx: &mut Ctx, k: &PaField, a: &[Pa], b: &[Pa], t: usize) -> Res<Series> {
    let mut out = vec![k.zero(); t];
    for (i, x) in a.iter().enumerate().take(t) {
        if k.is_zero(x) {
            continue;
        }
        for (j, y) in b.iter().enumerate().take(t - i) {
            if k.is_zero(y) {
                continue;
            }
            let p = k.mul(ctx, x, y)?;
            out[i + j] = k.add(ctx, &out[i + j], &p)?;
        }
    }
    Ok(out)
}

fn ser_inv(ctx: &mut Ctx, k: &PaField, a: &[Pa], t: usize) -> Res<Series> {
    let inv0 = k.inverse(ctx, &a[0])?;
    let mut out = vec![k.zero(); t];
    out[0] = inv0.clone();
    for n in 1..t {
        let mut s = k.zero();
        for j in 1..=n {
            if j < a.len() && !k.is_zero(&a[j]) {
                let p = k.mul(ctx, &a[j], &out[n - j])?;
                s = k.add(ctx, &s, &p)?;
            }
        }
        let p = k.mul(ctx, &s, &inv0)?;
        out[n] = k.neg(ctx, &p)?;
    }
    Ok(out)
}

/// p(x₀ + t) as a series.
fn shift(ctx: &mut Ctx, k: &PaField, p: &Poly<Pa>, x0: &Pa, t: usize) -> Res<Series> {
    let mut acc = vec![k.zero(); t];
    for c in p.coefficients().iter().rev() {
        let mut next = vec![k.zero(); t];
        for i in 0..t {
            if k.is_zero(&acc[i]) {
                continue;
            }
            let m = k.mul(ctx, &acc[i], x0)?;
            next[i] = k.add(ctx, &next[i], &m)?;
            if i + 1 < t {
                next[i + 1] = k.add(ctx, &next[i + 1], &acc[i])?;
            }
        }
        let c = embed(ctx, k, c)?;
        next[0] = k.add(ctx, &next[0], &c)?;
        acc = next;
    }
    Ok(acc)
}

impl Integrator<'_> {
    fn n(&self) -> usize {
        self.model.n
    }

    /// Q(x, y) and ∂Q/∂y at a point.
    fn q_values(&self, ctx: &mut Ctx, k: &PaField, x: &Pa, y: &Pa) -> Res<(Pa, Pa)> {
        let n = self.n();
        let mut q = power(ctx, k, y, n as u64)?;
        let nn = k.of_integer(ctx, &BigInt::from(n as u64))?;
        let mut dq = power(ctx, k, y, n as u64 - 1)?;
        dq = k.mul(ctx, &nn, &dq)?;
        for (i, qi) in self.model.q.iter().enumerate() {
            let v = eval(ctx, k, qi, x)?;
            let yi = power(ctx, k, y, i as u64)?;
            let t = k.mul(ctx, &v, &yi)?;
            q = k.add(ctx, &q, &t)?;
            if i >= 1 {
                let ii = k.of_integer(ctx, &BigInt::from(i as u64))?;
                let yi1 = power(ctx, k, y, i as u64 - 1)?;
                let t = k.mul(ctx, &v, &yi1)?;
                let t = k.mul(ctx, &ii, &t)?;
                dq = k.add(ctx, &dq, &t)?;
            }
        }
        Ok((q, dq))
    }

    /// F(P) = (x^p, the root of Q(x^p, Y) congruent to y^p).
    pub fn frobenius(&self, ctx: &mut Ctx, k: &PaField, p: &Point) -> Res<Point> {
        let x = power(ctx, k, &p.x, self.p)?;
        let mut y = power(ctx, k, &p.y, self.p)?;
        for _ in 0..(k.gr.level().ilog2() + 3) {
            let (q, dq) = self.q_values(ctx, k, &x, &y)?;
            if k.is_zero(&q) {
                break;
            }
            demand(k.valuation(&dq) == Some(0), FAIL, "a good point: ∂Q/∂y a unit")?;
            let inv = k.inverse(ctx, &dq)?;
            let step = k.mul(ctx, &q, &inv)?;
            y = k.sub(ctx, &y, &step)?;
        }
        let (q, _) = self.q_values(ctx, k, &x, &y)?;
        demand(k.is_zero(&q), FAIL, "Q(F(P)) = 0")?;
        Ok(Point { x, y })
    }

    /// η(P) = W⁰(x)·(yᵏ).
    pub fn eta(&self, ctx: &mut Ctx, k: &PaField, p: &Point) -> Res<Vec<Pa>> {
        let n = self.n();
        let rx = eval(ctx, k, &self.model.r, &p.x)?;
        demand(k.valuation(&rx) == Some(0), FAIL, "a good point: r(x) a unit")?;
        let rinv = k.inverse(ctx, &rx)?;
        let mut out = Vec::with_capacity(n);
        for row in self.w0 {
            let mut s = k.zero();
            for (j, (num, a)) in row.iter().enumerate() {
                if num.is_zero() {
                    continue;
                }
                let v = eval(ctx, k, num, &p.x)?;
                let ra = power(ctx, k, &rinv, *a)?;
                let yj = power(ctx, k, &p.y, j as u64)?;
                let t = k.mul(ctx, &v, &ra)?;
                let t = k.mul(ctx, &t, &yj)?;
                s = k.add(ctx, &s, &t)?;
            }
            out.push(s);
        }
        Ok(out)
    }

    /// fᵢ(P).
    pub fn f_at(&self, ctx: &mut Ctx, k: &PaField, i: usize, p: &Point) -> Res<Pa> {
        let eta = self.eta(ctx, k, p)?;
        let rx = eval(ctx, k, &self.model.r, &p.x)?;
        let rinv = k.inverse(ctx, &rx)?;
        let mut acc = k.zero();
        for (l, level) in self.f[i].iter().enumerate() {
            let rl = power(ctx, k, &rinv, l as u64)?;
            for (j, v) in level.iter().enumerate() {
                if v.is_zero() {
                    continue;
                }
                let val = eval(ctx, k, v, &p.x)?;
                let t = k.mul(ctx, &val, &eta[j])?;
                let t = k.mul(ctx, &t, &rl)?;
                acc = k.add(ctx, &acc, &t)?;
            }
        }
        Ok(acc)
    }

    /// ∫_(P₀)^(P₁) ωᵢ for the 2g basis forms, P₁ in P₀'s good disc (module docs).
    #[allow(clippy::needless_range_loop, reason = "Q's coefficients by degree, Yⁿ's apart")]
    pub fn tiny(&self, ctx: &mut Ctx, k: &PaField, p0: &Point, p1: &Point) -> Res<Vec<Pa>> {
        let n = self.n();
        let t = self.terms;
        // y(t) by Newton.
        let qs: Vec<Series> = self
            .model
            .q
            .iter()
            .map(|q| shift(ctx, k, q, &p0.x, t))
            .collect::<Res<_>>()?;
        let mut y = vec![k.zero(); t];
        y[0] = p0.y.clone();
        let mut precision = 1usize;
        while precision < 2 * t {
            let mut yk = vec![k.zero(); t];
            yk[0] = k.one();
            let mut q = vec![k.zero(); t];
            for i in 0..=n {
                let coefficient: Series = if i == n {
                    let mut one = vec![k.zero(); t];
                    one[0] = k.one();
                    one
                } else {
                    qs[i].clone()
                };
                let term = ser_mul(ctx, k, &coefficient, &yk, t)?;
                q = q.iter().zip(&term).map(|(a, b)| k.add(ctx, a, b)).collect::<Res<_>>()?;
                yk = ser_mul(ctx, k, &yk, &y, t)?;
            }
            // ∂Q/∂y(y) = Σ i·coefficient_i·y^(i−1).
            let mut yk1 = vec![k.zero(); t];
            yk1[0] = k.one();
            let mut dq = vec![k.zero(); t];
            for i in 1..=n {
                let coefficient: Series = if i == n {
                    let mut one = vec![k.zero(); t];
                    one[0] = k.of_integer(ctx, &BigInt::from(n as u64))?;
                    one
                } else {
                    let ii = k.of_integer(ctx, &BigInt::from(i as u64))?;
                    qs[i].iter().map(|c| k.mul(ctx, c, &ii)).collect::<Res<_>>()?
                };
                let term = ser_mul(ctx, k, &coefficient, &yk1, t)?;
                dq = dq
                    .iter()
                    .zip(&term)
                    .map(|(a, b)| k.add(ctx, a, b))
                    .collect::<Res<_>>()?;
                yk1 = ser_mul(ctx, k, &yk1, &y, t)?;
            }
            let inv = ser_inv(ctx, k, &dq, t)?;
            let step = ser_mul(ctx, k, &q, &inv, t)?;
            y = y.iter().zip(&step).map(|(a, b)| k.sub(ctx, a, b)).collect::<Res<_>>()?;
            precision *= 2;
        }
        // η(t) and 1/r(t).
        let rser = shift(ctx, k, &self.model.r, &p0.x, t)?;
        let rinv = ser_inv(ctx, k, &rser, t)?;
        let mut ypow = vec![{
            let mut one = vec![k.zero(); t];
            one[0] = k.one();
            one
        }];
        for _ in 1..n {
            let last = ypow.last().expect("a power").clone();
            ypow.push(ser_mul(ctx, k, &last, &y, t)?);
        }
        let mut rinv_pow = vec![{
            let mut one = vec![k.zero(); t];
            one[0] = k.one();
            one
        }];
        let max_a = self.w0.iter().flatten().map(|(_, a)| *a).max().unwrap_or(0) as usize;
        for _ in 0..=max_a {
            let last = rinv_pow.last().expect("a power").clone();
            rinv_pow.push(ser_mul(ctx, k, &last, &rinv, t)?);
        }
        let mut eta = Vec::with_capacity(n);
        for row in self.w0 {
            let mut s = vec![k.zero(); t];
            for (j, (num, a)) in row.iter().enumerate() {
                if num.is_zero() {
                    continue;
                }
                let v = shift(ctx, k, num, &p0.x, t)?;
                let v = ser_mul(ctx, k, &v, &rinv_pow[*a as usize], t)?;
                let v = ser_mul(ctx, k, &v, &ypow[j], t)?;
                s = s.iter().zip(&v).map(|(a, b)| k.add(ctx, a, b)).collect::<Res<_>>()?;
            }
            eta.push(s);
        }
        let xr = PolyRing::new(self.base.clone(), "x")?;
        let t1 = k.sub(ctx, &p1.x, &p0.x)?;
        demand(k.valuation(&t1).is_none_or(|v| v >= 1), FAIL, "the same residue disc")?;
        let mut out = Vec::with_capacity(2 * self.de_rham.g);
        for i in 0..2 * self.de_rham.g {
            let mut s = vec![k.zero(); t];
            for (pos, &(kk, j)) in self.de_rham.monomials.iter().enumerate() {
                let c = &self.de_rham.basis[i][pos];
                if k.is_zero(&embed(ctx, k, c)?) {
                    continue;
                }
                let mono = xr.monomial(ctx, c.clone(), j)?;
                let v = shift(ctx, k, &mono, &p0.x, t)?;
                let v = ser_mul(ctx, k, &v, &eta[kk], t)?;
                s = s.iter().zip(&v).map(|(a, b)| k.add(ctx, a, b)).collect::<Res<_>>()?;
            }
            let s = ser_mul(ctx, k, &s, &rinv, t)?;
            let mut acc = k.zero();
            let mut tp = t1.clone();
            for (j, c) in s.iter().enumerate() {
                if !k.is_zero(c) {
                    let jj = k.of_integer(ctx, &BigInt::from(j as u64 + 1))?;
                    let jinv = k.inverse(ctx, &jj)?;
                    let term = k.mul(ctx, c, &tp)?;
                    let term = k.mul(ctx, &term, &jinv)?;
                    acc = k.add(ctx, &acc, &term)?;
                }
                tp = k.mul(ctx, &tp, &t1)?;
            }
            out.push(acc);
        }
        Ok(out)
    }

    /// Tr_(Q_(p^k)/Q_p)(z), checked to lie in Q_p.
    fn trace(&self, ctx: &mut Ctx, o: &Orbit, z: &Pa) -> Res<Pa> {
        let k = &o.field;
        let mut s = k.zero();
        for j in 0..o.k {
            let v = k.sigma(ctx, &o.frob, z, j)?;
            s = k.add(ctx, &s, &v)?;
        }
        if k.is_zero(&s) {
            return Ok(self.base.zero());
        }
        demand(s.u.0[1..].iter().all(BigInt::is_zero), FAIL, "a trace in Q_p")?;
        let u: GrE = self.base.gr.from_poly(ctx, &s.u.0[..1])?;
        self.base.make(ctx, s.e, u)
    }

    /// ∫_D ωᵢ (i < 2g) for D = Σ n_O·O (module docs).
    pub fn integrate(&self, ctx: &mut Ctx, orbits: &[Orbit]) -> Res<Vec<Pa>> {
        Ok(self.integrate_with_rhs(ctx, orbits)?.0)
    }

    /// The integrals and the system's right-hand side Σ_O n_O·Tr(f(P_O) − ∫_(σP_O)^(F P_O) ω).
    pub fn integrate_with_rhs(&self, ctx: &mut Ctx, orbits: &[Orbit]) -> Res<(Vec<Pa>, Vec<Pa>)> {
        let g2 = 2 * self.de_rham.g;
        let degree: i64 = orbits.iter().map(|o| o.multiplicity * o.k as i64).sum();
        demand(degree == 0, FAIL, "a degree-zero divisor")?;
        let b = self.base;
        let mut rhs = vec![b.zero(); g2];
        for o in orbits {
            let k = &o.field;
            let fp = self.frobenius(ctx, k, &o.point)?;
            let sp = Point {
                x: k.sigma(ctx, &o.frob, &o.point.x, 1)?,
                y: k.sigma(ctx, &o.frob, &o.point.y, 1)?,
            };
            let tiny = self.tiny(ctx, k, &sp, &fp)?;
            let m = b.of_integer(ctx, &BigInt::from(o.multiplicity.unsigned_abs()))?;
            let m = if o.multiplicity < 0 { b.neg(ctx, &m)? } else { m };
            for i in 0..g2 {
                let fv = self.f_at(ctx, k, i, &o.point)?;
                let z = k.sub(ctx, &fv, &tiny[i])?;
                let tr = self.trace(ctx, o, &z)?;
                let t = b.mul(ctx, &m, &tr)?;
                rhs[i] = b.add(ctx, &rhs[i], &t)?;
            }
        }
        let mut lhs = vec![vec![b.zero(); g2]; g2];
        for i in 0..g2 {
            for j in 0..g2 {
                let v = b.neg(ctx, &self.a[i][j])?;
                lhs[i][j] = if i == j { b.add(ctx, &v, &b.one())? } else { v };
            }
        }
        let rhs_col: Vec<Vec<Pa>> = rhs.iter().map(|v| vec![v.clone()]).collect();
        let Some(sol) = solve(ctx, b, &lhs, &rhs_col)? else {
            return crate::execution::fail(FAIL, "I − A invertible");
        };
        Ok((sol.into_iter().map(|mut v| v.remove(0)).collect(), rhs))
    }
}

#[cfg(test)]
mod tests;
