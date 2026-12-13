// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: the measurement behind the number-field method (user decision 11: Trager's method and the relative van Hoeij
//! both built, the faster kept): work and native time of each on polynomials whose factorizations over K are known
//! by construction, including Belabas's Φₙ(X + Y) (J. Symbolic Comput. 37, 2004, §3.11.2) and his (X − α)(X + α)
//! over a large pure field (§3.11.3). Run on request, optimised:
//!
//! `cargo test --profile vectors -p rezanova-equation --test number_field_measure -- --ignored --nocapture`
//!
//! `REZANOVA_MEASURE_REPORT` writes the table to a file. A measurement, never a test of any result (the unit tests
//! check the factorizations, and here both methods must agree).

use std::fmt::Write as _;
use std::time::Instant;

use rezanova_bigint::BigInt;
use rezanova_equation::core::algebra::factor::Factoring;
use rezanova_equation::core::algebra::number_field::{K, KPoly, NumberField};
use rezanova_equation::core::algebra::number_field_factor::{NfMethod, factor_over_k};
use rezanova_equation::core::algebra::rational::{Rational, rational};
use rezanova_equation::core::algebra::van_hoeij::LllKind;
use rezanova_equation::core::execution::Ctx;

fn ints(v: &[i64]) -> Vec<BigInt> {
    v.iter().map(|&x| BigInt::from(x)).collect()
}

fn q(ctx: &mut Ctx, n: i64) -> Rational {
    rational(ctx, BigInt::from(n), BigInt::ONE).expect("a rational")
}

/// A polynomial over ℚ (lowest first) as one over K.
fn lift(ctx: &mut Ctx, k: &NumberField, c: &[i64]) -> KPoly {
    let v: Vec<Rational> = c.iter().map(|&x| q(ctx, x)).collect();
    k.lift(ctx, &v).expect("lifted")
}

fn pmul(a: &[i64], b: &[i64]) -> Vec<i64> {
    let mut out = vec![0i64; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] += x * y;
        }
    }
    out
}

/// Φₙ by division of yⁿ − 1 by Φ_d for the proper divisors d.
fn cyclotomic(n: usize) -> Vec<i64> {
    let mut f = vec![0i64; n + 1];
    f[0] = -1;
    f[n] = 1;
    for d in 1..n {
        if n.is_multiple_of(d) {
            let g = cyclotomic(d);
            // Exact division by the monic g.
            let mut rest = f.clone();
            let mut quotient = vec![0i64; rest.len() - g.len() + 1];
            for k in (0..quotient.len()).rev() {
                let c = rest[k + g.len() - 1];
                quotient[k] = c;
                for (j, gj) in g.iter().enumerate() {
                    rest[k + j] -= c * gj;
                }
            }
            f = quotient;
        }
    }
    f
}

/// Swinnerton-Dyer's S_k over ℤ for the first k primes (small k).
fn swinnerton_dyer(k: usize) -> Vec<i64> {
    let primes = [2i64, 3, 5, 7];
    let mut s = vec![0i64, 1];
    for &p in &primes[..k] {
        // S(x + √p)·S(x − √p) = E(x)² − p·O(x)², with S(x + √p) = E + √p·O.
        let n = s.len() - 1;
        let mut even = vec![0i64; n + 1];
        let mut odd = vec![0i64; n + 1];
        for (m, &sm) in s.iter().enumerate() {
            let mut binom = 1i64;
            for j in 0..=m {
                if j > 0 {
                    binom = binom * (m - j + 1) as i64 / j as i64;
                }
                let c = sm * binom * p.pow((j / 2) as u32);
                if j % 2 == 0 {
                    even[m - j] += c;
                } else {
                    odd[m - j] += c;
                }
            }
        }
        let e2 = pmul(&even, &even);
        let o2 = pmul(&odd, &odd);
        s = e2.iter().zip(&o2).map(|(a, b)| a - p * b).collect();
        while s.last() == Some(&0) {
            s.pop();
        }
    }
    s
}

/// Builds a case's polynomial over its field.
type Build = Box<dyn Fn(&mut Ctx, &NumberField) -> KPoly>;

struct Case {
    name: String,
    field: Vec<i64>,
    build: Build,
}

fn run(case: &Case, method: NfMethod, lll: LllKind, budget: u64) -> Option<(u64, f64, Vec<usize>)> {
    let mut ctx = Ctx::new(budget, u64::MAX / 4);
    ctx.set_factoring(Factoring {
        nf: method,
        lll,
        ..Factoring::default()
    });
    let k = NumberField::from_integer(&mut ctx, &ints(&case.field)).expect("a field");
    let f = (case.build)(&mut ctx, &k);
    let start = ctx.usage().0;
    let t = Instant::now();
    let factors = factor_over_k(&mut ctx, &k, &f).ok()?;
    let seconds = t.elapsed().as_secs_f64();
    let mut degrees: Vec<usize> = factors.iter().map(|(g, _)| g.len() - 1).collect();
    degrees.sort_unstable();
    Some((ctx.usage().0 - start, seconds, degrees))
}

#[test]
#[ignore = "a measurement, run on request"]
fn measure_number_field_methods() {
    let mut cases: Vec<Case> = Vec::new();
    // x⁴ − 10x² + 1 over ℚ(√2); S₃ and S₄ over ℚ(√2), ℚ(√2 + √3) and ℚ(√2 + √3 + √5).
    cases.push(Case {
        name: String::from("x⁴ − 10x² + 1 over ℚ(√2)"),
        field: vec![-2, 0, 1],
        build: Box::new(|ctx, k| lift(ctx, k, &[1, 0, -10, 0, 1])),
    });
    for (sk, label) in [(3usize, "S₃"), (4, "S₄")] {
        let s = swinnerton_dyer(sk);
        for (field, fname) in [
            (vec![-2i64, 0, 1], "ℚ(√2)"),
            (vec![1, 0, -10, 0, 1], "ℚ(√2 + √3)"),
            (swinnerton_dyer(3), "ℚ(√2 + √3 + √5)"),
        ] {
            if sk == 3 && fname == "ℚ(√2 + √3 + √5)" {
                continue;
            }
            let s = s.clone();
            cases.push(Case {
                name: format!("{label} over {fname}"),
                field,
                build: Box::new(move |ctx, k| lift(ctx, k, &s)),
            });
        }
    }
    // Belabas's Φₙ(y + θ) over small fields.
    for (field, fname) in [
        (vec![-2i64, 0, 1], "ℚ(√2)"),
        (vec![-3, 0, 0, 1], "ℚ(∛3)"),
        (vec![1, 1, 1, 1, 1], "ℚ(ζ₅)"),
        (vec![1, 1, 1, 1, 1, 1, 1], "ℚ(ζ₇)"),
    ] {
        for n in [8usize, 12, 15, 20, 24, 30] {
            let phi = cyclotomic(n);
            cases.push(Case {
                name: format!("Φ{n}(y + θ) over {fname}"),
                field: field.clone(),
                build: Box::new(move |ctx, k| {
                    let f = lift(ctx, k, &phi);
                    let theta: K = k.generator(ctx).expect("θ");
                    k.shift(ctx, &f, &theta).expect("shifted")
                }),
            });
        }
    }
    // (y − θ)(y + θ) over ℚ(2^(1/16)): small polynomial, larger field (Belabas §3.11.3).
    cases.push(Case {
        name: String::from("(y − θ)(y + θ) over ℚ(2^(1/16))"),
        field: {
            let mut m = vec![0i64; 17];
            m[0] = -2;
            m[16] = 1;
            m
        },
        build: Box::new(|ctx, k| {
            let theta: K = k.generator(ctx).expect("θ");
            let t2 = k.mul(ctx, &theta, &theta).expect("θ²");
            let minus = k.sub(ctx, &Vec::new(), &t2).expect("−θ²");
            let one_q = q(ctx, 1);
            let one = k.rational(ctx, &one_q).expect("1");
            k.trim(&[minus, Vec::new(), one])
        }),
    });
    let budget = 20_000_000_000u64;
    let mut out = String::from(
        "# W2b: the number-field methods, measured\n\n| Polynomial | Trager: work | Trager: s | Relative van Hoeij: work | Relative van Hoeij: s | Relative van Hoeij with L²: work | With L²: s | Factor degrees |\n| --- | --- | --- | --- | --- | --- | --- | --- |\n",
    );
    for case in &cases {
        let t = run(case, NfMethod::Trager, LllKind::Integral, budget);
        let h = run(case, NfMethod::RelativeVanHoeij, LllKind::Integral, budget);
        let l = run(case, NfMethod::RelativeVanHoeij, LllKind::Float, budget);
        if let (Some(a), Some(b)) = (&t, &h) {
            assert_eq!(a.2, b.2, "{}: the methods agree", case.name);
        }
        let cell = |r: &Option<(u64, f64, Vec<usize>)>| match r {
            Some((w, s, _)) => (w.to_string(), format!("{s:.3}")),
            None => (String::from("stopped"), String::from("—")),
        };
        let (tw, ts) = cell(&t);
        let (hw, hs) = cell(&h);
        let (lw, ls) = cell(&l);
        if let (Some(a), Some(b)) = (&t, &l) {
            assert_eq!(a.2, b.2, "{}: L² agrees", case.name);
        }
        let degrees = t
            .as_ref()
            .or(h.as_ref())
            .map_or(String::from("—"), |r| format!("{:?}", r.2));
        let _ = writeln!(
            out,
            "| {} | {tw} | {ts} | {hw} | {hs} | {lw} | {ls} | {degrees} |",
            case.name
        );
    }
    if let Ok(path) = std::env::var("REZANOVA_MEASURE_REPORT") {
        std::fs::write(path, &out).expect("the report is writable");
    }
    println!("{out}");
}
