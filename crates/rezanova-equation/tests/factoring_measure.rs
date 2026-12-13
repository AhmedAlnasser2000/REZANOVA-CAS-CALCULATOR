// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: the measurements behind the factorizer's settings (`docs/architecture/equation/w2-spec.md` §2, decisions 2
//! and 3): the work and native time of Zassenhaus's path, and of the large path with each LLL, on polynomials whose
//! factorizations are known by construction. Run on request, optimised:
//!
//! `cargo test --profile vectors -p rezanova-equation --test factoring_measure -- --ignored --nocapture`
//!
//! `REZANOVA_MEASURE_REPORT` writes the table to a file. A measurement, never a test of any result (the unit tests
//! check the factorizations).

use std::fmt::Write as _;
use std::time::Instant;

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::factor::{Factoring, factor_square_free_z};
use rezanova_equation::core::algebra::van_hoeij::LllKind;
use rezanova_equation::core::execution::Ctx;

fn int(v: i64) -> BigInt {
    BigInt::from(v)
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

/// Swinnerton-Dyer's S_k: S_k(x) = S_{k−1}(x + √p)·S_{k−1}(x − √p) for the k-th prime p.
fn swinnerton_dyer(k: usize) -> Vec<BigInt> {
    let primes = [2i64, 3, 5, 7, 11, 13, 17];
    let mut s = vec![int(0), int(1)];
    for &q in &primes[..k] {
        let n = s.len() - 1;
        let mut even = vec![BigInt::ZERO; n + 1];
        let mut odd = vec![BigInt::ZERO; n + 1];
        for (m, sm) in s.iter().enumerate() {
            for j in 0..=m {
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

fn x_n_minus_1(n: usize) -> Vec<BigInt> {
    let mut f = vec![BigInt::ZERO; n + 1];
    f[0] = int(-1);
    f[n] = int(1);
    f
}

/// One run: work, native seconds and the number of factors, or `None` when it stops on the budget.
fn run(f: &[BigInt], factoring: Factoring, budget: u64) -> Option<(u64, f64, usize)> {
    let mut ctx = Ctx::new(budget, u64::MAX / 4);
    ctx.set_factoring(factoring);
    let start = Instant::now();
    let out = factor_square_free_z(&mut ctx, f).ok()?;
    Some((ctx.usage().0, start.elapsed().as_secs_f64(), out.len()))
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_the_factorizer_settings() {
    let cases: Vec<(&str, Vec<BigInt>)> = vec![
        ("S₃ (degree 8)", swinnerton_dyer(3)),
        ("S₄ (degree 16)", swinnerton_dyer(4)),
        ("S₅ (degree 32)", swinnerton_dyer(5)),
        ("S₆ (degree 64)", swinnerton_dyer(6)),
        ("S₇ (degree 128)", swinnerton_dyer(7)),
        ("x¹²⁰ − 1 (16 factors)", x_n_minus_1(120)),
        (
            "S₄·S₃·(x² + 3) (degree 26)",
            pmul(
                &pmul(&swinnerton_dyer(4), &swinnerton_dyer(3)),
                &[int(3), int(0), int(1)],
            ),
        ),
    ];
    // The page's budget; Zassenhaus is cut at it.
    let budget = 20_000_000_000u64;
    let paths = [
        (
            "Zassenhaus (today)",
            Factoring {
                threshold: usize::MAX,
                lll: LllKind::Float,
                ..Factoring::default()
            },
        ),
        (
            "large path, exact LLL",
            Factoring {
                threshold: 0,
                lll: LllKind::Integral,
                ..Factoring::default()
            },
        ),
        (
            "large path, L²",
            Factoring {
                threshold: 0,
                lll: LllKind::Float,
                ..Factoring::default()
            },
        ),
    ];
    let mut out = String::from(
        "# W2a: the factorizer's settings, measured\n\n| Polynomial | Path | Work | Native s | Factors |\n| --- | --- | --- | --- | --- |\n",
    );
    for (name, f) in &cases {
        for (path, factoring) in &paths {
            match run(f, *factoring, budget) {
                Some((work, s, k)) => {
                    let _ = writeln!(out, "| {name} | {path} | {work} | {s:.3} | {k} |");
                }
                None => {
                    let _ = writeln!(out, "| {name} | {path} | stopped at 2·10¹⁰ | — | — |");
                }
            }
        }
    }
    if let Ok(path) = std::env::var("REZANOVA_MEASURE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}
