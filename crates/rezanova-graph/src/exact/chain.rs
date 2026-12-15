// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The subresultant sequence of two polynomials over GF(p), at one point of a grid (X1 specification, X1a).
//!
//! **Conventions.** For `P` of degree `p` and `Q` of degree `q < p`, the signed subresultants follow BPR (Basu,
//! Pollack, Roy, *Algorithms in Real Algebraic Geometry*, Notation 8.29): `sResP_j` is the determinantal polynomial of
//! the rows `x^{q−j−1}P, …, P, Q, …, x^{p−j−1}Q`, and `sRes_j` its coefficient of `x^j`. The usual subresultant
//! `S_j` (rows `x^{q−j−1}P, …, P, x^{p−j−1}Q, …, Q`; Asadi, Brandt and Moreno Maza 2021 §2) differs only by the order of
//! the `p − j` rows of `Q`: `sResP_j = ε_{p−j}·S_j` with `ε_i = (−1)^{i(i−1)/2}`. The resultant is `Res(P, Q) = S_0`.
//!
//! **Methods.** The resultant: the Euclidean algorithm over the field, `Res(A, B) = (−1)^{mn} lc(B)^{m−r} Res(B, A mod B)`,
//! with the common step `deg A = deg B + 1` done in one pass (one reduction per coefficient). The principal
//! coefficients: the same remainders and the fundamental theorem (von zur Gathen and Gerhard; as stated by Asadi,
//! Brandt and Moreno Maza, Prop. 1). The subresultant polynomials: the classical subresultant sequence (Ducos 1996;
//! their Algorithm 1), with each pseudo-remainder taken from the field remainder, `prem(A, −B) = (−lc B)^{δ+1}·(A mod B)`.

use alloc::vec;
use alloc::vec::Vec;

use super::field::PrimeField;
use super::poly::{degree, div_rem, scale, trim};

/// `ε_i = (−1)^{i(i−1)/2}` as a sign: `true` for −1.
#[inline]
pub fn epsilon_negative(i: usize) -> bool {
    (i * i.saturating_sub(1) / 2) % 2 == 1
}

/// `Res(A, B)` by Sylvester's definition, for any degrees; zero when either is the zero polynomial.
pub fn resultant<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> F::Elem {
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    trim(f, &mut x);
    trim(f, &mut y);
    let (Some(mut m), Some(mut n)) = (degree(&x), degree(&y)) else {
        return f.zero();
    };
    let mut negative = false;
    if m < n {
        core::mem::swap(&mut x, &mut y);
        core::mem::swap(&mut m, &mut n);
        negative = (m * n) % 2 == 1;
    }
    let mut res = f.one();
    loop {
        if n == 0 {
            res = f.mul(res, f.pow(y[0], m as u64));
            break;
        }
        let lc = y[n];
        let lc_inv = f
            .inv(lc)
            .expect("a trimmed polynomial has a nonzero leading coefficient");
        if m == n + 1 {
            // A = q1·x·B + q0·B + R: R_i = A_i − (q1·B_{i−1} + q0·B_i), one reduction per coefficient.
            let q1 = f.mul(x[m], lc_inv);
            let q0 = f.mul(f.sub(x[m - 1], f.mul(q1, y[n - 1])), lc_inv);
            let mut prev = f.zero();
            for i in 0..n {
                x[i] = f.sub(x[i], f.mul_add(q1, prev, q0, y[i]));
                prev = y[i];
            }
            x.truncate(n);
        } else {
            for d in (n..=m).rev() {
                let c = f.mul(x[d], lc_inv);
                if !f.is_zero(c) {
                    let k = f.constant(c);
                    for i in 0..n {
                        x[d - n + i] = f.sub(x[d - n + i], f.mul_const(y[i], k));
                    }
                }
            }
            x.truncate(n);
        }
        trim(f, &mut x);
        let Some(r) = degree(&x) else { return f.zero() };
        if (m * n) % 2 == 1 {
            negative = !negative;
        }
        res = f.mul(res, f.pow(lc, (m - r) as u64));
        core::mem::swap(&mut x, &mut y);
        m = n;
        n = r;
    }
    if negative { f.neg(res) } else { res }
}

/// The remainder sequence `r_0 = A, r_1 = B, …, r_l` (the last nonzero one) of the Euclidean algorithm over the field.
fn remainders<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<Vec<F::Elem>> {
    let mut seq = vec![a.to_vec(), b.to_vec()];
    loop {
        let k = seq.len();
        let (_, r) = div_rem(f, &seq[k - 2], &seq[k - 1]).expect("the divisor is not zero");
        if r.is_empty() {
            return seq;
        }
        seq.push(r);
    }
}

/// The principal coefficients `s_j = S_j`'s coefficient of `x^j`, `j = 0 ..= q`, of `P` (degree `p`) and `Q`
/// (degree `q`, `1 ≤ q < p`), in the unsigned convention: `s_q = lc(Q)^{p−q}`; zero where no remainder has degree `j`.
pub fn principal_unsigned<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    let (p, q) = (degree(a).expect("P is not zero"), degree(b).expect("Q is not zero"));
    assert!(q < p, "deg Q < deg P");
    let seq = remainders(f, a, b);
    let degs: Vec<usize> = seq.iter().map(|r| r.len() - 1).collect();
    let lc = |i: usize| seq[i][degs[i]];
    let mut out = vec![f.zero(); q + 1];
    // s_{n_i} = (−1)^{τ_i} Π_{1 ≤ j < i} lc(r_j)^{n_{j−1} − n_{j+1}} · lc(r_i)^{n_{i−1} − n_i},
    // τ_i = Σ_{1 ≤ j < i} (n_{j−1} − n_i)(n_j − n_i).
    let mut prefix = f.one();
    for i in 1..seq.len() {
        let ni = degs[i];
        if i >= 2 {
            prefix = f.mul(prefix, f.pow(lc(i - 1), (degs[i - 2] - degs[i]) as u64));
        }
        let mut tau = 0usize;
        for j in 1..i {
            tau += (degs[j - 1] - ni) * (degs[j] - ni);
        }
        let s = f.mul(prefix, f.pow(lc(i), (degs[i - 1] - ni) as u64));
        out[ni] = if tau % 2 == 1 { f.neg(s) } else { s };
    }
    out
}

/// BPR's signed principal subresultant coefficients `sRes_j`, `j = 0 ..= q`.
pub fn signed_principal_coefficients<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    let p = degree(a).expect("P is not zero");
    let mut s = principal_unsigned(f, a, b);
    for (j, v) in s.iter_mut().enumerate() {
        if epsilon_negative(p - j) {
            *v = f.neg(*v);
        }
    }
    s
}

/// The subresultant polynomials `S_j`, `j = 0 ..= q` (index `j`; the zero polynomial where `S_j = 0`), of `P`
/// (degree `p`) and `Q` (degree `q`, `1 ≤ q < p`), unsigned convention, by the classical subresultant sequence.
pub fn subresultants_unsigned<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<Vec<F::Elem>> {
    let (m, n) = (degree(a).expect("P is not zero"), degree(b).expect("Q is not zero"));
    assert!(n < m, "deg Q < deg P");
    let mut s: Vec<Vec<F::Elem>> = vec![Vec::new(); n + 1];
    let lcb = b[n];
    s[n] = scale(f, b, f.pow(lcb, (m - n - 1) as u64));
    // prem(X, −Y) = (−lc Y)^{deg X − deg Y + 1}·(X mod Y)
    let prem_neg = |x: &[F::Elem], y: &[F::Elem]| -> Vec<F::Elem> {
        let (dx, dy) = (degree(x).expect("x"), degree(y).expect("y"));
        let (_, r) = div_rem(f, x, y).expect("y is not zero");
        scale(f, &r, f.pow(f.neg(y[dy]), (dx - dy + 1) as u64))
    };
    let mut sv = f.pow(lcb, (m - n) as u64);
    let mut big_a = b.to_vec();
    let mut big_b = prem_neg(a, b);
    loop {
        let d = degree(&big_a).expect("A is not zero");
        let Some(e) = degree(&big_b) else { break };
        s[d - 1] = big_b.clone();
        let delta = d - e;
        let c = if delta > 1 {
            // S_e = lc(S_{d−1})^{δ−1}·S_{d−1} / s^{δ−1}  (Lazard)
            let num = f.pow(big_b[e], (delta - 1) as u64);
            let den = f
                .inv(f.pow(sv, (delta - 1) as u64))
                .expect("s is a nonzero principal coefficient");
            let c = scale(f, &big_b, f.mul(num, den));
            s[e] = c.clone();
            c
        } else {
            big_b.clone()
        };
        if e == 0 {
            break;
        }
        // S_{e−1} = prem(A, −B) / (s^δ · lc(A))
        let r = prem_neg(&big_a, &big_b);
        let den = f.inv(f.mul(f.pow(sv, delta as u64), big_a[d])).expect("nonzero");
        big_b = scale(f, &r, den);
        big_a = c;
        sv = big_a[degree(&big_a).expect("C is not zero")];
    }
    s
}

/// BPR's signed subresultant polynomials `sResP_j`, `j = 0 ..= q`.
pub fn signed_subresultants<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<Vec<F::Elem>> {
    let p = degree(a).expect("P is not zero");
    let mut s = subresultants_unsigned(f, a, b);
    for (j, poly) in s.iter_mut().enumerate() {
        if epsilon_negative(p - j) {
            for c in poly.iter_mut() {
                *c = f.neg(*c);
            }
        }
    }
    s
}
