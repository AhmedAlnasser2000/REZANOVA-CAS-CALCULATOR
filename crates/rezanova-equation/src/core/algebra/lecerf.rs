// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lecerf 2010's bivariate factorization over ℤ, run modulo one word prime (W2c, `docs/architecture/equation/
//! w2-spec.md` §6.2.1; Lecerf, *AAECC* 21 (2010), Algorithms 1, 3 and 4; the modular kernel by
//! `.memory/sessions/2026-12/2026-12-11/2026-12-11__w2c-several-variables/review-evaluation.md` A1).
//!
//! F ∈ ℤ[x, y] (level 2: x = x₁, y = x₂ the main variable) is primitive in both variables and square-free.
//! 1. **Hypothesis (N):** x ↦ x + b with b = 0, 1, −1, 2, …, until F(0, y) has degree d_y and is square-free (at most
//!    2·d_x·d_y + 1 tries, Lecerf's Proposition 7).
//! 2. **The fibre** F(0, y) is factored over ℚ (W2a); one factor proves F irreducible.
//! 3. **A word prime** p ∤ lc_y(F)(0) with F(0, y) square-free mod p: the fibre's factors lift in F_p[[x]][y] to
//!    x^(d_x + 1), and with Gᵢ = ⌈F̂ᵢ·∂Fᵢ/∂y⌉^(d_x + 1):
//!    - **BHKS's equations** (Belabas, van Hoeij, Klüners and Steel 2009, Lemmas 3.1 and 4.2): the coefficients of
//!      Gᵢ above the Newton polygon's bound vanish for every true recombination;
//!    - **Lecerf's map D** (Lemma 3): D̃(G) = QF + R in F_p[[x]][y], with Q's terms of x-degree 2d_x…3d_x − 1 and
//!      R below x^(3d_x) zero.
//!
//!    The true 0/1 vectors stay independent in the kernel mod p, so its dimension t is at least the number r of
//!    factors over ℚ; t = 1 proves F irreducible.
//! 4. **The recovery (Algorithm 3):** a 0/1 basis whose supports partition the fibre's factors is rebuilt over ℚ
//!    (the groups' products lifted in ℚ[[x]][y], times lc_y(F), primitive parts); an exact product F proves t = r and
//!    every factor irreducible (Proposition 6). Anything else is a bad prime, and the next prime is tried: bad primes
//!    divide a nonzero minor of the fixed rational system, so they are finitely many.

use rezanova_bigint::BigInt;

use crate::core::algebra::bivariate_series::{
    Fld, ModP, Rat, Yx, hensel_lift, monic_in_y, row_mul, yx_div_rem, yx_dx, yx_dy, yx_mul, yx_sub,
};
use crate::core::algebra::domain::ZZ;
use crate::core::algebra::factor::factor_square_free_z;
use crate::core::algebra::finite_field::{fp_from_big, fp_is_square_free, fp_monic};
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::modular::{inv_mod, mul_mod, sub_mod, word_prime};
use crate::core::algebra::multivariate::{eval_var, shift_var, to_uni};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::primitive_part;
use crate::core::algebra::polynomial_gcd::gcd_z;
use crate::core::algebra::rational::Rational;
use crate::core::algebra::recursive::{RPoly, degree, multiply, positive, primitive, terms};
use crate::core::execution::{Code, Ctx, Res, demand};

/// `grid[l][i]`: the coefficient of yˡxⁱ.
fn grid(f: &RPoly) -> Vec<Vec<BigInt>> {
    let mut out: Vec<Vec<BigInt>> = Vec::new();
    for (e, c) in terms(f, 2) {
        let (i, l) = (e[0], e[1]);
        if out.len() <= l {
            out.resize(l + 1, Vec::new());
        }
        if out[l].len() <= i {
            out[l].resize(i + 1, BigInt::ZERO);
        }
        out[l][i] = c;
    }
    out
}

fn to_yx<K: Fld>(k: &K, ctx: &mut Ctx, g: &[Vec<BigInt>], prec: usize) -> Res<Yx<K::E>> {
    let mut out = Vec::with_capacity(g.len());
    for row in g {
        let mut r = vec![k.zero(); prec];
        for (i, c) in row.iter().enumerate().take(prec) {
            r[i] = k.of_int(ctx, c)?;
        }
        out.push(r);
    }
    Ok(out)
}

/// The largest x-exponent of F's Newton polygon at y-exponent `y` (BHKS's Bᵢ for i = y − 1), or `None` when the
/// polygon does not reach `y`.
fn newton_bound(maxx: &[Option<i64>], y: i64) -> Option<i64> {
    let mut best: Option<i64> = None;
    for (e1, x1) in maxx.iter().enumerate() {
        let Some(x1) = x1 else { continue };
        for (e2, x2) in maxx.iter().enumerate() {
            let Some(x2) = x2 else { continue };
            let (e1, e2) = (e1 as i64, e2 as i64);
            if e1 > y || e2 < y {
                continue;
            }
            let v = if e1 == e2 {
                *x1
            } else {
                // ⌊x1 + (x2 − x1)(y − e1)/(e2 − e1)⌋
                (x1 * (e2 - e1) + (x2 - x1) * (y - e1)).div_euclid(e2 - e1)
            };
            best = Some(best.map_or(v, |b| b.max(v)));
        }
    }
    best
}

/// The reduced echelon basis of the kernel of `rows` (each of length s) over F_p.
pub(crate) fn kernel_rref(ctx: &mut Ctx, rows: &[Vec<u64>], s: usize, p: u64) -> Res<Vec<Vec<u64>>> {
    let mut m: Vec<Vec<u64>> = rows.to_vec();
    let mut pivots: Vec<usize> = Vec::new();
    let mut r = 0;
    for col in 0..s {
        ctx.tick(m.len() as u64)?;
        let Some(pr) = (r..m.len()).find(|&i| m[i][col] != 0) else {
            continue;
        };
        m.swap(r, pr);
        let inv = inv_mod(m[r][col], p)?;
        for v in m[r].iter_mut() {
            *v = mul_mod(*v, inv, p);
        }
        for i in 0..m.len() {
            if i != r && m[i][col] != 0 {
                let f = m[i][col];
                for j in 0..s {
                    let t = mul_mod(f, m[r][j], p);
                    m[i][j] = sub_mod(m[i][j], t, p);
                }
            }
        }
        pivots.push(col);
        r += 1;
        if r == m.len() {
            break;
        }
    }
    // One basis vector per free column, then the basis in reduced echelon form.
    let mut basis: Vec<Vec<u64>> = Vec::new();
    for free in (0..s).filter(|c| !pivots.contains(c)) {
        let mut v = vec![0u64; s];
        v[free] = 1;
        for (i, pc) in pivots.iter().enumerate() {
            v[*pc] = sub_mod(0, m[i][free], p);
        }
        basis.push(v);
    }
    let mut b = basis;
    let mut r = 0;
    for col in 0..s {
        let Some(pr) = (r..b.len()).find(|&i| b[i][col] != 0) else {
            continue;
        };
        b.swap(r, pr);
        let inv = inv_mod(b[r][col], p)?;
        for v in b[r].iter_mut() {
            *v = mul_mod(*v, inv, p);
        }
        for i in 0..b.len() {
            if i != r && b[i][col] != 0 {
                let f = b[i][col];
                for j in 0..s {
                    let t = mul_mod(f, b[r][j], p);
                    b[i][j] = sub_mod(b[i][j], t, p);
                }
            }
        }
        r += 1;
        if r == b.len() {
            break;
        }
    }
    Ok(b)
}

/// The groups of a 0/1 basis whose supports partition {0…s − 1}, or `None`.
pub(crate) fn partition(basis: &[Vec<u64>], s: usize) -> Option<Vec<Vec<usize>>> {
    let mut seen = vec![false; s];
    let mut groups = Vec::with_capacity(basis.len());
    for v in basis {
        let mut g = Vec::new();
        for (j, x) in v.iter().enumerate() {
            match x {
                0 => {}
                1 if !seen[j] => {
                    seen[j] = true;
                    g.push(j);
                }
                _ => return None,
            }
        }
        if g.is_empty() {
            return None;
        }
        groups.push(g);
    }
    seen.iter().all(|b| *b).then_some(groups)
}

/// The integer polynomial at level 2 from rational coefficients `a[l][i]` (of yˡxⁱ), scaled by the common
/// denominator.
fn integer_poly(ctx: &mut Ctx, a: &Yx<Rational>) -> Res<RPoly> {
    let mut den = BigInt::ONE;
    for row in a {
        for c in row {
            let p = imul(ctx, &den, &c.den)?;
            let g = igcd(ctx, &den, &c.den)?;
            den = iexact(ctx, &p, &g)?;
        }
    }
    let mut list = Vec::new();
    for (l, row) in a.iter().enumerate() {
        for (i, c) in row.iter().enumerate() {
            if !c.num.is_zero() {
                let q = iexact(ctx, &den, &c.den)?;
                list.push((vec![i, l], imul(ctx, &c.num, &q)?));
            }
        }
    }
    crate::core::algebra::multivariate::build(ctx, list, 2)
}

/// Rebuilds the factor of each group over ℚ (Algorithm 3, steps 4–6) and checks their product, or `None`.
fn rebuild(
    ctx: &mut Ctx,
    f: &RPoly,
    g: &[Vec<BigInt>],
    fibre: &[Vec<BigInt>],
    groups: &[Vec<usize>],
    dx: usize,
) -> Res<Option<Vec<RPoly>>> {
    let k = Rat;
    let prec = dx + 1;
    let fq = to_yx(&k, ctx, g, prec)?;
    let fbar = monic_in_y(&k, ctx, &fq, prec)?;
    let mut monic_groups = Vec::with_capacity(groups.len());
    for grp in groups {
        let mut h = vec![BigInt::ONE];
        for j in grp {
            h = poly::mul::<ZZ>(ctx, &h, &fibre[*j])?;
        }
        let lead = h[h.len() - 1].clone();
        let mut hq = Vec::with_capacity(h.len());
        for c in &h {
            hq.push(crate::core::algebra::rational::rational(ctx, c.clone(), lead.clone())?);
        }
        monic_groups.push(hq);
    }
    let lifted = hensel_lift(&k, ctx, &fbar, &monic_groups, prec)?;
    let c = &fq[fq.len() - 1];
    let mut out = Vec::with_capacity(lifted.len());
    let mut product = crate::core::algebra::multivariate::one(2);
    for h in &lifted {
        let mut scaled = Vec::with_capacity(h.len());
        for row in h {
            scaled.push(row_mul(&k, ctx, row, c, prec)?);
        }
        let ip = integer_poly(ctx, &scaled)?;
        let pp = primitive(ctx, &ip, 2)?;
        product = multiply(ctx, &product, &pp, 2)?;
        out.push(pp);
    }
    let lhs = positive(ctx, &product, 2)?;
    let rhs = positive(ctx, f, 2)?;
    Ok((lhs == rhs).then_some(out))
}

/// One attempt modulo p: the factors (of the shifted F), or `None` for a bad prime.
#[allow(clippy::too_many_arguments)]
fn attempt(
    ctx: &mut Ctx,
    f: &RPoly,
    g: &[Vec<BigInt>],
    fibre: &[Vec<BigInt>],
    dx: usize,
    dy: usize,
    p: u64,
) -> Res<Option<Vec<RPoly>>> {
    let k = ModP(p);
    let s = fibre.len();
    let prec = dx + 1;
    let fp = to_yx(&k, ctx, g, prec)?;
    let fbar = monic_in_y(&k, ctx, &fp, prec)?;
    let mut fib = Vec::with_capacity(s);
    for fj in fibre {
        let r = fp_from_big(ctx, fj, p)?;
        fib.push(fp_monic(ctx, &r, p)?);
    }
    let lifted = hensel_lift(&k, ctx, &fbar, &fib, prec)?;
    let c_row = vec![fp[dy].clone()];
    let mut gs: Vec<Yx<u64>> = Vec::with_capacity(s);
    for j in 0..s {
        let mut hat = c_row.clone();
        for (i, l) in lifted.iter().enumerate() {
            if i != j {
                hat = yx_mul(&k, ctx, &hat, l, prec)?;
            }
        }
        let d = yx_dy(&k, ctx, &lifted[j])?;
        gs.push(yx_mul(&k, ctx, &hat, &d, prec)?);
    }
    let mut rows: Vec<Vec<u64>> = Vec::new();
    // BHKS's equations from the Newton polygon.
    let mut maxx: Vec<Option<i64>> = vec![None; dy + 1];
    for (l, row) in g.iter().enumerate() {
        maxx[l] = row.iter().rposition(|c| !c.is_zero()).map(|i| i as i64);
    }
    for l in 0..dy {
        let bound = newton_bound(&maxx, l as i64 + 1).unwrap_or(-1);
        for i in (bound + 1).max(0) as usize..prec {
            rows.push(
                gs.iter()
                    .map(|gj| gj.get(l).and_then(|r| r.get(i)).copied().unwrap_or(0))
                    .collect(),
            );
        }
    }
    // Lecerf's map D.
    let p3 = 3 * dx;
    let fbig = to_yx(&k, ctx, g, p3)?;
    let fy = yx_dy(&k, ctx, &fbig)?;
    let fx = yx_dx(&k, ctx, &fbig)?;
    let fxy = yx_dx(&k, ctx, &fy)?;
    let fyy = yx_dy(&k, ctx, &fy)?;
    let a1 = yx_mul(&k, ctx, &fxy, &fy, p3)?;
    let a2 = yx_mul(&k, ctx, &fyy, &fx, p3)?;
    let w = yx_sub(&k, ctx, &a1, &a2, p3)?;
    let qlen = (2 * dy).saturating_sub(2);
    let mut vectors: Vec<Vec<u64>> = Vec::with_capacity(s);
    for gj in &gs {
        let gx = yx_dx(&k, ctx, gj)?;
        let gy = yx_dy(&k, ctx, gj)?;
        let t1 = yx_mul(&k, ctx, &gx, &fy, p3)?;
        let t2 = yx_mul(&k, ctx, &gy, &fx, p3)?;
        let t = yx_sub(&k, ctx, &t1, &t2, p3)?;
        let t = yx_mul(&k, ctx, &t, &fy, p3)?;
        let u = yx_mul(&k, ctx, &w, gj, p3)?;
        let dt = yx_sub(&k, ctx, &t, &u, p3)?;
        let (q, r) = if dt.len() > dy {
            yx_div_rem(&k, ctx, &dt, &fbig, p3)?
        } else {
            (Vec::new(), dt)
        };
        let mut v = Vec::new();
        for l in 0..qlen {
            for i in 2 * dx..p3 {
                v.push(q.get(l).and_then(|row| row.get(i)).copied().unwrap_or(0));
            }
        }
        for l in 0..dy {
            for i in 0..p3 {
                v.push(r.get(l).and_then(|row| row.get(i)).copied().unwrap_or(0));
            }
        }
        vectors.push(v);
    }
    let len = vectors.first().map_or(0, Vec::len);
    for pos in 0..len {
        let row: Vec<u64> = vectors.iter().map(|v| v[pos]).collect();
        if row.iter().any(|x| *x != 0) {
            rows.push(row);
        }
    }
    let basis = kernel_rref(ctx, &rows, s, p)?;
    demand(!basis.is_empty(), Code::VerificationFailed, "Lecerf: an empty kernel")?;
    if basis.len() == 1 {
        return Ok(Some(vec![f.clone()]));
    }
    let Some(groups) = partition(&basis, s) else {
        return Ok(None);
    };
    rebuild(ctx, f, g, fibre, &groups, dx)
}

/// Factors F ∈ ℤ[x, y] (level 2; x = x₁, y = x₂ main), primitive in both variables, square-free, of positive degree
/// in both, into its irreducible factors (primitive, positive, level 2).
pub fn lecerf_factor(ctx: &mut Ctx, f: &RPoly) -> Res<Vec<RPoly>> {
    let dy = degree(f) as usize;
    let dx = crate::core::algebra::multivariate::degree_in(f, 2, 1) as usize;
    demand(dy >= 1 && dx >= 1, Code::InvalidInput, "Lecerf: not bivariate")?;
    // Hypothesis (N) by a shift of x.
    let mut chosen: Option<(BigInt, Vec<BigInt>)> = None;
    let tries = 2 * dx * dy + 1;
    for t in 0..tries as i64 {
        let b = BigInt::from(if t == 0 {
            0
        } else if t % 2 == 1 {
            (t + 1) / 2
        } else {
            -(t / 2)
        });
        let fb = eval_var(ctx, f, 2, 1, &b)?;
        let u = to_uni(&fb, 2, 2);
        if u.len() != dy + 1 {
            continue;
        }
        let du = poly::derivative::<ZZ>(ctx, &u)?;
        let gg = gcd_z(ctx, &u, &du)?;
        if poly::degree(&gg) == 0 {
            chosen = Some((b, u));
            break;
        }
    }
    let (b, f0) = chosen.ok_or(crate::core::execution::EqError {
        code: Code::VerificationFailed,
        reason: "Lecerf: no shift satisfies Hypothesis (N)",
    })?;
    let shifted = shift_var(ctx, f, 2, 1, &b)?;
    let shifted = positive(ctx, &shifted, 2)?;
    let pp = primitive_part(ctx, &f0)?;
    let fibre = factor_square_free_z(ctx, &pp)?;
    if fibre.len() == 1 {
        return Ok(vec![f.clone()]);
    }
    let g = grid(&shifted);
    let lc0 = g[dy].first().cloned().unwrap_or(BigInt::ZERO);
    let mut idx = 0usize;
    loop {
        let Some(p) = word_prime(ctx, idx)? else {
            return Err(crate::core::execution::EqError {
                code: Code::VerificationFailed,
                reason: "Lecerf: the word primes ran out",
            });
        };
        idx += 1;
        if lc0.rem_euclid_u64(p) == Some(0) {
            continue;
        }
        let f0p = fp_from_big(ctx, &f0, p)?;
        if f0p.len() != dy + 1 || !fp_is_square_free(ctx, &f0p, p)? {
            continue;
        }
        if let Some(factors) = attempt(ctx, &shifted, &g, &fibre, dx, dy, p)? {
            let nb = -b.clone();
            let mut out = Vec::with_capacity(factors.len());
            for h in factors {
                let back = shift_var(ctx, &h, 2, 1, &nb)?;
                out.push(positive(ctx, &back, 2)?);
            }
            return Ok(out);
        }
    }
}

#[cfg(test)]
#[path = "lecerf_tests.rs"]
mod tests;
