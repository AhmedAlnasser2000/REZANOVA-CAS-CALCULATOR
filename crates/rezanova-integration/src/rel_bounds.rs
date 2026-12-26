// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b): exact integer bounds for the relative van Hoeij factoring over Z[θ], with no embeddings and no
//! numerics. Producer and checker compute them the same way, from the presentation H and the integral input F.
//!
//! - **Roots of H:** Fujiwara's bound R = 2·max_k ⌈|H_{d−k}|^{1/k}⌉ ≥ |σ(θ)| for every embedding σ (Fujiwara 1916;
//!   tighter than Cauchy's 1 + max |H_i|, which the outside review of G2b's plan showed 2,236 times too loose on
//!   Y² − 5·10⁶).
//! - **Embeddings of an element:** |σ(a)| ≤ Σ_m |a_m|·R^m, and ‖F^σ‖₂ ≤ ν := ⌊√(Σ_i E_i²)⌋ + 1 with E_i that bound for
//!   coefficient i.
//! - **Euler's dual basis:** if h(Y)/(Y − θ) = Σ_i b_i(θ)·Y^i, the coordinates of H′(θ)·α in θ's power basis are
//!   Tr(α·b_i(θ)) = Σ_σ σ(α)·b_i(σθ), and |b_i(σθ)| ≤ β_i := Σ_{l>i} |H_l|·R^{l−i−1}. So a bound A on every |σ(α)|
//!   bounds coordinate i of H′(θ)·α by d·A·β_i, with no lower bound on |H′(σθ)| (the review's point, checked exactly on
//!   three fields).
//! - **Logarithmic derivatives:** for every factor u of F (u = F included), |σ(Φ(u)_k)| ≤ n·C(n − 1, k)·ν, Φ(u) =
//!   F·u′/u (Belabas, van Hoeij, Klüners and Steel 2009, Lemma 5.1, embedding by embedding). Φ(u) has coefficients in
//!   O_K (their Lemma 3.1), so H′(θ)·Φ(u)_k ∈ Z[θ] with coordinates at most C_{k,i} = d·n·C(n − 1, k)·ν·β_i.
//! - **Monic factors:** for a monic factor g of F of any degree, lc(F)·g has |σ(·)_i| ≤ C(n, i)·ν (Mignotte, with
//!   M(lc(F)·g) ≤ M(F^σ) ≤ ‖F^σ‖₂), and H′(θ)·lc(F)·g lies in Z[θ][X] (Gauss's content lemma over O_K) with coordinates
//!   at most Y_{i,j} = d·C(n, i)·ν·β_j.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Ctx, Res};
use crate::integer::{iadd, imul, ipow, iquot};
use crate::rel_ring::Element;

/// The bounds of one input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// R ≥ |σ(θ)|.
    pub root: BigInt,
    /// ν ≥ ‖F^σ‖₂ for every σ.
    pub norm: BigInt,
    /// β_i, i < d.
    pub dual: Vec<BigInt>,
    /// C_{k,i}: coordinate i of H′(θ)·Φ(u)_k, k < n.
    pub derivatives: Vec<Vec<BigInt>>,
    /// Y_{i,j}: coordinate j of coefficient i of H′(θ)·lc(F)·g, i ≤ n.
    pub coefficients: Vec<Vec<BigInt>>,
}

/// ⌈n^{1/k}⌉ for n ≥ 0, k ≥ 1.
fn ceil_root(ctx: &mut Ctx, n: &BigInt, k: u64) -> Res<BigInt> {
    ctx.charge(rezanova_bigint::cost::nth_root(n, k))?;
    let r = n.nth_root(k).unwrap_or(BigInt::ZERO);
    let back = ipow(ctx, &r, k)?;
    if back == *n { Ok(r) } else { iadd(ctx, &r, &BigInt::ONE) }
}

/// Fujiwara's bound on the roots of the monic H, at least one.
pub fn root_bound(ctx: &mut Ctx, h: &[BigInt]) -> Res<BigInt> {
    let d = h.len() - 1;
    let mut best = BigInt::ONE;
    for k in 1..=d {
        let r = ceil_root(ctx, &h[d - k].abs(), k as u64)?;
        if r > best {
            best = r;
        }
    }
    imul(ctx, &best, &BigInt::from(2))
}

/// Σ_m |a_m|·R^m ≥ |σ(a)|.
pub fn embedding_bound(ctx: &mut Ctx, a: &[BigInt], root: &BigInt) -> Res<BigInt> {
    let mut acc = BigInt::ZERO;
    for c in a.iter().rev() {
        let t = imul(ctx, &acc, root)?;
        acc = iadd(ctx, &t, &c.abs())?;
    }
    Ok(acc)
}

/// C(n, k) for k ≤ n, by the product formula.
fn binomial(ctx: &mut Ctx, n: usize, k: usize) -> Res<BigInt> {
    let mut acc = BigInt::ONE;
    for i in 0..k {
        let t = imul(ctx, &acc, &BigInt::from((n - i) as u64))?;
        acc = iquot(ctx, &t, &BigInt::from((i + 1) as u64))?;
    }
    Ok(acc)
}

/// Every bound of the input F (degree n ≥ 1) over Z[θ] = Z[Y]/(H).
pub fn bounds(ctx: &mut Ctx, h: &[BigInt], f: &[Element]) -> Res<Bounds> {
    let d = h.len() - 1;
    let n = f.len() - 1;
    let root = root_bound(ctx, h)?;
    let mut square = BigInt::ZERO;
    for c in f {
        let e = embedding_bound(ctx, c, &root)?;
        let t = imul(ctx, &e, &e)?;
        square = iadd(ctx, &square, &t)?;
    }
    ctx.charge(rezanova_bigint::cost::nth_root(&square, 2))?;
    let norm = iadd(ctx, &square.isqrt().unwrap_or(BigInt::ZERO), &BigInt::ONE)?;
    let mut dual = Vec::with_capacity(d);
    for i in 0..d {
        let mut acc = BigInt::ZERO;
        for l in (i + 1..=d).rev() {
            let t = imul(ctx, &acc, &root)?;
            acc = iadd(ctx, &t, &h[l].abs())?;
        }
        dual.push(acc);
    }
    let scale = imul(ctx, &norm, &BigInt::from(d as u64))?;
    let mut derivatives = Vec::with_capacity(n);
    for k in 0..n {
        let c = binomial(ctx, n - 1, k)?;
        let c = imul(ctx, &c, &BigInt::from(n as u64))?;
        let c = imul(ctx, &c, &scale)?;
        derivatives.push(dual.iter().map(|b| imul(ctx, &c, b)).collect::<Res<Vec<BigInt>>>()?);
    }
    let mut coefficients = Vec::with_capacity(n + 1);
    for i in 0..=n {
        let c = binomial(ctx, n, i)?;
        let c = imul(ctx, &c, &scale)?;
        coefficients.push(dual.iter().map(|b| imul(ctx, &c, b)).collect::<Res<Vec<BigInt>>>()?);
    }
    Ok(Bounds {
        root,
        norm,
        dual,
        derivatives,
        coefficients,
    })
}

/// Σ_i |N_{i,l}|·bound_i: the bound on coordinate l of v·N for an integer row vector v with |v_i| ≤ bound_i.
pub fn transformed(ctx: &mut Ctx, n: &[Vec<BigInt>], bound: &[BigInt], l: usize) -> Res<BigInt> {
    let mut acc = BigInt::ZERO;
    for (row, b) in n.iter().zip(bound) {
        let t = imul(ctx, &row[l].abs(), b)?;
        acc = iadd(ctx, &acc, &t)?;
    }
    Ok(acc)
}
