// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The factoring cascade to 128 bits (PRIMES1 §3, `word/factor/` and `word/ecm.rs`) against the frozen PARI/FLINT
//! factorizations in `tests/data/`, the review-focus inputs, and budgets that run out at every point.
//!
//! Only every 10th frozen row is factored here. Above 64 bits the rows go to tiny ECM at 128-bit width, about 0.1 to
//! 0.2 s a row unoptimized (a hundred curves a row for the 128-bit semiprimes): the plain run takes the first ten
//! sampled rows of those files, and the ignored tests, which the optimized CI steps
//! "primes, frozen data, optimized (64-bit digits)" and "(32-bit digits)" run
//! (`cargo test --release -p rezanova-primes -- --include-ignored`), take every sampled row.

use rezanova_bigint::BigInt;
use rezanova_primes::{
    Budget, Counting, FactorStatus, Factorization, Meter, Primality, Stop, Unmetered, check, factor_u64, factor_u128,
    is_prime_u128,
};

const SPSP2: &str = include_str!("data/spsp2-below-2^32.txt");
const U64_RANDOM: &str = include_str!("data/u64-random.tsv");
const U64_SMALL_RANDOM: &str = include_str!("data/u64-small-random.tsv");
const U64_SEMIPRIMES: &str = include_str!("data/u64-semiprimes.tsv");
const U96_SEMIPRIMES: &str = include_str!("data/u96-semiprimes.tsv");
const U128_RANDOM: &str = include_str!("data/u128-random.tsv");
const U128_SEMIPRIMES: &str = include_str!("data/u128-semiprimes.tsv");

/// How many sampled rows of the files above 64 bits the plain, unoptimized run takes.
const WIDE_ROWS: usize = 10;

/// Every 10th row of a frozen `.tsv` file: n and the remaining columns.
fn sampled_rows(text: &str) -> impl Iterator<Item = (u128, Vec<&str>)> {
    text.lines().step_by(10).map(|line| {
        let mut cols = line.split('\t');
        let n = cols.next().unwrap().parse().unwrap();
        (n, cols.collect())
    })
}

/// The factorization as the frozen files write it: `p1^e1*p2*…`, ascending, the exponent only when above 1.
fn render(f: &Factorization) -> String {
    let parts: Vec<String> = f
        .factors
        .iter()
        .map(|x| match x.exponent {
            1 => x.value.to_string(),
            e => format!("{}^{e}", x.value),
        })
        .collect();
    parts.join("*")
}

/// The (prime, exponent) pairs, after checking that every factor is proved, by a certificate for that factor which
/// the checker accepts, and that they multiply back to n.
fn proved_pairs(n: u128, f: &Factorization) -> Vec<(u128, u32)> {
    assert_eq!(f.product(), BigInt::from(n), "{n}: the factors do not multiply back");
    f.factors
        .iter()
        .map(|x| {
            let FactorStatus::Prime(c) = &x.status else {
                panic!("{n}: {} is {:?}", x.value, x.status);
            };
            assert_eq!(c.prime(), Some(&x.value), "{n}");
            assert!(check(c), "{n}: {}", c.to_text());
            (x.value.to_u128().unwrap(), x.exponent)
        })
        .collect()
}

/// Factors n with both functions when it fits a `u64`, and checks that they agree, work included.
fn factor(n: u128) -> Factorization {
    let mut wide = Counting::default();
    let f = factor_u128(n, &mut wide);
    if let Ok(small) = u64::try_from(n) {
        let mut narrow = Counting::default();
        assert_eq!(factor_u64(small, &mut narrow), f, "{n}");
        assert_eq!((narrow.work, narrow.words), (wide.work, wide.words), "{n}");
    }
    f
}

/// Checks that the first `rows` sampled rows of a semiprime file factor exactly as [p, q], or [p²] when p = q.
fn semiprimes_factor(text: &str, rows: usize) {
    for (n, cols) in sampled_rows(text).take(rows) {
        let p: u128 = cols[0].parse().unwrap();
        let q: u128 = cols[1].parse().unwrap();
        let expected = if p == q { vec![(p, 2)] } else { vec![(p, 1), (q, 1)] };
        assert_eq!(proved_pairs(n, &factor(n)), expected, "{n}");
    }
}

#[test]
fn factors_multiply_back() {
    semiprimes_factor(U64_SEMIPRIMES, usize::MAX);
    semiprimes_factor(U96_SEMIPRIMES, WIDE_ROWS);
    semiprimes_factor(U128_SEMIPRIMES, 1);
}

#[test]
#[ignore = "tiny ECM at 128 bits, slow unoptimized: run by the CI steps \"primes, frozen data, optimized (64-bit digits)\" and \"(32-bit digits)\" (--release --include-ignored)"]
fn factors_multiply_back_wide() {
    semiprimes_factor(U96_SEMIPRIMES, usize::MAX);
    semiprimes_factor(U128_SEMIPRIMES, usize::MAX);
}

/// Checks the first `rows` sampled rows of a frozen factorization file.
fn factorizations_match(text: &str, rows: usize) {
    for (n, cols) in sampled_rows(text).take(rows) {
        let f = factor(n);
        proved_pairs(n, &f);
        assert_eq!(render(&f), cols[1], "{n}");
    }
}

#[test]
fn frozen_factorizations() {
    factorizations_match(U64_RANDOM, usize::MAX);
    factorizations_match(U64_SMALL_RANDOM, usize::MAX);
    factorizations_match(U128_RANDOM, WIDE_ROWS);
}

#[test]
#[ignore = "tiny ECM at 128 bits, slow unoptimized: run by the CI steps \"primes, frozen data, optimized (64-bit digits)\" and \"(32-bit digits)\" (--release --include-ignored)"]
fn frozen_factorizations_wide() {
    factorizations_match(U128_RANDOM, usize::MAX);
}

#[test]
fn review_focus_powers() {
    const P64: u128 = (1 << 64) - 59;
    const P32: u128 = 4_294_967_311;
    for (n, expected) in [
        (1u128 << 63, vec![(2, 63)]),
        (3u128.pow(40), vec![(3, 40)]),
        (P64 * P64, vec![(P64, 2)]),
        (P32 * P32, vec![(P32, 2)]),
        (P32.pow(3), vec![(P32, 3)]),
        (1u128 << 127, vec![(2, 127)]),
        (3u128.pow(80), vec![(3, 80)]),
        (P32 * P32 * 1_000_000_007, vec![(1_000_000_007, 1), (P32, 2)]),
        (65_521 * 65_521, vec![(65_521, 2)]),
        (65_537 * 65_537, vec![(65_537, 2)]),
        (65_537u128.pow(7), vec![(65_537, 7)]),
    ] {
        assert_eq!(proved_pairs(n, &factor(n)), expected, "{n}");
    }
}

/// The prime factorization of n < 2^32 by trial division.
fn oracle(mut n: u64) -> Vec<(u128, u32)> {
    let mut out = Vec::new();
    let mut d = 2;
    while d * d <= n {
        let mut e = 0;
        while n.is_multiple_of(d) {
            n /= d;
            e += 1;
        }
        if e > 0 {
            out.push((u128::from(d), e));
        }
        d += 1;
    }
    if n > 1 {
        out.push((u128::from(n), 1));
    }
    out
}

#[test]
fn review_focus_stalls() {
    // The Carmichael numbers of the prime tests' review focus.
    let carmichaels = [
        561u64,
        41041,
        825265,
        321197185,
        5394826801,
        232250619601,
        9746347772161,
    ];
    for n in carmichaels {
        let f = factor(n.into());
        let pairs = proved_pairs(n.into(), &f);
        assert!(pairs.len() >= 3, "{n}");
        if n < 1 << 32 {
            assert_eq!(pairs, oracle(n), "{n}");
        }
    }
    for line in SPSP2.lines().take(200) {
        let n: u64 = line.parse().unwrap();
        assert_eq!(proved_pairs(n.into(), &factor(n.into())), oracle(n), "{n}");
    }
    // Squares of primes in each micro-ECM band, and products of two primes just above the trial-division bound.
    for p in [65_537u128, 1_048_583, 16_777_259, 4_294_967_311] {
        assert_eq!(proved_pairs(p * p, &factor(p * p)), vec![(p, 2)], "{p}");
    }
    let (p, q) = (65_537u128, 65_539u128);
    assert_eq!(proved_pairs(p * q, &factor(p * q)), vec![(p, 1), (q, 1)]);
}

#[test]
fn tiny_inputs() {
    for n in [0u128, 1] {
        assert_eq!(factor(n), Factorization { factors: Vec::new() }, "{n}");
    }
    assert_eq!(proved_pairs(2, &factor(2)), vec![(2, 1)]);
    assert_eq!(proved_pairs(3, &factor(3)), vec![(3, 1)]);
    assert_eq!(proved_pairs(4, &factor(4)), vec![(2, 2)]);
    let max64 = [3, 5, 17, 257, 641, 65537, 6700417];
    let pairs: Vec<(u128, u32)> = max64.iter().map(|&p| (p, 1)).collect();
    assert_eq!(proved_pairs(u64::MAX.into(), &factor(u64::MAX.into())), pairs);
    let max128 = [3, 5, 17, 257, 641, 65537, 274177, 6700417, 67280421310721];
    let pairs: Vec<(u128, u32)> = max128.iter().map(|&p| (p, 1)).collect();
    assert_eq!(proved_pairs(u128::MAX, &factor(u128::MAX)), pairs);
    // The largest primes of each width.
    assert_eq!(
        proved_pairs(u128::from(u64::MAX - 58), &factor(u128::from(u64::MAX - 58))),
        vec![(u128::from(u64::MAX - 58), 1)]
    );
    assert_eq!(
        proved_pairs(u128::MAX - 158, &factor(u128::MAX - 158)),
        vec![(u128::MAX - 158, 1)]
    );
}

/// Inputs that reach each step of the cascade.
const BUDGET_INPUTS: [u128; 9] = [
    // Trial division only.
    720_720,
    // A square, then BPSW.
    4_294_967_311 * 4_294_967_311,
    // Hart's method or SQUFOF (below 2^62).
    1_000_003 * 1_000_000_007,
    // Micro-ECM (64 bits).
    3_596_218_603 * 3_689_862_217,
    // Tiny ECM (96 bits).
    263_269_037_556_253 * 281_413_938_486_539,
    // Several small factors and a large prime.
    (1 << 10) * 3 * 5 * 7 * 1_000_000_007,
    // A prime above 2^64.
    (1 << 89) - 1,
    // A Carmichael number.
    9_746_347_772_161,
    // u128::MAX.
    u128::MAX,
];

/// A meter that refuses every charge after the first `allowed`, and records the work it accepted.
struct Refusing {
    allowed: u32,
    work: u64,
    refused: bool,
}

impl Meter for Refusing {
    fn charge(&mut self, cost: rezanova_bigint::cost::Cost) -> Result<(), Stop> {
        if self.allowed == 0 {
            self.refused = true;
            return Err(Stop::Work);
        }
        self.allowed -= 1;
        self.work += cost.work;
        Ok(())
    }
}

/// Every part of an unfinished factorization: still multiplying back to n, the open parts carry the refusal, a part
/// labelled composite is never a prime (a part whose prime test did not finish is undecided), and a certificate is
/// always valid. A refusal leaves a part open, or a prime unproved (probable) when it came during the prime's proof.
fn check_partial(n: u128, f: &Factorization, stopped: bool) {
    assert_eq!(f.product(), BigInt::from(n), "{n}");
    let mut open = 0;
    for x in &f.factors {
        let effort = match &x.status {
            FactorStatus::Prime(c) => {
                assert!(check(c) && c.prime() == Some(&x.value), "{n}: {}", x.value);
                continue;
            }
            FactorStatus::Probable(_) => {
                assert!(stopped, "{n}: {} unproved, with no refusal", x.value);
                open += 1;
                continue;
            }
            FactorStatus::Composite(effort) => {
                let value = x.value.to_u128().unwrap();
                let answer = is_prime_u128(value, &mut Unmetered);
                assert!(
                    matches!(answer, Primality::Composite(_)),
                    "{n}: {value} is labelled composite"
                );
                effort
            }
            FactorStatus::Undecided(effort) => effort,
        };
        open += 1;
        if stopped {
            assert_eq!(effort.stop, Some(Stop::Work), "{n}: {}", x.value);
        }
        assert!(!effort.ledger.is_empty() || effort.stop.is_some(), "{n}: {}", x.value);
    }
    if stopped {
        assert!(
            open > 0,
            "{n}: a refused charge must leave a part open or a prime unproved"
        );
    }
}

#[test]
fn budgets_stop_cleanly_at_every_point() {
    for n in BUDGET_INPUTS {
        let mut counted = Counting::default();
        let full = factor_u128(n, &mut counted);
        proved_pairs(n, &full);
        // Exactly the counted work completes with the same answer; one unit less does not.
        let mut exact = Budget {
            work_left: counted.work,
            words_left: u64::MAX,
        };
        assert_eq!(factor_u128(n, &mut exact), full, "{n}");
        assert_eq!(exact.work_left, 0, "{n}");
        if counted.work > 0 {
            let mut short = Budget {
                work_left: counted.work - 1,
                words_left: u64::MAX,
            };
            check_partial(n, &factor_u128(n, &mut short), true);
        }
        // A refusal after every number of accepted charges; the work accepted grows with the charges allowed.
        let mut previous = 0;
        for allowed in 0..=200 {
            let mut meter = Refusing {
                allowed,
                work: 0,
                refused: false,
            };
            let f = factor_u128(n, &mut meter);
            let finished = !meter.refused;
            check_partial(n, &f, !finished);
            assert!(meter.work >= previous, "{n}: {allowed}");
            previous = meter.work;
            if finished {
                assert_eq!(f, full, "{n}: {allowed}");
                assert_eq!(meter.work, counted.work, "{n}: {allowed}");
                break;
            }
        }
    }
}

#[test]
fn unmetered_matches_counting() {
    for n in BUDGET_INPUTS {
        assert_eq!(
            factor_u128(n, &mut Unmetered),
            factor_u128(n, &mut Counting::default()),
            "{n}"
        );
    }
}
