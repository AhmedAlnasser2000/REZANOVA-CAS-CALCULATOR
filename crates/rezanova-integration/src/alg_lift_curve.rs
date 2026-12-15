// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L47 (PORT4 G15d): the curve modulo 𝔭^r, checked from the proof's own data (owner decisions 26–29 and 31 of
//! 2026-12-14; the review checks in `.task_tmp/port4-g15/review-check-g15d*`).
//!
//! **C′ → GR.** C′ = Q(γ′), α = s·γ′ integral with relation μ̃, 𝔭 = (p, φ(α)) a Katz prime (G15c) and GR = GR(p^r, f)
//! from the Hensel factor φ̃ᵣ | μ̃ (L46). An element of the local ring R = (O_C′)_𝔭 maps by γ′ ↦ t/s. One with p in
//! its coordinates' denominators (p^k at most) is multiplied first by ψ̃ᵣ(α)^j, j = ⌈k/r⌉: since μ̃ = φ̃ᵣψ̃ᵣ + p^r·h and
//! φ̃ᵣ(α) is a unit at every other prime over p, ψ̃ᵣ(α) ∈ p^r·A at each of them, so ψ̃ᵣ(α)^j·v lies in A = Z₍ₚ₎\[α\] for
//! v ∈ R (A is the intersection of its localizations), and its image is divided by ψ̃ᵣ(t)^j, a unit of GR (one lift in
//! both places; the first review's Q3, checked). Then R = A\[1/ψ̃(α)\] and no element of R is refused.
//!
//! **The curve.** The finite order's multiplication table (over C\[x\]) through C → C′ → GR, and G15b's normal basis
//! η (its O_fin coordinates and their inverse) reduced modulo p^r; the two stay inverse over GR\[x\] (checked), and the
//! η-table ηₐη_b = Σ T_abc·η_c is checked to keep deg T_abc ≤ δₐ + δ_b − δ_c, so L(m·(x)∞) has the basis xʲηᵢ
//! (j ≤ m − δᵢ) over GR as over C′ (the pushforward to P¹ splits as ⊕ O(−δᵢ)). The maximality certificates are not
//! re-checked here: G15c's check at the same prime already makes the model smooth over R.

extern crate alloc;

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_katz::{FP, Reducer, row_times, table_product};
use crate::alg_maximal::tables;
use crate::alg_obstruction::{NormalCertificate, normal_matrices};
use crate::alg_places::{E, Nf};
use crate::alg_residue_divisors::Map;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::gr::{Gr, GrE, Lift, check_lift};
use crate::nf_reduce::integral_presentation;
use crate::poly::{Poly, PolyRing};
use crate::rational::Rational;

const FAIL: Code = Code::VerificationFailed;

/// A polynomial over GR.
pub type GP = Poly<GrE>;

/// C, C′ → GR (module docs).
pub struct LevelMap<'a> {
    /// GR(p^r, f).
    pub gr: Gr,
    /// C → C′.
    pub(crate) map: Map<'a>,
    /// γ′'s image t/s.
    alpha: GrE,
    /// ψ̃ᵣ(s·γ′) in C′.
    psi_c: E,
    /// ψ̃ᵣ(t)⁻¹ in GR.
    psi_inverse: GrE,
}

fn p_exponent(d: &BigInt, p: u64) -> u32 {
    let pb = BigInt::from(p);
    let mut k = 0;
    let mut v = d.abs();
    loop {
        let (q, r) = v.div_rem_trunc(&pb);
        if !r.is_zero() || v.is_zero() {
            return k;
        }
        v = q;
        k += 1;
    }
}

impl<'a> LevelMap<'a> {
    /// C′.
    pub fn target(&self) -> Nf<'a> {
        self.map.target
    }

    fn coordinates(&self, v: &E) -> Res<Vec<Rational>> {
        let p = self.map.target.representative(v)?;
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            let Alg::Base(q) = c else {
                return fail(FAIL, "C′ over Q");
            };
            out.push(q.clone());
        }
        Ok(out)
    }

    fn evaluate(&self, ctx: &mut Ctx, qs: &[Rational]) -> Res<GrE> {
        let g = &self.gr;
        let mut out = g.zero();
        for q in qs.iter().rev() {
            out = g.mul(ctx, &out, &self.alpha)?;
            let c = g.rational(ctx, q.numerator(), q.denominator())?;
            out = g.add(ctx, &out, &c)?;
        }
        Ok(out)
    }

    /// An element of R (module docs); refused when it is not 𝔭-integral.
    pub fn scalar(&self, ctx: &mut Ctx, v: &E) -> Res<GrE> {
        let qs = self.coordinates(v)?;
        let p = self.gr.p();
        let k = qs.iter().map(|q| p_exponent(q.denominator(), p)).max().unwrap_or(0);
        if k == 0 {
            return self.evaluate(ctx, &qs);
        }
        let j = k.div_ceil(self.gr.level());
        let t = self.map.target;
        let mut w = v.clone();
        let mut inverse = self.gr.one();
        for _ in 0..j {
            w = t.mul(ctx, &w, &self.psi_c)?;
            inverse = self.gr.mul(ctx, &inverse, &self.psi_inverse)?;
        }
        let ws = self.coordinates(&w)?;
        demand(
            ws.iter().all(|q| p_exponent(q.denominator(), p) == 0),
            FAIL,
            "an element of C′ integral at 𝔭",
        )?;
        let image = self.evaluate(ctx, &ws)?;
        self.gr.mul(ctx, &image, &inverse)
    }

    /// An element of C, through ι.
    pub fn constant(&self, ctx: &mut Ctx, v: &CurveConstant) -> Res<GrE> {
        let e = self.map.value(ctx, v)?;
        self.scalar(ctx, &e)
    }

    /// A polynomial over C′.
    pub fn target_poly(&self, ctx: &mut Ctx, r: &PolyRing<Gr>, p: &Poly<E>) -> Res<GP> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.scalar(ctx, c)?);
        }
        r.make(ctx, out)
    }

    /// A polynomial over C.
    pub fn poly(&self, ctx: &mut Ctx, r: &PolyRing<Gr>, p: &Poly<CurveConstant>) -> Res<GP> {
        let mut out = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            out.push(self.constant(ctx, c)?);
        }
        r.make(ctx, out)
    }

    /// An F_q element lifted to C′ by β ↦ s·γ′ (its coordinates read as integers; the producer's saturation).
    pub fn lift_residue(&self, ctx: &mut Ctx, red: &Reducer<'_>, a: &crate::fq::FqE) -> Res<E> {
        let t = self.map.target;
        let poly = red.field.to_parent_poly(ctx, a)?;
        let gamma = t.generator(ctx)?;
        let integral = integral_presentation(ctx, &t)?;
        let s = t.rational(ctx, &Rational::integer(integral.scale.clone()))?;
        let alpha = t.mul(ctx, &s, &gamma)?;
        let mut out = t.zero();
        for c in poly.coefficients().iter().rev() {
            out = t.mul(ctx, &out, &alpha)?;
            let crate::fq::FqE::W(w) = c else {
                return fail(FAIL, "F_q over F_p");
            };
            let cv = t.rational(ctx, &Rational::integer(BigInt::from(*w)))?;
            out = t.add(ctx, &out, &cv)?;
        }
        Ok(out)
    }
}

/// The level-r map from the checked level-1 prime `red` (G15c) and the certificate's Hensel factors.
pub fn level_map<'a>(ctx: &mut Ctx, red: &Reducer<'a>, image: &E, lift: &Lift) -> Res<LevelMap<'a>> {
    let target = red.target;
    let integral = integral_presentation(ctx, &target)?;
    let gr = check_lift(ctx, &red.prime, &red.field, &integral.integral, lift)?;
    let m = crate::alg_residue_divisors::map(ctx, red.c, target, image)?;
    let t = gr.generator(ctx)?;
    let s = gr.of_integer(ctx, &integral.scale)?;
    let s_inverse = gr.inverse(ctx, &s)?;
    let alpha = gr.mul(ctx, &t, &s_inverse)?;
    // ψ̃ᵣ(s·γ′) in C′ and ψ̃ᵣ(t) in GR.
    let gamma = target.generator(ctx)?;
    let sc = target.rational(ctx, &Rational::integer(integral.scale.clone()))?;
    let alpha_c = target.mul(ctx, &sc, &gamma)?;
    let mut psi_c = target.zero();
    let mut psi_t = gr.zero();
    for c in lift.psi.iter().rev() {
        psi_c = target.mul(ctx, &psi_c, &alpha_c)?;
        let cv = target.rational(ctx, &Rational::integer(c.clone()))?;
        psi_c = target.add(ctx, &psi_c, &cv)?;
        psi_t = gr.mul(ctx, &psi_t, &t)?;
        let cg = gr.of_integer(ctx, c)?;
        psi_t = gr.add(ctx, &psi_t, &cg)?;
    }
    demand(gr.is_unit(&psi_t), FAIL, "ψ̃ᵣ(t) a unit (gcd(φ, ψ) = 1)")?;
    let psi_inverse = gr.inverse(ctx, &psi_t)?;
    Ok(LevelMap {
        gr,
        map: m,
        alpha,
        psi_c,
        psi_inverse,
    })
}

/// The curve modulo 𝔭^r (module docs).
pub struct LiftedCurve {
    /// GR\[x\].
    pub x: PolyRing<Gr>,
    /// n.
    pub n: usize,
    /// δᵢ.
    pub weights: Vec<u64>,
    /// 1 − n + Σδᵢ.
    pub genus: u64,
    /// eta\[a\]\[i\]\[b\]: the i-th η-coordinate of ηₐ·η_b (the layout of [`table_product`]).
    pub eta: Vec<Vec<Vec<GP>>>,
    /// Rows: ηᵢ in O_fin's coordinates.
    pub to_order: Vec<Vec<GP>>,
}

/// The η-table modulo p^r (module docs).
pub fn lift_curve(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &NormalCertificate,
    lm: &LevelMap<'_>,
) -> Res<LiftedCurve> {
    let n = curve.coordinates.degree;
    let x = PolyRing::new(lm.gr.clone(), "x")?;
    let t = tables(s, &curve.finite)?;
    let mut finite = Vec::with_capacity(t.multiplication.len());
    for m in t.multiplication {
        let mut rows = Vec::with_capacity(m.len());
        for row in m {
            rows.push(row.iter().map(|p| lm.poly(ctx, &x, p)).collect::<Res<Vec<_>>>()?);
        }
        finite.push(rows);
    }
    let (fin, _) = normal_matrices(ctx, s, curve, normal)?;
    let mut rows = Vec::with_capacity(n);
    for row in &fin {
        let mut out = Vec::with_capacity(n);
        for v in row {
            demand(v.denominator().degree() == 0, FAIL, "η polynomial in O_fin")?;
            let p = lm.poly(ctx, &x, v.numerator())?;
            let d = lm.constant(ctx, &v.denominator().coefficients()[0])?;
            let d = lm.gr.inverse(ctx, &d)?;
            let d = x.constant(ctx, d)?;
            out.push(x.mul(ctx, &p, &d)?);
        }
        rows.push(out);
    }
    let mut to_eta = Vec::with_capacity(n);
    for row in &normal.finite_inverse {
        to_eta.push(row.iter().map(|p| lm.poly(ctx, &x, p)).collect::<Res<Vec<_>>>()?);
    }
    for (i, row) in rows.iter().enumerate() {
        let p = row_times(ctx, &x, row, &to_eta)?;
        for (j, v) in p.iter().enumerate() {
            let expected = if i == j { x.one() } else { x.zero() };
            demand(*v == expected, FAIL, "η a basis of O_fin modulo 𝔭^r")?;
        }
    }
    let weights = normal.weights.clone();
    demand(weights.len() == n, FAIL, "normal weights")?;
    let mut eta = vec_of(n, || vec_of(n, || vec_of(n, || x.zero())));
    for (a, ra) in rows.iter().enumerate() {
        for (b, rb) in rows.iter().enumerate() {
            let p = table_product(ctx, &x, &finite, ra, rb)?;
            let coords = row_times(ctx, &x, &p, &to_eta)?;
            for (c, v) in coords.into_iter().enumerate() {
                let bound = (weights[a] + weights[b]) as isize - weights[c] as isize;
                demand(
                    v.is_zero() || v.degree() <= bound,
                    FAIL,
                    "the η-table keeps the weights",
                )?;
                eta[a][c][b] = v;
            }
        }
    }
    let total: u64 = weights.iter().sum();
    demand(total + 1 >= n as u64, FAIL, "a nonnegative genus")?;
    Ok(LiftedCurve {
        x,
        n,
        genus: total + 1 - n as u64,
        weights,
        eta,
        to_order: rows,
    })
}

fn vec_of<T>(n: usize, f: impl Fn() -> T) -> Vec<T> {
    (0..n).map(|_| f()).collect()
}

/// An F_q polynomial's degree bound helper for the producer: the level-1 image of a GR polynomial.
pub fn reduce_poly(ctx: &mut Ctx, gr: &Gr, r1: &PolyRing<crate::fq::Fq>, p: &GP) -> Res<FP> {
    let mut out = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        out.push(gr.reduce(ctx, c)?);
    }
    r1.make(ctx, out)
}
