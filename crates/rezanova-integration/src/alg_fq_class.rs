// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L43 (PORT4 G15c): divisor classes on a curve reduced at a prime (G15c's [`crate::alg_katz`]), certified by
//! membership tests and one rank: whether N·D̄ is principal (owner decisions 21–24 of 2026-12-14).
//!
//! **Ideals.** An effective divisor E is its ideal on each chart, in η-coordinates: over F_q\[x\] an upper-triangular
//! basis (row i zero before column i, nonzero diagonal); at infinity, in the basis x^(−δ)·η over F_q\[u\]_(u), an
//! upper-triangular basis with diagonal exactly u^dᵢ, kept as polynomials of degree below P = Σ dᵢ (the ideal contains
//! u^P·O_∞, so it is determined modulo u^P). Membership and the canonical remainder are column by column: division by
//! the diagonal (finite) or truncation below u^dᵢ (infinity). deg E = Σ deg(diagonal) + Σ dᵢ.
//!
//! **Relations.** "div g + Σ Yₜ + k·A ≥ X" for effective Yₜ, X (ideals) and A = r·(x)∞: g times every product of the
//! Yₜ's basis rows lies in X's ideal (finite), and u^(k·r)·g times every product of their rows at infinity lies in X's
//! ideal there; with deg X = Σ deg Yₜ + k·n·r both sides have degree zero, so div g = X − Σ Yₜ − k·A exactly. The
//! chain's identities are all of this form:
//!
//! - a product J = I·I′ (g = 1);
//! - the start: D̄ = D⁺ − D⁻ (the specialized components with whole-number counts), E₁ ~ A + D̄ by
//!   div f₀ + D⁺ + A ≥ E₁ + D⁻ (the product E₁·D⁻);
//! - a step: div g + Eₐ + E_b − A ≥ E_c, so E_c ~ A + (cₐ + c_b)·D̄ when Eₐ ~ A + cₐ·D̄ and E_b ~ A + c_b·D̄;
//!   every Eₖ has degree n·r.
//!
//! **The end.** E_N ~ A + N·D̄, so N·D̄ is principal iff L(A − E_N) ≠ 0. That space is the kernel of the evaluation
//! map L(A) → O_fin/I(E_N) ⊕ O_∞/I∞(E_N), f ↦ (f, u^r·f), with L(A)'s basis xʲηᵢ (0 ≤ j ≤ r − δᵢ; Hess 2002,
//! Thm 5.1 with D = 0): a nonzero kernel vector shows N·D̄ principal; a full-rank witness (an invertible maximal minor
//! with its inverse) shows it is not.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_katz::{FMat, FP, Reduced, table_product};
use crate::alg_places::Mat;
use crate::alg_residue_divisors::Component;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_lattice::FqFraction;
use crate::poly::{PolyRing, divide};

const FAIL: Code = Code::VerificationFailed;

/// A function: its η-coordinates' numerators over one denominator.
#[derive(Clone, Debug, PartialEq)]
pub struct Function {
    /// The numerators.
    pub numerators: Vec<FP>,
    /// The denominator.
    pub denominator: FP,
}

/// Where an ideal comes from.
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    /// A G15b component, specialized: integral rows ℓ = U·B of its ideal over C′ (B G15b's basis), whose reductions
    /// span this ideal.
    Component {
        /// The component's index.
        index: usize,
        /// ℓ (coordinates in O_fin's basis over C′\[x\], or O_∞'s over C′\[u\]).
        lifts: Mat,
        /// U.
        coefficients: Mat,
    },
    /// The product of two earlier ideals.
    Product(usize, usize),
    /// E₁, by the chain's opening relation.
    Start,
    /// E_c from Eₐ + E_b − A + div g.
    Step {
        /// a.
        left: usize,
        /// b.
        right: usize,
        /// g.
        function: Function,
    },
}

/// An ideal on both charts (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct ClassIdeal {
    /// The finite basis.
    pub finite: FMat,
    /// The basis at infinity.
    pub infinity: FMat,
    /// Its source.
    pub source: Source,
}

/// The end of a chain.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// A nonzero element of L(A − E_N), by its coordinates in L(A)'s basis.
    Principal(Vec<FqE>),
    /// The evaluation matrix's rows forming an invertible minor, and its inverse.
    Empty {
        /// The rows.
        rows: Vec<usize>,
        /// The inverse.
        inverse: Vec<Vec<FqE>>,
    },
}

/// A chain from D̄ to N·D̄ (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct ClassChain {
    /// r.
    pub anchor: u64,
    /// The ideals, each from earlier ones (the start from the opening relation).
    pub ideals: Vec<ClassIdeal>,
    /// D⁺'s ideal.
    pub positive: usize,
    /// D⁻'s ideal.
    pub negative: usize,
    /// E₁·D⁻'s ideal.
    pub joined: usize,
    /// f₀.
    pub opening: Function,
    /// E_N.
    pub last: usize,
    /// The end.
    pub end: End,
}

// ---- Truncated series in u. ----

/// Coefficients of u⁰, u¹, … (missing ones zero).
pub type Series = Vec<FqE>;

pub(crate) fn series_of(f: &Fq, p: &FP, len: usize) -> Series {
    let mut out = vec![f.zero(); len];
    for (o, c) in out.iter_mut().zip(p.coefficients()) {
        *o = c.clone();
    }
    out
}

pub(crate) fn series_mul(ctx: &mut Ctx, f: &Fq, a: &[FqE], b: &[FqE], len: usize) -> Res<Series> {
    let mut out = vec![f.zero(); len];
    for (i, x) in a.iter().enumerate().take(len) {
        if f.is_zero(x) {
            continue;
        }
        for (j, y) in b.iter().enumerate().take(len - i) {
            if f.is_zero(y) {
                continue;
            }
            let t = f.mul(ctx, x, y)?;
            out[i + j] = f.add(ctx, &out[i + j], &t)?;
        }
    }
    Ok(out)
}

pub(crate) fn series_inverse(ctx: &mut Ctx, f: &Fq, a: &[FqE], len: usize) -> Res<Series> {
    let a0 = a.first().cloned().unwrap_or_else(|| f.zero());
    demand(!f.is_zero(&a0), FAIL, "a unit at u = 0")?;
    let inv0 = f.inverse(ctx, &a0)?;
    let mut out = vec![f.zero(); len];
    for k in 0..len {
        let mut acc = if k == 0 { f.one() } else { f.zero() };
        for i in 1..=k.min(a.len().saturating_sub(1)) {
            let t = f.mul(ctx, &a[i], &out[k - i])?;
            acc = f.sub(ctx, &acc, &t)?;
        }
        out[k] = f.mul(ctx, &acc, &inv0)?;
    }
    Ok(out)
}

pub(crate) fn series_sub(ctx: &mut Ctx, f: &Fq, a: &mut [FqE], b: &[FqE]) -> Res<()> {
    for (x, y) in a.iter_mut().zip(b) {
        if !f.is_zero(y) {
            *x = f.sub(ctx, x, y)?;
        }
    }
    Ok(())
}

/// A fraction of F_q\[u\]_(u) as a series.
pub fn fraction_series(ctx: &mut Ctx, f: &Fq, v: &FqFraction, len: usize) -> Res<Series> {
    let n = series_of(f, v.numerator(), len);
    let d = series_of(f, v.denominator(), len);
    let inv = series_inverse(ctx, f, &d, len)?;
    series_mul(ctx, f, &n, &inv, len)
}

/// a·b at infinity (series coordinates in the basis x^(−δ)·η).
pub(crate) fn local_product(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    a: &[Series],
    b: &[Series],
    len: usize,
) -> Res<Vec<Series>> {
    let f = &red.reducer.field;
    let n = red.n;
    let mut out = vec![vec![f.zero(); len]; n];
    for (ia, va) in a.iter().enumerate() {
        if va.iter().all(|c| f.is_zero(c)) {
            continue;
        }
        for (ib, vb) in b.iter().enumerate() {
            if vb.iter().all(|c| f.is_zero(c)) {
                continue;
            }
            let ab = series_mul(ctx, f, va, vb, len)?;
            for (c, o) in out.iter_mut().enumerate() {
                let t = &red.local[ia][ib][c];
                if t.is_zero() {
                    continue;
                }
                let ts = series_of(f, t, len);
                let v = series_mul(ctx, f, &ab, &ts, len)?;
                for (x, y) in o.iter_mut().zip(&v) {
                    *x = f.add(ctx, x, y)?;
                }
            }
        }
    }
    Ok(out)
}

// ---- Ideals. ----

/// The diagonal exponents dᵢ of an ideal at infinity (each diagonal entry exactly u^dᵢ, each row zero before it).
pub fn local_exponents(f: &Fq, basis: &FMat, n: usize) -> Res<Vec<usize>> {
    demand(
        basis.len() == n && basis.iter().all(|row| row.len() == n),
        FAIL,
        "an ideal at infinity: n rows",
    )?;
    let mut out = Vec::with_capacity(n);
    for (i, row) in basis.iter().enumerate() {
        demand(
            row[..i].iter().all(|p| p.is_zero()),
            FAIL,
            "upper triangular at infinity",
        )?;
        let d = &row[i];
        let k = d.degree();
        demand(k >= 0, FAIL, "a nonzero diagonal at infinity")?;
        let k = k as usize;
        demand(
            d.coefficients()[..k].iter().all(|c| f.is_zero(c)) && d.coefficients()[k] == f.one(),
            FAIL,
            "a diagonal u^d at infinity",
        )?;
        out.push(k);
    }
    Ok(out)
}

/// The degree of the finite basis (checked upper triangular with a nonzero diagonal).
pub fn finite_degree(basis: &FMat, n: usize) -> Res<usize> {
    demand(
        basis.len() == n && basis.iter().all(|row| row.len() == n),
        FAIL,
        "a finite ideal: n rows",
    )?;
    let mut total = 0;
    for (i, row) in basis.iter().enumerate() {
        demand(row[..i].iter().all(|p| p.is_zero()), FAIL, "upper triangular")?;
        demand(!row[i].is_zero(), FAIL, "a nonzero diagonal")?;
        total += row[i].degree() as usize;
    }
    Ok(total)
}

/// v modulo the finite ideal, column by column (the canonical remainder).
pub fn finite_remainder(ctx: &mut Ctx, x: &PolyRing<Fq>, basis: &FMat, v: &[FP]) -> Res<Vec<FP>> {
    let mut v = v.to_vec();
    for (i, row) in basis.iter().enumerate() {
        let q = divide(ctx, x, &v[i], &row[i])?;
        if q.quotient.is_zero() {
            continue;
        }
        for (j, b) in row.iter().enumerate().skip(i) {
            if b.is_zero() {
                continue;
            }
            let t = x.mul(ctx, &q.quotient, b)?;
            v[j] = x.sub(ctx, &v[j], &t)?;
        }
    }
    Ok(v)
}

/// v (series to precision P = Σ dᵢ) modulo the ideal at infinity, column by column.
pub fn local_remainder(ctx: &mut Ctx, f: &Fq, basis: &FMat, d: &[usize], v: &[Series]) -> Res<Vec<Series>> {
    let p: usize = d.iter().sum();
    let mut v: Vec<Series> = v.iter().map(|s| s.iter().take(p).cloned().collect()).collect();
    for s in v.iter_mut() {
        s.resize(p, f.zero());
    }
    for (i, row) in basis.iter().enumerate() {
        let di = d[i];
        if di >= p {
            continue;
        }
        let q: Series = v[i][di..].to_vec();
        if q.iter().all(|c| f.is_zero(c)) {
            continue;
        }
        // q = (v[i] − its part below u^dᵢ)/u^dᵢ; v − q·rowᵢ clears column i above u^dᵢ (the diagonal is u^dᵢ).
        for (j, b) in row.iter().enumerate().skip(i) {
            if b.is_zero() {
                continue;
            }
            let bs = series_of(f, b, p);
            let mut qs = vec![f.zero(); p];
            for (k, c) in q.iter().enumerate() {
                qs[k] = c.clone();
            }
            let t = series_mul(ctx, f, &qs, &bs, p)?;
            series_sub(ctx, f, &mut v[j], &t)?;
        }
    }
    Ok(v)
}

/// An ideal's checked shape: its degree and its exponents at infinity.
struct Shape {
    degree: usize,
    exponents: Vec<usize>,
}

fn shape(red: &Reduced<'_>, i: &ClassIdeal) -> Res<Shape> {
    let f = &red.reducer.field;
    let fd = finite_degree(&i.finite, red.n)?;
    let exponents = local_exponents(f, &i.infinity, red.n)?;
    Ok(Shape {
        degree: fd + exponents.iter().sum::<usize>(),
        exponents,
    })
}

pub(crate) fn infinity_rows(f: &Fq, i: &ClassIdeal, len: usize) -> Vec<Vec<Series>> {
    i.infinity
        .iter()
        .map(|row| row.iter().map(|p| series_of(f, p, len)).collect())
        .collect()
}

/// The ideal is stable under multiplication by O_fin and O_∞.
fn check_closed(ctx: &mut Ctx, red: &Reduced<'_>, i: &ClassIdeal, s: &Shape) -> Res<()> {
    let n = red.n;
    let f = &red.reducer.field;
    let x = &red.x;
    for row in &i.finite {
        for k in 0..n {
            let mut e = vec![x.zero(); n];
            e[k] = x.one();
            let p = table_product(ctx, x, &red.eta, &e, row)?;
            let rem = finite_remainder(ctx, x, &i.finite, &p)?;
            demand(rem.iter().all(|v| v.is_zero()), FAIL, "a finite ideal")?;
        }
    }
    let p: usize = s.exponents.iter().sum();
    let rows = infinity_rows(f, i, p.max(1));
    for row in &rows {
        for k in 0..n {
            let mut e = vec![vec![f.zero(); p.max(1)]; n];
            e[k][0] = f.one();
            let prod = local_product(ctx, red, &e, row, p.max(1))?;
            let rem = local_remainder(ctx, f, &i.infinity, &s.exponents, &prod)?;
            demand(
                rem.iter().all(|s| s.iter().all(|c| f.is_zero(c))),
                FAIL,
                "an ideal at infinity",
            )?;
        }
    }
    Ok(())
}

/// g's coordinates at infinity times u^(−v): series, with v the least valuation (module docs).
pub(crate) fn function_at_infinity(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    g: &Function,
    len: usize,
) -> Res<(i64, Vec<Series>)> {
    let f = &red.reducer.field;
    let dd = g.denominator.degree() as i64;
    let mut v = i64::MAX;
    for (num, w) in g.numerators.iter().zip(&red.weights) {
        if !num.is_zero() {
            v = v.min(dd - num.degree() as i64 - *w as i64);
        }
    }
    if v == i64::MAX {
        return fail(FAIL, "a nonzero function");
    }
    let rev = |p: &FP| -> Series {
        let mut c: Series = p.coefficients().to_vec();
        c.reverse();
        c
    };
    let den = rev(&g.denominator);
    let inverse = series_inverse(ctx, f, &den, len)?;
    let mut out = Vec::with_capacity(red.n);
    for (num, w) in g.numerators.iter().zip(&red.weights) {
        if num.is_zero() {
            out.push(vec![f.zero(); len]);
            continue;
        }
        let shift = (dd - num.degree() as i64 - *w as i64 - v) as usize;
        let mut s = vec![f.zero(); len];
        for (k, c) in rev(num).iter().enumerate() {
            if shift + k < len {
                s[shift + k] = c.clone();
            }
        }
        out.push(series_mul(ctx, f, &s, &inverse, len)?);
    }
    Ok((v, out))
}

/// The relation "div g + Σ Yₜ + k·A ≥ X" with equal degrees (module docs); `g` None is the constant 1.
#[allow(clippy::too_many_arguments)]
fn relation(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    ideals: &[ClassIdeal],
    shapes: &[Shape],
    anchor: u64,
    g: Option<&Function>,
    sources: &[usize],
    k: i64,
    target: usize,
) -> Res<()> {
    let n = red.n;
    let f = &red.reducer.field;
    let x = &red.x;
    let ar = (anchor * n as u64) as i64;
    let lhs: i64 = sources.iter().map(|&t| shapes[t].degree as i64).sum::<i64>() + k * ar;
    demand(lhs == shapes[target].degree as i64, FAIL, "a relation of degree zero")?;
    if let Some(g) = g {
        demand(
            g.numerators.len() == n && !g.denominator.is_zero() && g.numerators.iter().any(|p| !p.is_zero()),
            FAIL,
            "a nonzero function",
        )?;
    }
    let x_target = &ideals[target];
    // Finite: g·(products of the sources' rows) in X; `None` is the empty product 1.
    let mut gens: Vec<Option<Vec<FP>>> = vec![None];
    for &t in sources {
        let mut next = Vec::with_capacity(gens.len() * n);
        for a in &gens {
            for b in &ideals[t].finite {
                next.push(Some(match a {
                    None => b.clone(),
                    Some(a) => table_product(ctx, x, &red.eta, a, b)?,
                }));
            }
        }
        gens = next;
    }
    for y in &gens {
        let z = match (g, y) {
            (None, Some(y)) => y.clone(),
            (None, None) => return fail(FAIL, "a relation without a function or a source"),
            (Some(g), y) => {
                let p = match y {
                    None => g.numerators.clone(),
                    Some(y) => table_product(ctx, x, &red.eta, &g.numerators, y)?,
                };
                let mut out = Vec::with_capacity(n);
                for c in &p {
                    let q = divide(ctx, x, c, &g.denominator)?;
                    demand(q.remainder.is_zero(), FAIL, "g·Y polynomial")?;
                    out.push(q.quotient);
                }
                out
            }
        };
        let rem = finite_remainder(ctx, x, &x_target.finite, &z)?;
        demand(rem.iter().all(|v| v.is_zero()), FAIL, "g·Y in X (finite)")?;
    }
    // Infinity: u^(k·r)·g·(products) in X, to precision P = X's exponents.
    let p: usize = shapes[target].exponents.iter().sum();
    let (v, gs) = match g {
        None => (0, Vec::new()),
        Some(g) => {
            let need = (p as i64 - k * anchor as i64 - g_valuation_floor(red, g)).max(1) as usize;
            let (v, s) = function_at_infinity(ctx, red, g, need)?;
            (v, s)
        }
    };
    let shift = k * anchor as i64 + v;
    let len = (p as i64 - shift).max(1) as usize;
    let mut gens: Vec<Option<Vec<Series>>> = vec![None];
    for &t in sources {
        let rows = infinity_rows(f, &ideals[t], len);
        let mut next = Vec::with_capacity(gens.len() * n);
        for a in &gens {
            for b in &rows {
                next.push(Some(match a {
                    None => b.clone(),
                    Some(a) => local_product(ctx, red, a, b, len)?,
                }));
            }
        }
        gens = next;
    }
    let gl: Vec<Series> = gs.iter().map(|s| s.iter().take(len).cloned().collect()).collect();
    for y in &gens {
        let z = match (g, y) {
            (None, Some(y)) => y.clone(),
            (None, None) => return fail(FAIL, "a relation without a function or a source"),
            (Some(_), None) => gl.clone(),
            (Some(_), Some(y)) => local_product(ctx, red, &gl, y, len)?,
        };
        // z represents u^(−shift)·(the element); shift it back, demanding no negative powers.
        let mut shifted = Vec::with_capacity(n);
        for s in &z {
            let mut out = vec![f.zero(); p.max(1)];
            for (k2, c) in s.iter().enumerate() {
                let e = k2 as i64 + shift;
                if e < 0 {
                    demand(f.is_zero(c), FAIL, "g·Y in O_∞")?;
                } else if (e as usize) < out.len() {
                    out[e as usize] = c.clone();
                }
            }
            shifted.push(out);
        }
        let rem = local_remainder(ctx, f, &x_target.infinity, &shapes[target].exponents, &shifted)?;
        demand(
            rem.iter().all(|s| s.iter().all(|c| f.is_zero(c))),
            FAIL,
            "g·Y in X (infinity)",
        )?;
    }
    Ok(())
}

/// A lower bound for g's valuation at infinity (for the precision).
fn g_valuation_floor(red: &Reduced<'_>, g: &Function) -> i64 {
    let dd = g.denominator.degree() as i64;
    g.numerators
        .iter()
        .zip(&red.weights)
        .filter(|(p, _)| !p.is_zero())
        .map(|(p, w)| dd - p.degree() as i64 - *w as i64)
        .min()
        .unwrap_or(0)
}

/// The evaluation matrix of L(A) → O_fin/I(E) ⊕ O_∞/I∞(E) (rows: the quotient's coordinates; columns: xʲηᵢ).
pub fn evaluation(ctx: &mut Ctx, red: &Reduced<'_>, anchor: u64, ideal: &ClassIdeal) -> Res<Vec<Vec<FqE>>> {
    let n = red.n;
    let f = &red.reducer.field;
    let x = &red.x;
    let s = shape(red, ideal)?;
    let p: usize = s.exponents.iter().sum();
    let mut columns: Vec<Vec<FqE>> = Vec::new();
    for (i, w) in red.weights.iter().enumerate() {
        if *w > anchor {
            continue;
        }
        for j in 0..=(anchor - w) as usize {
            let mut col = Vec::new();
            let mut v = vec![x.zero(); n];
            let mut cs = vec![f.zero(); j + 1];
            cs[j] = f.one();
            v[i] = x.make(ctx, cs)?;
            let rem = finite_remainder(ctx, x, &ideal.finite, &v)?;
            for (t, row) in ideal.finite.iter().enumerate() {
                let d = row[t].degree() as usize;
                for k in 0..d {
                    col.push(rem[t].coefficients().get(k).cloned().unwrap_or_else(|| f.zero()));
                }
            }
            if p > 0 {
                let e = (anchor - w) as usize - j;
                let mut sv = vec![vec![f.zero(); p]; n];
                if e < p {
                    sv[i][e] = f.one();
                }
                let rem = local_remainder(ctx, f, &ideal.infinity, &s.exponents, &sv)?;
                for (t, d) in s.exponents.iter().enumerate() {
                    col.extend(rem[t][..*d].iter().cloned());
                }
            }
            columns.push(col);
        }
    }
    let rows = s.degree;
    Ok((0..rows)
        .map(|r| columns.iter().map(|c| c[r].clone()).collect())
        .collect())
}

/// What a checked chain shows.
#[derive(Clone, Debug, PartialEq)]
pub struct Shown {
    /// N.
    pub multiplier: BigInt,
    /// Whether N·D̄ is principal.
    pub principal: bool,
}

/// The components specialized (S1 of the review check): ℓ = U·B over C′ with det ℓ of the component's degree (or order
/// at u), so ℓ is a basis of the component's ideal; ℓ integral at 𝔭, its reduction moved into η (or x^(−δ)·η) lies in
/// the given triangular ideal, and its determinant keeps the degree, so ℓ spans the closure over the local ring at 𝔭
/// and the given ideal is its specialization.
fn check_component(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    comp: &Component,
    lifts: &Mat,
    coefficients: &Mat,
    i: &ClassIdeal,
    s: &Shape,
) -> Res<()> {
    let n = red.n;
    let f = &red.reducer.field;
    let r = &red.reducer;
    let identity = |ring: &PolyRing<Fq>| -> FMat {
        (0..n)
            .map(|a| (0..n).map(|b| if a == b { ring.one() } else { ring.zero() }).collect())
            .collect()
    };
    demand(s.degree == comp.degree, FAIL, "a component's degree kept")?;
    let variable = if comp.infinity { "u" } else { "x" };
    let ring = PolyRing::new(r.target, variable)?;
    demand(
        lifts.len() == n && coefficients.len() == n && lifts.iter().chain(coefficients).all(|row| row.len() == n),
        FAIL,
        "a component's lifts",
    )?;
    let product = crate::alg_katz::matrix_product(ctx, &ring, coefficients, &comp.ideal.basis)?;
    demand(product == *lifts, FAIL, "a component's lifts in its ideal")?;
    let cf = crate::alg_curve::curve_field(&r.target, variable)?;
    let m: Vec<Vec<_>> = lifts
        .iter()
        .map(|row| row.iter().map(|p| cf.from_poly(p.clone())).collect())
        .collect();
    let Some((_, det)) = crate::alg_matrix::invert_determinant(ctx, &cf, &m)? else {
        return fail(FAIL, "a component's lifts of full rank");
    };
    let low = |p: &crate::poly::Poly<crate::alg_places::E>| {
        p.coefficients().iter().take_while(|c| r.target.is_zero(c)).count()
    };
    if comp.infinity {
        demand(
            low(det.denominator()) == 0 && low(det.numerator()) == comp.degree,
            FAIL,
            "a component's lifts span its ideal at infinity",
        )?;
    } else {
        demand(
            det.denominator().degree() == 0 && det.numerator().degree() as usize == comp.degree,
            FAIL,
            "a component's lifts span its ideal",
        )?;
    }
    if !comp.infinity {
        demand(i.infinity == identity(&red.u.ring), FAIL, "a finite component")?;
        let mut rows = Vec::with_capacity(n);
        for row in lifts {
            let reduced = row
                .iter()
                .map(|p| r.target_poly(ctx, &red.x, p))
                .collect::<Res<Vec<_>>>()?;
            rows.push(crate::alg_katz::row_times(ctx, &red.x, &reduced, &red.to_eta)?);
        }
        for row in &rows {
            let rem = finite_remainder(ctx, &red.x, &i.finite, row)?;
            demand(
                rem.iter().all(|v| v.is_zero()),
                FAIL,
                "a component's lifts in its ideal at 𝔭",
            )?;
        }
        let fx = crate::rational_function::FractionField::new(red.x.clone());
        let m: Vec<Vec<FqFraction>> = rows
            .iter()
            .map(|row| row.iter().map(|p| fx.from_poly(p.clone())).collect())
            .collect();
        let Some((_, det)) = crate::alg_matrix::invert_determinant(ctx, &fx, &m)? else {
            return fail(FAIL, "a component's lifts of full rank at 𝔭");
        };
        demand(
            det.denominator().degree() == 0 && det.numerator().degree() as usize == comp.degree,
            FAIL,
            "a component's degree kept at 𝔭",
        )
    } else {
        demand(i.finite == identity(&red.x), FAIL, "a component at infinity")?;
        let p: usize = s.exponents.iter().sum();
        let mut rows = Vec::with_capacity(n);
        for row in lifts {
            let reduced = row
                .iter()
                .map(|q| r.target_poly(ctx, &red.u.ring, q))
                .collect::<Res<Vec<_>>>()?;
            let fr: Vec<FqFraction> = reduced.into_iter().map(|q| red.u.from_poly(q)).collect();
            rows.push(crate::alg_katz::row_times(ctx, &red.u, &fr, &red.to_local)?);
        }
        for row in &rows {
            let series = row
                .iter()
                .map(|v| fraction_series(ctx, f, v, p.max(1)))
                .collect::<Res<Vec<_>>>()?;
            let rem = local_remainder(ctx, f, &i.infinity, &s.exponents, &series)?;
            demand(
                rem.iter().all(|s| s.iter().all(|c| f.is_zero(c))),
                FAIL,
                "a component's lifts in its ideal at infinity at 𝔭",
            )?;
        }
        let Some((_, det)) = crate::alg_matrix::invert_determinant(ctx, &red.u, &rows)? else {
            return fail(FAIL, "a component's lifts of full rank at infinity at 𝔭");
        };
        let order = det
            .numerator()
            .coefficients()
            .iter()
            .take_while(|c| f.is_zero(c))
            .count();
        let d0 = det
            .denominator()
            .coefficients()
            .first()
            .cloned()
            .unwrap_or_else(|| f.zero());
        demand(
            !f.is_zero(&d0) && order == comp.degree,
            FAIL,
            "a component's degree kept at 𝔭 (infinity)",
        )
    }
}

/// Checks a chain on the reduced curve for the divisor Σ counts·components; returns N and whether N·D̄ is principal.
pub fn check_chain(
    ctx: &mut Ctx,
    red: &Reduced<'_>,
    components: &[Component],
    counts: &[BigInt],
    chain: &ClassChain,
) -> Res<Shown> {
    let n = red.n;
    let m = components.len();
    demand(counts.len() == m && chain.anchor >= 1, FAIL, "a chain's divisor")?;
    let mut shapes = Vec::with_capacity(chain.ideals.len());
    // Per ideal: its divisor's counts (divisor ideals) or its multiplier (classes).
    let mut divisor: Vec<Option<Vec<BigInt>>> = Vec::with_capacity(chain.ideals.len());
    let mut class: Vec<Option<BigInt>> = Vec::with_capacity(chain.ideals.len());
    let mut start = None;
    let nr = chain.anchor as usize * n;
    for (idx, ideal) in chain.ideals.iter().enumerate() {
        let s = shape(red, ideal)?;
        let earlier = |t: usize| t < idx;
        match &ideal.source {
            Source::Component {
                index: c,
                lifts,
                coefficients,
            } => {
                demand(*c < m, FAIL, "a component index")?;
                check_component(ctx, red, &components[*c], lifts, coefficients, ideal, &s)?;
                let mut v = vec![BigInt::ZERO; m];
                v[*c] = BigInt::from(1u64);
                divisor.push(Some(v));
                class.push(None);
            }
            Source::Product(a, b) => {
                demand(earlier(*a) && earlier(*b), FAIL, "a product of earlier ideals")?;
                check_closed(ctx, red, ideal, &s)?;
                shapes.push(s);
                relation(ctx, red, &chain.ideals, &shapes, chain.anchor, None, &[*a, *b], 0, idx)?;
                let v = match (&divisor[*a], &divisor[*b]) {
                    (Some(x), Some(y)) => Some(
                        x.iter()
                            .zip(y)
                            .map(|(p, q)| crate::integer::iadd(ctx, p, q))
                            .collect::<Res<Vec<_>>>()?,
                    ),
                    _ => None,
                };
                divisor.push(v);
                class.push(None);
                continue;
            }
            Source::Start => {
                demand(start.is_none() && s.degree == nr, FAIL, "one start of degree n·r")?;
                check_closed(ctx, red, ideal, &s)?;
                start = Some(idx);
                divisor.push(None);
                class.push(Some(BigInt::from(1u64)));
            }
            Source::Step { left, right, function } => {
                demand(earlier(*left) && earlier(*right), FAIL, "a step from earlier classes")?;
                let (Some(cl), Some(cr)) = (class[*left].clone(), class[*right].clone()) else {
                    return fail(FAIL, "a step from classes");
                };
                demand(s.degree == nr, FAIL, "a class of degree n·r")?;
                check_closed(ctx, red, ideal, &s)?;
                shapes.push(s);
                relation(
                    ctx,
                    red,
                    &chain.ideals,
                    &shapes,
                    chain.anchor,
                    Some(function),
                    &[*left, *right],
                    -1,
                    idx,
                )?;
                divisor.push(None);
                class.push(Some(crate::integer::iadd(ctx, &cl, &cr)?));
                continue;
            }
        }
        shapes.push(s);
    }
    // The opening: D⁺ and D⁻ from the counts, E₁·D⁻, and div f₀ + D⁺ + A ≥ E₁·D⁻.
    let Some(start) = start else {
        return fail(FAIL, "a chain's start");
    };
    let k = chain.ideals.len();
    demand(
        chain.positive < k && chain.negative < k && chain.joined < k && chain.last < k,
        FAIL,
        "chain indices",
    )?;
    let positive: Vec<BigInt> = counts
        .iter()
        .map(|c| if c.is_positive() { c.clone() } else { BigInt::ZERO })
        .collect();
    let negative: Vec<BigInt> = counts
        .iter()
        .map(|c| if c.is_negative() { -c } else { BigInt::ZERO })
        .collect();
    demand(
        divisor[chain.positive].as_ref() == Some(&positive) && divisor[chain.negative].as_ref() == Some(&negative),
        FAIL,
        "D⁺ and D⁻",
    )?;
    demand(
        matches!(chain.ideals[chain.joined].source, Source::Product(a, b)
            if (a, b) == (start, chain.negative) || (a, b) == (chain.negative, start)),
        FAIL,
        "E₁·D⁻",
    )?;
    relation(
        ctx,
        red,
        &chain.ideals,
        &shapes,
        chain.anchor,
        Some(&chain.opening),
        &[chain.positive],
        1,
        chain.joined,
    )?;
    let Some(multiplier) = class[chain.last].clone() else {
        return fail(FAIL, "a chain ending on a class");
    };
    let matrix = evaluation(ctx, red, chain.anchor, &chain.ideals[chain.last])?;
    let f = &red.reducer.field;
    let columns = matrix.first().map_or(0, Vec::len);
    let principal = match &chain.end {
        End::Principal(h) => {
            demand(
                h.len() == columns && h.iter().any(|c| !f.is_zero(c)),
                FAIL,
                "a nonzero h",
            )?;
            for row in &matrix {
                let mut acc = f.zero();
                for (a, b) in row.iter().zip(h) {
                    let t = f.mul(ctx, a, b)?;
                    acc = f.add(ctx, &acc, &t)?;
                }
                demand(f.is_zero(&acc), FAIL, "h ∈ L(A − E_N)")?;
            }
            true
        }
        End::Empty { rows, inverse } => {
            demand(
                rows.len() == columns
                    && inverse.len() == columns
                    && inverse.iter().all(|r| r.len() == columns)
                    && rows
                        .iter()
                        .enumerate()
                        .all(|(i, a)| *a < matrix.len() && !rows[..i].contains(a)),
                FAIL,
                "a full-rank witness",
            )?;
            for (i, inv) in inverse.iter().enumerate() {
                let mut acc = vec![f.zero(); columns];
                for (w, &r) in inv.iter().zip(rows) {
                    for (a, m) in acc.iter_mut().zip(&matrix[r]) {
                        let t = f.mul(ctx, w, m)?;
                        *a = f.add(ctx, a, &t)?;
                    }
                }
                for (j, a) in acc.iter().enumerate() {
                    let expected = if i == j { f.one() } else { f.zero() };
                    demand(*a == expected, FAIL, "L(A − E_N) = 0")?;
                }
            }
            false
        }
    };
    Ok(Shown { multiplier, principal })
}

#[cfg(test)]
mod tests;
