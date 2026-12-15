// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L51 (PORT4 G15e): a basis of H¹_dR(U) through H¹_dR(X) and the holomorphic forms (Cai–Keller, arXiv 2610.33970,
//! Thm 5.3, Prop. 5.8–5.9, Alg. 5.10), exact over the constant field, for the model of L50.
//!
//! Forms are Σ wᵢηᵢ·dx/r and functions Σ vᵢηᵢ (η = b⁰). Since W = diag(x^(−δ)), Thm 5.3's spaces are boxes:
//! E₀ ∩ E∞ is deg wᵢ ≤ deg r − 2 + δmax − δᵢ, B₀ ∩ B∞ is deg vᵢ ≤ δmax − 1 − δᵢ, and the forms of order ≥ −1 above
//! ∞ (Alg. 5.10 (4)) are deg wᵢ ≤ deg r − 1 − δᵢ. d(Σvᵢηᵢ) = Σ (r·vᵢ′ + Σⱼ M⁰ᵢⱼvⱼ)ηᵢ·dx/r.
//!
//! **Residues.** At a root x₀ of r the residue matrix R(x₀) = M⁰(x₀)/r′(x₀) is diagonalizable with eigenvalues in
//! S ∪ {0}, S = {j/e : 1 ≤ j < e ≤ n} (CK Prop. 4.7 (2): on each O_P/(t^e) it is triangular with the distinct
//! diagonal 0, 1/e, …; idempotents are killed). So P(λ) = Π_(ν∈S) (ν − λ)/ν projects onto the 0-eigenspace along the
//! others, and the residues vanish there exactly when P(R)·w ≡ 0 (mod r), with R = M⁰·(r′)⁻¹ mod r — every root at
//! once, no splitting of r (Prop. 5.8). Above ∞ the form is first reduced (Prop. 5.1 (2), exactly) until its b^∞
//! coordinates have degree ≤ deg r − 1; then P(G^∞₋₁) kills the x^(deg r − 1) coefficient vector (Prop. 5.9).
//! Both annihilations are checked: Π_(ν∈S∪{0}) (R − ν) ≡ 0 (mod r) and the same for G^∞₋₁.
//!
//! **The basis** (Alg. 5.10 (6)): the holomorphic forms (kernel of every condition and the box of order ≥ −1); then
//! the second-kind forms completing them modulo d(B₀ ∩ B∞); then E₀ ∩ E∞ modulo the second kind; then d(B₀ ∩ B∞)
//! (functions in the box, the constant left out). Kernels come from reduced echelon forms and each completion is
//! greedy in a fixed order, so the basis is unique; each kernel vector is scaled to make its first nonzero entry one
//! (integrality at the prime and the loss c_end are measured there). The inverse of the basis matrix gives every
//! form's coordinates (Alg. 5.11 (3)).

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::alg_coleman_model::Model;
use crate::alg_matrix::invert_determinant;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::poly::{Poly, PolyRing, divide, extended_gcd};

const FAIL: Code = Code::VerificationFailed;

/// A Laurent polynomial Σ cₖx^(low + k).
#[derive(Clone, Debug, PartialEq)]
pub struct Laurent<E> {
    /// The exponent of the first coefficient.
    pub low: isize,
    /// The coefficients.
    pub c: Vec<E>,
}

/// The de Rham data (module docs).
#[derive(Clone, Debug, PartialEq)]
pub struct DeRham<E> {
    /// deg r.
    pub degr: usize,
    /// max δ.
    pub dmax: u64,
    /// E₀ ∩ E∞'s monomials (i, j): x^j·ηᵢ·dx/r, ordered by i then j.
    pub monomials: Vec<(usize, usize)>,
    /// B₀ ∩ B∞'s monomials without the constant.
    pub functions: Vec<(usize, usize)>,
    /// g.
    pub g: usize,
    /// m = dim H¹_dR(U).
    pub m: usize,
    /// The basis in monomial coordinates: ω₁…ω_m, then dg for each function.
    pub basis: Vec<Vec<E>>,
    /// The inverse of the basis matrix: row k gives a form's k-th basis coordinate from its monomial coordinates.
    pub inverse: Vec<Vec<E>>,
}

/// The exponents S (module docs), as fractions j/e with 1 ≤ j < e ≤ n, distinct.
fn exponents<F: Field>(ctx: &mut Ctx, f: &F, n: usize) -> Res<Vec<F::E>> {
    let mut out: Vec<F::E> = Vec::new();
    for e in 2..=n {
        for j in 1..e {
            let jj = f.of_integer(ctx, &BigInt::from(j as u64))?;
            let ee = f.of_integer(ctx, &BigInt::from(e as u64))?;
            let ei = f.inverse(ctx, &ee)?;
            let v = f.mul(ctx, &jj, &ei)?;
            if !out.contains(&v) {
                out.push(v);
            }
        }
    }
    Ok(out)
}

/// P(λ) = Π (ν − λ)/ν, low degree first.
fn projector<F: Field>(ctx: &mut Ctx, f: &F, s: &[F::E]) -> Res<Vec<F::E>> {
    let mut p = vec![f.one()];
    for nu in s {
        let inv = f.inverse(ctx, nu)?;
        let minus = f.neg(ctx, &inv)?;
        // multiply by (1 − λ/ν)
        let mut next = vec![f.zero(); p.len() + 1];
        for (k, c) in p.iter().enumerate() {
            next[k] = f.add(ctx, &next[k], c)?;
            let t = f.mul(ctx, c, &minus)?;
            next[k + 1] = f.add(ctx, &next[k + 1], &t)?;
        }
        p = next;
    }
    Ok(p)
}

fn mat_mul<R: Ring>(ctx: &mut Ctx, r: &R, a: &[Vec<R::E>], b: &[Vec<R::E>]) -> Res<Vec<Vec<R::E>>> {
    let n = a.len();
    let mut out = vec![vec![r.zero(); n]; n];
    for i in 0..n {
        for k in 0..n {
            if r.is_zero(&a[i][k]) {
                continue;
            }
            for j in 0..n {
                let t = r.mul(ctx, &a[i][k], &b[k][j])?;
                out[i][j] = r.add(ctx, &out[i][j], &t)?;
            }
        }
    }
    Ok(out)
}

/// A reduction applied after each step (modulo r, or none).
type Reduce<'a, E> = &'a dyn Fn(&mut Ctx, E) -> Res<E>;

/// An echelon form and its pivot columns.
pub type Echelon<E> = (Vec<Vec<E>>, Vec<usize>);

/// p(A) for a polynomial p with coefficients in the base of R (given as R elements).
#[allow(clippy::needless_range_loop, reason = "square matrix indices")]
fn evaluate_matrix<R: Ring>(
    ctx: &mut Ctx,
    r: &R,
    p: &[R::E],
    a: &[Vec<R::E>],
    reduce: Reduce<'_, R::E>,
) -> Res<Vec<Vec<R::E>>> {
    let n = a.len();
    let mut out = vec![vec![r.zero(); n]; n];
    for c in p.iter().rev() {
        out = mat_mul(ctx, r, &out, a)?;
        for i in 0..n {
            out[i][i] = r.add(ctx, &out[i][i], c)?;
            for j in 0..n {
                let v = core::mem::replace(&mut out[i][j], r.zero());
                out[i][j] = reduce(ctx, v)?;
            }
        }
    }
    Ok(out)
}

fn rem<F: Field>(ctx: &mut Ctx, x: &PolyRing<F>, a: &Poly<F::E>, m: &Poly<F::E>) -> Res<Poly<F::E>> {
    Ok(divide(ctx, x, a, m)?.remainder)
}

fn coefficient<F: Ring>(f: &F, p: &Poly<F::E>, k: usize) -> F::E {
    p.coefficient(k).cloned().unwrap_or_else(|| f.zero())
}

/// Reduced row echelon form over a field; returns the rows and pivot columns.
pub fn echelon<F: Field>(ctx: &mut Ctx, f: &F, rows: &[Vec<F::E>], columns: usize) -> Res<Echelon<F::E>> {
    let mut m: Vec<Vec<F::E>> = rows.to_vec();
    let mut pivots = Vec::new();
    let mut ri = 0;
    for c in 0..columns {
        let Some(pr) = (ri..m.len()).find(|&i| !f.is_zero(&m[i][c])) else {
            continue;
        };
        m.swap(ri, pr);
        let inv = f.inverse(ctx, &m[ri][c])?;
        for v in m[ri].iter_mut() {
            *v = f.mul(ctx, v, &inv)?;
        }
        for i in 0..m.len() {
            if i == ri || f.is_zero(&m[i][c]) {
                continue;
            }
            let factor = m[i][c].clone();
            for k in 0..columns {
                let t = f.mul(ctx, &factor, &m[ri][k])?;
                m[i][k] = f.sub(ctx, &m[i][k], &t)?;
            }
        }
        pivots.push(c);
        ri += 1;
        if ri == m.len() {
            break;
        }
    }
    m.truncate(ri);
    Ok((m, pivots))
}

/// A basis of {v : rows·v = 0}.
pub fn kernel<F: Field>(ctx: &mut Ctx, f: &F, rows: &[Vec<F::E>], columns: usize) -> Res<Vec<Vec<F::E>>> {
    let (m, pivots) = echelon(ctx, f, rows, columns)?;
    let mut out = Vec::new();
    for free in (0..columns).filter(|c| !pivots.contains(c)) {
        let mut v = vec![f.zero(); columns];
        v[free] = f.one();
        for (row, &pc) in m.iter().zip(&pivots) {
            v[pc] = f.neg(ctx, &row[free])?;
        }
        out.push(v);
    }
    Ok(out)
}

fn rank<F: Field>(ctx: &mut Ctx, f: &F, rows: &[Vec<F::E>], columns: usize) -> Res<usize> {
    Ok(echelon(ctx, f, rows, columns)?.1.len())
}

/// The vectors of `candidates` that extend `base` (greedy, in order).
fn extend<F: Field>(
    ctx: &mut Ctx,
    f: &F,
    base: &[Vec<F::E>],
    candidates: &[Vec<F::E>],
    columns: usize,
) -> Res<Vec<Vec<F::E>>> {
    let mut all = base.to_vec();
    let mut r = rank(ctx, f, &all, columns)?;
    let mut out = Vec::new();
    for v in candidates {
        all.push(v.clone());
        let r2 = rank(ctx, f, &all, columns)?;
        if r2 > r {
            r = r2;
            out.push(v.clone());
        } else {
            all.pop();
        }
    }
    Ok(out)
}

/// Exact infinite reduction (CK Prop. 5.1 (2)) of b^∞ coordinates until every degree is ≤ `stop`; returns the
/// remainder and the subtracted function's η-coordinates as Laurent polynomials.
#[allow(clippy::type_complexity)]
pub fn reduce_infinity<F: Field>(
    ctx: &mut Ctx,
    f: &F,
    m: &Model<F::E>,
    w: &mut [Laurent<F::E>],
    stop: isize,
) -> Res<Vec<Laurent<F::E>>> {
    let n = m.n;
    let lr = coefficient(f, &m.r, m.r.degree() as usize);
    let lri = f.inverse(ctx, &lr)?;
    let mut fun = vec![Laurent { low: 0, c: Vec::new() }; n];
    loop {
        let dw = w.iter().map(top).max().unwrap_or(isize::MIN);
        if dw <= stop {
            return Ok(fun);
        }
        let mu = dw - m.r.degree() + 1;
        demand(mu >= 1, FAIL, "an infinite reduction step µ ≥ 1")?;
        let mut a = vec![vec![f.zero(); n]; n];
        let mut rhs = Vec::with_capacity(n);
        let mu_e = f.of_integer(ctx, &BigInt::from(mu as u64))?;
        for i in 0..n {
            for j in 0..n {
                a[i][j] = m.ginf[i][j].clone();
            }
            a[i][i] = f.sub(ctx, &a[i][i], &mu_e)?;
            let c = at(f, &w[i], dw);
            let t = f.mul(ctx, &c, &lri)?;
            rhs.push(f.neg(ctx, &t)?);
        }
        let Some((inv, _)) = invert_determinant(ctx, f, &a)? else {
            return fail(FAIL, "G^∞₋₁ − µ invertible (exponents in [0, 1))");
        };
        let mut v = vec![f.zero(); n];
        for i in 0..n {
            for j in 0..n {
                let t = f.mul(ctx, &inv[i][j], &rhs[j])?;
                v[i] = f.add(ctx, &v[i], &t)?;
            }
        }
        for i in 0..n {
            for j in 0..n {
                if f.is_zero(&v[j]) || m.m0[i][j].is_zero() {
                    continue;
                }
                let shift = m.weights[i] as isize - m.weights[j] as isize + mu;
                let term = Laurent {
                    low: shift,
                    c: scale(ctx, f, m.m0[i][j].coefficients(), &v[j])?,
                };
                w[i] = sub(ctx, f, &w[i], &term)?;
            }
            if f.is_zero(&v[i]) {
                continue;
            }
            let k = f.of_integer(ctx, &BigInt::from((mu - m.weights[i] as isize).unsigned_abs() as u64))?;
            let k = if mu >= m.weights[i] as isize {
                k
            } else {
                f.neg(ctx, &k)?
            };
            let kv = f.mul(ctx, &k, &v[i])?;
            let term = Laurent {
                low: mu - 1,
                c: scale(ctx, f, m.r.coefficients(), &kv)?,
            };
            w[i] = sub(ctx, f, &w[i], &term)?;
            let fi = Laurent {
                low: mu - m.weights[i] as isize,
                c: vec![v[i].clone()],
            };
            fun[i] = add(ctx, f, &fun[i], &fi)?;
        }
        let after = w.iter().map(top).max().unwrap_or(isize::MIN);
        demand(after < dw, FAIL, "the infinite reduction lowers the degree")?;
    }
}

fn scale<F: Ring>(ctx: &mut Ctx, f: &F, c: &[F::E], v: &F::E) -> Res<Vec<F::E>> {
    c.iter().map(|a| f.mul(ctx, a, v)).collect()
}

/// The highest exponent with a nonzero coefficient (`isize::MIN` for zero; coefficients are kept trimmed).
pub fn top<E>(l: &Laurent<E>) -> isize {
    if l.c.is_empty() {
        return isize::MIN;
    }
    l.low + l.c.len() as isize - 1
}

/// The coefficient of x^k.
pub fn at<F: Ring>(f: &F, l: &Laurent<F::E>, k: isize) -> F::E {
    let i = k - l.low;
    if i < 0 || i as usize >= l.c.len() {
        return f.zero();
    }
    l.c[i as usize].clone()
}

fn trim<F: Ring>(f: &F, mut l: Laurent<F::E>) -> Laurent<F::E> {
    while l.c.last().is_some_and(|v| f.is_zero(v)) {
        l.c.pop();
    }
    let lead = l.c.iter().take_while(|v| f.is_zero(v)).count();
    if lead > 0 {
        l.c.drain(..lead);
        l.low += lead as isize;
    }
    if l.c.is_empty() {
        l.low = 0;
    }
    l
}

/// a + b.
pub fn add<F: Ring>(ctx: &mut Ctx, f: &F, a: &Laurent<F::E>, b: &Laurent<F::E>) -> Res<Laurent<F::E>> {
    if a.c.is_empty() {
        return Ok(trim(f, b.clone()));
    }
    if b.c.is_empty() {
        return Ok(trim(f, a.clone()));
    }
    let low = a.low.min(b.low);
    let high = top(a).max(top(b));
    let mut c = Vec::with_capacity((high - low + 1) as usize);
    for k in low..=high {
        c.push(f.add(ctx, &at(f, a, k), &at(f, b, k))?);
    }
    Ok(trim(f, Laurent { low, c }))
}

/// a − b.
pub fn sub<F: Ring>(ctx: &mut Ctx, f: &F, a: &Laurent<F::E>, b: &Laurent<F::E>) -> Res<Laurent<F::E>> {
    let neg = Laurent {
        low: b.low,
        c: b.c.iter().map(|v| f.neg(ctx, v)).collect::<Res<Vec<_>>>()?,
    };
    add(ctx, f, a, &neg)
}

/// The de Rham data for the model (module docs).
#[allow(clippy::needless_range_loop, reason = "the projector's rows by index")]
pub fn de_rham<F: Field + Clone>(ctx: &mut Ctx, f: &F, m: &Model<F::E>) -> Res<DeRham<F::E>> {
    let n = m.n;
    let x = PolyRing::new(f.clone(), "x")?;
    let degr = m.r.degree();
    demand(degr >= 1, FAIL, "deg r ≥ 1")?;
    let degr = degr as usize;
    let dmax = *m.weights.iter().max().expect("n ≥ 2");
    let ebound = |i: usize| degr as isize - 2 + dmax as isize - m.weights[i] as isize;
    let mut monomials = Vec::new();
    for i in 0..n {
        for j in 0..=ebound(i).max(-1) {
            monomials.push((i, j as usize));
        }
    }
    let ne = monomials.len();
    // Finite residues: R = M⁰·(r′)⁻¹ mod r, P(R)·w ≡ 0.
    let dr = x.derivative(ctx, &m.r)?;
    let bez = extended_gcd(ctx, &x, &dr, &m.r)?;
    demand(bez.gcd.degree() == 0, FAIL, "r squarefree")?;
    let g0 = coefficient(f, &bez.gcd, 0);
    let g0i = f.inverse(ctx, &g0)?;
    let s = x.scale(ctx, &bez.s, &g0i)?;
    let r = m.r.clone();
    let reduce = |ctx: &mut Ctx, v: Poly<F::E>| rem(ctx, &x, &v, &r);
    let mut rm = vec![vec![x.zero(); n]; n];
    for i in 0..n {
        for j in 0..n {
            let t = x.mul(ctx, &m.m0[i][j], &s)?;
            rm[i][j] = reduce(ctx, t)?;
        }
    }
    let ex = exponents(ctx, f, n)?;
    let p = projector(ctx, f, &ex)?;
    let pp: Vec<Poly<F::E>> = p.iter().map(|c| x.constant(ctx, c.clone())).collect::<Res<_>>()?;
    let pr = evaluate_matrix(ctx, &x, &pp, &rm, &reduce)?;
    // Π(R − ν)·(R) ≡ 0: every eigenvalue in S ∪ {0}.
    let mut ann = vec![x.zero(), x.one()];
    for nu in &ex {
        let neg = f.neg(ctx, nu)?;
        let mut next = vec![x.zero(); ann.len() + 1];
        for (k, c) in ann.iter().enumerate() {
            let nc = x.constant(ctx, neg.clone())?;
            let t = x.mul(ctx, c, &nc)?;
            next[k] = x.add(ctx, &next[k], &t)?;
            next[k + 1] = x.add(ctx, &next[k + 1], c)?;
        }
        ann = next;
    }
    let zero_check = evaluate_matrix(ctx, &x, &ann, &rm, &reduce)?;
    demand(
        zero_check.iter().all(|row| row.iter().all(Poly::is_zero)),
        FAIL,
        "the finite exponents lie in S ∪ {0}",
    )?;
    let mut rows: Vec<Vec<F::E>> = Vec::new();
    for a in 0..n {
        let mut images = Vec::with_capacity(ne);
        for &(i, j) in &monomials {
            let xj = x.monomial(ctx, f.one(), j)?;
            let t = x.mul(ctx, &pr[a][i], &xj)?;
            images.push(reduce(ctx, t)?);
        }
        for t in 0..degr {
            rows.push(images.iter().map(|p| coefficient(f, p, t)).collect());
        }
    }
    // Infinite residues.
    let pinf_rows: Vec<Vec<F::E>> = {
        let gi: Vec<Vec<F::E>> = m.ginf.clone();
        let id = |ctx: &mut Ctx, v: F::E| -> Res<F::E> {
            let _ = ctx;
            Ok(v)
        };
        let pinf = evaluate_matrix(ctx, f, &p, &gi, &id)?;
        let mut annf = vec![f.zero(), f.one()];
        for nu in &ex {
            let neg = f.neg(ctx, nu)?;
            let mut next = vec![f.zero(); annf.len() + 1];
            for (k, c) in annf.iter().enumerate() {
                let t = f.mul(ctx, c, &neg)?;
                next[k] = f.add(ctx, &next[k], &t)?;
                next[k + 1] = f.add(ctx, &next[k + 1], c)?;
            }
            annf = next;
        }
        let z = evaluate_matrix(ctx, f, &annf, &gi, &id)?;
        demand(
            z.iter().all(|row| row.iter().all(|v| f.is_zero(v))),
            FAIL,
            "the exponents at ∞ lie in S ∪ {0}",
        )?;
        let mut cols = Vec::with_capacity(ne);
        for &(i, j) in &monomials {
            let mut w: Vec<Laurent<F::E>> = vec![Laurent { low: 0, c: Vec::new() }; n];
            w[i] = Laurent {
                low: j as isize + m.weights[i] as isize,
                c: vec![f.one()],
            };
            reduce_infinity(ctx, f, m, &mut w, degr as isize - 1)?;
            let v: Vec<F::E> = w.iter().map(|l| at(f, l, degr as isize - 1)).collect();
            let mut out = vec![f.zero(); n];
            for a in 0..n {
                for b in 0..n {
                    let t = f.mul(ctx, &pinf[a][b], &v[b])?;
                    out[a] = f.add(ctx, &out[a], &t)?;
                }
            }
            cols.push(out);
        }
        (0..n).map(|a| cols.iter().map(|c| c[a].clone()).collect()).collect()
    };
    rows.extend(pinf_rows);
    let second = kernel(ctx, f, &rows, ne)?;
    let mut hrows = rows.clone();
    for (k, &(i, j)) in monomials.iter().enumerate() {
        if j as isize > degr as isize - 1 - m.weights[i] as isize {
            let mut row = vec![f.zero(); ne];
            row[k] = f.one();
            hrows.push(row);
        }
    }
    let holo = kernel(ctx, f, &hrows, ne)?;
    demand(holo.len() as u64 == m.genus, FAIL, "dim H⁰(Ω¹) = g")?;
    // d(B₀ ∩ B∞) without the constant.
    let mut functions = Vec::new();
    let mut exact = Vec::new();
    for i in 0..n {
        let bound = dmax as isize - 1 - m.weights[i] as isize;
        for j in 0..=bound.max(-1) {
            if i == m.one && j == 0 {
                continue;
            }
            let j = j as usize;
            let xj = x.monomial(ctx, f.one(), j)?;
            let dxj = x.derivative(ctx, &xj)?;
            let mut w = vec![x.zero(); n];
            w[i] = x.mul(ctx, &m.r, &dxj)?;
            for (a, wa) in w.iter_mut().enumerate() {
                let t = x.mul(ctx, &m.m0[a][i], &xj)?;
                *wa = x.add(ctx, wa, &t)?;
            }
            let mut v = vec![f.zero(); ne];
            for (a, wa) in w.iter().enumerate() {
                demand(wa.degree() <= ebound(a), FAIL, "d(B₀ ∩ B∞) ⊂ E₀ ∩ E∞")?;
                for (k, c) in wa.coefficients().iter().enumerate() {
                    let pos = monomials
                        .iter()
                        .position(|&(ii, jj)| ii == a && jj == k)
                        .expect("in the box");
                    v[pos] = c.clone();
                }
            }
            functions.push((i, j));
            exact.push(v);
        }
    }
    let holo = normalize_all(ctx, f, holo)?;
    let second = normalize_all(ctx, f, second)?;
    let mut base = holo.clone();
    base.extend(exact.iter().cloned());
    let rest2 = extend(ctx, f, &base, &second, ne)?;
    demand(rest2.len() as u64 == m.genus, FAIL, "dim H¹_dR(X) = 2g")?;
    let units: Vec<Vec<F::E>> = (0..ne)
        .map(|k| (0..ne).map(|t| if t == k { f.one() } else { f.zero() }).collect())
        .collect();
    let mut base2 = holo.clone();
    base2.extend(rest2.iter().cloned());
    base2.extend(second.iter().cloned());
    base2.extend(exact.iter().cloned());
    let rest3 = extend(ctx, f, &base2, &units, ne)?;
    let mut basis = holo;
    basis.extend(rest2);
    basis.extend(rest3);
    let mdim = basis.len();
    basis.extend(exact);
    demand(basis.len() == ne, FAIL, "a basis of E₀ ∩ E∞")?;
    let columns: Vec<Vec<F::E>> = (0..ne)
        .map(|rw| basis.iter().map(|v| v[rw].clone()).collect())
        .collect();
    let Some((inverse, _)) = invert_determinant(ctx, f, &columns)? else {
        return fail(FAIL, "the basis invertible");
    };
    Ok(DeRham {
        degr,
        dmax,
        monomials,
        functions,
        g: m.genus as usize,
        m: mdim,
        basis,
        inverse,
    })
}

/// Scales a kernel vector so its first nonzero entry is one (deterministic; integrality is handled at the prime).
fn normalize_all<F: Field>(ctx: &mut Ctx, f: &F, vs: Vec<Vec<F::E>>) -> Res<Vec<Vec<F::E>>> {
    let mut out = Vec::with_capacity(vs.len());
    for v in vs {
        let Some(first) = v.iter().find(|c| !f.is_zero(c)).cloned() else {
            return fail(FAIL, "a nonzero kernel vector");
        };
        let inv = f.inverse(ctx, &first)?;
        out.push(v.iter().map(|c| f.mul(ctx, c, &inv)).collect::<Res<Vec<_>>>()?);
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
