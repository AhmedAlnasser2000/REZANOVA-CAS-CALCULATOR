// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of `big/partial.rs`: the factors multiply back to N ± 1 on the frozen special and coverage rows, the work of
//! a 1,000-digit number with a large prime cofactor stays within its declared figures, a refused charge is an error,
//! and Pollard P−1's stage 1 finds what rho's bound alone does not reach.
//!
//! These are unit tests, not an integration test: `split` is crate-private (Task 9's interface).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use super::*;
use crate::meter::{Budget, Counting, Unmetered};
use crate::outcome::Primality;

const SPECIAL: &str = include_str!("../../tests/data/big/special.tsv");
const COVERAGE: &str = include_str!("../../tests/data/big/coverage.tsv");
const BPSW_1000: &str = include_str!("../../tests/data/big/bpsw-1000.tsv");

fn int(text: &str) -> BigInt {
    BigInt::from_str_decimal(text).unwrap()
}

/// The product of the factors with their exponents, times the cofactor.
fn multiply_back(p: &Partial) -> BigInt {
    let mut product = p.cofactor.clone();
    for (q, e) in &p.factors {
        product = &product * &q.pow(u64::from(*e));
    }
    product
}

/// What every answer must satisfy: it multiplies back; each factor is a probable prime at least 2 and not above the
/// number, in ascending order with no repeats; the cofactor has no prime factor below the trial bound.
fn check_partial(n: &BigInt, p: &Partial) {
    assert_eq!(multiply_back(p), *n, "{n}");
    let mut last = BigInt::ONE;
    for (q, e) in &p.factors {
        assert!(*q > last && *e >= 1, "ascending, merged: {q}");
        last = q.clone();
        assert!(q.gcd(&p.cofactor).is_one(), "{q} does not divide the cofactor of {n}");
        assert!(
            matches!(crate::is_prime(q, &mut Unmetered), Primality::Probable(_)),
            "{q} of {n} is a probable prime"
        );
    }
    assert!(!p.cofactor.is_zero() && !p.cofactor.is_negative());
    if p.cofactor > BigInt::ONE {
        assert_eq!(p.trial_bound, 1 << 16);
    }
}

fn rows(text: &str) -> Vec<BigInt> {
    text.lines().map(|l| int(l.split('\t').next().unwrap())).collect()
}

/// The work the rows of `split_multiplies_back` get: enough for every row but those whose cofactor is a large
/// composite that no step splits, which would run P−1 and four rho runs to their bounds.
const ROW_WORK: u64 = 10_000_000;

/// Runs `split` on every row's N − 1 and N + 1, cut off once half the bits are factored, under a budget, checks each answer, and gives how many were refused
/// (each with the work stop: never a wrong answer) and how many finished.
fn rows_multiply_back(rows: Vec<BigInt>) -> (usize, usize) {
    let one = BigInt::ONE;
    let (mut refused, mut done) = (0, 0);
    for n in rows {
        for side in [&n - &one, &n + &one] {
            let bound = u32::try_from(side.bit_len() / 2).unwrap();
            let mut budget = Budget {
                work_left: ROW_WORK,
                words_left: u64::MAX,
            };
            match split(&side, bound, &mut budget) {
                Ok(p) => {
                    check_partial(&side, &p);
                    done += 1;
                }
                Err(stop) => {
                    assert_eq!(stop, Stop::Work);
                    refused += 1;
                }
            }
        }
    }
    (refused, done)
}

#[test]
fn split_multiplies_back() {
    // Every special row, as far as its factors go: N − 1 and N + 1.
    let (refused, done) = rows_multiply_back(rows(SPECIAL));
    assert_eq!(refused + done, 52);
    assert!(done >= 25, "{done} of 52 finished");
    // Every fifth coverage row (all of them take about a minute in a debug build), cut off once half the bits are
    // factored.
    let (refused, done) = rows_multiply_back(rows(COVERAGE).into_iter().step_by(5).collect());
    assert_eq!(refused + done, 80);
    assert!(done >= 32, "{done} of 80 finished");
}

#[test]
fn split_bounded() {
    // 2^5 · 3^2 · 7 times the first 1,000-digit probable prime of the frozen data.
    let prime = BPSW_1000
        .lines()
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .find(|c| c[1] == "prime" && c[2] == "1")
        .map(|c| int(c[0]))
        .unwrap();
    let n = &BigInt::from(2016) * &prime;
    let mut meter = Counting::default();
    let p = split(&n, u32::MAX, &mut meter).unwrap();
    check_partial(&n, &p);
    let factors: Vec<(BigInt, u32)> = [(2u64, 5u32), (3, 2), (7, 1)]
        .iter()
        .map(|&(q, e)| (BigInt::from(q), e))
        .chain([(prime.clone(), 1)])
        .collect();
    assert_eq!(p.factors, factors);
    assert_eq!(p.cofactor, BigInt::ONE);
    // The declared work: the trial division, the power check and one BPSW test of the prime, and no more.
    let mut bpsw = Counting::default();
    crate::is_prime(&prime, &mut bpsw);
    let declared = bpsw.work
        + trial_division_cost(&n).work
        + rezanova_bigint::cost::perfect_power(&prime).work
        + 64 * rezanova_bigint::cost::div_rem(&n, &BigInt::from(7)).work;
    assert!(meter.work <= declared, "{} within {declared}", meter.work);
    assert!(meter.work >= bpsw.work, "the prime was tested");
}

/// 72 · q · P: q = 1,057,905,386,519 is 40 bits, q − 1 = 2·2341·8819·25621 is 2^16-smooth, and rho's walk modulo q
/// has length at least 755,690 for c = 1 to 4, past its 2^16 iterations. P is a 150-digit prime whose P − 1 is not
/// smooth. Built with PARI/GP (setrand 20261226).
const SMOOTH_Q: &str = "1057905386519";
const BIG_P: &str = "191352669391104356202838607898675583577800409563528553580475981500638799776004028153405135355179787805365449533134252312485938287818690941945440285569";
const SMOOTH_N: &str = "14575177416501984551690061551089748133580379845474164856395344009862901184815809025794889263162310975221950781388697708891412440217159358343860454048244481164790392";

#[test]
fn p_minus_1_finds_smooth() {
    let n = int(SMOOTH_N);
    assert_eq!(n, &(&BigInt::from(72) * &int(SMOOTH_Q)) * &int(BIG_P));
    let p = split(&n, u32::MAX, &mut Unmetered).unwrap();
    check_partial(&n, &p);
    let want: Vec<(BigInt, u32)> = [(2u64, 3u32), (3, 2), (1_057_905_386_519, 1)]
        .iter()
        .map(|&(q, e)| (BigInt::from(q), e))
        .chain([(int(BIG_P), 1)])
        .collect();
    assert_eq!(p.factors, want);
    assert_eq!(p.cofactor, BigInt::ONE);
}

/// p1 · q2 with p1 = 674,096,399 (30 bits, p1 − 1 = 2·10987·30677 smooth, rho's walk 10,992 for c = 1) and
/// q2 a 120-bit prime with q2 − 1 smooth: stage 1 gives the whole number, so rho must finish it.
#[test]
fn p_minus_1_falls_through_to_rho() {
    let n = int("761575896612319663881154284001965869616502081");
    assert_eq!(n.bit_len(), 150);
    let p = split(&n, u32::MAX, &mut Unmetered).unwrap();
    check_partial(&n, &p);
    let want = [
        (BigInt::from(674_096_399u64), 1),
        (int("1129772978674997585740187708675129519"), 1),
    ];
    assert_eq!(p.factors, want);
    assert_eq!(p.cofactor, BigInt::ONE);
}

#[test]
fn degenerate_numbers() {
    for v in [0i64, 1, -5] {
        let n = BigInt::from(v);
        let p = split(&n, u32::MAX, &mut Unmetered).unwrap();
        assert!(p.factors.is_empty());
        assert_eq!(p.cofactor, n);
    }
}

#[test]
fn split_refusal() {
    // Above 2^128, so the steps are trial division, the power check, BPSW and P−1, with no certificate (which the word
    // cascade would add, and whose refusal it keeps): every charge of every step is a refusal point.
    let n = int(SMOOTH_N);
    let mut total = Counting::default();
    split(&n, u32::MAX, &mut total).unwrap();
    assert!(total.work > 1_000_000);
    // Every smaller budget is refused, with the work stop, and gives an error: never a partial answer.
    for left in [0, 1, 1000, total.work / 2, total.work - 1] {
        let mut budget = Budget {
            work_left: left,
            words_left: u64::MAX,
        };
        assert_eq!(
            split(&n, u32::MAX, &mut budget).err(),
            Some(Stop::Work),
            "budget {left}"
        );
    }
    let mut exact = Budget {
        work_left: total.work,
        words_left: u64::MAX,
    };
    assert!(split(&n, u32::MAX, &mut exact).is_ok());
    let mut memory = Budget {
        work_left: u64::MAX,
        words_left: 0,
    };
    assert_eq!(split(&n, u32::MAX, &mut memory).err(), Some(Stop::Memory));
}

#[test]
fn exponent_has_the_stated_bits() {
    let e = p_minus_1_exponent();
    // 2^16 / ln 2 bits, within a 64-bit word of the stated bound.
    assert_eq!(e.bit_len(), 94_449);
    assert!(e.bit_len() <= P_MINUS_1_BITS && P_MINUS_1_BITS - e.bit_len() < 64);
    // 2^16 divides it (the power of 2), and so does 3^10 = 59,049 but not 3^11.
    assert_eq!(e.trailing_zeros(), Some(16));
    assert_eq!(e.rem_euclid_u64(59_049), Some(0));
    assert_ne!(e.rem_euclid_u64(3u64.pow(11)), Some(0));
    // The largest prime below 2^16 divides it once.
    assert_eq!(e.rem_euclid_u64(65_521), Some(0));
    assert_ne!(e.rem_euclid_u64(65_521 * 65_521), Some(0));
}

/// Rho on its own, within its bound, does not reach the 40-bit prime q: its walk modulo q is longer than 2^16 for
/// every c (PARI/GP: 2,281,570, 1,396,541, 1,953,085 and 755,690 steps). So `p_minus_1_finds_smooth` is stage 1's.
#[test]
fn rho_alone_misses_the_smooth_prime() {
    // q times the Mersenne prime 2^61 − 1, whose own walk is far longer than 2^16 too.
    let n = &int(SMOOTH_Q) * &(&BigInt::ONE.shl(61) - &BigInt::ONE);
    let ctx = MontgomeryCtx::new(&n).unwrap();
    for k in RHO_CS {
        assert_eq!(rho(&n, &ctx, k, &mut Unmetered), Ok(None), "c = {k}");
    }
}

#[test]
fn early_stop_leaves_the_rest() {
    let n = int(SMOOTH_N);
    // 2^3 · 3^2 reach 5 bits by the count of `State::prime`: trial division always runs, then the loop stops.
    let mut meter = Counting::default();
    let p = split(&n, 5, &mut meter).unwrap();
    let small: Vec<(BigInt, u32)> = vec![(BigInt::from(2), 3), (BigInt::from(3), 2)];
    assert_eq!(p.factors, small);
    assert_eq!(p.cofactor, &int(SMOOTH_Q) * &int(BIG_P));
    assert_eq!(p.trial_bound, 1 << 16);
    // Only trial division and the product of the cofactor were charged: no P−1, whose power costs far more.
    assert!(meter.work < modpow_cost(&p_minus_1_exponent(), &n).work);
}

/// p²·r with p = 674,096,399 (p − 1 smooth, so P−1 splits it) and r the 150-digit prime: stopped once r's bits are
/// factored, a copy of p can stay in an unworked part, and must be moved into p's exponent.
#[test]
fn a_found_prime_does_not_divide_the_cofactor() {
    let p = BigInt::from(674_096_399u64);
    let r = int(BIG_P);
    let n = &(&p * &p) * &r;
    let full = split(&n, u32::MAX, &mut Unmetered).unwrap();
    check_partial(&n, &full);
    assert_eq!(full.factors, vec![(p.clone(), 2), (r.clone(), 1)]);
    let bound = u32::try_from(r.bit_len()).unwrap();
    let early = split(&n, bound, &mut Unmetered).unwrap();
    check_partial(&n, &early);
    let exponent: u32 = early.factors.iter().filter(|(q, _)| *q == p).map(|(_, e)| *e).sum();
    // p is found, with both its copies.
    assert_eq!(exponent, 2);
}
