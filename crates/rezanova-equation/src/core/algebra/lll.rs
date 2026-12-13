// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: the exact integral LLL (`docs/architecture/equation/w2-spec.md` §3.2): de Weger's fraction-free algorithm,
//! as Cohen gives it (*A Course in Computational Algebraic Number Theory*, Algorithm 2.6.7).
//!
//! The basis vectors are the rows. With `bᵢ*` the Gram–Schmidt vectors and `μᵢⱼ` the coefficients, the algorithm
//! keeps only integers:
//! - `d[0] = 1` and `d[i]` the Gram determinant of the first `i` vectors, so `‖bᵢ*‖² = d[i+1]/d[i]`;
//! - `λ[i][j] = d[j+1]·μᵢⱼ` for `j < i`.
//!
//! Every division is exact. The result is (δ, ½)-reduced for a rational δ in (¼, 1):
//! - size reduction: `|μᵢⱼ| ≤ ½`;
//! - Lovász's condition: `‖bₖ*‖² ≥ (δ − μₖ,ₖ₋₁²)·‖bₖ₋₁*‖²`.
//!
//! The cut test of van Hoeij's recombination reads `‖bᵢ*‖²` exactly from `d`. Every operation charges the context.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, iexact, imul, isub};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A reduced basis.
#[derive(Clone, Debug)]
pub struct Reduced {
    /// The reduced basis, one vector per row.
    pub basis: Vec<Vec<BigInt>>,
    /// The Gram determinants: `d[0] = 1`, `d[i]` that of the first `i` vectors; `‖bᵢ*‖² = d[i+1]/d[i]`.
    pub d: Vec<BigInt>,
    /// When asked for: the unimodular matrix `U` with `reduced = U · input`.
    pub transform: Option<Vec<Vec<BigInt>>>,
}

/// The working state: the basis, `d`, `λ` and the optional transform.
struct State {
    b: Vec<Vec<BigInt>>,
    d: Vec<BigInt>,
    lambda: Vec<Vec<BigInt>>,
    u: Option<Vec<Vec<BigInt>>>,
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

/// The integer nearest to `n/d` for `d > 0` (halves rounded up).
fn nearest(ctx: &mut Ctx, n: &BigInt, d: &BigInt) -> Res<BigInt> {
    let two_n = iadd(ctx, n, n)?;
    let num = iadd(ctx, &two_n, d)?;
    let den = iadd(ctx, d, d)?;
    ctx.charge(rezanova_bigint::cost::div_rem(&num, &den))?;
    Ok(num.div_rem_euclid(&den).0)
}

impl State {
    /// Cohen's REDI(k, l): size-reduces `b[k]` against `b[l]` when `|2λₖₗ| > d[l+1]`.
    fn reduce(&mut self, ctx: &mut Ctx, k: usize, l: usize) -> Res<()> {
        ctx.tick(1)?;
        let twice = iadd(ctx, &self.lambda[k][l], &self.lambda[k][l])?;
        if twice.abs() <= self.d[l + 1] {
            return Ok(());
        }
        let q = nearest(ctx, &self.lambda[k][l], &self.d[l + 1])?;
        sub_multiple(ctx, &mut self.b, k, l, &q)?;
        if let Some(u) = self.u.as_mut() {
            sub_multiple(ctx, u, k, l, &q)?;
        }
        let t = imul(ctx, &q, &self.d[l + 1])?;
        self.lambda[k][l] = isub(ctx, &self.lambda[k][l], &t)?;
        for i in 0..l {
            let t = imul(ctx, &q, &self.lambda[l][i])?;
            self.lambda[k][i] = isub(ctx, &self.lambda[k][i], &t)?;
        }
        Ok(())
    }

    /// Cohen's SWAPI(k): exchanges `b[k−1]` and `b[k]` and updates `λ` and `d[k]`; `kmax` is the last vector whose
    /// Gram–Schmidt data is known.
    fn swap(&mut self, ctx: &mut Ctx, k: usize, kmax: usize) -> Res<()> {
        ctx.tick(1)?;
        self.b.swap(k, k - 1);
        if let Some(u) = self.u.as_mut() {
            u.swap(k, k - 1);
        }
        for j in 0..k - 1 {
            let t = std::mem::take(&mut self.lambda[k][j]);
            self.lambda[k][j] = std::mem::replace(&mut self.lambda[k - 1][j], t);
        }
        let lam = self.lambda[k][k - 1].clone();
        // B = (d[k−1]·d[k+1] + λ²)/d[k]: the new Gram determinant of the first k vectors.
        let a = imul(ctx, &self.d[k - 1], &self.d[k + 1])?;
        let l2 = imul(ctx, &lam, &lam)?;
        let s = iadd(ctx, &a, &l2)?;
        let big_b = iexact(ctx, &s, &self.d[k])?;
        for i in k + 1..=kmax {
            let t = self.lambda[i][k].clone();
            let x = imul(ctx, &self.d[k + 1], &self.lambda[i][k - 1])?;
            let y = imul(ctx, &lam, &t)?;
            let z = isub(ctx, &x, &y)?;
            self.lambda[i][k] = iexact(ctx, &z, &self.d[k])?;
            let x = imul(ctx, &big_b, &t)?;
            let y = imul(ctx, &lam, &self.lambda[i][k])?;
            let z = iadd(ctx, &x, &y)?;
            self.lambda[i][k - 1] = iexact(ctx, &z, &self.d[k + 1])?;
        }
        self.d[k] = big_b;
        Ok(())
    }

    /// Cohen's incremental Gram–Schmidt for vector `k`: `λ[k][j]` for `j < k`, and `d[k+1]`.
    fn gram_schmidt(&mut self, ctx: &mut Ctx, k: usize) -> Res<()> {
        for j in 0..=k {
            let mut u = dot(ctx, &self.b[k], &self.b[j])?;
            for i in 0..j {
                let x = imul(ctx, &self.d[i + 1], &u)?;
                let y = imul(ctx, &self.lambda[k][i], &self.lambda[j][i])?;
                let z = isub(ctx, &x, &y)?;
                u = iexact(ctx, &z, &self.d[i])?;
            }
            if j < k {
                self.lambda[k][j] = u;
            } else {
                demand(
                    !u.is_zero(),
                    Code::InvalidInput,
                    "LLL needs linearly independent vectors",
                )?;
                self.d[k + 1] = u;
            }
        }
        Ok(())
    }
}

/// Reduces `basis` (linearly independent integer rows) with Lovász's constant δ = `delta.0 / delta.1` in (¼, 1).
/// With `transform`, also returns `U` with `reduced = U · basis`.
pub fn lll_integral(ctx: &mut Ctx, basis: Vec<Vec<BigInt>>, delta: (u64, u64), transform: bool) -> Res<Reduced> {
    let (a, b) = delta;
    demand(4 * a > b && a < b, Code::InvalidInput, "LLL needs 1/4 < δ < 1")?;
    let n = basis.len();
    if n == 0 {
        return Ok(Reduced {
            basis,
            d: vec![BigInt::ONE],
            transform: transform.then(Vec::new),
        });
    }
    let u = transform.then(|| {
        (0..n)
            .map(|i| {
                (0..n)
                    .map(|j| if i == j { BigInt::ONE } else { BigInt::ZERO })
                    .collect()
            })
            .collect()
    });
    let mut s = State {
        b: basis,
        d: vec![BigInt::ZERO; n + 1],
        lambda: vec![vec![BigInt::ZERO; n]; n],
        u,
    };
    s.d[0] = BigInt::ONE;
    let first = s.b[0].clone();
    s.d[1] = dot(ctx, &first, &first)?;
    demand(
        !s.d[1].is_zero(),
        Code::InvalidInput,
        "LLL needs linearly independent vectors",
    )?;
    let (big_a, big_b) = (BigInt::from(a), BigInt::from(b));
    let mut k = 1;
    let mut kmax = 0;
    while k < n {
        ctx.tick(1)?;
        if k > kmax {
            kmax = k;
            s.gram_schmidt(ctx, k)?;
        }
        loop {
            s.reduce(ctx, k, k - 1)?;
            // Lovász fails when b·d[k+1]·d[k−1] < a·d[k]² − b·λ[k][k−1]².
            let left = imul(ctx, &s.d[k + 1], &s.d[k - 1])?;
            let left = imul(ctx, &big_b, &left)?;
            let dk2 = imul(ctx, &s.d[k], &s.d[k])?;
            let right = imul(ctx, &big_a, &dk2)?;
            let l2 = imul(ctx, &s.lambda[k][k - 1], &s.lambda[k][k - 1])?;
            let l2 = imul(ctx, &big_b, &l2)?;
            let right = isub(ctx, &right, &l2)?;
            if left < right {
                s.swap(ctx, k, kmax)?;
                k = (k - 1).max(1);
                continue;
            }
            for l in (0..k - 1).rev() {
                s.reduce(ctx, k, l)?;
            }
            k += 1;
            break;
        }
    }
    Ok(Reduced {
        basis: s.b,
        d: s.d,
        transform: s.u,
    })
}

/// `‖bᵢ*‖²` of a reduced basis as an exact fraction `(d[i+1], d[i])`.
pub fn gs_norm2(reduced: &Reduced, i: usize) -> Res<(BigInt, BigInt)> {
    demand(
        i + 1 < reduced.d.len(),
        Code::InvalidInput,
        "no such Gram–Schmidt vector",
    )?;
    Ok((reduced.d[i + 1].clone(), reduced.d[i].clone()))
}

#[cfg(test)]
#[path = "lll_tests.rs"]
pub(crate) mod tests;
