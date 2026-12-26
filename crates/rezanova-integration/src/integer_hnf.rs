// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (9A G1): the Hermite normal form over Z, for the exponent lattices of symbolic constants: the Z-module that
//! integer rows generate, its basis in row Hermite form, and every generator's integer coordinates in that basis.
//!
//! **The form.** Rows h₁, …, h_r with pivot columns p₁ < … < p_r: hⱼ is zero before pⱼ, hⱼ[pⱼ] > 0, and every row
//! above it has 0 ≤ hᵢ[pⱼ] < hⱼ[pⱼ]. A lattice has exactly one basis of this form (Cohen, *A Course in Computational
//! Algebraic Number Theory*, Thm 2.4.3), so the basis depends only on the module, never on the generators or their
//! order. The rows are echelon, hence linearly independent over Q.
//!
//! **The certificate** ([`Hnf`]): the basis H, the generators' coordinates M (G = M·H) and the basis rows'
//! combinations of the generators V (H = V·G). [`verify_hnf`] checks both products and the form, so H generates
//! exactly the module of G, with no reduction run again: it calls no producer.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::{BigInt, cost};

use crate::execution::{Code, Ctx, Res, demand};
use crate::integer::{iadd, iexact, imul, ineg, isub};
use crate::lattice::Matrix;

/// A Hermite basis with its certificate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hnf {
    /// H: the basis rows, in Hermite form.
    pub basis: Matrix,
    /// M: each generator's integer coordinates in the basis (G = M·H).
    pub coordinates: Matrix,
    /// V: each basis row's integer combination of the generators (H = V·G).
    pub combinations: Matrix,
}

/// The extended GCD (g, s, t), s·a + t·b = g ≥ 0, metered.
fn ext_gcd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<(BigInt, BigInt, BigInt)> {
    ctx.charge(cost::ext_gcd(a, b))?;
    Ok(a.ext_gcd(b))
}

/// ⌊a / b⌋ for b > 0, metered.
fn floor_div(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::div_rem(a, b))?;
    Ok(a.div_rem_floor(b).0)
}

/// x·a + y·b.
fn lin(ctx: &mut Ctx, x: &BigInt, a: &BigInt, y: &BigInt, b: &BigInt) -> Res<BigInt> {
    let xa = imul(ctx, x, a)?;
    let yb = imul(ctx, y, b)?;
    iadd(ctx, &xa, &yb)
}

/// Rows i and j replaced by s·rᵢ + t·rⱼ and u·rᵢ + v·rⱼ (the old rows on the right).
fn combine(ctx: &mut Ctx, rows: &mut [Vec<BigInt>], i: usize, j: usize, m: [&BigInt; 4]) -> Res<()> {
    for c in 0..rows[i].len() {
        let (a, b) = (rows[i][c].clone(), rows[j][c].clone());
        rows[i][c] = lin(ctx, m[0], &a, m[1], &b)?;
        rows[j][c] = lin(ctx, m[2], &a, m[3], &b)?;
    }
    Ok(())
}

/// Row i minus q times row j.
fn subtract(ctx: &mut Ctx, rows: &mut [Vec<BigInt>], i: usize, j: usize, q: &BigInt) -> Res<()> {
    for c in 0..rows[i].len() {
        let t = imul(ctx, q, &rows[j][c])?;
        rows[i][c] = isub(ctx, &rows[i][c], &t)?;
    }
    Ok(())
}

fn negate(ctx: &mut Ctx, row: &mut [BigInt]) -> Res<()> {
    for v in row.iter_mut() {
        *v = ineg(ctx, v)?;
    }
    Ok(())
}

fn check_width(rows: &[Vec<BigInt>], width: usize, what: &str) -> Res<()> {
    demand(rows.iter().all(|r| r.len() == width), Code::InvalidInput, what)
}

/// The Hermite basis of the module the rows of `generators` (each of length `width`) generate, with its
/// certificate. A producer: [`verify_hnf`] checks its result.
pub fn hnf(ctx: &mut Ctx, generators: &[Vec<BigInt>], width: usize) -> Res<Hnf> {
    ctx.producer("hnf")?;
    check_width(generators, width, "lattice generator width")?;
    let m = generators.len();
    ctx.allocate((m * (m + width)) as u64)?;
    let mut a = generators.to_vec();
    let mut u: Matrix = (0..m)
        .map(|i| {
            (0..m)
                .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                .collect()
        })
        .collect();
    let mut r = 0;
    for c in 0..width {
        if r == m {
            break;
        }
        for i in r + 1..m {
            ctx.tick(1)?;
            if a[i][c].is_zero() {
                continue;
            }
            if a[r][c].is_zero() {
                a.swap(r, i);
                u.swap(r, i);
                continue;
            }
            let (g, s, t) = ext_gcd(ctx, &a[r][c], &a[i][c])?;
            let p = iexact(ctx, &a[r][c], &g)?;
            let q = iexact(ctx, &a[i][c], &g)?;
            let q = ineg(ctx, &q)?;
            // det [[s, t], [−q, p]] = (s·a + t·b)/g = 1: unimodular.
            combine(ctx, &mut a, r, i, [&s, &t, &q, &p])?;
            combine(ctx, &mut u, r, i, [&s, &t, &q, &p])?;
        }
        if a[r][c].is_zero() {
            continue;
        }
        if a[r][c].is_negative() {
            negate(ctx, &mut a[r])?;
            negate(ctx, &mut u[r])?;
        }
        for i in 0..r {
            let q = floor_div(ctx, &a[i][c], &a[r][c])?;
            if !q.is_zero() {
                subtract(ctx, &mut a, i, r, &q)?;
                subtract(ctx, &mut u, i, r, &q)?;
            }
        }
        r += 1;
    }
    a.truncate(r);
    u.truncate(r);
    let mut coordinates = Vec::with_capacity(m);
    for g in generators {
        match solve(ctx, &a, g)? {
            Some(x) => coordinates.push(x),
            None => return crate::execution::fail(Code::VerificationFailed, "generator in its Hermite basis"),
        }
    }
    Ok(Hnf {
        basis: a,
        coordinates,
        combinations: u,
    })
}

/// The pivot column of a row: its first nonzero entry.
fn pivot(row: &[BigInt]) -> Option<usize> {
    row.iter().position(|v| !v.is_zero())
}

/// The integer coordinates of `v` in an echelon basis (pivots increasing), or `None` when `v` is not in the module
/// the basis generates. Back-substitution with exact divisions, so it is no search and no producer.
pub fn solve(ctx: &mut Ctx, basis: &[Vec<BigInt>], v: &[BigInt]) -> Res<Option<Vec<BigInt>>> {
    let mut rest = v.to_vec();
    let mut out = Vec::with_capacity(basis.len());
    for row in basis {
        demand(row.len() == rest.len(), Code::DomainMismatch, "lattice vector width")?;
        let Some(p) = pivot(row) else {
            return crate::execution::fail(Code::VerificationFailed, "nonzero Hermite row");
        };
        ctx.charge(cost::div_rem(&rest[p], &row[p]))?;
        let (q, remainder) = rest[p].div_rem_floor(&row[p]);
        if !remainder.is_zero() {
            return Ok(None);
        }
        if !q.is_zero() {
            for (x, y) in rest.iter_mut().zip(row) {
                let t = imul(ctx, &q, y)?;
                *x = isub(ctx, x, &t)?;
            }
        }
        out.push(q);
    }
    Ok(rest.iter().all(BigInt::is_zero).then_some(out))
}

/// Fails unless `basis` is in row Hermite form (nonzero rows, increasing pivots, positive pivot entries, entries above
/// a pivot reduced modulo it).
pub fn check_form(ctx: &mut Ctx, basis: &[Vec<BigInt>]) -> Res<()> {
    let mut previous: Option<usize> = None;
    for (j, row) in basis.iter().enumerate() {
        ctx.tick(row.len() as u64)?;
        let p = pivot(row);
        let increasing = match (p, previous) {
            (Some(p), Some(q)) => p > q,
            (Some(_), None) => true,
            (None, _) => false,
        };
        demand(increasing, Code::VerificationFailed, "Hermite pivots")?;
        let p = p.unwrap_or(0);
        demand(row[p].is_positive(), Code::VerificationFailed, "Hermite pivot sign")?;
        for above in &basis[..j] {
            let reduced = !above[p].is_negative() && above[p] < row[p];
            demand(reduced, Code::VerificationFailed, "Hermite reduction above a pivot")?;
        }
        previous = Some(p);
    }
    Ok(())
}

/// Σ coefficients[i]·rows[i], each row of length `width`.
pub fn combination(ctx: &mut Ctx, coefficients: &[BigInt], rows: &[Vec<BigInt>], width: usize) -> Res<Vec<BigInt>> {
    demand(
        coefficients.len() == rows.len(),
        Code::VerificationFailed,
        "lattice combination length",
    )?;
    let mut out = vec![BigInt::ZERO; width];
    for (c, row) in coefficients.iter().zip(rows) {
        demand(
            row.len() == width,
            Code::VerificationFailed,
            "lattice combination width",
        )?;
        if c.is_zero() {
            continue;
        }
        for (x, y) in out.iter_mut().zip(row) {
            let t = imul(ctx, c, y)?;
            *x = iadd(ctx, x, &t)?;
        }
    }
    Ok(out)
}

/// Checks a Hermite basis of the module of `generators` (rows of length `width`) without reducing: the form, G = M·H
/// and H = V·G.
pub fn verify_hnf(ctx: &mut Ctx, generators: &[Vec<BigInt>], width: usize, h: &Hnf) -> Res<()> {
    check_width(generators, width, "lattice generator width")?;
    check_width(&h.basis, width, "Hermite basis width")?;
    check_form(ctx, &h.basis)?;
    demand(
        h.coordinates.len() == generators.len() && h.combinations.len() == h.basis.len(),
        Code::VerificationFailed,
        "Hermite certificate shape",
    )?;
    for (g, m) in generators.iter().zip(&h.coordinates) {
        let back = combination(ctx, m, &h.basis, width)?;
        demand(
            back == *g,
            Code::VerificationFailed,
            "generator from its Hermite coordinates",
        )?;
    }
    for (row, v) in h.basis.iter().zip(&h.combinations) {
        let back = combination(ctx, v, generators, width)?;
        demand(
            back == *row,
            Code::VerificationFailed,
            "Hermite row from the generators",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
