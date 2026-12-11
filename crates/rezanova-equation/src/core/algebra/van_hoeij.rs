// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: van Hoeij's recombination with the coefficients of the logarithmic derivative, in the form of Hart, van Hoeij
//! and Novocin (ISSAC 2011), for factoring in one variable over ℤ (`docs/architecture/equation/w2-spec.md` §3.2).
//!
//! **Setting.** `f` is primitive and square-free of degree `n` with leading coefficient `ℓ`; `f₁, …, f_r` are its
//! p-adic factors, monic modulo `M = p^a`, with `ℓ·∏fᵢ ≡ f`. A true factor `g` of `f` over ℤ is, modulo `M`, `lc(g)`
//! times the product of a subset `S` of them.
//!
//! **The coefficients of the logarithmic derivative (CLDs).** For each `i`, `cᵢ = f·fᵢ′/fᵢ mod M`, computed as
//! `(f/fᵢ mod M)·fᵢ′`. Logarithmic derivatives add, so for a true factor `g` with subset `S`,
//! `Σ_{i∈S} cᵢ ≡ f·g′/g = (f/g)·g′ (mod M)`, and `(f/g)·g′` has integer coefficients whatever `lc(f)` is.
//!
//! **The bound.** Every coefficient of `(f/g)·g′` is at most `B = n·2ⁿ·‖f‖₂` in absolute value: it is at most
//! `‖f/g‖₁·‖g′‖₁ ≤ n·‖f/g‖₁·‖g‖₁`, and `‖q‖₁ ≤ 2^deg(q)·M(q)` for every polynomial `q`, with Mahler's measure
//! multiplicative and `M(f) ≤ ‖f‖₂` (Landau). Hart–van Hoeij–Novocin's per-coefficient bounds are sharper; this one
//! is cruder but rigorous, so it can only cost columns, never a factor.
//!
//! **The lattice.** It starts as the identity on `r` coordinates. Columns are fed one at a time, from both ends
//! (coefficients 0, n−1, 1, n−2, …). A column j is scaled by `2^t`: each basis vector gets `Σᵢ vᵢ·round(c_{i,j}/2^t)`,
//! and a new vector `round(M/2^t)` is added in that column. For a true factor, `|Σ_{i∈S} c_{i,j} − k·M| ≤ B` with
//! `|k| ≤ |S|/2 + ½`, so its column entry is at most `βⱼ = B/2^t + (3r + 1)/4`. Its whole vector has squared norm at
//! most `B_cut² = r + Σⱼ βⱼ²`.
//!
//! **The proof.** After each reduction, trailing vectors with a certified `‖bᵢ*‖² > B_cut²` are cut
//! (`lattice_cut.rs`). No true factor's vector is lost. When the remaining vectors' first `r` coordinates, brought
//! to reduced echelon form over ℚ, are 0/1 rows with disjoint supports covering every index, each true factor is a
//! union of these parts. Each part is then rebuilt as `pp(ℓ·∏_{i∈P} fᵢ mod M)` in symmetric representation and
//! tried by exact division. When every part divides `f` exactly, each part is also a union of true factors, so the
//! parts are exactly the irreducible factors. A failed reconstruction means only that more columns or more
//! precision are needed.
//!
//! LLL's quality changes only how many columns and how much precision are needed. Every operation charges the
//! context, so a run out of budget stops as everywhere else.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::finite_field::Fp;
use crate::core::algebra::hensel::{div_rem_monic, hensel_lift, mul, reduce};
use crate::core::algebra::integer::{iadd, imul, irem, isqrt, isub};
use crate::core::algebra::lattice_cut::{Bound, cut_certified, cut_exact};
use crate::core::algebra::lll::lll_integral;
use crate::core::algebra::lll_float::{lll_float, precision_for};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{exact_quotient, primitive_part};
use crate::core::algebra::rational::{Rational, r_divide, r_from_integer, r_multiply, r_subtract};
use crate::core::execution::{Code, Ctx, Res, demand};

/// Which LLL reduces the lattice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LllKind {
    /// The exact integral LLL (`lll.rs`), δ = 0.99; its cut is exact.
    Integral,
    /// L² (`lll_float.rs`); its cut is certified by intervals.
    Float,
}

/// Bits of information each column must carry above the bound: `M > 2^(2r + SLACK)·B`.
const SLACK: u64 = 40;

/// Bits kept in a scaled column above the bound's scale (`B/2^t ≤ 2^KEEP`).
const KEEP: u64 = 8;

/// `n·2ⁿ·(⌊‖f‖₂⌋ + 1)`.
fn cld_bound(ctx: &mut Ctx, f: &[BigInt]) -> Res<BigInt> {
    let mut norm2 = BigInt::ZERO;
    for c in f {
        let sq = imul(ctx, c, c)?;
        norm2 = iadd(ctx, &norm2, &sq)?;
    }
    let root = &isqrt(ctx, &norm2)? + &BigInt::ONE;
    let n = f.len() as u64 - 1;
    let scaled = root.shl(n);
    imul(ctx, &scaled, &BigInt::from(n))
}

fn symmetric(ctx: &mut Ctx, c: &BigInt, m: &BigInt) -> Res<BigInt> {
    let r = irem(ctx, c, m)?;
    let r = if r.is_negative() { &r + m } else { r };
    let twice = iadd(ctx, &r, &r)?;
    if &twice > m { isub(ctx, &r, m) } else { Ok(r) }
}

/// The CLD polynomials `cᵢ = (f/fᵢ mod M)·fᵢ′ mod M` in symmetric representation, `n` coefficients each.
fn clds(ctx: &mut Ctx, f: &[BigInt], lifted: &[Vec<BigInt>], m: &BigInt) -> Res<Vec<Vec<BigInt>>> {
    let n = f.len() - 1;
    let fm = reduce(ctx, f, m)?;
    let mut out = Vec::with_capacity(lifted.len());
    for fi in lifted {
        let (q, rest) = div_rem_monic(ctx, &fm, fi, m)?;
        demand(
            rest.iter().all(BigInt::is_zero),
            Code::VerificationFailed,
            "a lifted factor does not divide f modulo M",
        )?;
        let d = poly::derivative::<ZZ>(ctx, fi)?;
        let c = mul(ctx, &q, &d, m)?;
        let mut row = Vec::with_capacity(n);
        for j in 0..n {
            row.push(match c.get(j) {
                Some(v) => symmetric(ctx, v, m)?,
                None => BigInt::ZERO,
            });
        }
        out.push(row);
    }
    Ok(out)
}

/// `round(a / 2^t)` (halves away from zero).
fn scale_down(a: &BigInt, t: u64) -> BigInt {
    if t == 0 {
        return a.clone();
    }
    let half = BigInt::ONE.shl(t - 1);
    if a.is_negative() {
        let magnitude = (&a.abs() + &half).shr_floor(t);
        -&magnitude
    } else {
        (a + &half).shr_floor(t)
    }
}

/// The 0/1 partition read from the first `r` coordinates of `basis`, if they form one: the rows of their reduced
/// echelon form over ℚ, as sets of indices, in order of their first index.
fn partition(ctx: &mut Ctx, basis: &[Vec<BigInt>], r: usize) -> Res<Option<Vec<Vec<usize>>>> {
    let mut m: Vec<Vec<Rational>> = Vec::with_capacity(basis.len());
    for v in basis {
        let mut row = Vec::with_capacity(r);
        for x in &v[..r] {
            row.push(r_from_integer(ctx, x)?);
        }
        m.push(row);
    }
    let mut pivot_row = 0;
    for col in 0..r {
        ctx.tick(1)?;
        let Some(p) = (pivot_row..m.len()).find(|&i| !m[i][col].num.is_zero()) else {
            continue;
        };
        m.swap(pivot_row, p);
        let lead = m[pivot_row][col].clone();
        for x in m[pivot_row].iter_mut() {
            *x = r_divide(ctx, x, &lead)?;
        }
        for i in 0..m.len() {
            if i == pivot_row || m[i][col].num.is_zero() {
                continue;
            }
            let factor = m[i][col].clone();
            for j in 0..r {
                let t = r_multiply(ctx, &factor, &m[pivot_row][j])?;
                m[i][j] = r_subtract(ctx, &m[i][j], &t)?;
            }
        }
        pivot_row += 1;
        if pivot_row == m.len() {
            break;
        }
    }
    let mut parts = Vec::new();
    let mut seen = vec![false; r];
    for row in m.iter().take(pivot_row) {
        let mut part = Vec::new();
        for (j, x) in row.iter().enumerate() {
            if x.num.is_zero() {
                continue;
            }
            if !(x.num.is_one() && x.den.is_one()) || seen[j] {
                return Ok(None);
            }
            seen[j] = true;
            part.push(j);
        }
        parts.push(part);
    }
    if pivot_row < m.len() || !seen.iter().all(|&s| s) {
        return Ok(None);
    }
    Ok(Some(parts))
}

/// Rebuilds the factors of a partition and proves them by exact division; `None` if one does not divide.
fn reconstruct(
    ctx: &mut Ctx,
    f: &[BigInt],
    lifted: &[Vec<BigInt>],
    m: &BigInt,
    parts: &[Vec<usize>],
) -> Res<Option<Vec<Vec<BigInt>>>> {
    let lc = poly::leading(f)?;
    let mut rest = f.to_vec();
    let mut found = Vec::with_capacity(parts.len());
    for part in parts {
        ctx.tick(1)?;
        let mut product = vec![symmetric(ctx, &lc, m)?];
        for &i in part {
            product = mul(ctx, &product, &lifted[i], m)?;
        }
        let mut sym = Vec::with_capacity(product.len());
        for c in &product {
            sym.push(symmetric(ctx, c, m)?);
        }
        let g = poly::make::<ZZ>(ctx, sym)?;
        if poly::degree(&g) < 1 {
            return Ok(None);
        }
        let mut pp = primitive_part(ctx, &g)?;
        if poly::leading(&pp)?.is_negative() {
            pp = poly::neg::<ZZ>(ctx, &pp)?;
        }
        match exact_quotient::<ZZ>(ctx, &rest, &pp) {
            Ok(q) => {
                rest = q;
                found.push(pp);
            }
            Err(e) if e.code == Code::NonexactDivision => return Ok(None),
            Err(e) => return Err(e),
        }
    }
    if poly::degree(&rest) != 0 {
        return Ok(None);
    }
    Ok(Some(found))
}

/// One attempt at precision `m`: feeds columns until a partition is proven, or returns `None` when every column is
/// used without one.
fn attempt(
    ctx: &mut Ctx,
    f: &[BigInt],
    lifted: &[Vec<BigInt>],
    m: &BigInt,
    b: &BigInt,
    kind: LllKind,
) -> Res<Option<Vec<Vec<BigInt>>>> {
    let n = f.len() - 1;
    let r = lifted.len();
    let c = clds(ctx, f, lifted, m)?;
    let mut basis: Vec<Vec<BigInt>> = (0..r)
        .map(|i| {
            (0..r)
                .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                .collect()
        })
        .collect();
    // B_cut² = r + Σ βⱼ², kept as an integer upper bound.
    let mut bound = BigInt::from(r as u64);
    let t = b.bit_len().saturating_sub(KEEP);
    let beta = &(&b.shr_floor(t) + &BigInt::ONE) + &BigInt::from((3 * r as u64 + 1).div_ceil(4));
    let beta2 = imul(ctx, &beta, &beta)?;
    let order = (0..n).map(|k| if k % 2 == 0 { k / 2 } else { n - 1 - k / 2 });
    for j in order {
        ctx.tick(1)?;
        let column: Vec<BigInt> = (0..r).map(|i| scale_down(&c[i][j], t)).collect();
        for v in basis.iter_mut() {
            let mut s = BigInt::ZERO;
            for (vi, ci) in v[..r].iter().zip(&column) {
                let p = imul(ctx, vi, ci)?;
                s = iadd(ctx, &s, &p)?;
            }
            v.push(s);
        }
        let width = basis[0].len();
        let mut modulus = vec![BigInt::ZERO; width];
        modulus[width - 1] = scale_down(m, t);
        basis.push(modulus);
        bound = iadd(ctx, &bound, &beta2)?;
        let cut_bound = Bound {
            num: bound.clone(),
            den: BigInt::ONE,
        };
        let keep = match kind {
            LllKind::Integral => {
                let red = lll_integral(ctx, basis, (99, 100), false)?;
                let keep = cut_exact(ctx, &red.d, &cut_bound)?;
                basis = red.basis;
                keep
            }
            LllKind::Float => {
                let red = lll_float(ctx, basis, false)?;
                let prec = precision_for(red.basis.len());
                let keep = cut_certified(ctx, &red.basis, &cut_bound, prec)?;
                basis = red.basis;
                keep
            }
        };
        demand(keep >= 1, Code::VerificationFailed, "the cut left no vector")?;
        basis.truncate(keep);
        if let Some(parts) = partition(ctx, &basis, r)?
            && let Some(factors) = reconstruct(ctx, f, lifted, m, &parts)?
        {
            return Ok(Some(factors));
        }
    }
    Ok(None)
}

/// The irreducible factors of `f` (primitive, square-free, degree ≥ 2) from its modular factors at `p`, by van
/// Hoeij's recombination, lifting to `M = p^(2^j)` above `2^(2r+40)·B` and squaring `M` again whenever every column
/// is used without a proven partition.
pub fn van_hoeij(ctx: &mut Ctx, f: &[BigInt], modular: &[Fp], p: u64, kind: LllKind) -> Res<Vec<Vec<BigInt>>> {
    demand(
        poly::degree(f) >= 2 && modular.len() >= 2,
        Code::InvalidInput,
        "van Hoeij needs two modular factors",
    )?;
    let r = modular.len() as u64;
    let b = cld_bound(ctx, f)?;
    let lc = poly::leading(f)?.abs();
    let target = imul(ctx, &b.shl(2 * r + SLACK), &lc)?;
    let mut m = crate::core::algebra::hensel::lift_modulus(ctx, p, &target)?;
    loop {
        let lifted = hensel_lift(ctx, f, modular, p, &m)?;
        if let Some(factors) = attempt(ctx, f, &lifted, &m, &b, kind)? {
            return Ok(factors);
        }
        m = imul(ctx, &m, &m)?;
    }
}

#[cfg(test)]
#[path = "van_hoeij_tests.rs"]
mod tests;
