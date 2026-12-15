// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L38 (PORT4 G15a): the certificate that principal parts at infinity cannot be removed (TypeScript's infinity
//! obstruction), checked by differentiation, coordinates and one inconsistent linear system; and the holomorphy of a
//! differential through the codifferents of the maximal orders.
//!
//! **The theorem** (Liouville; Trager 1984, ch. 5; Schultz, "Trager's algorithm revisited", 2015, §4). Let h = g′ + r
//! in K with r·dx of at most simple poles at the finite places (D·r ∈ O_fin for a squarefree D: at a place over a
//! root of D, v(r) ≥ −e). If ∫h dx were elementary, h·dx = dG₀ + Σ γⱼ·duⱼ/uⱼ over C̄, and G = G₀ − g would make
//! r·dx − dG logarithmic: G has no finite pole (dG would have a double one), so G ∈ O_fin ⊗ C̄ (O_fin maximal), and
//! x·(r − G′) ∈ O_∞ ⊗ C̄ (O_∞ maximal; at a place over ∞, v(dx) = −e − 1). With η a basis of O_fin whose x^(−δᵢ)ηᵢ form
//! a basis of O_∞ (a normal basis), v(G) ≥ min(0, v(x·r)) at every place over ∞ (v(x·G′) = v(G) where G has a pole),
//! so G = Σ pⱼ·ηⱼ with deg pⱼ ≤ k₀ − δⱼ, k₀ = max(0, maxᵢ deg[x·r]ᵢ + δᵢ) ([·]ᵢ the η-coordinates). The condition is
//! linear over C: for every i, the polynomial part of x^δᵢ·[x·(r − G′)]ᵢ has no positive power of x. A vector c
//! with cᵀA = 0 and cᵀb ≠ 0 shows the system A·z = b has no solution over C, hence none over C̄: not elementary.
//!
//! **Holomorphy:** φ·dx is holomorphic at the finite places iff φ lies in the codifferent of O_fin (v(D⁻¹) = 1 − e in
//! characteristic 0), i.e. Tr(φ·eⱼ) ∈ C\[x\] for O_fin's basis; at infinity dx = −u⁻²·du, so iff Tr(−x²φ·eⱼ) ∈ C\[u\]_(u)
//! for O_∞'s basis.

extern crate alloc;

use alloc::vec::Vec;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveScalar, CurveSetting};
use crate::alg_derivative::differentiate;
use crate::alg_maximal::PolyMatrix;
use crate::algebraic::Alg;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::Ring;
use crate::poly::{Bezout, Poly, divide, extended_gcd};
use crate::quotient::verify_bezout;
use crate::tower::Element;

const FAIL: Code = Code::VerificationFailed;

type P = Poly<CurveConstant>;

/// A normal basis with its unimodularity certificates.
#[derive(Clone, Debug, PartialEq)]
pub struct NormalCertificate {
    /// ηᵢ.
    pub normal: Vec<Alg<Element>>,
    /// δᵢ ≥ 0.
    pub weights: Vec<u64>,
    /// The inverse of the η's coordinates in O_fin's basis (rows: ηᵢ), over C\[x\].
    pub finite_inverse: PolyMatrix,
    /// The inverse of the x^(−δᵢ)ηᵢ's coordinates in O_∞'s basis, over C\[u\]_(u).
    pub infinity_inverse: Vec<Vec<CurveScalar>>,
}

/// A matrix over C(x) or C(u), by rows.
pub type ScalarMatrix = Vec<Vec<CurveScalar>>;

/// The certificate (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Obstruction {
    /// g.
    pub field_part: Alg<Element>,
    /// r = h − g′.
    pub remainder: Alg<Element>,
    /// D, monic.
    pub denominator: P,
    /// gcd(D, D′) = 1.
    pub separable: Bezout<CurveConstant>,
    /// The normal basis.
    pub normal: NormalCertificate,
    /// c.
    pub witness: Vec<CurveConstant>,
}

fn x_power(ctx: &mut Ctx, s: &CurveSetting<'_>, k: i64) -> Res<Alg<Element>> {
    let r = &s.scalar.ring;
    let one = r.one();
    let monomial = r.monomial(ctx, s.c.one(), k.unsigned_abs() as usize)?;
    let v = if k >= 0 {
        s.scalar.make(ctx, &monomial, &one)?
    } else {
        s.scalar.make(ctx, &one, &monomial)?
    };
    s.scalar_native(ctx, &v)
}

/// A value's coordinates in an order's basis.
fn order_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    infinity: bool,
    v: &Alg<Element>,
) -> Res<Vec<CurveScalar>> {
    let order = if infinity { &curve.infinity } else { &curve.finite };
    s.order_coordinates(ctx, &curve.coordinates, order, v)
}

fn polynomial(s: &CurveSetting<'_>, v: &CurveScalar) -> Option<P> {
    (*v.denominator() == s.scalar.ring.one()).then(|| v.numerator().clone())
}

/// Whether a C(u) value lies in C\[u\]_(u).
fn local(s: &CurveSetting<'_>, v: &CurveScalar) -> bool {
    v.denominator().coefficient(0).is_some_and(|c| !s.c.is_zero(c))
}

/// Whether φ·dx is holomorphic (module docs).
pub fn holomorphic(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, phi: &Alg<Element>) -> Res<bool> {
    let x2 = x_power(ctx, s, 2)?;
    let at_infinity = s.owner.mul(ctx, &x2, phi)?;
    let at_infinity = s.owner.neg(ctx, &at_infinity)?;
    for (infinity, v) in [(false, phi), (true, &at_infinity)] {
        let f = s.chart_of(infinity);
        let gram = if infinity {
            &curve.infinity.gram
        } else {
            &curve.finite.gram
        };
        let a = order_coordinates(ctx, s, curve, infinity, v)?;
        // Tr(v·eⱼ) = Σₖ aₖ·Tr(eₖeⱼ), the trace form symmetric.
        for row in gram {
            let mut t = f.zero();
            for (ak, g) in a.iter().zip(row) {
                let p = f.mul(ctx, ak, g)?;
                t = f.add(ctx, &t, &p)?;
            }
            let ok = if infinity {
                local(s, &t)
            } else {
                polynomial(s, &t).is_some()
            };
            if !ok {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// The η-coordinates of a value: (F⁻¹)ᵀ times its O_fin coordinates.
fn normal_coordinates(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    inverse: &PolyMatrix,
    v: &Alg<Element>,
) -> Res<Vec<CurveScalar>> {
    let a = order_coordinates(ctx, s, curve, false, v)?;
    let f = &s.scalar;
    let mut out = alloc::vec![f.zero(); a.len()];
    for (ak, row) in a.iter().zip(inverse) {
        for (acc, w) in out.iter_mut().zip(row) {
            if w.is_zero() {
                continue;
            }
            let t = f.mul(ctx, &f.from_poly(w.clone()), ak)?;
            *acc = f.add(ctx, acc, &t)?;
        }
    }
    Ok(out)
}

fn degree(v: &CurveScalar) -> Option<i64> {
    (!v.numerator().is_zero()).then(|| v.numerator().degree() as i64 - v.denominator().degree() as i64)
}

/// The coefficients of x¹, x², … of the polynomial part of x^δ·v.
fn principal(ctx: &mut Ctx, s: &CurveSetting<'_>, v: &CurveScalar, delta: u64) -> Res<Vec<CurveConstant>> {
    let r = &s.scalar.ring;
    let shift = r.monomial(ctx, s.c.one(), delta as usize)?;
    let n = r.mul(ctx, v.numerator(), &shift)?;
    let q = divide(ctx, r, &n, v.denominator())?.quotient;
    Ok(q.coefficients().iter().skip(1).cloned().collect())
}

/// The system A·z = b (module docs): b's rows and A's columns, one row per (i, power).
fn system(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    o: &Obstruction,
) -> Res<(Vec<CurveConstant>, Vec<Vec<CurveConstant>>)> {
    let x = x_power(ctx, s, 1)?;
    let xr = s.owner.mul(ctx, &x, &o.remainder)?;
    let rho = normal_coordinates(ctx, s, curve, &o.normal.finite_inverse, &xr)?;
    let mut k0 = 0i64;
    for (v, d) in rho.iter().zip(&o.normal.weights) {
        if let Some(e) = degree(v) {
            k0 = k0.max(e + *d as i64);
        }
    }
    let mut columns = Vec::new();
    for (eta, d) in o.normal.normal.iter().zip(&o.normal.weights) {
        for t in 0..=(k0 - *d as i64).max(-1) {
            let xt = x_power(ctx, s, t)?;
            let g = s.owner.mul(ctx, &xt, eta)?;
            let dg = differentiate(ctx, s.owner.tower, s.owner.h, &g)?.value;
            let xdg = s.owner.mul(ctx, &x, &dg)?;
            columns.push(normal_coordinates(ctx, s, curve, &o.normal.finite_inverse, &xdg)?);
        }
    }
    let (mut b, mut a) = (Vec::new(), Vec::new());
    for (i, d) in o.normal.weights.iter().enumerate() {
        let bi = principal(ctx, s, &rho[i], *d)?;
        let mut cols = Vec::with_capacity(columns.len());
        for c in &columns {
            cols.push(principal(ctx, s, &c[i], *d)?);
        }
        let height = cols.iter().map(Vec::len).chain([bi.len()]).max().unwrap_or(0);
        for p in 0..height {
            b.push(bi.get(p).cloned().unwrap_or_else(|| s.c.zero()));
            a.push(
                cols.iter()
                    .map(|c| c.get(p).cloned().unwrap_or_else(|| s.c.zero()))
                    .collect(),
            );
        }
    }
    Ok((b, a))
}

/// The normal basis's coordinates: ηᵢ in O_fin's basis (polynomial, checked) and x^(−δᵢ)·ηᵢ in O_∞'s basis (in
/// C\[u\]_(u), checked), rows by i; G15c reduces them at a prime.
pub fn normal_matrices(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    o: &NormalCertificate,
) -> Res<(ScalarMatrix, ScalarMatrix)> {
    let n = o.normal.len();
    let mut fin = Vec::with_capacity(n);
    let mut inf = Vec::with_capacity(n);
    for (eta, d) in o.normal.iter().zip(&o.weights) {
        let row = order_coordinates(ctx, s, curve, false, eta)?;
        demand(
            row.iter().all(|v| polynomial(s, v).is_some()),
            FAIL,
            "normal basis in O_fin",
        )?;
        fin.push(row);
        let scale = x_power(ctx, s, -(*d as i64))?;
        let v = s.owner.mul(ctx, &scale, eta)?;
        let row = order_coordinates(ctx, s, curve, true, &v)?;
        demand(row.iter().all(|v| local(s, v)), FAIL, "normal basis in O_∞")?;
        inf.push(row);
    }
    Ok((fin, inf))
}

/// Checks the bases: F (η in O_fin) polynomial with a polynomial inverse; N (x^(−δᵢ)ηᵢ in O_∞) and its inverse in
/// C\[u\]_(u).
pub fn check_normal(ctx: &mut Ctx, s: &CurveSetting<'_>, curve: &AlgebraicCurve, o: &NormalCertificate) -> Res<()> {
    let n = curve.coordinates.degree;
    demand(
        o.normal.len() == n && o.weights.len() == n && o.finite_inverse.len() == n && o.infinity_inverse.len() == n,
        FAIL,
        "normal basis dimensions",
    )?;
    let (f, u) = (&s.scalar, &s.chart);
    let (fin, inf) = normal_matrices(ctx, s, curve, o)?;
    for (i, row) in fin.iter().enumerate() {
        for j in 0..n {
            let mut acc = f.zero();
            for (k, v) in row.iter().enumerate() {
                let w = o.finite_inverse[k]
                    .get(j)
                    .cloned()
                    .unwrap_or_else(|| s.scalar.ring.zero());
                let t = f.mul(ctx, v, &f.from_poly(w))?;
                acc = f.add(ctx, &acc, &t)?;
            }
            demand(
                acc == if i == j { f.one() } else { f.zero() },
                FAIL,
                "normal basis unimodular over C[x]",
            )?;
        }
    }
    for (i, row) in inf.iter().enumerate() {
        for j in 0..n {
            let mut acc = u.zero();
            for (k, v) in row.iter().enumerate() {
                let w = o.infinity_inverse[k].get(j).cloned().unwrap_or_else(|| u.zero());
                demand(local(s, &w), FAIL, "normal basis inverse in C[u]_(u)")?;
                let t = u.mul(ctx, v, &w)?;
                acc = u.add(ctx, &acc, &t)?;
            }
            demand(
                acc == if i == j { u.one() } else { u.zero() },
                FAIL,
                "normal basis unimodular at infinity",
            )?;
        }
    }
    Ok(())
}

/// Checks an infinity obstruction for the integrand `input` on a curve with certified maximal orders.
pub fn verify_obstruction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    input: &Alg<Element>,
    o: &Obstruction,
) -> Res<()> {
    let (k, h) = (s.owner, s.owner.h);
    let dg = differentiate(ctx, k.tower, h, &o.field_part)?.value;
    let sum = k.add(ctx, &dg, &o.remainder)?;
    demand(sum == *input, FAIL, "obstruction: h = g′ + r")?;
    let r = &s.scalar.ring;
    let d = &o.denominator;
    demand(
        d.degree() >= 0 && r.leading(d)? == s.c.one(),
        FAIL,
        "obstruction: monic D",
    )?;
    let dd = r.derivative(ctx, d)?;
    verify_bezout(ctx, r, d, &dd, &o.separable)?;
    demand(o.separable.gcd == r.one(), FAIL, "obstruction: D squarefree")?;
    let dk = s.scalar_native(ctx, &s.scalar.from_poly(d.clone()))?;
    let dr = k.mul(ctx, &dk, &o.remainder)?;
    let coordinates = order_coordinates(ctx, s, curve, false, &dr)?;
    demand(
        coordinates.iter().all(|v| polynomial(s, v).is_some()),
        FAIL,
        "obstruction: simple finite poles",
    )?;
    check_normal(ctx, s, curve, &o.normal)?;
    let (b, a) = system(ctx, s, curve, o)?;
    demand(o.witness.len() == b.len(), FAIL, "obstruction: witness length")?;
    let c = &s.c;
    let columns = a.first().map_or(0, Vec::len);
    for j in 0..columns {
        let mut acc = c.zero();
        for (w, row) in o.witness.iter().zip(&a) {
            let t = c.mul(ctx, w, &row[j])?;
            acc = c.add(ctx, &acc, &t)?;
        }
        demand(c.is_zero(&acc), FAIL, "obstruction: cᵀA = 0")?;
    }
    let mut acc = c.zero();
    for (w, v) in o.witness.iter().zip(&b) {
        let t = c.mul(ctx, w, v)?;
        acc = c.add(ctx, &acc, &t)?;
    }
    demand(!c.is_zero(&acc), FAIL, "obstruction: cᵀb ≠ 0")
}

/// A vector c with cᵀA = 0 and cᵀb ≠ 0 by Gauss–Jordan on \[A | b\] with the transformation (producer).
fn inconsistency(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    b: &[CurveConstant],
    a: &[Vec<CurveConstant>],
) -> Res<Vec<CurveConstant>> {
    let c = &s.c;
    let m = b.len();
    let columns = a.first().map_or(0, Vec::len) + 1;
    let mut rows: Vec<Vec<CurveConstant>> = a
        .iter()
        .zip(b)
        .map(|(row, v)| row.iter().cloned().chain([v.clone()]).collect())
        .collect();
    let mut e: Vec<Vec<CurveConstant>> = (0..m)
        .map(|i| (0..m).map(|j| if i == j { c.one() } else { c.zero() }).collect())
        .collect();
    let mut rank = 0;
    for col in 0..columns {
        let Some(p) = (rank..m).find(|&i| !c.is_zero(&rows[i][col])) else {
            continue;
        };
        rows.swap(rank, p);
        e.swap(rank, p);
        if col == columns - 1 {
            return Ok(e.swap_remove(rank));
        }
        let inv = crate::field::Field::inverse(c, ctx, &rows[rank][col])?;
        for v in rows[rank].iter_mut().chain(e[rank].iter_mut()) {
            *v = c.mul(ctx, v, &inv)?;
        }
        for k in 0..m {
            if k == rank || c.is_zero(&rows[k][col]) {
                continue;
            }
            let factor = rows[k][col].clone();
            for j in 0..columns {
                let t = c.mul(ctx, &factor, &rows[rank][j])?;
                rows[k][j] = c.sub(ctx, &rows[k][j], &t)?;
            }
            for j in 0..m {
                let t = c.mul(ctx, &factor, &e[rank][j])?;
                e[k][j] = c.sub(ctx, &e[k][j], &t)?;
            }
        }
        rank += 1;
    }
    fail(FAIL, "obstruction: the system at infinity is consistent")
}

/// The normal basis with its unimodularity certificates (producer).
pub fn normal_certificate(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &crate::alg_infinity::NormalBasis,
) -> Res<NormalCertificate> {
    let n = curve.coordinates.degree;
    let weights: Vec<u64> = normal.weights.iter().map(|w| *w as u64).collect();
    let f = &s.scalar;
    let mut fin = Vec::with_capacity(n);
    let mut inf = Vec::with_capacity(n);
    for (eta, w) in normal.basis.iter().zip(&weights) {
        fin.push(order_coordinates(ctx, s, curve, false, eta)?);
        let scale = x_power(ctx, s, -(*w as i64))?;
        let v = s.owner.mul(ctx, &scale, eta)?;
        inf.push(order_coordinates(ctx, s, curve, true, &v)?);
    }
    let Some((fi, _)) = crate::alg_matrix::invert_determinant(ctx, f, &fin)? else {
        return fail(FAIL, "normal basis invertible");
    };
    let Some((ii, _)) = crate::alg_matrix::invert_determinant(ctx, &s.chart, &inf)? else {
        return fail(FAIL, "normal basis invertible at infinity");
    };
    let mut finite_inverse = Vec::with_capacity(n);
    for row in &fi {
        let mut out = Vec::with_capacity(n);
        for v in row {
            out.push(polynomial(s, v).ok_or_else(|| crate::execution::Error {
                code: FAIL,
                reason: "normal basis unimodular over C[x]".into(),
            })?);
        }
        finite_inverse.push(out);
    }
    Ok(NormalCertificate {
        normal: normal.basis.clone(),
        weights,
        finite_inverse,
        infinity_inverse: ii,
    })
}

/// The certificate from G11's reduction that stopped at infinity and the curve's normal basis (producer).
pub fn certify_obstruction(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    reduction: &crate::alg_infinity::DifferentialReduction,
    normal: &crate::alg_infinity::NormalBasis,
) -> Res<Obstruction> {
    let hermite = &reduction.hermite;
    let r = &s.scalar.ring;
    let d = crate::poly::monic(ctx, r, &hermite.remainder_denominator)?;
    let dd = r.derivative(ctx, &d)?;
    let separable = extended_gcd(ctx, r, &d, &dd)?;
    let mut o = Obstruction {
        field_part: hermite.field_part.clone(),
        remainder: hermite.remainder.clone(),
        denominator: d,
        separable,
        normal: normal_certificate(ctx, s, curve, normal)?,
        witness: Vec::new(),
    };
    let (b, a) = system(ctx, s, curve, &o)?;
    o.witness = inconsistency(ctx, s, &b, &a)?;
    Ok(o)
}

#[cfg(test)]
mod tests;
