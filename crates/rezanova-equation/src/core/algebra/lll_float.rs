// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: L², Nguyen and Stehlé's floating-point LLL (*SIAM J. Comput.* 39(3), 2009), on our own multiprecision
//! float (`bigfloat.rs`), so it runs the same natively and in WebAssembly (`docs/architecture/equation/w2-spec.md`
//! §3.2).
//!
//! The basis and its Gram matrix are kept exactly, as integers. The Gram–Schmidt data, `r[i][j] = ⟨bᵢ, bⱼ*⟩` and
//! `μ[i][j] = r[i][j]/r[j][j]`, is approximated by floats at a fixed precision, recomputed row by row from the exact
//! Gram matrix (the Cholesky factorization algorithm). Each new vector is size-reduced lazily, until every
//! `|μ| ≤ η̄`, then inserted at the first position where Lovász's condition holds.
//!
//! The precision is Nguyen–Stehlé's bound for the dimension with a margin. The aim is a (δ, η)-reduced basis with
//! δ = 0.99 and η = 0.51, but nothing depends on it for correctness: van Hoeij's recombination certifies its cut
//! separately (`lattice_cut.rs`), and every factor it finds is proven by exact division. A run whose precision were
//! too low would only reduce less well or end on the work budget. Every operation charges the context.

use std::cmp::Ordering;

use rezanova_bigint::{BigInt, Round};

use crate::core::algebra::bigfloat::{Float, cmp, div, from_ratio, mul, round_to_integer, sub};
use crate::core::algebra::integer::{iadd, imul, isub};
use crate::core::execution::{Code, Ctx, Res, demand};

/// The basis L² returns.
#[derive(Clone, Debug)]
pub struct FloatReduced {
    /// The reduced basis, one vector per row.
    pub basis: Vec<Vec<BigInt>>,
    /// When asked for: the unimodular matrix `U` with `reduced = U · input`.
    pub transform: Option<Vec<Vec<BigInt>>>,
    /// The precision used, in bits.
    pub precision: u64,
}

/// Bits of precision for dimension `d`: Nguyen–Stehlé's `d·log₂((1+η)²/(δ−η²))` is about 1.65·d for δ = 0.99 and
/// η = 0.51; this takes 2·d plus a margin of 64 bits for the lower-order terms.
pub fn precision_for(d: usize) -> u64 {
    2 * d as u64 + 64
}

fn dot(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<BigInt> {
    let mut s = BigInt::ZERO;
    for (x, y) in a.iter().zip(b) {
        let p = imul(ctx, x, y)?;
        s = iadd(ctx, &s, &p)?;
    }
    Ok(s)
}

/// `row[k] −= q·row[l]`.
fn sub_multiple(ctx: &mut Ctx, rows: &mut [Vec<BigInt>], k: usize, l: usize, q: &BigInt) -> Res<()> {
    for c in 0..rows[k].len() {
        let t = imul(ctx, q, &rows[l][c])?;
        rows[k][c] = isub(ctx, &rows[k][c], &t)?;
    }
    Ok(())
}

struct State {
    b: Vec<Vec<BigInt>>,
    /// The exact Gram matrix, kept in the basis's current order.
    g: Vec<Vec<BigInt>>,
    r: Vec<Vec<Float>>,
    mu: Vec<Vec<Float>>,
    s: Vec<Float>,
    u: Option<Vec<Vec<BigInt>>>,
    prec: u64,
}

impl State {
    /// Recomputes row and column `k` of the Gram matrix from the vectors.
    fn gram_row(&mut self, ctx: &mut Ctx, k: usize) -> Res<()> {
        for j in 0..self.b.len() {
            let v = dot(ctx, &self.b[k], &self.b[j])?;
            self.g[k][j] = v.clone();
            self.g[j][k] = v;
        }
        Ok(())
    }

    /// The Cholesky factorization algorithm for row `k`: `r[k][j]`, `μ[k][j]` for `j < k`, and `s[0..=k]`.
    fn cholesky_row(&mut self, ctx: &mut Ctx, k: usize) -> Res<()> {
        let p = self.prec;
        for j in 0..k {
            let mut v = Float::from_int(&self.g[k][j]);
            for i in 0..j {
                let t = mul(ctx, &self.mu[j][i], &self.r[k][i], p, Round::Nearest)?;
                v = sub(ctx, &v, &t, p, Round::Nearest)?;
            }
            self.mu[k][j] = div(ctx, &v, &self.r[j][j], p, Round::Nearest)?;
            self.r[k][j] = v;
        }
        self.s[0] = Float::from_int(&self.g[k][k]);
        for j in 1..=k {
            let t = mul(ctx, &self.mu[k][j - 1], &self.r[k][j - 1], p, Round::Nearest)?;
            self.s[j] = sub(ctx, &self.s[j - 1], &t, p, Round::Nearest)?;
        }
        self.r[k][k] = self.s[k].clone();
        Ok(())
    }

    /// Lazy size reduction of `b[k]` against the vectors before it, until every `|μ[k][j]| ≤ η̄`.
    fn size_reduce(&mut self, ctx: &mut Ctx, k: usize, eta_bar: &Float) -> Res<()> {
        loop {
            ctx.tick(1)?;
            self.cholesky_row(ctx, k)?;
            let mut reduced = true;
            for m in &self.mu[k][..k] {
                if cmp(ctx, &m.abs(), eta_bar)? == Ordering::Greater {
                    reduced = false;
                    break;
                }
            }
            if reduced {
                return Ok(());
            }
            let mut changed = false;
            for i in (0..k).rev() {
                let x = round_to_integer(ctx, &self.mu[k][i])?;
                if x.is_zero() {
                    continue;
                }
                changed = true;
                sub_multiple(ctx, &mut self.b, k, i, &x)?;
                if let Some(u) = self.u.as_mut() {
                    sub_multiple(ctx, u, k, i, &x)?;
                }
                let xf = Float::from_int(&x);
                for j in 0..i {
                    let t = mul(ctx, &xf, &self.mu[i][j], self.prec, Round::Nearest)?;
                    self.mu[k][j] = sub(ctx, &self.mu[k][j], &t, self.prec, Round::Nearest)?;
                }
            }
            if !changed {
                // Every |μ| rounds to 0 although one exceeds η̄ (possible only when η̄ < ½); nothing more to do.
                return Ok(());
            }
            self.gram_row(ctx, k)?;
        }
    }

    /// Moves vector `from` to position `to` (`to ≤ from`), shifting the ones between up by one, in the basis, the
    /// Gram matrix and the transform.
    fn insert(&mut self, to: usize, from: usize) {
        if to == from {
            return;
        }
        self.b[to..=from].rotate_right(1);
        if let Some(u) = self.u.as_mut() {
            u[to..=from].rotate_right(1);
        }
        self.g[to..=from].rotate_right(1);
        for row in &mut self.g {
            row[to..=from].rotate_right(1);
        }
    }
}

/// Reduces `basis` (linearly independent integer rows) with L², δ = 0.99 and η = 0.51. With `transform`, also
/// returns `U` with `reduced = U · basis`.
pub fn lll_float(ctx: &mut Ctx, basis: Vec<Vec<BigInt>>, transform: bool) -> Res<FloatReduced> {
    let d = basis.len();
    let prec = precision_for(d);
    if d == 0 {
        return Ok(FloatReduced {
            basis,
            transform: transform.then(Vec::new),
            precision: prec,
        });
    }
    let u = transform.then(|| {
        (0..d)
            .map(|i| {
                (0..d)
                    .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                    .collect()
            })
            .collect()
    });
    let mut s = State {
        b: basis,
        g: vec![vec![BigInt::ZERO; d]; d],
        r: vec![vec![Float::ZERO; d]; d],
        mu: vec![vec![Float::ZERO; d]; d],
        s: vec![Float::ZERO; d + 1],
        u,
        prec,
    };
    for k in 0..d {
        s.gram_row(ctx, k)?;
    }
    demand(
        !s.g[0][0].is_zero(),
        Code::InvalidInput,
        "LLL needs linearly independent vectors",
    )?;
    s.r[0][0] = Float::from_int(&s.g[0][0]);
    // δ̄ = (δ + 1)/2 and η̄ = (η + ½)/2, as Nguyen and Stehlé use inside the loop.
    let delta_bar = from_ratio(ctx, &BigInt::from(199), &BigInt::from(200), prec, Round::Nearest)?;
    let eta_bar = from_ratio(ctx, &BigInt::from(101), &BigInt::from(200), prec, Round::Nearest)?;
    let mut k = 1;
    while k < d {
        ctx.tick(1)?;
        s.size_reduce(ctx, k, &eta_bar)?;
        // s[k] may be meaningless here (a vector still long against its Gram–Schmidt part cancels in floating
        // point); the insertion below moves such a vector, and its data is recomputed when it is reached again.
        // Insert b[k] at the first position where Lovász's condition holds: move down while δ̄·r[p−1][p−1] > s[p−1].
        let from = k;
        let mut to = k;
        while to >= 1 {
            let lhs = mul(ctx, &delta_bar, &s.r[to - 1][to - 1], prec, Round::Nearest)?;
            if cmp(ctx, &lhs, &s.s[to - 1])? != Ordering::Greater {
                break;
            }
            to -= 1;
        }
        if to != from {
            let (mu_row, r_row) = (s.mu[from].clone(), s.r[from].clone());
            s.mu[to][..to].clone_from_slice(&mu_row[..to]);
            s.r[to][..to].clone_from_slice(&r_row[..to]);
            s.r[to][to] = s.s[to].clone();
            s.insert(to, from);
        }
        k = to + 1;
    }
    Ok(FloatReduced {
        basis: s.b,
        transform: s.u,
        precision: prec,
    })
}

#[cfg(test)]
#[path = "lll_float_tests.rs"]
mod tests;
