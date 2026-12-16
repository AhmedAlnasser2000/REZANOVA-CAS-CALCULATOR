// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Fast products over a Fourier prime (X1 specification, X1b): the context of one prime — its field, a root of unity of
//! order `2^k` and the twiddles of every length used so far — and products by the number-theoretic transform of X1a
//! above a size threshold, schoolbook below it. The fast gcd and resultant ([`super::halfgcd`], [`super::intbasis`]) are
//! written against it.

use alloc::vec;
use alloc::vec::Vec;

use super::field::PrimeField;
use super::ntt::{Twiddles, forward, inverse};
use super::poly;
use super::primes::Prime;

/// Products whose output has fewer coefficients than this are schoolbook (the X1b measurement in Chrome 158: 24 to 128
/// tried; 96 and 128 the fastest, Yun's quotients gaining most).
pub const SCHOOLBOOK_BELOW: usize = 96;

/// One Fourier prime's field, its roots of unity and the twiddles used so far.
#[derive(Clone, Debug)]
pub struct Fourier<F: PrimeField> {
    /// The field.
    pub field: F,
    /// The prime.
    pub prime: Prime,
    /// `tw[i]`: the twiddles of length `2^i`, once used.
    tw: Vec<Option<Twiddles<F>>>,
}

impl<F: PrimeField> Fourier<F> {
    /// The context of `prime` (its 2-adicity bounds the transform lengths).
    pub fn new(field: F, prime: Prime) -> Fourier<F> {
        Fourier {
            field,
            prime,
            tw: vec![None; prime.two_adicity as usize + 1],
        }
    }

    /// The largest transform length, `2^{two_adicity}`.
    pub fn capacity(&self) -> usize {
        1usize << self.prime.two_adicity
    }

    /// A root of unity of order exactly `2^log` (`log ≤ two_adicity`).
    pub fn root(&self, log: u32) -> F::Elem {
        let f = &self.field;
        f.pow(f.elem(self.prime.g), (self.prime.p - 1) >> log)
    }

    /// The twiddles of length `2^log`.
    pub fn twiddles(&mut self, log: u32) -> &Twiddles<F> {
        let l = log as usize;
        if self.tw[l].is_none() {
            let root = self.root(log);
            self.tw[l] = Some(Twiddles::new(&self.field, 1 << log, root));
        }
        self.tw[l].as_ref().expect("just made")
    }

    /// `a·b` (trimmed inputs and output).
    pub fn mul(&mut self, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
        if a.is_empty() || b.is_empty() {
            return Vec::new();
        }
        let n = a.len() + b.len() - 1;
        if n < SCHOOLBOOK_BELOW || a.len().min(b.len()) < 8 {
            return poly::mul(&self.field, a, b);
        }
        let len = n.next_power_of_two();
        if len > self.capacity() {
            return poly::mul(&self.field, a, b); // a prime of small 2-adicity (tests with small primes)
        }
        let log = len.trailing_zeros();
        let f = self.field;
        let mut x = a.to_vec();
        x.resize(len, f.zero());
        let mut y = b.to_vec();
        y.resize(len, f.zero());
        let tw = self.twiddles(log);
        forward(&f, &mut x, tw);
        forward(&f, &mut y, tw);
        for (u, v) in x.iter_mut().zip(&y) {
            *u = f.mul(*u, *v);
        }
        inverse(&f, &mut x, tw);
        x.truncate(n);
        poly::trim(&f, &mut x);
        x
    }
}

/// A 2 × 2 matrix of polynomials, row by row.
pub type Mat2<E> = [[Vec<E>; 2]; 2];

impl<F: PrimeField> Fourier<F> {
    /// The transform of `p` (zero-padded) at length `2^log`.
    fn spectrum(&mut self, p: &[F::Elem], log: u32) -> Vec<F::Elem> {
        let f = self.field;
        let mut v = p.to_vec();
        v.resize(1 << log, f.zero());
        let tw = self.twiddles(log);
        forward(&f, &mut v, tw);
        v
    }

    /// The polynomial (`n` coefficients, trimmed) of a spectrum at length `2^log`.
    fn back(&mut self, mut v: Vec<F::Elem>, log: u32, n: usize) -> Vec<F::Elem> {
        let f = self.field;
        let tw = self.twiddles(log);
        inverse(&f, &mut v, tw);
        v.truncate(n);
        poly::trim(&f, &mut v);
        v
    }

    /// The transform length for outputs of `n` coefficients, or `None` when schoolbook products are the better choice
    /// or the prime's 2-adicity is too small.
    fn length_for(&self, n: usize) -> Option<u32> {
        if n < SCHOOLBOOK_BELOW {
            return None;
        }
        let len = n.next_power_of_two();
        (len <= self.capacity()).then(|| len.trailing_zeros())
    }

    /// `S·T` with every entry transformed once and the products summed in the transform domain (12 transforms instead
    /// of 24; van der Hoeven 2022, §2's 2 × 2 products with μ = 4).
    pub fn mat_mul(&mut self, s: &Mat2<F::Elem>, t: &Mat2<F::Elem>) -> Mat2<F::Elem> {
        let f = self.field;
        let mut n = 0;
        for row in s {
            for (sk, tk) in row.iter().zip(t) {
                for tkj in tk {
                    if !sk.is_empty() && !tkj.is_empty() {
                        n = n.max(sk.len() + tkj.len() - 1);
                    }
                }
            }
        }
        let Some(log) = self.length_for(n) else {
            let entry = |i: usize, j: usize| {
                poly::add(
                    &f,
                    &poly::mul(&f, &s[i][0], &t[0][j]),
                    &poly::mul(&f, &s[i][1], &t[1][j]),
                )
            };
            let (a, b, c, d) = (entry(0, 0), entry(0, 1), entry(1, 0), entry(1, 1));
            return [[a, b], [c, d]];
        };
        let ss: [[Vec<F::Elem>; 2]; 2] =
            core::array::from_fn(|i| core::array::from_fn(|k| self.spectrum(&s[i][k], log)));
        let tt: [[Vec<F::Elem>; 2]; 2] =
            core::array::from_fn(|k| core::array::from_fn(|j| self.spectrum(&t[k][j], log)));
        core::array::from_fn(|i| {
            core::array::from_fn(|j| {
                let v: Vec<F::Elem> = (0..1usize << log)
                    .map(|x| f.mul_add(ss[i][0][x], tt[0][j][x], ss[i][1][x], tt[1][j][x]))
                    .collect();
                self.back(v, log, n)
            })
        })
    }

    /// `(m00·u + m01·v, m10·u + m11·v)` in the transform domain (8 transforms instead of 12).
    pub fn mat_apply(&mut self, m: &Mat2<F::Elem>, u: &[F::Elem], v: &[F::Elem]) -> [Vec<F::Elem>; 2] {
        let f = self.field;
        let mut n = 0;
        for row in m {
            for (e, w) in row.iter().zip([u, v]) {
                if !e.is_empty() && !w.is_empty() {
                    n = n.max(e.len() + w.len() - 1);
                }
            }
        }
        let Some(log) = self.length_for(n) else {
            let row = |a: &[F::Elem], b: &[F::Elem]| poly::add(&f, &poly::mul(&f, a, u), &poly::mul(&f, b, v));
            return [row(&m[0][0], &m[0][1]), row(&m[1][0], &m[1][1])];
        };
        let (su, sv) = (self.spectrum(u, log), self.spectrum(v, log));
        core::array::from_fn(|i| {
            let (a, b) = (self.spectrum(&m[i][0], log), self.spectrum(&m[i][1], log));
            let w: Vec<F::Elem> = (0..1usize << log)
                .map(|x| f.mul_add(a[x], su[x], b[x], sv[x]))
                .collect();
            self.back(w, log, n)
        })
    }
}

impl<F: PrimeField> Fourier<F> {
    /// The coefficients at positions `lo ..= hi` of `(m00·u + m01·v, m10·u + m11·v)`, when both sums vanish above `hi`:
    /// a middle product (van der Hoeven 2022). Only `u`, `v` from position `lo − d` up matter (`d` the largest degree in
    /// `m`), and a cyclic product of length at least `hi − (lo − d) + 1` leaves the window clean — what wraps from above
    /// `hi` is zero and what falls below `lo` is discarded.
    pub fn mat_apply_window(
        &mut self,
        m: &Mat2<F::Elem>,
        u: &[F::Elem],
        v: &[F::Elem],
        lo: usize,
        hi: usize,
    ) -> [Vec<F::Elem>; 2] {
        let f = self.field;
        let dm = m.iter().flatten().map(|e| e.len().saturating_sub(1)).max().unwrap_or(0);
        let o = lo.saturating_sub(dm);
        let (u2, v2) = (&u[o.min(u.len())..], &v[o.min(v.len())..]);
        let span = hi + 1 - o;
        let window = |full: [Vec<F::Elem>; 2]| -> [Vec<F::Elem>; 2] {
            full.map(|row| {
                let mut w: Vec<F::Elem> = (lo..=hi).map(|t| row.get(t - o).copied().unwrap_or(f.zero())).collect();
                poly::trim(&f, &mut w);
                w
            })
        };
        let Some(log) = self.length_for(span) else {
            let row = |a: &[F::Elem], b: &[F::Elem]| {
                let mut s = poly::add(&f, &poly::mul(&f, a, u2), &poly::mul(&f, b, v2));
                s.resize(span.max(s.len()), f.zero());
                s
            };
            return window([row(&m[0][0], &m[0][1]), row(&m[1][0], &m[1][1])]);
        };
        let l = 1usize << log;
        let fold = |p: &[F::Elem]| -> Vec<F::Elem> {
            let mut w = vec![f.zero(); l];
            for (i, &c) in p.iter().enumerate() {
                w[i % l] = f.add(w[i % l], c);
            }
            w
        };
        let (su, sv) = (self.spectrum(&fold(u2), log), self.spectrum(&fold(v2), log));
        let rows: [Vec<F::Elem>; 2] = core::array::from_fn(|i| {
            let (a, b) = (self.spectrum(&m[i][0], log), self.spectrum(&m[i][1], log));
            let mut w: Vec<F::Elem> = (0..l).map(|x| f.mul_add(a[x], su[x], b[x], sv[x])).collect();
            let tw = self.twiddles(log);
            inverse(&f, &mut w, tw);
            // position p ≥ o of the true sum sits at (p − o) mod l; the window needs p − o < span ≤ l
            w
        });
        window(rows)
    }
}

impl<F: PrimeField> Fourier<F> {
    /// `1/a mod x^k` for `a(0) ≠ 0`, by Newton's iteration (MCA Algorithm 9.3): each step doubles the precision,
    /// `g ← g − g·(a·g − 1)`. The product `a·g` is taken cyclically at the new precision's length: its coefficients
    /// below the old precision are known (`1, 0, …`) and only they receive what wraps around.
    pub fn series_inverse(&mut self, a: &[F::Elem], k: usize) -> Vec<F::Elem> {
        let f = self.field;
        let mut g = vec![f.inv(a[0]).expect("a(0) ≠ 0")];
        while g.len() < k {
            let prec = g.len();
            let next = (2 * prec).min(k);
            let low = &a[..a.len().min(next)];
            // e = the coefficients prec .. next of a·g
            let mut e: Vec<F::Elem> = match self.length_for(next) {
                Some(log) => {
                    let (sa, sg) = (self.spectrum(low, log), self.spectrum(&g, log));
                    let mut w: Vec<F::Elem> = sa.iter().zip(&sg).map(|(&x, &y)| f.mul(x, y)).collect();
                    let tw = self.twiddles(log);
                    inverse(&f, &mut w, tw);
                    w[prec..next].to_vec()
                }
                None => {
                    let full = poly::mul(&f, low, &g);
                    (prec..next).map(|t| full.get(t).copied().unwrap_or(f.zero())).collect()
                }
            };
            poly::trim(&f, &mut e);
            // the new coefficients: −(g·e mod x^{next − prec})
            let h = self.mul(&g[..next - prec], &e);
            g.extend((0..next - prec).map(|t| f.neg(h.get(t).copied().unwrap_or(f.zero()))));
        }
        g
    }

    /// The quotient of the division of `a` by `b` (trimmed, `b ≠ 0`), in particular `a/b` when `b` divides `a`. It
    /// depends only on the top `k + 1` coefficients of each (`k = deg a − deg b`; MCA §9.1): `rev(q) = rev(a)·rev(b)^{−1}
    /// mod x^{k+1}`, in `O(M(k))` whatever the degree of `b`. Short series are divided directly, under the products'
    /// own schoolbook cutoffs.
    pub fn quotient(&mut self, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
        let f = self.field;
        let m = poly::degree(b).expect("b is not zero");
        let Some(n) = poly::degree(a).filter(|&n| n >= m) else {
            return Vec::new();
        };
        let k = n - m;
        let used = k.min(m) + 1; // the coefficients of rev(b) that matter
        let ra: Vec<F::Elem> = (0..=k).map(|i| a[n - i]).collect();
        let rb: Vec<F::Elem> = (0..used).map(|i| b[m - i]).collect();
        let mut rq = if k + 1 < SCHOOLBOOK_BELOW || used < 8 {
            let inv = f.inv(rb[0]).expect("lc b ≠ 0");
            let mut q: Vec<F::Elem> = Vec::with_capacity(k + 1);
            for i in 0..=k {
                let mut t = ra[i];
                for j in 1..used.min(i + 1) {
                    t = f.sub(t, f.mul(rb[j], q[i - j]));
                }
                q.push(f.mul(t, inv));
            }
            q
        } else {
            let inv = self.series_inverse(&rb, k + 1);
            let mut q = self.mul(&ra, &inv);
            q.resize(k + 1, f.zero());
            q
        };
        rq.truncate(k + 1);
        rq.reverse();
        poly::trim(&f, &mut rq);
        rq
    }
}
