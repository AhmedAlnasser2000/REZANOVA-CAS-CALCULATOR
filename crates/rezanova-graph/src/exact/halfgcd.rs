// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The half-gcd over GF(p) (X1 specification, X1b; the user's decision of 2026-12-15): all quotients of the Euclidean
//! algorithm in `O(M(n) log n)` operations, and from them the resultant — the same value as the classical code of X1a
//! ([`super::chain::resultant`]); [`super::route`] uses it above the measured crossover. (The gcd goes by the
//! interpolant bases, [`super::intbasis`], which the X1b measurement found faster.)
//!
//! **The algorithm** is von zur Gathen and Gerhard's Algorithm 11.6 (MCA 3rd ed., §11.1): the first quotients depend
//! only on the top coefficients (Lemmas 11.1, 11.3), so the recursion runs on truncations `f↾k` (the `k + 1` top
//! coefficients), splits the quotient degrees in halves, and returns `h = η(k)`, the quotients `q_1 … q_h` and
//! `R_h = Q_h⋯Q_1`. Products go through [`super::fastpoly::Fourier`]; van der Hoeven's 2022 constant-factor
//! refinements (middle products, transform caching) are applied where the X1b measurement shows the time.
//!
//! **The resultant from the quotients:** `n_i = n_{i−1} − deg q_i`, `lc(r_i) = lc(r_{i−1})/lc(q_i)`, and
//! `Res(r_{i−1}, r_i) = (−1)^{n_{i−1} n_i}·lc(r_i)^{n_{i−1} − n_{i+1}}·Res(r_i, r_{i+1})`, ending with `lc(r_ℓ)^{n_{ℓ−1}}`
//! when the last remainder is constant (zero otherwise).

use alloc::vec;
use alloc::vec::Vec;

use super::fastpoly::Fourier;
use super::field::PrimeField;
use super::poly::{self, degree, div_rem, trim};

/// A 2 × 2 matrix of polynomials, row by row.
type Mat<E> = [[Vec<E>; 2]; 2];

/// `(h, q_1 … q_h, R_h)`.
type Step<E> = (usize, Vec<Vec<E>>, Mat<E>);

/// All quotients and the matrix `R_ℓ`.
pub type Quotients<E> = (Vec<Vec<E>>, [[Vec<E>; 2]; 2]);

fn identity<F: PrimeField>(f: &F) -> Mat<F::Elem> {
    [[vec![f.one()], Vec::new()], [Vec::new(), vec![f.one()]]]
}

/// `f↾k`, up to a common power of `x`: the `k + 1` top coefficients of `f` when `k < deg f`, else `f` itself (MCA's
/// `f↾k` is then `f·x^{k−deg f}`; the algorithm only uses degree differences and truncations, which a power of `x` shared
/// by both inputs leaves unchanged — `(f·x^i)↾k = f↾k` — so the padding would only double the products); zero for
/// `k < 0` or `f = 0`.
fn top<E: Copy>(f: &[E], k: isize) -> Vec<E> {
    let Some(n) = degree(f) else { return Vec::new() };
    if k < 0 {
        return Vec::new();
    }
    let k = k as usize;
    if k >= n { f.to_vec() } else { f[n - k..].to_vec() }
}

/// `S·T`.
fn product<F: PrimeField>(c: &mut Fourier<F>, s: &Mat<F::Elem>, t: &Mat<F::Elem>) -> Mat<F::Elem> {
    c.mat_mul(s, t)
}

/// `Q·R` for `Q = [[0, 1], [1, −q]]`.
fn step<F: PrimeField>(c: &mut Fourier<F>, q: &[F::Elem], r: &Mat<F::Elem>) -> Mat<F::Elem> {
    let f = c.field;
    let r10 = poly::sub(&f, &r[0][0], &c.mul(q, &r[1][0]));
    let r11 = poly::sub(&f, &r[0][1], &c.mul(q, &r[1][1]));
    [[r[1][0].clone(), r[1][1].clone()], [r10, r11]]
}

/// Below this `k` the quotients come from classical Euclid steps on the (truncated) inputs: by MCA's Lemma 11.3 they are
/// the first `η(k)` quotients, as the recursion would give (the X1b measurement in Chrome 158: 32 to 256 tried; 48 and
/// 64 the fastest).
pub const CLASSICAL_BELOW: usize = 64;

/// Algorithm 11.6's result by classical division steps: the quotients while their degrees sum to at most `k`.
fn classical<F: PrimeField>(c: &mut Fourier<F>, r0: &[F::Elem], r1: &[F::Elem], k: usize) -> Step<F::Elem> {
    let f = c.field;
    let (mut x, mut y) = (r0.to_vec(), r1.to_vec());
    let mut r = identity(&f);
    let mut quotients = Vec::new();
    let mut used = 0;
    while let (Some(nx), Some(ny)) = (degree(&x), degree(&y)) {
        if used + (nx - ny) > k {
            break;
        }
        let (q, rem) = div_rem(&f, &x, &y).expect("y is not zero");
        used += nx - ny;
        r = step(c, &q, &r);
        quotients.push(q);
        x = y;
        y = rem;
    }
    (quotients.len(), quotients, r)
}

/// Algorithm 11.6: `(h, quotients, R_h)` for `deg r0 ≥ deg r1` (trimmed, `r0 ≠ 0`) and `0 ≤ k ≤ deg r0`. Recursion
/// depth is `log₂ k`.
fn half_gcd<F: PrimeField>(c: &mut Fourier<F>, r0: &[F::Elem], r1: &[F::Elem], k: usize) -> Step<F::Elem> {
    let f = c.field;
    if k < CLASSICAL_BELOW {
        return classical(c, r0, r1, k);
    }
    let n0 = degree(r0).expect("r0 is not zero");
    let Some(n1) = degree(r1) else {
        return (0, Vec::new(), identity(&f));
    };
    let gap = n0 - n1;
    if k < gap {
        return (0, Vec::new(), identity(&f));
    }
    if k == 0 {
        // gap = 0: one constant quotient
        let q = f.mul(r0[n0], f.inv(r1[n1]).expect("lc ≠ 0"));
        return (
            1,
            vec![vec![q]],
            [[Vec::new(), vec![f.one()]], [vec![f.one()], vec![f.neg(q)]]],
        );
    }
    let d = k.div_ceil(2);
    let (h1, mut quotients, r) = half_gcd(
        c,
        &top(r0, 2 * d as isize - 2),
        &top(r1, 2 * d as isize - 2 - gap as isize),
        d - 1,
    );
    let j = h1 + 1;
    let delta = degree(&r[1][1]).expect("R is unimodular");
    // Only the window from U + δ − 2k (what the rest of the step and the second call read) up to U − δ (above it the
    // sums vanish) is computed: a middle product. Both results are then shifted down by the same amount, which the
    // algorithm does not see (it reads degree differences and top coefficients only).
    let (u, v) = (top(r0, 2 * k as isize), top(r1, 2 * k as isize - gap as isize));
    let big_u = degree(&u).expect("u is not zero");
    let lo = (big_u + delta).saturating_sub(2 * k);
    let [rj1, rj] = c.mat_apply_window(&r, &u, &v, lo, big_u - delta);
    let (Some(nj1), nj) = (degree(&rj1), degree(&rj)) else {
        unreachable!("r̃_{{j−1}} is not zero")
    };
    if nj.is_none_or(|nj| k < delta + nj1 - nj) {
        return (j - 1, quotients, r);
    }
    let nj = nj.expect("checked");
    let (q, rj2) = div_rem(&f, &rj1, &rj).expect("r̃_j is not zero");
    let d_star = k - delta - (nj1 - nj);
    let second = match degree(&rj2) {
        None => (0, Vec::new(), identity(&f)),
        Some(nj2) => {
            let lo = 2 * d_star as isize - (nj - nj2) as isize;
            half_gcd(c, &top(&rj, 2 * d_star as isize), &top(&rj2, lo), d_star)
        }
    };
    let (h2, q2, s) = second;
    let qr = step(c, &q, &r);
    quotients.push(q);
    quotients.extend(q2);
    (h2 + j, quotients, product(c, &s, &qr))
}

/// All quotients of the Euclidean algorithm for `deg a ≥ deg b` (trimmed, `a ≠ 0`), and the matrix `R_ℓ`.
pub fn quotients<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem], b: &[F::Elem]) -> Quotients<F::Elem> {
    let n = degree(a).expect("a is not zero");
    let (_, q, r) = half_gcd(c, a, b, n);
    (q, r)
}

/// `Res(A, B)` (any degrees; zero when either is zero), by the half-gcd.
pub fn resultant<F: PrimeField>(c: &mut Fourier<F>, a: &[F::Elem], b: &[F::Elem]) -> F::Elem {
    let f = c.field;
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    trim(&f, &mut x);
    trim(&f, &mut y);
    let (Some(m), Some(n)) = (degree(&x), degree(&y)) else {
        return f.zero();
    };
    let mut negative = false;
    if m < n {
        core::mem::swap(&mut x, &mut y);
        negative = (m * n) % 2 == 1;
    }
    let (qs, _) = quotients(c, &x, &y);
    // degrees and leading coefficients of r_0, r_1, …, r_ℓ
    let mut degs = vec![degree(&x).expect("x"), degree(&y).expect("y")];
    let mut lcs = vec![*x.last().expect("x"), *y.last().expect("y")];
    for q in qs.iter().skip(1) {
        let i = degs.len() - 1;
        degs.push(degs[i] - (q.len() - 1));
        lcs.push(f.mul(
            lcs[i],
            f.inv(*q.last().expect("a quotient is not zero")).expect("lc ≠ 0"),
        ));
    }
    // the last remainder is r_ℓ with ℓ = number of quotients (r_{ℓ+1} = 0)
    let l = qs.len();
    assert_eq!(degs.len(), l + 1, "one remainder per quotient");
    if degs[l] > 0 {
        return f.zero();
    }
    let mut res = f.pow(lcs[l], degs[l - 1] as u64);
    for i in 1..l {
        res = f.mul(res, f.pow(lcs[i], (degs[i - 1] - degs[i + 1]) as u64));
        if (degs[i - 1] * degs[i]) % 2 == 1 {
            negative = !negative;
        }
    }
    if (degs[l - 1] * degs[l]) % 2 == 1 {
        negative = !negative;
    }
    if negative { f.neg(res) } else { res }
}
