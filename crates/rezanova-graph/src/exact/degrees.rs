// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Proven ranges in `x` of the minors of subresultant matrices in two variables (X1 specification, X1c): before any
//! transform is sized, each wanted value `V(x)` gets `low ≤ v_x(V)` and `deg_x V ≤ high`, so `high − low + 1` points
//! suffice (the values divided by `x₀^{low}` first; the coset never holds 0).
//!
//! **The assignment bound.** A minor is `Σ_σ ±Π_i a_{i,σ(i)}`, so `deg_x V ≤ max_σ Σ_i deg_x a_{i,σ(i)}` and
//! `v_x(V) ≥ min_σ Σ_i v_x(a_{i,σ(i)})` over the permutations through nonzero entries only: a maximum-weight and a
//! minimum-weight perfect matching, found by the Hungarian method (Kuhn–Munkres with potentials, `O(r³)` integer steps).
//! No such permutation means the minor is identically zero. It uses the entries' actual degrees, so it is never above the
//! closed forms below, and it is strictly lower on sparse and defective curves (the round-4 review, checked in the notes).
//!
//! **Closed forms**, for matrices larger than [`ASSIGNMENT_UP_TO`] (where the cubic cost would show): with `p`, `q` the
//! total degrees of `P`, `Q`, the coefficient of `y^k` in `P` has `x`-degree at most `p − k`, so entry `(row y^s·P,
//! column y^e)` has degree at most `(p + s) − e`; summing over rows and columns bounds every permutation. For the
//! principal coefficient this is `(p − j)(q − j) − (p − m)(q − n)` (`m`, `n` the `y`-degrees; derived in the X1c notes and
//! checked on 544 cases); with it, BPR's Prop. 8.45 (= Asadi's Thm 8): `d·(m + n − 2j)`, `d` the larger `x`-degree.

use alloc::vec;
use alloc::vec::Vec;

use super::zpoly::{self, ZPoly};

/// Matrices of up to this many rows get the assignment bound; larger ones the closed forms.
pub const ASSIGNMENT_UP_TO: usize = 160;

/// `x^low` divides the value and its degree is at most `high`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Range {
    /// A lower bound of the `x`-adic valuation.
    pub low: usize,
    /// An upper bound of the degree in `x`.
    pub high: usize,
}

impl Range {
    /// The number of points that determine the value: `high − low + 1`.
    pub fn points(&self) -> usize {
        self.high - self.low + 1
    }
}

/// The minimum cost of a perfect matching of the square matrix `cost` (`None` entries are forbidden), or `None` when every
/// perfect matching meets a forbidden entry.
pub fn assignment(cost: &[Vec<Option<i64>>]) -> Option<i64> {
    let n = cost.len();
    if n == 0 {
        return Some(0);
    }
    let finite = cost
        .iter()
        .flatten()
        .flatten()
        .map(|c| c.unsigned_abs())
        .max()
        .unwrap_or(0) as i64;
    // a forbidden entry costs more than any two matchings of allowed ones can differ: the optimum uses one only when
    // every perfect matching does
    let big = (finite + 1) * (2 * n as i64 + 1);
    let at = |i: usize, j: usize| cost[i - 1][j - 1].unwrap_or(big);
    let inf = i64::MAX / 4;
    let (mut u, mut v) = (vec![0i64; n + 1], vec![0i64; n + 1]);
    let (mut row_of, mut way) = (vec![0usize; n + 1], vec![0usize; n + 1]);
    for i in 1..=n {
        row_of[0] = i;
        let mut j0 = 0usize;
        let mut minv = vec![inf; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let i0 = row_of[j0];
            let (mut delta, mut j1) = (inf, 0usize);
            for j in 1..=n {
                if !used[j] {
                    let cur = at(i0, j) - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[row_of[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }
            j0 = j1;
            if row_of[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            row_of[j0] = row_of[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut total = 0i64;
    for j in 1..=n {
        let c = cost[row_of[j] - 1][j - 1]?;
        total += c;
    }
    Some(total)
}

/// The entry of row `y^s·A` in the column of `y^e`: the coefficient of `y^{e−s}` in `A`, `None` when it is zero.
fn entry(a: &[ZPoly], s: usize, e: usize) -> Option<&ZPoly> {
    e.checked_sub(s).and_then(|k| a.get(k)).filter(|c| !c.is_empty())
}

/// The `x`-range of the minor with rows `y^s·P` (`s < rows_p`) and `y^s·Q` (`s < rows_q`) and the columns of the powers
/// `cols` of `y`; `None` when it is identically zero. `P`, `Q` trimmed and nonzero.
pub fn minor_range(p: &[ZPoly], q: &[ZPoly], rows_p: usize, rows_q: usize, cols: &[usize]) -> Option<Range> {
    let r = rows_p + rows_q;
    assert_eq!(r, cols.len(), "a square matrix");
    if r == 0 {
        return Some(Range { low: 0, high: 0 });
    }
    let rows: Vec<(&[ZPoly], usize)> = (0..rows_p).map(|s| (p, s)).chain((0..rows_q).map(|s| (q, s))).collect();
    if r <= ASSIGNMENT_UP_TO {
        let degree: Vec<Vec<Option<i64>>> = rows
            .iter()
            .map(|&(a, s)| {
                cols.iter()
                    .map(|&e| entry(a, s, e).map(|c| -((c.len() - 1) as i64)))
                    .collect()
            })
            .collect();
        let valuation: Vec<Vec<Option<i64>>> = rows
            .iter()
            .map(|&(a, s)| {
                cols.iter()
                    .map(|&e| entry(a, s, e).map(|c| c.iter().position(|x| !x.is_zero()).expect("nonzero") as i64))
                    .collect()
            })
            .collect();
        let high = -assignment(&degree)?;
        let low = assignment(&valuation).expect("the same entries are allowed");
        return Some(Range {
            low: low as usize,
            high: high as usize,
        });
    }
    closed_range(p, q, rows_p, rows_q, cols)
}

/// The closed forms of [`minor_range`] (taken for matrices above [`ASSIGNMENT_UP_TO`] rows): entry `(y^s·A, y^e)` has
/// degree at most `tot(A) + s − e`, summed over the rows and columns, and BPR's Prop. 8.45; the low bound `0`. `None`
/// when the sum is negative (every term has a zero entry).
pub fn closed_range(p: &[ZPoly], q: &[ZPoly], rows_p: usize, rows_q: usize, cols: &[usize]) -> Option<Range> {
    let r = rows_p + rows_q;
    let tot = |a: &[ZPoly]| -> i64 {
        a.iter()
            .enumerate()
            .filter_map(|(k, c)| zpoly::degree(c).map(|i| (i + k) as i64))
            .max()
            .expect("nonzero")
    };
    let tri = |k: usize| (k * k.saturating_sub(1) / 2) as i64;
    let weighted = rows_p as i64 * tot(p) + tri(rows_p) + rows_q as i64 * tot(q) + tri(rows_q)
        - cols.iter().map(|&e| e as i64).sum::<i64>();
    if weighted < 0 {
        return None;
    }
    let d = p
        .iter()
        .chain(q)
        .filter_map(|c| zpoly::degree(c))
        .max()
        .expect("nonzero") as i64;
    Some(Range {
        low: 0,
        high: weighted.min(d * r as i64) as usize,
    })
}

/// The columns of the coefficient of `y^power` in the `j`-th subresultant of `P`, `Q` (`y`-degrees `m`, `n`): the powers
/// `m + n − j − 1` down to `j + 1`, then `power` (`power ≤ j`).
pub fn subresultant_columns(m: usize, n: usize, j: usize, power: usize) -> Vec<usize> {
    let mut cols: Vec<usize> = (j + 1..m + n - j).rev().collect();
    cols.push(power);
    cols
}

/// The `x`-range of the coefficient of `y^power` in the `j`-th subresultant of `P` and `Q` (`j ≤ min(m, n)`, the
/// rows `y^s·P`, `s < n − j`, and `y^s·Q`, `s < m − j`; the order of rows changes only a sign); `None` when identically
/// zero. For `j = power = 0` this is the resultant.
pub fn subresultant_range(p: &[ZPoly], q: &[ZPoly], j: usize, power: usize) -> Option<Range> {
    let (m, n) = (p.len() - 1, q.len() - 1);
    assert!(j <= m.min(n) && power <= j, "j ≤ min(m, n), power ≤ j");
    if m + n - 2 * j == 0 {
        return Some(Range { low: 0, high: 0 });
    }
    minor_range(p, q, n - j, m - j, &subresultant_columns(m, n, j, power))
}
