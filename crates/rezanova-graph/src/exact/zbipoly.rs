// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomials in two variables over Z (X1 specification, X1c): `F = Σ_j F_j(x)·y^j`, held as the coefficients of
//! `y^j`, lowest first, each a [`ZPoly`] in `x`; the vector is trimmed (no zero polynomial on top) and the zero polynomial
//! is the empty vector.
//!
//! **Contents.** `cont_Z(F)` is the gcd of all integer coefficients; `cont_y(F) ∈ Z[x]` the gcd over Z[x] of the
//! coefficients of `y^j` (the factors in `x` alone: vertical lines), by X1b's certified gcd; `cont_x(F) ∈ Z[y]` that of
//! the coefficients of `x^i` (horizontal lines), by swapping the variables. Primitive parts carry the sign rule of
//! [`super::zpoly::primitive`]: the leading coefficient (in `x`) of `lc_y` is positive.
//!
//! **Products**, needed only by exact checks, substitute `y = x^K` with `K` above both factors' `x`-degrees and go
//! through [`super::zpoly::mul`] (itself Kronecker's substitution on `rezanova-bigint`'s products).

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::fault::Fault;
use super::zgcd;
use super::zpoly::{self, ZPoly};

/// A polynomial in `x` and `y` over Z: the coefficients of `y^j` (each a polynomial in `x`), lowest first, trimmed.
pub type ZBiPoly = Vec<ZPoly>;

/// Trims every coefficient and drops zero coefficients from the top.
pub fn trim(a: &mut ZBiPoly) {
    for c in a.iter_mut() {
        zpoly::trim(c);
    }
    while a.last().is_some_and(Vec::is_empty) {
        a.pop();
    }
}

/// A trimmed copy.
pub fn trimmed(a: &[ZPoly]) -> ZBiPoly {
    let mut v = a.to_vec();
    trim(&mut v);
    v
}

/// The degree in `y`, or `None` for zero (a trimmed vector).
pub fn degree_y(a: &[ZPoly]) -> Option<usize> {
    a.len().checked_sub(1)
}

/// The degree in `x`, or `None` for zero.
pub fn degree_x(a: &[ZPoly]) -> Option<usize> {
    a.iter().filter_map(|c| zpoly::degree(c)).max()
}

/// The total degree, or `None` for zero.
pub fn total_degree(a: &[ZPoly]) -> Option<usize> {
    a.iter()
        .enumerate()
        .filter_map(|(j, c)| zpoly::degree(c).map(|i| i + j))
        .max()
}

/// The leading coefficient in `y` (the empty polynomial for zero).
pub fn lc_y(a: &[ZPoly]) -> ZPoly {
    a.last().cloned().unwrap_or_default()
}

/// `cont_Z(F)`: the nonnegative gcd of every integer coefficient (zero for zero).
pub fn content_z(a: &[ZPoly]) -> BigInt {
    let mut g = BigInt::ZERO;
    for c in a {
        if g.is_one() {
            break;
        }
        g = g.gcd(&zpoly::content(c));
    }
    g
}

/// `(u, pp)` with `F = u·pp`, `u = ±cont_Z(F)` and the leading coefficient of `lc_y(pp)` positive; `(0, [])` for zero.
pub fn primitive_z(a: &[ZPoly]) -> (BigInt, ZBiPoly) {
    let Some(top) = a.last().and_then(|c| c.last()) else {
        return (BigInt::ZERO, Vec::new());
    };
    let c = content_z(a);
    let u = if top.is_negative() { -&c } else { c };
    if u.is_one() {
        return (u, a.to_vec());
    }
    let pp = a
        .iter()
        .map(|p| {
            p.iter()
                .map(|x| x.div_exact(&u).expect("the content divides"))
                .collect()
        })
        .collect();
    (u, pp)
}

/// `cont_y(F) ∈ Z[x]`: the gcd over Z[x] of the coefficients of `y^j`, with a positive leading coefficient (empty for
/// zero).
pub fn content_y(a: &[ZPoly]) -> Result<ZPoly, Fault> {
    let mut g: ZPoly = Vec::new();
    for c in a {
        if g.len() == 1 && g[0].is_one() {
            break;
        }
        g = zgcd::gcd(&g, c)?;
    }
    Ok(g)
}

/// `(c, pp)` with `F = c·pp`, `c = ±cont_y(F) ∈ Z[x]` and the leading coefficient of `lc_y(pp)` positive; `([], [])` for
/// zero.
pub fn primitive_y(a: &[ZPoly]) -> Result<(ZPoly, ZBiPoly), Fault> {
    let Some(top) = a.last().and_then(|c| c.last()) else {
        return Ok((Vec::new(), Vec::new()));
    };
    let mut c = content_y(a)?;
    if top.is_negative() {
        c = zpoly::scale(&c, &BigInt::from(-1i64));
    }
    let pp = div_exact_x(a, &c).expect("the content divides every coefficient");
    Ok((c, pp))
}

/// `cont_x(F) ∈ Z[y]`: the gcd over Z[y] of the coefficients of `x^i`, with a positive leading coefficient.
pub fn content_x(a: &[ZPoly]) -> Result<ZPoly, Fault> {
    content_y(&swap(a))
}

/// `F(y, x)`: the variables exchanged.
pub fn swap(a: &[ZPoly]) -> ZBiPoly {
    let Some(dx) = degree_x(a) else {
        return Vec::new();
    };
    let mut out: ZBiPoly = (0..=dx).map(|_| alloc::vec![BigInt::ZERO; a.len()]).collect();
    for (j, c) in a.iter().enumerate() {
        for (i, v) in c.iter().enumerate() {
            out[i][j] = v.clone();
        }
    }
    trim(&mut out);
    out
}

/// `∂F/∂y`.
pub fn derivative_y(a: &[ZPoly]) -> ZBiPoly {
    let mut d: ZBiPoly = (1..a.len())
        .map(|j| zpoly::scale(&a[j], &BigInt::from(j as u64)))
        .collect();
    trim(&mut d);
    d
}

/// `∂F/∂x`.
pub fn derivative_x(a: &[ZPoly]) -> ZBiPoly {
    let mut d: ZBiPoly = a.iter().map(|c| zpoly::derivative(c)).collect();
    trim(&mut d);
    d
}

/// `F_ℓ = Σ_{j ≤ ℓ} F_j·y^j`, the truncation in `y` (trimmed).
pub fn truncate_y(a: &[ZPoly], l: usize) -> ZBiPoly {
    let mut t: ZBiPoly = a.iter().take(l + 1).cloned().collect();
    trim(&mut t);
    t
}

/// `a + b`.
pub fn add(a: &[ZPoly], b: &[ZPoly]) -> ZBiPoly {
    let n = a.len().max(b.len());
    let mut c: ZBiPoly = (0..n)
        .map(|j| match (a.get(j), b.get(j)) {
            (Some(x), Some(y)) => zpoly::add(x, y),
            (Some(x), None) => x.clone(),
            (None, Some(y)) => y.clone(),
            (None, None) => Vec::new(),
        })
        .collect();
    trim(&mut c);
    c
}

/// `a − b`.
pub fn sub(a: &[ZPoly], b: &[ZPoly]) -> ZBiPoly {
    let neg: ZBiPoly = b.iter().map(|c| zpoly::scale(c, &BigInt::from(-1i64))).collect();
    add(a, &neg)
}

/// `c·a` for an integer `c`.
pub fn scale(a: &[ZPoly], c: &BigInt) -> ZBiPoly {
    let mut s: ZBiPoly = a.iter().map(|p| zpoly::scale(p, c)).collect();
    trim(&mut s);
    s
}

/// `c(x)·a`.
pub fn mul_x(a: &[ZPoly], c: &[BigInt]) -> ZBiPoly {
    let mut s: ZBiPoly = a.iter().map(|p| zpoly::mul(p, c)).collect();
    trim(&mut s);
    s
}

/// Each coefficient of `y^j` divided exactly by `c(x)` (nonzero); `None` when one is not divisible.
pub fn div_exact_x(a: &[ZPoly], c: &[BigInt]) -> Option<ZBiPoly> {
    let mut q = Vec::with_capacity(a.len());
    for p in a {
        q.push(zpoly::div_exact(p, c)?);
    }
    trim(&mut q);
    Some(q)
}

/// `a·b`, by the substitution `y = x^K` with `K = deg_x a + deg_x b + 1`.
pub fn mul(a: &[ZPoly], b: &[ZPoly]) -> ZBiPoly {
    let (Some(da), Some(db)) = (degree_x(a), degree_x(b)) else {
        return Vec::new();
    };
    let k = da + db + 1;
    let pack = |p: &[ZPoly], d: usize| -> ZPoly {
        let mut v = alloc::vec![BigInt::ZERO; (p.len() - 1) * k + d + 1];
        for (j, c) in p.iter().enumerate() {
            for (i, x) in c.iter().enumerate() {
                v[j * k + i] = x.clone();
            }
        }
        zpoly::trim(&mut v);
        v
    };
    let prod = zpoly::mul(&pack(a, da), &pack(b, db));
    let mut out: ZBiPoly = prod.chunks(k).map(<[BigInt]>::to_vec).collect();
    trim(&mut out);
    out
}

/// `‖F‖∞`, the largest absolute value of a coefficient.
pub fn norm_inf(a: &[ZPoly]) -> BigInt {
    a.iter().map(|c| zpoly::norm_inf(c)).max().unwrap_or(BigInt::ZERO)
}

/// `‖F‖₁`, the sum of the absolute values of the coefficients.
pub fn norm1(a: &[ZPoly]) -> BigInt {
    a.iter().fold(BigInt::ZERO, |s, c| s + zpoly::norm1(c))
}

/// `Σ_j ‖F_j‖₁²`: the squared length of a Sylvester row of `F` once each entry `F_j(x)` is replaced by its one-norm, the
/// row norm of Goldstein and Graham's bound (`|F_j(ζ)| ≤ ‖F_j‖₁` on the unit circle).
pub fn row_norm2_squared(a: &[ZPoly]) -> BigInt {
    a.iter().fold(BigInt::ZERO, |s, c| {
        let n = zpoly::norm1(c);
        s + &n * &n
    })
}
