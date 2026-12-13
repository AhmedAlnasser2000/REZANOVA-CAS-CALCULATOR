// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: the certified cut of van Hoeij's recombination (`docs/architecture/equation/w2-spec.md` §3.2, decision 5).
//!
//! **The theorem.** Let `b₀, …, b_{d−1}` be a lattice basis with Gram–Schmidt vectors `bᵢ*`. If `‖b_{d−1}*‖² > B²`,
//! every lattice vector `v` with `‖v‖² ≤ B²` lies in the span of `b₀, …, b_{d−2}`. Writing `v = Σ cᵢbᵢ`, the
//! `b_{d−1}*` component of `v` is `c_{d−1}·b_{d−1}*`, so `‖v‖² ≥ c_{d−1}²·‖b_{d−1}*‖²`, and `c_{d−1}` must be 0.
//! The Gram–Schmidt vectors of the first vectors do not depend on the last, so the cut repeats from the end.
//!
//! **Certification.** A vector is cut only when `‖bᵢ*‖² > B²` is proven:
//! - after the exact integral LLL, from its Gram determinants (`‖bᵢ*‖² = d[i+1]/d[i]`), exactly;
//! - after L², by Gram–Schmidt in outward-rounded intervals from the exact Gram matrix (`bigfloat.rs`). When an
//!   interval does not decide, the exact leading minors of the Gram matrix decide (fraction-free elimination; the
//!   matrix is positive definite, so no pivoting is needed).
//!
//! Every operation charges the context.

use std::cmp::Ordering;

use rezanova_bigint::{BigInt, Round};

use crate::core::algebra::bigfloat::{Ball, ball_div, ball_mul, ball_sub, cmp, from_ratio};
use crate::core::algebra::integer::{iadd, iexact, imul, isub};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A squared bound `num/den`, `den > 0`.
#[derive(Clone, Debug)]
pub struct Bound {
    /// The numerator.
    pub num: BigInt,
    /// The denominator.
    pub den: BigInt,
}

/// How many leading vectors stay, given the exact Gram determinants `d` (`d[0] = 1`, `d.len() = n + 1`): trailing
/// vectors are cut while `d[i+1]/d[i] > B²`.
pub fn cut_exact(ctx: &mut Ctx, d: &[BigInt], bound: &Bound) -> Res<usize> {
    demand(
        !d.is_empty() && bound.den.signum() > 0,
        Code::InvalidInput,
        "a cut needs determinants and a bound",
    )?;
    let mut keep = d.len() - 1;
    while keep > 0 {
        ctx.tick(1)?;
        // d[keep]/d[keep−1] > num/den ⟺ d[keep]·den > num·d[keep−1] (determinants are positive).
        let left = imul(ctx, &d[keep], &bound.den)?;
        let right = imul(ctx, &bound.num, &d[keep - 1])?;
        if left <= right {
            break;
        }
        keep -= 1;
    }
    Ok(keep)
}

fn dot(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<BigInt> {
    let mut s = BigInt::ZERO;
    for (x, y) in a.iter().zip(b) {
        let p = imul(ctx, x, y)?;
        s = iadd(ctx, &s, &p)?;
    }
    Ok(s)
}

/// The exact Gram matrix of `basis`.
pub fn gram(ctx: &mut Ctx, basis: &[Vec<BigInt>]) -> Res<Vec<Vec<BigInt>>> {
    let n = basis.len();
    let mut g = vec![vec![BigInt::ZERO; n]; n];
    for i in 0..n {
        for j in 0..=i {
            let v = dot(ctx, &basis[i], &basis[j])?;
            g[i][j] = v.clone();
            g[j][i] = v;
        }
    }
    Ok(g)
}

/// The leading principal minors `D₀ = 1, D₁, …, D_n` of a positive definite integer matrix, by fraction-free
/// elimination: the k-th pivot is the k-th leading minor.
pub fn leading_minors(ctx: &mut Ctx, g: &[Vec<BigInt>]) -> Res<Vec<BigInt>> {
    let n = g.len();
    let mut a = g.to_vec();
    let mut minors = vec![BigInt::ONE];
    let mut prev = BigInt::ONE;
    for k in 0..n {
        demand(
            a[k][k].signum() > 0,
            Code::InvalidInput,
            "the Gram matrix is not positive definite",
        )?;
        for i in k + 1..n {
            for j in k + 1..n {
                let x = imul(ctx, &a[i][j], &a[k][k])?;
                let y = imul(ctx, &a[i][k], &a[k][j])?;
                let z = isub(ctx, &x, &y)?;
                a[i][j] = iexact(ctx, &z, &prev)?;
            }
        }
        prev = a[k][k].clone();
        minors.push(prev.clone());
    }
    Ok(minors)
}

/// Lower and upper bounds of `‖bᵢ*‖²` for every `i`, by Gram–Schmidt in intervals at `prec` bits; `None` for an
/// index whose interval computation divided by an interval containing zero (and every later one).
fn interval_norms(ctx: &mut Ctx, g: &[Vec<BigInt>], prec: u64) -> Res<Vec<Option<Ball>>> {
    let n = g.len();
    let mut r: Vec<Vec<Ball>> = vec![Vec::with_capacity(n); n];
    let mut mu: Vec<Vec<Ball>> = vec![Vec::with_capacity(n); n];
    let mut out = Vec::with_capacity(n);
    let mut broken = false;
    for i in 0..n {
        if broken {
            out.push(None);
            continue;
        }
        for j in 0..=i {
            let mut v = Ball::int(&g[i][j]);
            for k in 0..j {
                let t = ball_mul(ctx, &mu[j][k], &r[i][k], prec)?;
                v = ball_sub(ctx, &v, &t, prec)?;
            }
            if j < i {
                let Some(m) = ball_div(ctx, &v, &r[j][j], prec)? else {
                    broken = true;
                    break;
                };
                mu[i].push(m);
                r[i].push(v);
            } else {
                r[i].push(v.clone());
                out.push(Some(v));
            }
        }
        if broken {
            out.push(None);
        }
    }
    out.truncate(n);
    Ok(out)
}

/// How many leading vectors of `basis` stay: trailing vectors are cut while `‖bᵢ*‖² > B²` is proven, by intervals
/// first and the exact leading minors when an interval does not decide.
pub fn cut_certified(ctx: &mut Ctx, basis: &[Vec<BigInt>], bound: &Bound, prec: u64) -> Res<usize> {
    demand(
        bound.den.signum() > 0,
        Code::InvalidInput,
        "a cut needs a positive denominator",
    )?;
    let n = basis.len();
    if n == 0 {
        return Ok(0);
    }
    let g = gram(ctx, basis)?;
    let norms = interval_norms(ctx, &g, prec)?;
    let upper = from_ratio(ctx, &bound.num, &bound.den, prec, Round::Up)?;
    let lower = from_ratio(ctx, &bound.num, &bound.den, prec, Round::Down)?;
    let mut exact: Option<Vec<BigInt>> = None;
    let mut keep = n;
    while keep > 0 {
        ctx.tick(1)?;
        let i = keep - 1;
        let decided = match &norms[i] {
            // Proven above: its lower end exceeds an upper bound of B².
            Some(ball) if cmp(ctx, &ball.lo, &upper)? == Ordering::Greater => Some(true),
            // Proven not above: its upper end is at most a lower bound of B².
            Some(ball) if cmp(ctx, &ball.hi, &lower)? != Ordering::Greater => Some(false),
            _ => None,
        };
        let above = match decided {
            Some(v) => v,
            None => {
                if exact.is_none() {
                    exact = Some(leading_minors(ctx, &g)?);
                }
                let d = exact.as_ref().expect("computed above");
                let left = imul(ctx, &d[i + 1], &bound.den)?;
                let right = imul(ctx, &bound.num, &d[i])?;
                left > right
            }
        };
        if !above {
            break;
        }
        keep -= 1;
    }
    Ok(keep)
}

#[cfg(test)]
#[path = "lattice_cut_tests.rs"]
mod tests;
