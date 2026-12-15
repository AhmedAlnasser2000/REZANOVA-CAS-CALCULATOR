// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L50 (PORT4 G15e): the good model (Q, W⁰, W^∞) of Cai–Keller (arXiv 2610.33970, §3.1; Tuitman, Finite Fields
//! Appl. 45 (2017), Assumption 1) built from G15b's normal basis η (owner decisions 35–40 of 2026-12-15).
//!
//! **The model.** y is the first primitive element among ηₖ, then ηₐ + ηᵦ, then ηₐ + 2ηᵦ (index order, the identity
//! skipped): its powers yᵏ (k < n) in η's coordinates form Y, invertible over C(x) exactly when y generates K. Q is y's
//! characteristic polynomial, read from yⁿ = Σ cₖyᵏ (monic, with C\[x\] coefficients since y is integral; checked).
//! W⁰ = Y⁻¹ gives ηᵢ = Σₖ W⁰ᵢₖyᵏ, and W^∞ follows from the weights: x^(−δᵢ)ηᵢ, so W = (W⁰)⁻¹W^∞ = diag(x^(−δ)) and
//! the spaces of Cai–Keller Thm 5.3 become degree boxes (L52). Δ = (−1)^(n(n−1)/2)·Res_y(Q, Q_y) and
//! r = Δ/gcd(Δ, Δ′) (the gcd monic, so r is squarefree with Δ's zeros and leading coefficient).
//!
//! **The connection.** dηⱼ/dx = Σᵢ G⁰ᵢⱼηᵢ, from ηⱼ = Σₖ W⁰ⱼₖyᵏ and y′ = −Q_x(x, y)/Q_y(x, y) (Q_y inverted by
//! solving with its multiplication matrix over C(x)); M⁰ = r·G⁰ is polynomial (CK Prop. 4.7 (1); checked). At
//! infinity b^∞ⱼ = x^(−δⱼ)ηⱼ has G^∞ᵢⱼ = x^(δᵢ−δⱼ)G⁰ᵢⱼ − δⱼ/x·\[i = j\], and its residue matrix G^∞₋₁ = −x·G^∞ at
//! x = ∞ (CK Prop. 5.9) is a constant matrix; a positive power of x there would make ∇ irregular and is refused.
//!
//! Everything here is exact over the constant field; the conditions at the prime are checked where the prime is known.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_curve::{AlgebraicCurve, CurveConstant, CurveSetting};
use crate::alg_katz::{row_times, table_product};
use crate::alg_matrix::invert_determinant;
use crate::alg_maximal::tables;
use crate::alg_obstruction::{NormalCertificate, normal_matrices};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::poly::{Poly, PolyRing, exact_divide, gcd};
use crate::rational_function::{Fraction, FractionField};
use crate::subresultant::resultant;

const FAIL: Code = Code::VerificationFailed;

/// The η-table over C\[x\]: `eta[a][i][b]` is the i-th coordinate of ηₐ·η_b (L47's layout).
#[derive(Clone, Debug, PartialEq)]
pub struct EtaTable<E> {
    /// n.
    pub n: usize,
    /// δᵢ.
    pub weights: Vec<u64>,
    /// The table.
    pub eta: Vec<Vec<Vec<Poly<E>>>>,
}

/// The model (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct Model<E> {
    /// n.
    pub n: usize,
    /// δᵢ.
    pub weights: Vec<u64>,
    /// g = 1 − n + Σδᵢ.
    pub genus: u64,
    /// The index of η's identity element.
    pub one: usize,
    /// y = Σ yᵢηᵢ.
    pub y: Vec<E>,
    /// yᵏ in η's coordinates, k = 0..=n.
    pub powers: Vec<Vec<Poly<E>>>,
    /// Q = Yⁿ + Σ_(k<n) qₖYᵏ.
    pub q: Vec<Poly<E>>,
    /// W⁰: ηᵢ = Σₖ w0\[i\]\[k\]·yᵏ.
    pub w0: Vec<Vec<Fraction<E>>>,
    /// Δ.
    pub disc: Poly<E>,
    /// r.
    pub r: Poly<E>,
    /// M⁰ = r·G⁰: `m0[i][j]` with dηⱼ = Σᵢ G⁰ᵢⱼηᵢ·dx.
    pub m0: Vec<Vec<Poly<E>>>,
    /// G^∞₋₁.
    pub ginf: Vec<Vec<E>>,
}

fn unit<F: Ring>(f: &F, n: usize, i: usize) -> Vec<F::E> {
    (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect()
}

/// The identity's index: a weight-0 ηᵢ whose table is the identity.
fn identity<F: Field>(t: &EtaTable<F::E>, x: &PolyRing<F>) -> Res<usize> {
    let n = t.n;
    for i in 0..n {
        let ok = t.weights[i] == 0
            && (0..n).all(|c| (0..n).all(|b| t.eta[i][c][b] == if c == b { x.one() } else { x.zero() }));
        if ok {
            return Ok(i);
        }
    }
    fail(FAIL, "η contains the identity")
}

/// The candidates for y in order (module docs).
fn candidates<F: Field>(ctx: &mut Ctx, f: &F, n: usize, one: usize) -> Res<Vec<Vec<F::E>>> {
    let idx: Vec<usize> = (0..n).filter(|i| *i != one).collect();
    let mut out = Vec::new();
    for &a in &idx {
        out.push(unit(f, n, a));
    }
    let two = f.of_integer(ctx, &BigInt::from(2u64))?;
    for coefficient in [f.one(), two] {
        for (i, &a) in idx.iter().enumerate() {
            for &b in &idx[i + 1..] {
                let mut v = unit(f, n, a);
                v[b] = coefficient.clone();
                out.push(v);
            }
        }
    }
    Ok(out)
}

fn to_fractions<F: Field>(ff: &FractionField<F>, v: &[Poly<F::E>]) -> Vec<Fraction<F::E>> {
    v.iter().map(|p| ff.from_poly(p.clone())).collect()
}

fn polynomial<F: Field>(ctx: &mut Ctx, x: &PolyRing<F>, v: &Fraction<F::E>, what: &'static str) -> Res<Poly<F::E>> {
    demand(v.denominator().degree() == 0, FAIL, what)?;
    let d = x.leading(v.denominator())?;
    let inv = x.base.inverse(ctx, &d)?;
    x.scale(ctx, v.numerator(), &inv)
}

/// The η-table over C\[x\] from the curve and G15b's normal basis (the products of L47 over C itself).
pub fn eta_table(
    ctx: &mut Ctx,
    s: &CurveSetting<'_>,
    curve: &AlgebraicCurve,
    normal: &NormalCertificate,
) -> Res<EtaTable<CurveConstant>> {
    let n = curve.coordinates.degree;
    let x = &s.scalar.ring;
    let t = tables(s, &curve.finite)?;
    let (fin, _) = normal_matrices(ctx, s, curve, normal)?;
    let mut rows = Vec::with_capacity(n);
    for row in &fin {
        let mut out = Vec::with_capacity(n);
        for v in row {
            out.push(polynomial(ctx, x, v, "η polynomial in O_fin")?);
        }
        rows.push(out);
    }
    let to_eta = &normal.finite_inverse;
    let mut eta = vec![vec![vec![x.zero(); n]; n]; n];
    for (a, ra) in rows.iter().enumerate() {
        for (b, rb) in rows.iter().enumerate() {
            let p = table_product(ctx, x, t.multiplication, ra, rb)?;
            let coords = row_times(ctx, x, &p, to_eta)?;
            for (c, v) in coords.into_iter().enumerate() {
                eta[a][c][b] = v;
            }
        }
    }
    demand(normal.weights.len() == n, FAIL, "normal weights")?;
    Ok(EtaTable {
        n,
        weights: normal.weights.clone(),
        eta,
    })
}

/// a·z as a map z ↦ coordinates: `m[i][b]` = (a·η_b)ᵢ.
#[allow(clippy::needless_range_loop, reason = "the matrix's columns by index")]
fn multiplication<R: Ring>(ctx: &mut Ctx, r: &R, eta: &[Vec<Vec<R::E>>], a: &[R::E]) -> Res<Vec<Vec<R::E>>> {
    let n = a.len();
    let mut m = vec![vec![r.zero(); n]; n];
    for b in 0..n {
        let e = unit(r, n, b);
        let p = table_product(ctx, r, eta, a, &e)?;
        for (i, v) in p.into_iter().enumerate() {
            m[i][b] = v;
        }
    }
    Ok(m)
}

/// Solves m·z = w over a field.
fn solve<F: Field>(ctx: &mut Ctx, f: &F, m: &[Vec<F::E>], w: &[F::E]) -> Res<Vec<F::E>> {
    let Some((inv, _)) = invert_determinant(ctx, f, &m.to_vec())? else {
        return fail(FAIL, "an invertible multiplication matrix");
    };
    let mut out = Vec::with_capacity(w.len());
    for row in &inv {
        let mut s = f.zero();
        for (a, b) in row.iter().zip(w) {
            let t = f.mul(ctx, a, b)?;
            s = f.add(ctx, &s, &t)?;
        }
        out.push(s);
    }
    Ok(out)
}

/// The model (module docs).
pub fn model<F: Field + Clone>(ctx: &mut Ctx, field: &F, t: &EtaTable<F::E>) -> Res<Model<F::E>> {
    let n = t.n;
    demand(
        n >= 2 && t.weights.len() == n && t.eta.len() == n,
        FAIL,
        "an η-table of degree n ≥ 2",
    )?;
    let x = PolyRing::new(field.clone(), "x")?;
    let ff = FractionField::new(x.clone());
    let one = identity(t, &x)?;
    let fe: Vec<Vec<Vec<Fraction<F::E>>>> = t
        .eta
        .iter()
        .map(|a| a.iter().map(|row| to_fractions(&ff, row)).collect())
        .collect();
    // y and Y.
    let mut chosen = None;
    for cand in candidates(ctx, field, n, one)? {
        let y: Vec<Poly<F::E>> = cand.iter().map(|c| x.constant(ctx, c.clone())).collect::<Res<_>>()?;
        let mut powers = vec![unit(&x, n, one)];
        for _ in 0..n {
            let last = powers.last().expect("one power");
            let next = table_product(ctx, &x, &t.eta, last, &y)?;
            powers.push(next);
        }
        let ym: Vec<Vec<Fraction<F::E>>> = powers[..n].iter().map(|row| to_fractions(&ff, row)).collect();
        if let Some((inv, _)) = invert_determinant(ctx, &ff, &ym)? {
            chosen = Some((cand, powers, inv));
            break;
        }
    }
    let Some((y, powers, w0)) = chosen else {
        return fail(FAIL, "a primitive element among the η-combinations");
    };
    // Q: yⁿ = Σ cₖyᵏ, qₖ = −cₖ.
    let top = to_fractions(&ff, &powers[n]);
    let c = row_times(ctx, &ff, &top, &w0)?;
    let mut q = Vec::with_capacity(n);
    for v in &c {
        let neg = ff.neg(ctx, v)?;
        q.push(polynomial(ctx, &x, &neg, "Q has polynomial coefficients")?);
    }
    // Δ and r.
    let yr = PolyRing::new(x.clone(), "Y")?;
    let mut qc = q.clone();
    qc.push(x.one());
    let qy_poly = yr.make(ctx, qc)?;
    let dqy = yr.derivative(ctx, &qy_poly)?;
    let res = resultant(ctx, &yr, &qy_poly, &dqy)?;
    let disc = if (n * (n - 1) / 2) % 2 == 1 {
        x.neg(ctx, &res)?
    } else {
        res
    };
    demand(!disc.is_zero(), FAIL, "Q separable")?;
    let ddisc = x.derivative(ctx, &disc)?;
    let common = gcd(ctx, &x, &disc, &ddisc)?;
    let r = exact_divide(ctx, &x, &disc, &common)?;
    // y′ = −Q_x(x, y)/Q_y(x, y).
    let mut qx = vec![x.zero(); n];
    let mut qyv = vec![x.zero(); n];
    for k in 0..=n {
        let coefficient = if k == n { x.one() } else { q[k].clone() };
        let dk = x.derivative(ctx, &coefficient)?;
        for i in 0..n {
            let a = x.mul(ctx, &dk, &powers[k][i])?;
            qx[i] = x.add(ctx, &qx[i], &a)?;
            if k >= 1 {
                let kk = x.of_integer(ctx, &BigInt::from(k as u64))?;
                let b = x.mul(ctx, &coefficient, &powers[k - 1][i])?;
                let b = x.mul(ctx, &kk, &b)?;
                qyv[i] = x.add(ctx, &qyv[i], &b)?;
            }
        }
    }
    let mqy = multiplication(ctx, &ff, &fe, &to_fractions(&ff, &qyv))?;
    let mut minus_qx = Vec::with_capacity(n);
    for v in &qx {
        let f = ff.from_poly(v.clone());
        minus_qx.push(ff.neg(ctx, &f)?);
    }
    let dy = solve(ctx, &ff, &mqy, &minus_qx)?;
    // G⁰: dηⱼ = Σₖ (W⁰ⱼₖ)′yᵏ + W⁰ⱼₖ·k·yᵏ⁻¹·y′.
    let fp: Vec<Vec<Fraction<F::E>>> = powers.iter().map(|row| to_fractions(&ff, row)).collect();
    let mut dpow = Vec::with_capacity(n);
    for k in 0..n {
        if k == 0 {
            dpow.push(vec![ff.zero(); n]);
            continue;
        }
        let p = table_product(ctx, &ff, &fe, &fp[k - 1], &dy)?;
        let kk = ff.of_integer(ctx, &BigInt::from(k as u64))?;
        dpow.push(p.iter().map(|v| ff.mul(ctx, &kk, v)).collect::<Res<Vec<_>>>()?);
    }
    let mut m0 = vec![vec![x.zero(); n]; n];
    for j in 0..n {
        let mut d = vec![ff.zero(); n];
        for k in 0..n {
            let wd = ff.derivative(ctx, &w0[j][k])?;
            for i in 0..n {
                let a = ff.mul(ctx, &wd, &fp[k][i])?;
                let b = ff.mul(ctx, &w0[j][k], &dpow[k][i])?;
                let s = ff.add(ctx, &a, &b)?;
                d[i] = ff.add(ctx, &d[i], &s)?;
            }
        }
        let rf = ff.from_poly(r.clone());
        for i in 0..n {
            let v = ff.mul(ctx, &rf, &d[i])?;
            m0[i][j] = polynomial(ctx, &x, &v, "M⁰ = r·G⁰ polynomial")?;
        }
    }
    // G^∞₋₁.
    let mut ginf = vec![vec![field.zero(); n]; n];
    let lr = x.leading(&r)?;
    let lr_inv = field.inverse(ctx, &lr)?;
    for i in 0..n {
        for j in 0..n {
            let m = &m0[i][j];
            let mut v = field.zero();
            if !m.is_zero() {
                let e = 1 + t.weights[i] as isize - t.weights[j] as isize + m.degree() - r.degree();
                demand(e <= 0, FAIL, "∇ regular at ∞")?;
                if e == 0 {
                    let lm = x.leading(m)?;
                    v = field.mul(ctx, &lm, &lr_inv)?;
                }
            }
            v = field.neg(ctx, &v)?;
            if i == j {
                let d = field.of_integer(ctx, &BigInt::from(t.weights[j]))?;
                v = field.add(ctx, &v, &d)?;
            }
            ginf[i][j] = v;
        }
    }
    let total: u64 = t.weights.iter().sum();
    demand(total + 1 >= n as u64, FAIL, "a nonnegative genus")?;
    Ok(Model {
        n,
        weights: t.weights.clone(),
        genus: total + 1 - n as u64,
        one,
        y,
        powers,
        q,
        w0,
        disc,
        r,
        m0,
        ginf,
    })
}

/// a·y in y's powers, modulo Q.
fn times_y<F: Field>(ctx: &mut Ctx, x: &PolyRing<F>, q: &[Poly<F::E>], a: &[Poly<F::E>]) -> Res<Vec<Poly<F::E>>> {
    let n = q.len();
    let mut out = vec![x.zero(); n];
    out[1..n].clone_from_slice(&a[..n - 1]);
    let top = &a[n - 1];
    if !top.is_zero() {
        for k in 0..n {
            let t = x.mul(ctx, top, &q[k])?;
            out[k] = x.sub(ctx, &out[k], &t)?;
        }
    }
    Ok(out)
}

/// Newton's data for F(y) (CK Lemma 3.1 and Prop. 4.3): s = Δ·(∂Q/∂y)⁻¹ in y's powers (polynomial by the resultant
/// identity; checked), and the least m ≥ 1 with r^m = g·Δ.
#[allow(clippy::type_complexity)]
pub fn newton_data<F: Field + Clone>(
    ctx: &mut Ctx,
    field: &F,
    m: &Model<F::E>,
) -> Res<(Vec<Poly<F::E>>, Poly<F::E>, u64)> {
    let n = m.n;
    let x = PolyRing::new(field.clone(), "x")?;
    let ff = FractionField::new(x.clone());
    let mut qy = vec![x.zero(); n];
    let nn = x.of_integer(ctx, &BigInt::from(n as u64))?;
    qy[n - 1] = nn;
    for k in 1..n {
        let kk = x.of_integer(ctx, &BigInt::from(k as u64))?;
        let t = x.mul(ctx, &kk, &m.q[k])?;
        qy[k - 1] = x.add(ctx, &qy[k - 1], &t)?;
    }
    let mut columns = vec![qy];
    for _ in 1..n {
        let last = columns.last().expect("a column");
        let next = times_y(ctx, &x, &m.q, last)?;
        columns.push(next);
    }
    let mat: Vec<Vec<Fraction<F::E>>> = (0..n)
        .map(|i| columns.iter().map(|c| ff.from_poly(c[i].clone())).collect())
        .collect();
    let mut rhs = vec![ff.zero(); n];
    rhs[0] = ff.from_poly(m.disc.clone());
    let z = solve(ctx, &ff, &mat, &rhs)?;
    let mut s = Vec::with_capacity(n);
    for v in &z {
        s.push(polynomial(ctx, &x, v, "s = Δ/Q_y polynomial")?);
    }
    let mut power = m.r.clone();
    for exponent in 1..=(2 * n as u64 + 2) {
        let d = crate::poly::divide(ctx, &x, &power, &m.disc)?;
        if d.remainder.is_zero() {
            return Ok((s, d.quotient, exponent));
        }
        power = x.mul(ctx, &power, &m.r)?;
    }
    fail(FAIL, "Δ divides a power of r")
}

/// W⁰ over powers of r: rows of (numerator, exponent).
pub type W0Table<E> = Vec<Vec<(Poly<E>, u64)>>;

/// W⁰ over powers of r: `out[i][k] = (N, a)` with W⁰ᵢₖ = N/r^a (a least; the denominator divides r^a, checked).
pub fn w0_over_r<F: Field + Clone>(ctx: &mut Ctx, field: &F, m: &Model<F::E>) -> Res<W0Table<F::E>> {
    let x = PolyRing::new(field.clone(), "x")?;
    let mut out = Vec::with_capacity(m.n);
    for row in &m.w0 {
        let mut line = Vec::with_capacity(m.n);
        for v in row {
            let mut power = x.one();
            let mut found = None;
            for a in 0..=(2 * m.n as u64 + 2) {
                let d = crate::poly::divide(ctx, &x, &power, v.denominator())?;
                if d.remainder.is_zero() {
                    let num = x.mul(ctx, v.numerator(), &d.quotient)?;
                    found = Some((num, a));
                    break;
                }
                power = x.mul(ctx, &power, &m.r)?;
            }
            let Some(entry) = found else {
                return fail(FAIL, "W⁰ ∈ GL(C[x, 1/r])");
            };
            line.push(entry);
        }
        out.push(line);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
