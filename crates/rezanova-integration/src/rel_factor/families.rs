// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! G2b's exit evidence, run by hand (ignored by default; `--ignored --nocapture`): Belabas's family Φ_n(X − γ), all
//! n ≤ 100, over his six fields (J. Symbolic Comput. 37, 2004, p. 663), timed per field with every certificate checked.
//! The expected factor counts come from Φ_n's Galois theory: over Q(√2) two factors when 8 | n; over Q(ζ_l) l − 1
//! factors when l | n; over Q(∛3) and Q(5^{1/5}) none split.

extern crate std;

use super::*;
use crate::algebraic::AlgebraicTower;
use crate::execution::Limits;
use crate::nf_prime::{dimension, from_coordinates};
use rezanova_bigint::BigInt;

fn ctx() -> Ctx {
    Ctx::new(Limits {
        work: 1 << 50,
        allocation: 1 << 44,
    })
}

fn rational(n: i64) -> Rational {
    Rational::integer(BigInt::from(n))
}

/// Φ_n's integer coefficients, lowest first, by dividing x^n − 1 by Φ_d for every proper divisor d.
fn cyclotomic(n: usize) -> Vec<i64> {
    let mut table: Vec<Vec<i64>> = vec![Vec::new(); n + 1];
    for m in 1..=n {
        if !n.is_multiple_of(m) {
            continue;
        }
        let mut num = vec![0i64; m + 1];
        num[0] = -1;
        num[m] = 1;
        for (d, den) in table.iter().enumerate().take(m).skip(1) {
            if m.is_multiple_of(d) {
                let mut q = vec![0i64; num.len() - den.len() + 1];
                for i in (0..q.len()).rev() {
                    let c = num[i + den.len() - 1];
                    q[i] = c;
                    for (j, &e) in den.iter().enumerate() {
                        num[i + j] -= c * e;
                    }
                }
                num = q;
            }
        }
        table[m] = num;
    }
    table[n].clone()
}

fn shifted(c: &mut Ctx, k: &AlgebraicField<'_, RationalField>, p: &[i64]) -> Poly<Alg<Rational>> {
    let ring = k.tower.ring(1, "x").unwrap();
    let g = k.generator(c).unwrap();
    let minus_g = k.neg(c, &g).unwrap();
    let s = ring.make(c, vec![minus_g, k.one()]).unwrap();
    let mut acc = ring.zero();
    for &coefficient in p.iter().rev() {
        acc = ring.mul(c, &acc, &s).unwrap();
        let mut q = vec![rational(coefficient)];
        q.resize(dimension(k).unwrap(), Rational::zero());
        let value = from_coordinates(c, k, &q).unwrap();
        let constant = ring.make(c, vec![value]).unwrap();
        acc = ring.add(c, &acc, &constant).unwrap();
    }
    acc
}

fn family(name: &str, relation: &[i64], expected: impl Fn(usize) -> usize, top: usize) {
    if std::env::var("G2B_FIELD").is_ok_and(|f| !name.contains(f.as_str())) {
        return;
    }
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let cs = relation.iter().map(|&v| Alg::Base(rational(v))).collect();
    let rel = t.ring(0, "a").unwrap().make(c, cs).unwrap();
    t.extend(c, "a", rel).unwrap();
    let k = t.top();
    let start = std::time::Instant::now();
    let (mut lattice, mut patterns, mut trager) = (0, 0, 0);
    for n in 2..=top {
        let f = shifted(c, &k, &cyclotomic(n));
        let one = std::time::Instant::now();
        let result = factor_over_number_field(c, &k, &f).unwrap();
        verify_over_number_field(c, &k, &f, &result).unwrap();
        match result.route {
            Route::Lattice(_) => lattice += 1,
            Route::Patterns(_) => patterns += 1,
            Route::Trager(_) => trager += 1,
            Route::Linear | Route::Presented(_) => {}
        }
        assert_eq!(result.factors.len(), expected(n), "{name}, n = {n}");
        let ms = one.elapsed().as_millis();
        if ms > 500 {
            std::eprintln!("  {name} n = {n}: {ms} ms");
        }
    }
    std::eprintln!(
        "{name}: n = 2..{top} in {:.1} s (patterns {patterns}, lattice {lattice}, Trager {trager})",
        start.elapsed().as_secs_f64()
    );
}

#[test]
#[ignore]
fn belabas_phi_n_over_six_fields() {
    let top: usize = std::env::var("G2B_TOP")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(100);
    family("Q(√2)", &[-2, 0, 1], |n| if n % 8 == 0 { 2 } else { 1 }, top);
    family("Q(∛3)", &[-3, 0, 0, 1], |_| 1, top);
    family("Q(ζ₅)", &[1, 1, 1, 1, 1], |n| if n % 5 == 0 { 4 } else { 1 }, top);
    family("Q(5^{1/5})", &[-5, 0, 0, 0, 0, 1], |_| 1, top);
    family("Q(ζ₇)", &[1, 1, 1, 1, 1, 1, 1], |n| if n % 7 == 0 { 6 } else { 1 }, top);
    family("Q(ζ₁₁)", &[1; 11], |n| if n % 11 == 0 { 10 } else { 1 }, top);
}

/// xⁿ − 2 over Q(2^{1/n}) = Π_{d|n} γ^{φ(d)}·Φ_d(x/γ); Φ_d(x/γ) splits in two exactly when 8 | d (√2 ∈ Q(γ) ∩ Q(ζ_d)).
#[test]
#[ignore]
fn x_n_minus_2_over_its_own_radical_field() {
    let top: usize = std::env::var("G2B_TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(16);
    for n in 2..=top {
        let c = &mut ctx();
        let mut relation = vec![0i64; n + 1];
        relation[0] = -2;
        relation[n] = 1;
        let mut t = AlgebraicTower::new(RationalField);
        let cs = relation.iter().map(|&v| Alg::Base(rational(v))).collect();
        let rel = t.ring(0, "a").unwrap().make(c, cs).unwrap();
        t.extend(c, "a", rel).unwrap();
        let k = t.top();
        let mut fs = vec![vec![0i64]; n + 1];
        fs[0] = vec![-2];
        fs[n] = vec![1];
        let d = dimension(&k).unwrap();
        let mut coefficients = Vec::new();
        for row in &fs {
            let mut q: Vec<Rational> = row.iter().map(|&v| rational(v)).collect();
            q.resize(d, Rational::zero());
            coefficients.push(from_coordinates(c, &k, &q).unwrap());
        }
        let f = k.tower.ring(1, "x").unwrap().make(c, coefficients).unwrap();
        let start = std::time::Instant::now();
        let result = factor_over_number_field(c, &k, &f).unwrap();
        verify_over_number_field(c, &k, &f, &result).unwrap();
        let expected: usize = (1..=n)
            .filter(|e| n % e == 0)
            .map(|e| if e % 8 == 0 { 2 } else { 1 })
            .sum();
        assert_eq!(result.factors.len(), expected, "n = {n}");
        let route = match result.route {
            Route::Lattice(_) => "lattice",
            Route::Patterns(_) => "patterns",
            Route::Trager(_) => "Trager",
            Route::Linear => "linear",
            Route::Presented(_) => "presented",
        };
        std::eprintln!(
            "x^{n} − 2: {} factors, {route}, {} ms",
            result.factors.len(),
            start.elapsed().as_millis()
        );
    }
}

#[test]
#[ignore]
fn swinnerton_dyer_over_q_sqrt2() {
    let top: usize = std::env::var("G2B_SD").ok().and_then(|v| v.parse().ok()).unwrap_or(6);
    let primes = [2i64, 3, 5, 7, 11, 13, 17];
    let c = &mut ctx();
    let mut t = AlgebraicTower::new(RationalField);
    let cs = [-2i64, 0, 1].iter().map(|&v| Alg::Base(rational(v))).collect();
    let rel = t.ring(0, "a").unwrap().make(c, cs).unwrap();
    t.extend(c, "a", rel).unwrap();
    let k = t.top();
    for count in 3..=top {
        let s = super::tests::swinnerton_dyer(&primes[..count]);
        let mut coefficients = Vec::new();
        for v in &s {
            let q = vec![Rational::integer(v.clone()), Rational::zero()];
            coefficients.push(from_coordinates(c, &k, &q).unwrap());
        }
        let f = k.tower.ring(1, "x").unwrap().make(c, coefficients).unwrap();
        let start = std::time::Instant::now();
        let result = factor_over_number_field(c, &k, &f).unwrap();
        let produced = start.elapsed().as_millis();
        verify_over_number_field(c, &k, &f, &result).unwrap();
        assert_eq!(result.factors.len(), 2, "S{count}");
        let (r, steps, dim) = match &result.route {
            Route::Lattice(z) => (
                z.local.factors.len(),
                z.steps.len(),
                z.steps.iter().map(|s| s.reduced.len()).max().unwrap_or(0),
            ),
            _ => (0, 0, 0),
        };
        std::eprintln!(
            "S{count} (degree {}): factor {produced} ms, total {} ms; r = {r}, steps {steps}, largest lattice {dim}",
            s.len() - 1,
            start.elapsed().as_millis()
        );
    }
}

/// S₅ over the tower Q(√2)(√3)(√5): eight factors of degree four (Trager: 57 s as a tower, unfinished as a simple field).
#[test]
#[ignore]
fn swinnerton_dyer_s5_over_a_degree_8_tower() {
    let c = &mut ctx();
    let t = super::tests::quadratic_tower(c, &[2, 3, 5]);
    let k = t.top();
    let f = super::tests::rational_poly(c, &k, &super::tests::swinnerton_dyer(&[2, 3, 5, 7, 11]));
    let start = std::time::Instant::now();
    let result = factor_over_number_field(c, &k, &f).unwrap();
    let produced = start.elapsed().as_millis();
    verify_over_number_field(c, &k, &f, &result).unwrap();
    assert_eq!(result.factors.len(), 8);
    std::eprintln!(
        "S5 over Q(√2)(√3)(√5): factor {produced} ms, total {} ms",
        start.elapsed().as_millis()
    );
}
