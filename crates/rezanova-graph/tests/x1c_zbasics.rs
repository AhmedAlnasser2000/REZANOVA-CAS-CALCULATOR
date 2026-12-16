// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! X1c (X1 specification §2): polynomials in two variables over Z against schoolbook definitions, the coset points of
//! the truncated transform against direct evaluation, and the ranges in `x` against brute force (every permutation) and
//! against the values themselves.

mod support;

use rezanova_bigint::BigInt;
use rezanova_graph::exact::bigrid::CosetPoints;
use rezanova_graph::exact::degrees::{Range, assignment, closed_range, subresultant_columns, subresultant_range};
use rezanova_graph::exact::field::{Fp31, PrimeField};
use rezanova_graph::exact::primes::{Prime, fourier_primes};
use rezanova_graph::exact::zbipoly::{self, ZBiPoly};
use rezanova_graph::exact::zpoly::{self, ZPoly};
use support::Rng;
use support::bivariate::signed_chain_y;

fn big(rng: &mut Rng, bits: u64) -> BigInt {
    let k = rng.below(bits + 1);
    rng.big(k)
}

/// A random polynomial of `y`-degree `m` and `x`-degree at most `dx`; `sparse` leaves most terms out.
fn bi(rng: &mut Rng, m: usize, dx: usize, bits: u64, sparse: bool) -> ZBiPoly {
    loop {
        let mut f: ZBiPoly = (0..=m)
            .map(|_| {
                let mut c: ZPoly = (0..=dx)
                    .map(|_| {
                        if sparse && rng.below(3) > 0 {
                            BigInt::ZERO
                        } else {
                            big(rng, bits)
                        }
                    })
                    .collect();
                zpoly::trim(&mut c);
                c
            })
            .collect();
        if f[m].is_empty() {
            f[m] = vec![BigInt::from(1 + rng.below(5))];
        }
        zbipoly::trim(&mut f);
        if f.len() == m + 1 {
            return f;
        }
    }
}

fn schoolbook(a: &ZBiPoly, b: &ZBiPoly) -> ZBiPoly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out: ZBiPoly = vec![Vec::new(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let mut p = vec![BigInt::ZERO; (x.len() + y.len()).saturating_sub(1)];
            for (k, u) in x.iter().enumerate() {
                for (l, v) in y.iter().enumerate() {
                    p[k + l] = &p[k + l] + &(u * v);
                }
            }
            out[i + j] = zpoly::add(&out[i + j], &p);
        }
    }
    zbipoly::trim(&mut out);
    out
}

#[test]
fn products_swaps_and_derivatives_follow_the_definitions() {
    let mut rng = Rng::new(0x1c_0001);
    for _ in 0..80 {
        let (m, n) = (rng.below(5) as usize, rng.below(5) as usize);
        let (dxa, sa) = (rng.below(5) as usize, rng.flip());
        let a = bi(&mut rng, m, dxa, 60, sa);
        let (dxb, sb) = (rng.below(5) as usize, rng.flip());
        let b = bi(&mut rng, n, dxb, 60, sb);
        let ab = zbipoly::mul(&a, &b);
        assert_eq!(ab, schoolbook(&a, &b), "a·b");
        assert_eq!(zbipoly::swap(&zbipoly::swap(&a)), a, "swap twice");
        assert_eq!(
            zbipoly::swap(&ab),
            zbipoly::mul(&zbipoly::swap(&a), &zbipoly::swap(&b)),
            "swap of a product"
        );
        assert_eq!(
            zbipoly::degree_y(&zbipoly::swap(&a)),
            zbipoly::degree_x(&a),
            "degrees exchange"
        );
        // the derivatives by the definition on each term
        let dy = zbipoly::derivative_y(&a);
        for (j, c) in a.iter().enumerate().skip(1) {
            assert_eq!(
                dy.get(j - 1).cloned().unwrap_or_default(),
                zpoly::scale(c, &BigInt::from(j as u64))
            );
        }
        assert_eq!(
            zbipoly::derivative_x(&a),
            zbipoly::swap(&zbipoly::derivative_y(&zbipoly::swap(&a))),
            "∂x by the swap"
        );
        // the product rule ties both together
        assert_eq!(
            zbipoly::derivative_y(&ab),
            zbipoly::add(
                &zbipoly::mul(&zbipoly::derivative_y(&a), &b),
                &zbipoly::mul(&a, &zbipoly::derivative_y(&b))
            )
        );
        assert_eq!(zbipoly::sub(&ab, &ab), ZBiPoly::new(), "a − a");
        let l = rng.below(m as u64 + 1) as usize;
        let t = zbipoly::truncate_y(&a, l);
        assert!(
            t.len() <= l + 1 && t.iter().zip(&a).all(|(x, y)| x == y),
            "the truncation keeps y^0 … y^ℓ"
        );
        let tot = zbipoly::total_degree(&a).expect("nonzero");
        assert!(
            a.iter()
                .enumerate()
                .all(|(j, c)| c.is_empty() || c.len() - 1 + j <= tot)
        );
    }
}

#[test]
fn contents_and_primitive_parts() {
    let mut rng = Rng::new(0x1c_0002);
    for _ in 0..40 {
        let (my, dx) = (1 + rng.below(3) as usize, rng.below(3) as usize);
        let g = bi(&mut rng, my, dx, 20, false);
        let (_, g) = zbipoly::primitive_y(&g).expect("no fault");
        // c(x) times a y-primitive polynomial, times an integer
        let mut c: ZPoly = (0..=rng.below(3) as usize).map(|_| big(&mut rng, 10)).collect();
        zpoly::trim(&mut c);
        if c.is_empty() {
            c = vec![BigInt::from(3)];
        }
        let k = BigInt::from(-(1 + rng.below(6) as i64));
        let f = zbipoly::scale(&zbipoly::mul_x(&g, &c), &k);
        let (u, pp) = zbipoly::primitive_y(&f).expect("no fault");
        assert_eq!(zbipoly::mul_x(&pp, &u), f, "f = cont·pp");
        assert!(
            pp.last().and_then(|c| c.last()).is_some_and(BigInt::is_positive),
            "lc of lc_y positive"
        );
        assert_eq!(pp, g, "the y-primitive part");
        let (z, zp) = zbipoly::primitive_z(&f);
        assert_eq!(zbipoly::scale(&zp, &z), f);
        assert!(zbipoly::content_z(&zp).is_one());
        assert!(
            zp.last().and_then(|c| c.last()).is_some_and(BigInt::is_positive),
            "lc of lc_y positive"
        );
        let lead_negative = f.last().and_then(|c| c.last()).is_some_and(BigInt::is_negative);
        assert_eq!(
            z.is_negative(),
            lead_negative,
            "the unit carries the sign of F's leading coefficient"
        );
        // the x-content of F is the y-content of F(y, x)
        assert_eq!(
            zbipoly::content_x(&f).expect("no fault"),
            zbipoly::content_y(&zbipoly::swap(&f)).expect("no fault")
        );
        // exact division of polynomials in one variable
        let mut a: ZPoly = (0..4).map(|_| big(&mut rng, 30)).collect();
        zpoly::trim(&mut a);
        if !a.is_empty() {
            assert_eq!(zpoly::div_exact(&zpoly::mul(&a, &c), &c), Some(a.clone()));
            let plus_one = zpoly::add(&zpoly::mul(&a, &c), &[BigInt::ONE]);
            if zpoly::degree(&c) > Some(0) {
                assert_eq!(zpoly::div_exact(&plus_one, &c), None, "a remainder is left");
            }
        }
    }
}

fn prime31(k: u32) -> (Fp31, Prime) {
    let p = fourier_primes(31, k, 1)[0];
    (Fp31::new(p as u32), Prime::new(p))
}

fn eval<F: PrimeField>(f: &F, a: &[F::Elem], x: F::Elem) -> F::Elem {
    a.iter().rev().fold(f.zero(), |acc, &c| f.add(f.mul(acc, x), c))
}

#[test]
fn coset_points_evaluate_and_interpolate() {
    let mut rng = Rng::new(0x1c_0003);
    let (f, prime) = prime31(12);
    for l in [1usize, 2, 3, 5, 8, 13, 64, 65, 100, 513, 1000] {
        let t = 1 + rng.below(5);
        let pts = CosetPoints::with_t(f, prime, l, t);
        // shorter, equal and longer inputs (the long ones folded modulo z^N − α^N)
        for len in [1usize, l, l + 3, 2 * pts.capacity() + 5] {
            let a: Vec<u32> = (0..len).map(|_| f.elem(rng.u64())).collect();
            let v = pts.evaluate(&a);
            assert_eq!(v.len(), l);
            for (s, &val) in v.iter().enumerate() {
                assert_eq!(val, eval(&f, &a, pts.point(s)), "value at point {s} of {l}");
            }
        }
        // interpolation from the first k points recovers a polynomial of degree < k
        for k in [1usize, l.div_ceil(2), l] {
            let a: Vec<u32> = (0..k).map(|_| f.elem(rng.u64())).collect();
            let mut v = pts.evaluate(&a);
            v.truncate(k);
            pts.interpolate(&mut v);
            assert_eq!(v, a, "interpolation of length {k} on {l} points");
        }
    }
    // the search leaves the coset t = 1 when a guard vanishes on it
    let pts1 = CosetPoints::with_t(f, prime, 40, 1);
    let root = pts1.point(17);
    let guard = vec![f.neg(root), f.one()]; // x − root
    let found = CosetPoints::search(f, prime, 40, &[&guard]).expect("another coset");
    assert_eq!(found.t, 2, "t = 1 holds a root of the guard");
    assert!((0..40).all(|s| eval(&f, &guard, found.point(s)) != f.zero()));
}

/// The best perfect matching by trying every permutation.
fn brute(cost: &[Vec<Option<i64>>]) -> Option<i64> {
    fn go(cost: &[Vec<Option<i64>>], row: usize, used: &mut Vec<bool>) -> Option<i64> {
        if row == cost.len() {
            return Some(0);
        }
        let mut best: Option<i64> = None;
        for c in 0..cost.len() {
            if !used[c]
                && let Some(w) = cost[row][c]
            {
                used[c] = true;
                if let Some(rest) = go(cost, row + 1, used) {
                    best = Some(best.map_or(w + rest, |b: i64| b.min(w + rest)));
                }
                used[c] = false;
            }
        }
        best
    }
    go(cost, 0, &mut vec![false; cost.len()])
}

#[test]
fn the_assignment_is_the_best_permutation() {
    let mut rng = Rng::new(0x1c_0004);
    for _ in 0..400 {
        let n = 1 + rng.below(6) as usize;
        let cost: Vec<Vec<Option<i64>>> = (0..n)
            .map(|_| {
                (0..n)
                    .map(|_| {
                        if rng.below(4) == 0 {
                            None
                        } else {
                            Some(rng.range(-50, 50))
                        }
                    })
                    .collect()
            })
            .collect();
        assert_eq!(assignment(&cost), brute(&cost), "{cost:?}");
    }
}

fn valuation(c: &ZPoly) -> usize {
    c.iter().position(|x| !x.is_zero()).unwrap_or(usize::MAX)
}

#[test]
fn the_ranges_hold_the_principal_coefficients() {
    let mut rng = Rng::new(0x1c_0005);
    let mut tight = 0;
    for case in 0..60 {
        let m = 2 + rng.below(4) as usize;
        let n = 1 + rng.below(m as u64 - 1) as usize;
        let sparse = case % 3 != 0;
        let (dxp, dxq) = (rng.below(4) as usize, rng.below(4) as usize);
        let mut p = bi(&mut rng, m, dxp, 8, sparse);
        let q = bi(&mut rng, n, dxq, 8, sparse);
        if case % 5 == 0 {
            // a common power of x: the low bound must see it
            p = zbipoly::mul_x(&p, &[BigInt::ZERO, BigInt::ZERO, BigInt::ONE]);
        }
        let chain = signed_chain_y(&p, &q);
        for (j, s) in chain.iter().enumerate().take(n + 1) {
            let value = s.get(j).cloned().unwrap_or_default();
            // the closed forms (taken above the assignment's size) also hold the value, never below the assignment
            let closed = closed_range(&p, &q, n - j, m - j, &subresultant_columns(m, n, j, j));
            match (closed, subresultant_range(&p, &q, j, j)) {
                (None, exact) => assert!(value.is_empty() && exact.is_none(), "closed form None: sRes_{j} = 0"),
                (Some(c), exact) => {
                    assert!(
                        value.is_empty() || value.len() - 1 <= c.high,
                        "closed form holds sRes_{j}"
                    );
                    assert!(
                        exact.is_none_or(|e| e.high <= c.high),
                        "the assignment is never above the closed form"
                    );
                }
            }
            match subresultant_range(&p, &q, j, j) {
                None => assert!(value.is_empty(), "a range None means sRes_{j} = 0"),
                Some(Range { low, high }) => {
                    if !value.is_empty() {
                        assert!(
                            value.len() - 1 <= high && valuation(&value) >= low,
                            "sRes_{j} in [{low}, {high}]"
                        );
                        tight += usize::from(value.len() - 1 == high);
                    }
                }
            }
        }
    }
    assert!(tight > 0, "the bound is reached somewhere");
}
