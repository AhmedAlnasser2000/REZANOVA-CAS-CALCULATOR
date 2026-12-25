// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2c, decisions 26 and 28): recombining more than [`crate::ef_lift::SUBSET_LIMIT`] lifted factors by linear
//! algebra over Q, at one point of one stage (spec §2, decision 28; the third outside review's PO-1 to PO-6).
//!
//! The lifted local factors f_i at the point are monic with Π f_i = f′/ℓ. Let f″ := e·f′, integral over Q[c_s] (e
//! clears f′'s coordinate denominators). Define Ψ_i := M·(Π_{j≠i} f_j)·f_i′ = χ′(θ)·Φ_i, where Φ_i := (f″/f_i)·f_i′ is
//! Belabas–van Hoeij–Klüners–Steel's f·g′/g. For a product g of true factors:
//! - Φ(g) has integral coefficients (their Lemma 3.1);
//! - ‖[x^j]Φ(g)‖ ≤ U(j + 1), with U the upper concave envelope of the points (k, ‖e·a_k‖) (their Lemma 4.2, at each
//!   place over c_s = ∞, where w(c_s) = −1);
//! - Euler's dual basis then bounds the θ(z)-coordinate t of [x^j]Ψ(g) by γ_{j,t} := ⌊max_u(deg χ_{t+u+1} + u·A) +
//!   U(j + 1)⌋ in c_s ([`windows`]).
//!
//! Two systems in the unknowns e ∈ Q^r:
//! - **System A** ([`system_a`]; BvHKS §4.3). The digits above γ of Σ e_i·coord_t([x^j]Ψ_i) vanish. W ⊆ its kernel
//!   at every σ, where W is the span of the true 0/1 vectors.
//! - **System B** ([`system_b`]; Lecerf, AAECC 2010, Prop. 1, transferred).
//!   - H_e := Σ_j x^j Σ_t ⌈Σ e_i·coord_t([x^j]Ψ_i)⌉_{≤ γ⁺}·θ^t ∈ A_E[x], with A_E = Q[c_s][θ]/χ at the point, and
//!     G_e := H_e/χ′(θ).
//!   - The Q-coefficients of prem_x(χ′³·D̃(G_e), f″) vanish, where D̃(G) = ∂G·f_x² − G_x·∂f·f_x − (∂f_x·f_x −
//!     f_xx·∂f)·G and ∂ = d/dc_s, with ∂θ = −χ_c(θ)/χ′(θ).
//!   - Its kernel ⊆ W at every σ, and = W at σ_B := max γ⁺ + 1.
//!
//! A kernel whose reduced echelon basis is a 0/1 partition gives the groups. The partition is a producer's; the
//! groups' products are read back and kept only by the exact product.

use alloc::collections::BTreeMap;
use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::Alg;
use crate::ef_point::Prepared;
use crate::ef_series::Series;
use crate::execution::{Ctx, Res};
use crate::field::{RationalField, Ring};
use crate::lecerf::kernel_basis;
use crate::multivariate::Mv;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;
use crate::series::derivative;
use crate::tower::Element;
use crate::zmv::ZPoly;

/// A small exact fraction (degrees at c_s = ∞ and their ratios), denominator positive.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frac(pub(crate) i128, pub(crate) i128);

impl Frac {
    pub(crate) fn int(n: i128) -> Frac {
        Frac(n, 1)
    }
    fn reduce(self) -> Frac {
        let (mut a, mut b) = (self.0.abs(), self.1);
        while b != 0 {
            (a, b) = (b, a % b);
        }
        let g = a.max(1);
        Frac(self.0 / g, self.1 / g)
    }
    pub(crate) fn add(self, o: Frac) -> Frac {
        Frac(self.0 * o.1 + o.0 * self.1, self.1 * o.1).reduce()
    }
    pub(crate) fn sub(self, o: Frac) -> Frac {
        self.add(Frac(-o.0, o.1))
    }
    pub(crate) fn scale(self, n: i128) -> Frac {
        Frac(self.0 * n, self.1).reduce()
    }
    pub(crate) fn div(self, n: i128) -> Frac {
        Frac(self.0, self.1 * n).reduce()
    }
    pub(crate) fn max(self, o: Frac) -> Frac {
        if self.0 * o.1 >= o.0 * self.1 { self } else { o }
    }
    pub(crate) fn floor(self) -> i128 {
        self.0.div_euclid(self.1)
    }
}

/// The degree data at c_s = ∞ that the cap and the windows share: A ≥ ‖θ‖, deg χ_u (zero coefficients absent), and
/// ‖e·a_k‖ ≤ max_t(deg(e·a_{k,t}) + t·A) for the nonzero coefficients of f′ (zero ones absent). Every degree is a
/// numerator's, an upper bound that specializing the other constants keeps. `None` when θ is not integral over Q[c].
pub(crate) struct Degrees {
    /// A.
    pub(crate) a: Frac,
    /// deg_{c_s} χ_u.
    pub(crate) chi: Vec<Option<i128>>,
    /// ‖e·a_k‖.
    pub(crate) norms: Vec<Option<Frac>>,
}

/// [`Degrees`] for the constant c_s.
pub(crate) fn degrees(prepared: &Prepared, s: usize) -> Option<Degrees> {
    let chi = &prepared.chi;
    let rows = &prepared.coordinates;
    let m = chi.len().checked_sub(1)?;
    let constant = |p: &ZPoly| p.terms().iter().all(|t| t.powers.iter().all(|&e| e == 0));
    if m == 0 || rows.is_empty() || chi.iter().any(|e| !constant(&e.den)) {
        return None;
    }
    let deg = |p: &ZPoly| p.terms().iter().map(|t| t.powers[s] as i128).max();
    let mut dens: Vec<&ZPoly> = Vec::new();
    for e in rows.iter().flatten() {
        if !dens.contains(&&e.den) {
            dens.push(&e.den);
        }
    }
    let chi_degrees: Vec<Option<i128>> = chi.iter().map(|e| deg(&e.num)).collect();
    let a = (0..m)
        .filter_map(|u| chi_degrees[u].map(|g| Frac(g, (m - u) as i128)))
        .fold(Frac::int(0), Frac::max);
    let deg_e: i128 = dens.iter().filter_map(|p| deg(p)).sum();
    let norms = rows
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .filter_map(|(t, e)| {
                    let n = deg(&e.num)?;
                    Some(Frac::int(deg_e - deg(&e.den).unwrap_or(0) + n).add(a.scale(t as i128)))
                })
                .reduce(Frac::max)
        })
        .collect();
    Some(Degrees {
        a,
        chi: chi_degrees,
        norms,
    })
}

/// max_{0 ≤ u ≤ m−1−t}(deg χ_{t+u+1} + u·A): Euler's dual-basis term for the θ-coordinate t.
pub(crate) fn euler_term(d: &Degrees, t: usize) -> Frac {
    let m = d.chi.len() - 1;
    (0..m - t)
        .filter_map(|u| d.chi[t + u + 1].map(|g| Frac::int(g).add(d.a.scale(u as i128))))
        .fold(Frac::int(0), Frac::max)
}

/// U(x) for the upper concave envelope U of the points (k, ‖e·a_k‖); `None` left of the first point (those
/// coefficients of Φ(g) vanish).
fn envelope(norms: &[Option<Frac>], x: usize) -> Option<Frac> {
    let points: Vec<(usize, Frac)> = norms
        .iter()
        .enumerate()
        .filter_map(|(k, n)| n.map(|n| (k, n)))
        .collect();
    let mut best: Option<Frac> = None;
    for &(k1, y1) in &points {
        for &(k2, y2) in &points {
            if k1 > x || k2 < x || (k1 == k2 && k1 != x) {
                continue;
            }
            let v = if k1 == k2 {
                y1
            } else {
                y1.add(y2.sub(y1).scale((x - k1) as i128).div((k2 - k1) as i128))
            };
            best = Some(best.map_or(v, |b| b.max(v)));
        }
    }
    best
}

/// γ_{j,t} for j < d and t < m at the stage of c_s; −1 where the coordinate must vanish. `None` when θ is not
/// integral over Q[c].
pub fn windows(prepared: &Prepared, s: usize) -> Option<Vec<Vec<i128>>> {
    let d = degrees(prepared, s)?;
    let m = d.chi.len() - 1;
    let n = prepared.coordinates.len() - 1;
    Some(
        (0..n)
            .map(|j| {
                (0..m)
                    .map(|t| envelope(&d.norms, j + 1).map_or(-1, |u| euler_term(&d, t).add(u).floor().max(-1)))
                    .collect()
            })
            .collect(),
    )
}

/// σ_B = max γ⁺ + 1.
pub fn sigma_b(windows: &[Vec<i128>]) -> u64 {
    windows.iter().flatten().map(|&g| g.max(0) as u64).max().unwrap_or(0) + 1
}

/// The θ(z)-coordinates of [x^j]Ψ_i, digit by digit, for every lifted factor: `[i][j][t][k]`, j < d, k < σ.
pub fn psi_coordinates(
    ctx: &mut Ctx,
    series: &Series<'_, RationalField>,
    lifted: &[Mv<Alg<Rational>>],
    m_series: &Mv<Alg<Rational>>,
    powers: &[Mv<Alg<Rational>>],
    d: usize,
) -> Res<Vec<Vec<Vec<Vec<Rational>>>>> {
    let r = lifted.len();
    let one = series.ring.one();
    let mut prefix = vec![one.clone()];
    for f in lifted {
        let next = series.mul(ctx, prefix.last().unwrap_or(&one), f)?;
        prefix.push(next);
    }
    let mut suffix = vec![one.clone(); r + 1];
    for i in (0..r).rev() {
        suffix[i] = series.mul(ctx, &lifted[i], &suffix[i + 1])?;
    }
    let mut out = Vec::with_capacity(r);
    for i in 0..r {
        let others = series.mul(ctx, &prefix[i], &suffix[i + 1])?;
        let fi_x = derivative(ctx, &series.ring, &lifted[i], 0)?;
        let t = series.mul(ctx, m_series, &others)?;
        let psi = series.mul(ctx, &t, &fi_x)?;
        let mut rows = Vec::with_capacity(d);
        for j in 0..d {
            let z = Series::<RationalField>::x_coefficient(&psi, j as u64);
            rows.push(series.to_coordinates(ctx, &z, powers)?);
        }
        out.push(rows);
    }
    Ok(out)
}

/// System A's kernel at precision σ: the digits k of coord_t([x^j]Ψ) with γ_{j,t} < k < σ vanish. Its rank and reduced
/// echelon basis.
pub fn system_a(
    ctx: &mut Ctx,
    psi: &[Vec<Vec<Vec<Rational>>>],
    windows: &[Vec<i128>],
    sigma: u64,
) -> Res<(usize, Vec<Vec<Rational>>)> {
    let mut columns: Vec<BTreeMap<(usize, usize, usize), Rational>> = Vec::with_capacity(psi.len());
    for rows in psi {
        let mut column = BTreeMap::new();
        for (j, coordinates) in rows.iter().enumerate() {
            for (t, digits) in coordinates.iter().enumerate() {
                let from = (windows[j][t] + 1).max(0) as usize;
                for (k, v) in digits.iter().enumerate().take(sigma as usize).skip(from) {
                    if !v.is_zero() {
                        column.insert((j, t, k), v.clone());
                    }
                }
            }
        }
        columns.push(column);
    }
    kernel_basis(ctx, &columns)
}

/// The groups of a reduced echelon basis that is a 0/1 partition of the r factors; `None` otherwise.
pub fn partition(basis: &[Vec<Rational>], r: usize) -> Option<Vec<Vec<usize>>> {
    let mut covered = vec![false; r];
    let mut groups = Vec::with_capacity(basis.len());
    for row in basis {
        let mut group = Vec::new();
        for (i, v) in row.iter().enumerate() {
            if v.is_zero() {
                continue;
            }
            if *v != Rational::one() || covered[i] {
                return None;
            }
            covered[i] = true;
            group.push(i);
        }
        if group.is_empty() {
            return None;
        }
        groups.push(group);
    }
    covered.iter().all(|&c| c).then_some(groups)
}

/// Arithmetic in A_E = Q[c_s][θ]/χ at the point: elements are θ-coordinates, polynomials in c_s.
struct Ae {
    r: PolyRing<RationalField>,
    /// χ's coefficients in c_s, monic, lowest first.
    chi: Vec<Poly<Rational>>,
}

type E = Vec<Poly<Rational>>;
type X = Vec<E>;

impl Ae {
    fn m(&self) -> usize {
        self.chi.len() - 1
    }
    fn zero(&self) -> E {
        vec![self.r.zero(); self.m()]
    }
    fn add(&self, ctx: &mut Ctx, a: &E, b: &E) -> Res<E> {
        a.iter().zip(b).map(|(x, y)| self.r.add(ctx, x, y)).collect()
    }
    fn sub(&self, ctx: &mut Ctx, a: &E, b: &E) -> Res<E> {
        a.iter().zip(b).map(|(x, y)| self.r.sub(ctx, x, y)).collect()
    }
    fn mul(&self, ctx: &mut Ctx, a: &E, b: &E) -> Res<E> {
        let m = self.m();
        let mut wide = vec![self.r.zero(); 2 * m - 1];
        for (i, x) in a.iter().enumerate() {
            if x.is_zero() {
                continue;
            }
            for (j, y) in b.iter().enumerate() {
                if y.is_zero() {
                    continue;
                }
                let t = self.r.mul(ctx, x, y)?;
                wide[i + j] = self.r.add(ctx, &wide[i + j], &t)?;
            }
        }
        for top in (m..2 * m - 1).rev() {
            let c = core::mem::replace(&mut wide[top], self.r.zero());
            if c.is_zero() {
                continue;
            }
            for u in 0..m {
                let t = self.r.mul(ctx, &c, &self.chi[u])?;
                wide[top - m + u] = self.r.sub(ctx, &wide[top - m + u], &t)?;
            }
        }
        wide.truncate(m);
        Ok(wide)
    }
    fn scale(&self, ctx: &mut Ctx, a: &E, k: u64) -> Res<E> {
        let c = self.r.constant(ctx, Rational::integer(BigInt::from(k)))?;
        a.iter().map(|x| self.r.mul(ctx, x, &c)).collect()
    }
    fn is_zero(a: &E) -> bool {
        a.iter().all(Poly::is_zero)
    }
    /// χ′(θ).
    fn chi_prime(&self, ctx: &mut Ctx) -> Res<E> {
        let mut out = self.zero();
        for u in 1..=self.m() {
            let c = self.r.constant(ctx, Rational::integer(BigInt::from(u as u64)))?;
            out[u - 1] = self.r.mul(ctx, &self.chi[u], &c)?;
        }
        Ok(out)
    }
    /// χ_c(θ) = Σ_u (dχ_u/dc_s)·θ^u.
    fn chi_c(&self, ctx: &mut Ctx) -> Res<E> {
        let mut out = self.zero();
        for u in 0..self.m() {
            out[u] = self.r.derivative(ctx, &self.chi[u])?;
        }
        Ok(out)
    }
    /// δ(p) := χ′(θ)·∂p = χ′·Σ_t p_t′θ^t − (Σ_t t·p_t·θ^{t−1})·χ_c(θ), in A_E.
    fn delta(&self, ctx: &mut Ctx, p: &E, chi_prime: &E, chi_c: &E) -> Res<E> {
        let m = self.m();
        let mut dc = self.zero();
        let mut dt = self.zero();
        for t in 0..m {
            dc[t] = self.r.derivative(ctx, &p[t])?;
            if t > 0 {
                let c = self.r.constant(ctx, Rational::integer(BigInt::from(t as u64)))?;
                dt[t - 1] = self.r.mul(ctx, &p[t], &c)?;
            }
        }
        let first = self.mul(ctx, chi_prime, &dc)?;
        let second = self.mul(ctx, &dt, chi_c)?;
        self.sub(ctx, &first, &second)
    }
    fn trim(x: &mut X) {
        while x.last().is_some_and(Ae::is_zero) {
            x.pop();
        }
    }
    fn xsub(&self, ctx: &mut Ctx, a: &X, b: &X) -> Res<X> {
        let n = a.len().max(b.len());
        let zero = self.zero();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            out.push(self.sub(ctx, a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero))?);
        }
        Ae::trim(&mut out);
        Ok(out)
    }
    fn xmul(&self, ctx: &mut Ctx, a: &X, b: &X) -> Res<X> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = vec![self.zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            if Ae::is_zero(x) {
                continue;
            }
            for (j, y) in b.iter().enumerate() {
                if Ae::is_zero(y) {
                    continue;
                }
                let t = self.mul(ctx, x, y)?;
                out[i + j] = self.add(ctx, &out[i + j], &t)?;
            }
        }
        Ae::trim(&mut out);
        Ok(out)
    }
    fn xscalar(&self, ctx: &mut Ctx, c: &E, a: &X) -> Res<X> {
        let mut out = a.iter().map(|x| self.mul(ctx, c, x)).collect::<Res<X>>()?;
        Ae::trim(&mut out);
        Ok(out)
    }
    fn xderivative(&self, ctx: &mut Ctx, a: &X) -> Res<X> {
        let mut out = Vec::with_capacity(a.len().saturating_sub(1));
        for (k, c) in a.iter().enumerate().skip(1) {
            out.push(self.scale(ctx, c, k as u64)?);
        }
        Ae::trim(&mut out);
        Ok(out)
    }
    fn xdelta(&self, ctx: &mut Ctx, a: &X, chi_prime: &E, chi_c: &E) -> Res<X> {
        let mut out = a
            .iter()
            .map(|x| self.delta(ctx, x, chi_prime, chi_c))
            .collect::<Res<X>>()?;
        Ae::trim(&mut out);
        Ok(out)
    }
    /// prem_x(a, f): a multiplied by f's leading coefficient until its degree is below f's.
    fn prem(&self, ctx: &mut Ctx, a: &X, f: &X) -> Res<X> {
        let d = f.len() - 1;
        let lead = f[d].clone();
        let mut rest = a.clone();
        while rest.len() > d {
            ctx.tick(1)?;
            let top = rest.len() - 1;
            let c = rest[top].clone();
            let mut next = self.xscalar(ctx, &lead, &rest)?;
            for (k, fk) in f.iter().enumerate() {
                let t = self.mul(ctx, &c, fk)?;
                let i = top - d + k;
                next[i] = self.sub(ctx, &next[i], &t)?;
            }
            Ae::trim(&mut next);
            rest = next;
        }
        Ok(rest)
    }
}

/// The value of Q(c) as a polynomial in c_s, the other constants at the point; `None` when its denominator depends on
/// c_s or vanishes there.
fn univariate(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    e: &Element,
    point: &[BigInt],
    s: usize,
) -> Res<Option<Poly<Rational>>> {
    let collapse = |ctx: &mut Ctx, p: &ZPoly| -> Res<Vec<Rational>> {
        let mut out: Vec<Rational> = Vec::new();
        for t in p.terms() {
            let mut c = Rational::integer(t.coefficient.clone());
            for (j, &n) in t.powers.iter().enumerate() {
                if j != s && n > 0 {
                    let power = crate::integer::ipow(ctx, &point[j], n)?;
                    c = c.mul(ctx, &Rational::integer(power))?;
                }
            }
            let k = t.powers[s] as usize;
            if out.len() <= k {
                out.resize(k + 1, Rational::zero());
            }
            out[k] = out[k].add(ctx, &c)?;
        }
        Ok(out)
    };
    let den = collapse(ctx, &e.den)?;
    if den.len() != 1 || den[0].is_zero() {
        return Ok(None);
    }
    let inverse = Rational::one().div(ctx, &den[0])?;
    let mut num = collapse(ctx, &e.num)?;
    for c in num.iter_mut() {
        *c = c.mul(ctx, &inverse)?;
    }
    Ok(Some(r.make(ctx, num)?))
}

/// Σ_k digits[k]·(c_s − a_s)^k as a polynomial in c_s.
fn shifted(ctx: &mut Ctx, r: &PolyRing<RationalField>, digits: &[Rational], a: &BigInt) -> Res<Poly<Rational>> {
    let neg_a = Rational::integer(a.clone()).neg(ctx)?;
    let linear = r.make(ctx, vec![neg_a, Rational::one()])?;
    let mut out = r.zero();
    for d in digits.iter().rev() {
        out = r.mul(ctx, &out, &linear)?;
        let c = r.constant(ctx, d.clone())?;
        out = r.add(ctx, &out, &c)?;
    }
    Ok(out)
}

/// System B's kernel (exact, at the precision the digits reach; equal to W once they reach σ_B): its rank and reduced
/// echelon basis; `None` when χ or f″ does not specialize to polynomials in c_s at the point.
pub fn system_b(
    ctx: &mut Ctx,
    prepared: &Prepared,
    point: &[BigInt],
    s: usize,
    psi: &[Vec<Vec<Vec<Rational>>>],
    windows: &[Vec<i128>],
) -> Res<Option<(usize, Vec<Vec<Rational>>)>> {
    let r = PolyRing::new(RationalField, "c")?;
    let q = prepared.presentation.field.base().clone();
    let mut chi = Vec::with_capacity(prepared.chi.len());
    for e in &prepared.chi {
        let Some(p) = univariate(ctx, &r, e, point, s)? else {
            return Ok(None);
        };
        chi.push(p);
    }
    let ae = Ae { r: r.clone(), chi };
    let m = ae.m();
    let mut dens: Vec<ZPoly> = Vec::new();
    for e in prepared.coordinates.iter().flatten() {
        if !dens.contains(&e.den) {
            dens.push(e.den.clone());
        }
    }
    let mut e_value = q.one();
    for d in dens {
        let de = Element {
            num: d,
            den: q.one().den.clone(),
        };
        e_value = q.mul(ctx, &e_value, &de)?;
    }
    let mut f: X = Vec::with_capacity(prepared.coordinates.len());
    for row in &prepared.coordinates {
        let mut c = ae.zero();
        for (t, a) in row.iter().enumerate() {
            let cleared = q.mul(ctx, &e_value, a)?;
            let Some(p) = univariate(ctx, &r, &cleared, point, s)? else {
                return Ok(None);
            };
            c[t] = p;
        }
        f.push(c);
    }
    Ae::trim(&mut f);
    let chi_prime = ae.chi_prime(ctx)?;
    let chi_c = ae.chi_c(ctx)?;
    let fx = ae.xderivative(ctx, &f)?;
    let fxx = ae.xderivative(ctx, &fx)?;
    let fx2 = ae.xmul(ctx, &fx, &fx)?;
    let df = ae.xdelta(ctx, &f, &chi_prime, &chi_c)?;
    let dfx = ae.xdelta(ctx, &fx, &chi_prime, &chi_c)?;
    let t1 = ae.xmul(ctx, &dfx, &fx)?;
    let t2 = ae.xmul(ctx, &fxx, &df)?;
    let p3 = ae.xsub(ctx, &t1, &t2)?;
    let dfx_f = ae.xmul(ctx, &df, &fx)?;
    let d_chi_prime = ae.delta(ctx, &chi_prime, &chi_prime, &chi_c)?;
    let mut columns: Vec<BTreeMap<(usize, usize, usize), Rational>> = Vec::with_capacity(psi.len());
    for rows in psi {
        let mut h: X = Vec::with_capacity(rows.len());
        for (j, coordinates) in rows.iter().enumerate() {
            let mut c = ae.zero();
            for (t, digits) in coordinates.iter().enumerate().take(m) {
                let keep = (windows[j][t].max(0) as usize + 1).min(digits.len());
                c[t] = shifted(ctx, &r, &digits[..keep], &point[s])?;
            }
            h.push(c);
        }
        Ae::trim(&mut h);
        // X = (χ′·δH − H·δχ′)·f_x² − χ′·H_x·δf·f_x − χ′·(δf_x·f_x − f_xx·δf)·H = χ′³·D̃(H/χ′).
        let dh = ae.xdelta(ctx, &h, &chi_prime, &chi_c)?;
        let hx = ae.xderivative(ctx, &h)?;
        let a1 = ae.xscalar(ctx, &chi_prime, &dh)?;
        let a2 = ae.xscalar(ctx, &d_chi_prime, &h)?;
        let a = ae.xsub(ctx, &a1, &a2)?;
        let first = ae.xmul(ctx, &a, &fx2)?;
        let b = ae.xmul(ctx, &hx, &dfx_f)?;
        let second = ae.xscalar(ctx, &chi_prime, &b)?;
        let c = ae.xmul(ctx, &p3, &h)?;
        let third = ae.xscalar(ctx, &chi_prime, &c)?;
        let x = ae.xsub(ctx, &first, &second)?;
        let x = ae.xsub(ctx, &x, &third)?;
        let remainder = ae.prem(ctx, &x, &f)?;
        let mut column = BTreeMap::new();
        for (n, coefficient) in remainder.iter().enumerate() {
            for (t, p) in coefficient.iter().enumerate() {
                for (k, v) in p.coefficients().iter().enumerate() {
                    if !v.is_zero() {
                        column.insert((n, t, k), v.clone());
                    }
                }
            }
        }
        columns.push(column);
    }
    Ok(Some(kernel_basis(ctx, &columns)?))
}
