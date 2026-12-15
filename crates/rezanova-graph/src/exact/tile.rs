// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Lockstep tiles (X1 specification, X1a): `t` grid points advance through their Euclidean remainder sequences
//! together, with one batch inversion per step (Montgomery's trick) instead of one inversion per point and step —
//! the inversion is the main cost of a per-point chain (measured: 4× faster per point at degree 30). The points of a
//! tile must share their degree sequence; most do, also when it is defective (a structural gap such as `y^d + c(x)`).
//! A tile whose points do not agree returns `false`, and the caller finishes its points one by one with
//! [`super::chain`], which gives the same values.
//!
//! **Layout.** Row `c` of a tile (the coefficient of `x^c` at every point) is `[c·t, c·t + t)`; lane `l` is point `l`.
//!
//! **Output.** The unsigned principal coefficients `s_j`, `j = 0 ..= n` (see [`super::chain`]) at every point, row `j`
//! of `out`; the resultant is `s_0`. They come from the fundamental theorem with the tile's common degrees: for the
//! generic sequence (`n_i = m − i`) every `τ_i` is even and `s_{m−1−k} = lc(r_1)²⋯lc(r_k)²·lc(r_{k+1})`.

use alloc::vec;
use alloc::vec::Vec;

use super::field::{PrimeField, batch_inverse};

/// The tile width the benchmark chose: 64 points.
pub const TILE: usize = 64;

/// The principal coefficients of `t` pairs `(A, B)` with `deg A = m > deg B = n ≥ 1` at every point. `false` when a
/// leading coefficient vanishes at a point or the points do not share their degree sequence; `out` is then
/// unspecified and the caller takes the points one by one.
pub fn principal_tile<F: PrimeField>(
    f: &F,
    t: usize,
    m: usize,
    n: usize,
    a: &[F::Elem],
    b: &[F::Elem],
    out: &mut [F::Elem],
) -> bool {
    assert!(n >= 1 && n < m && a.len() == (m + 1) * t && b.len() == (n + 1) * t && out.len() == (n + 1) * t);
    // A point where lc(A) vanishes has a lower degree there: it leaves the tile.
    if a[m * t..].iter().any(|&c| f.is_zero(c)) {
        return false;
    }
    // The fast kernel takes the generic pattern only; any other tile, the portable code takes whole (same bits).
    if n + 1 == m && f.tile_fast(t, m, a, b, out) == Some(true) {
        return true;
    }
    general(f, t, m, n, a, b, out)
}

fn general<F: PrimeField>(
    f: &F,
    t: usize,
    m: usize,
    n: usize,
    a: &[F::Elem],
    b: &[F::Elem],
    out: &mut [F::Elem],
) -> bool {
    for v in out.iter_mut() {
        *v = f.zero();
    }
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    let (mut dx, mut dy) = (m, n);
    let mut degs: Vec<usize> = vec![m, n];
    let mut lc = vec![f.zero(); t];
    let mut inv = vec![f.zero(); t];
    // prefix_l = Π_{1 ≤ j < i} lc(r_j)^{n_{j−1} − n_{j+1}}; previous_l = lc(r_{i−1})
    let mut prefix = vec![f.one(); t];
    let mut previous = vec![f.zero(); t];
    for i in 1.. {
        // y is r_i (degree dy = n_i), x is r_{i−1}.
        lc.copy_from_slice(&y[dy * t..dy * t + t]);
        if lc.iter().any(|&c| f.is_zero(c)) {
            return false;
        }
        if i >= 2 {
            let e = (degs[i - 2] - degs[i]) as u64;
            for l in 0..t {
                prefix[l] = f.mul(prefix[l], f.pow(previous[l], e));
            }
        }
        let tau: usize = (1..i).map(|j| (degs[j - 1] - dy) * (degs[j] - dy)).sum();
        let e = (degs[i - 1] - dy) as u64;
        for l in 0..t {
            let s = f.mul(prefix[l], f.pow(lc[l], e));
            out[dy * t + l] = if tau % 2 == 1 { f.neg(s) } else { s };
        }
        previous.copy_from_slice(&lc);
        if dy == 0 {
            return true;
        }
        batch_inverse(f, &lc, &mut inv).expect("every leading coefficient of the step is nonzero");
        // x ← x mod y in every lane
        if dx == dy + 1 {
            for l in 0..t {
                let q1 = f.mul(x[dx * t + l], inv[l]);
                let q0 = f.mul(f.sub(x[(dx - 1) * t + l], f.mul(q1, y[(dy - 1) * t + l])), inv[l]);
                let mut prev = f.zero();
                for c in 0..dy {
                    let yc = y[c * t + l];
                    x[c * t + l] = f.sub(x[c * t + l], f.mul_add(q1, prev, q0, yc));
                    prev = yc;
                }
            }
        } else {
            for d in (dy..=dx).rev() {
                for l in 0..t {
                    let c = f.mul(x[d * t + l], inv[l]);
                    if f.is_zero(c) {
                        continue;
                    }
                    let k = f.constant(c);
                    for cc in 0..dy {
                        let at = (d - dy + cc) * t + l;
                        x[at] = f.sub(x[at], f.mul_const(y[cc * t + l], k));
                    }
                }
            }
        }
        x.truncate(dy * t);
        // the remainder's common degree
        let mut r = dy;
        while r > 0 && (0..t).all(|l| f.is_zero(x[(r - 1) * t + l])) {
            r -= 1;
        }
        if r == 0 {
            return true; // every point has a common factor: the rest of the s_j are zero
        }
        // A point whose remainder is of lower degree has a zero in this row: the next step's check declines it.
        let r = r - 1;
        x.truncate((r + 1) * t);
        core::mem::swap(&mut x, &mut y);
        dx = dy;
        dy = r;
        degs.push(r);
    }
    unreachable!("the loop returns")
}
