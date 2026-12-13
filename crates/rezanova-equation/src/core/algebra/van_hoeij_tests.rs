// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! van Hoeij's recombination on factorizations known by construction:
//! - Swinnerton-Dyer polynomials (irreducible, with at least 2^(k−1) modular factors at every prime);
//! - xⁿ − 1 (the cyclotomic polynomials Φ_d, d | n);
//! - non-monic and unbalanced products.
//!
//! Both LLLs are checked, and Zassenhaus's answer is compared wherever it finishes.

use rezanova_bigint::BigInt;

use super::*;
use crate::core::algebra::factor::factor_square_free_z;
use crate::core::algebra::finite_field::{fp_factor_square_free, fp_from_big, fp_is_square_free, fp_monic};
use crate::core::algebra::lll::tests::TEST_WORK;
use crate::core::algebra::modular::word_prime;
use crate::core::execution::Ctx;

/// A finite budget, so a broken reduction or recombination that never ends stops (and fails) instead of hanging.
fn ctx() -> Ctx {
    Ctx::new(TEST_WORK, u64::MAX / 4)
}

fn int(v: i64) -> BigInt {
    BigInt::from(v)
}

fn p(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|&x| int(x)).collect()
}

fn pmul(a: &[BigInt], b: &[BigInt]) -> Vec<BigInt> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = &out[i + j] + &(x * y);
        }
    }
    out
}

fn binomial(n: usize, k: usize) -> BigInt {
    let mut c = BigInt::ONE;
    for i in 0..k {
        c = (&c * &int((n - i) as i64)).div_rem_trunc(&int((i + 1) as i64)).0;
    }
    c
}

/// S_k from S_{k−1}: with A(x, y) = S_{k−1}(x + y) = E(x, y²) + y·O(x, y²), S_k = E² − q·O² at y² = q.
fn swinnerton_dyer(k: usize) -> Vec<BigInt> {
    let primes = [2i64, 3, 5, 7, 11, 13];
    let mut s = p(&[0, 1]);
    for &q in &primes[..k] {
        let n = s.len() - 1;
        let mut even = vec![BigInt::ZERO; n + 1];
        let mut odd = vec![BigInt::ZERO; n + 1];
        for (m, sm) in s.iter().enumerate() {
            for j in 0..=m {
                // sm·C(m, j)·x^(m−j)·y^j, with y^j = q^(j/2) (even j) or y·q^((j−1)/2) (odd j).
                let c = &(sm * &binomial(m, j)) * &int(q).pow((j / 2) as u64);
                if j % 2 == 0 {
                    even[m - j] = &even[m - j] + &c;
                } else {
                    odd[m - j] = &odd[m - j] + &c;
                }
            }
        }
        let e2 = pmul(&even, &even);
        let o2 = pmul(&odd, &odd);
        s = e2
            .iter()
            .zip(o2.iter().chain(std::iter::repeat(&BigInt::ZERO)))
            .map(|(a, b)| a - &(b * &int(q)))
            .collect();
        while s.last().is_some_and(BigInt::is_zero) {
            s.pop();
        }
    }
    s
}

/// The modular factors of `f` at the first suitable word prime.
fn modular_factors(c: &mut Ctx, f: &[BigInt]) -> (u64, Vec<Vec<u64>>) {
    let n = f.len() - 1;
    let mut index = 0;
    loop {
        let q = word_prime(c, index).unwrap().expect("a prime");
        index += 1;
        if f[n].div_rem_trunc(&BigInt::from(q)).1.is_zero() {
            continue;
        }
        let raw = fp_from_big(c, f, q).unwrap();
        let fp = fp_monic(c, &raw, q).unwrap();
        if fp.len() - 1 != n || !fp_is_square_free(c, &fp, q).unwrap() {
            continue;
        }
        return (q, fp_factor_square_free(c, &fp, q).unwrap());
    }
}

/// Sorted factor lists compare as multisets.
fn sorted(mut v: Vec<Vec<BigInt>>) -> Vec<Vec<BigInt>> {
    v.sort();
    v
}

fn product(factors: &[Vec<BigInt>]) -> Vec<BigInt> {
    factors.iter().fold(p(&[1]), |acc, g| pmul(&acc, g))
}

/// van Hoeij with both LLLs: the product is f, and the factors equal `want` (as a multiset) when given.
fn check(f: &[BigInt], want: Option<Vec<Vec<BigInt>>>) -> Vec<Vec<BigInt>> {
    let mut c = ctx();
    let (q, modular) = modular_factors(&mut c, f);
    let mut results = Vec::new();
    for kind in [LllKind::Integral, LllKind::Float] {
        let got = van_hoeij(&mut c, f, &modular, q, kind).unwrap();
        assert_eq!(product(&got), f.to_vec(), "the product is f ({kind:?})");
        results.push(sorted(got));
    }
    assert_eq!(results[0], results[1], "both LLLs give the same factors");
    if let Some(want) = want {
        assert_eq!(results[0], sorted(want));
    }
    results.swap_remove(0)
}

#[test]
fn swinnerton_dyer_polynomials_are_built_as_published() {
    // S₁ = x² − 2, S₂ = x⁴ − 10x² + 1.
    assert_eq!(swinnerton_dyer(1), p(&[-2, 0, 1]));
    assert_eq!(swinnerton_dyer(2), p(&[1, 0, -10, 0, 1]));
    assert_eq!(swinnerton_dyer(3).len(), 9);
}

#[test]
fn small_swinnerton_dyer_polynomials_are_proved_irreducible() {
    for k in 2..=4 {
        let s = swinnerton_dyer(k);
        let got = check(&s, Some(vec![s.clone()]));
        assert_eq!(got.len(), 1, "S_{k} is irreducible");
    }
}

#[test]
fn x60_minus_1_splits_into_twelve_cyclotomic_factors() {
    let mut f = vec![BigInt::ZERO; 61];
    f[0] = int(-1);
    f[60] = int(1);
    let got = check(&f, None);
    assert_eq!(got.len(), 12, "one Φ_d for each of the twelve divisors of 60");
    let mut degrees: Vec<usize> = got.iter().map(|g| g.len() - 1).collect();
    degrees.sort_unstable();
    // φ(d) for d | 60: 1, 1, 2, 2, 2, 4, 4, 4, 8, 8, 8, 16.
    assert_eq!(degrees, vec![1, 1, 2, 2, 2, 4, 4, 4, 8, 8, 8, 16]);
}

#[test]
fn non_monic_and_unbalanced_products_factor_as_built() {
    let a = p(&[1, 0, 3]); // 3x² + 1
    let b = p(&[7, -2, 0, 5]); // 5x³ − 2x + 7
    let s3 = swinnerton_dyer(3);
    let f = pmul(&pmul(&a, &b), &s3);
    check(&f, Some(vec![a.clone(), b.clone(), s3.clone()]));
    // The reversed S₄ has leading coefficient S₄(0) and is irreducible too.
    let mut rev = swinnerton_dyer(4);
    rev.reverse();
    let g = pmul(&p(&[1, 0, 1]), &rev);
    check(&g, Some(vec![p(&[1, 0, 1]), rev]));
}

#[test]
fn zassenhaus_agrees_where_it_finishes() {
    let cases = [
        pmul(&swinnerton_dyer(3), &p(&[-3, 0, 0, 1])),
        pmul(&pmul(&p(&[1, 1, 1]), &p(&[-1, 0, 0, 0, 1])), &p(&[2, 0, 0, 0, 0, 1])),
    ];
    for f in cases {
        let mut c = ctx();
        let zassenhaus = sorted(factor_square_free_z(&mut c, &f).unwrap());
        assert_eq!(check(&f, None), zassenhaus);
    }
}

#[test]
#[ignore = "runs optimised, in the vectors lane (tools/run-rust-core.mjs)"]
fn swinnerton_dyer_s5_and_s6_are_proved_irreducible() {
    for k in [5usize, 6] {
        let s = swinnerton_dyer(k);
        let mut c = ctx();
        let (_, modular) = modular_factors(&mut c, &s);
        assert!(
            modular.len() >= 1 << (k - 1),
            "S_{k} has at least 2^(k−1) modular factors"
        );
        let got = check(&s, Some(vec![s.clone()]));
        assert_eq!(got.len(), 1);
    }
}
