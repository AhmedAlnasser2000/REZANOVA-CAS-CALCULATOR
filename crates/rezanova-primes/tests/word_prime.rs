// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The machine-word prime tests (PRIMES1 §3, `word/prime.rs`) against a trial-division oracle, the frozen PARI/FLINT
//! data in `tests/data/`, and a 13-base strong test (Sorenson–Webster) written here with `rezanova-bigint`, so the
//! cross-check shares no arithmetic with the code it checks.

use rezanova_bigint::BigInt;
use rezanova_primes::{
    Budget, Counting, Effort, Primality, ProbableTest, Stop, Unmetered, Witness, is_prime_u64, is_prime_u128,
};

const SPSP2: &str = include_str!("data/spsp2-below-2^32.txt");
const U64_RANDOM: &str = include_str!("data/u64-random.tsv");
const U64_SMALL_RANDOM: &str = include_str!("data/u64-small-random.tsv");
const U64_BOUNDARY: &str = include_str!("data/u64-boundary.tsv");
const U64_SEMIPRIMES: &str = include_str!("data/u64-semiprimes.tsv");
const U128_RANDOM: &str = include_str!("data/u128-random.tsv");
const U128_BOUNDARY: &str = include_str!("data/u128-boundary.tsv");
const U128_SEMIPRIMES: &str = include_str!("data/u128-semiprimes.tsv");
const U96_SEMIPRIMES: &str = include_str!("data/u96-semiprimes.tsv");

/// ψ₁₃ (Sorenson and Webster, 2015): below it, the strong test to the 13 prime bases 2 … 41 decides primality.
const PSI_13: u128 = 3_317_044_064_679_887_385_961_981;
const SW_BASES: [u64; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];

const PROBABLE: Primality = Primality::Probable(ProbableTest::Bpsw2021);

/// The rows of a frozen `.tsv` file: n and the remaining columns.
fn rows(text: &str) -> impl Iterator<Item = (u128, Vec<&str>)> {
    text.lines().map(|line| {
        let mut cols = line.split('\t');
        let n = cols.next().unwrap().parse().unwrap();
        (n, cols.collect())
    })
}

/// The isprime column of a frozen primality row.
fn frozen_prime(cols: &[&str]) -> bool {
    match cols[0] {
        "1" => true,
        "0" => false,
        other => panic!("bad isprime column {other}"),
    }
}

/// The smallest prime factor of n ≥ 2, by trial division.
fn smallest_factor(n: u64) -> u64 {
    (2..)
        .take_while(|d| d * d <= n)
        .find(|d| n.is_multiple_of(*d))
        .unwrap_or(n)
}

/// Whether odd n > 2 is a strong probable prime to `base`, in `BigInt` arithmetic.
fn strong_probable_prime(n: u128, base: u64) -> bool {
    let big_n = BigInt::from(n);
    let s = (n - 1).trailing_zeros();
    let d = BigInt::from((n - 1) >> s);
    let minus_one = BigInt::from(n - 1);
    let two = BigInt::from(2u64);
    let mut x = BigInt::from(base).mod_pow(&d, &big_n).unwrap();
    if x.is_one() || x == minus_one {
        return true;
    }
    for _ in 1..s {
        x = x.mod_pow(&two, &big_n).unwrap();
        if x == minus_one {
            return true;
        }
    }
    false
}

/// The strong test to the 13 bases 2 … 41, which decides primality below ψ₁₃.
fn sorenson_webster(n: u128) -> bool {
    assert!(n < PSI_13);
    if n < 2 {
        return false;
    }
    for p in SW_BASES.map(u128::from) {
        if n == p {
            return true;
        }
        if n.is_multiple_of(p) {
            return false;
        }
    }
    SW_BASES.iter().all(|&b| strong_probable_prime(n, b))
}

/// Checks a composite answer's witness independently.
fn check_witness(n: u128, witness: &Witness) {
    match witness {
        Witness::Factor(f) => {
            let f = f.to_u128().unwrap();
            assert!(1 < f && f < n && n.is_multiple_of(f), "{n}: factor {f}");
        }
        Witness::Base(b) => {
            assert_eq!(*b, 2, "{n}");
            assert!(!strong_probable_prime(n, 2), "{n}: base 2 passes");
        }
        // Only the Lucas part failed, so the base-2 test passed.
        Witness::Lucas => assert!(strong_probable_prime(n, 2), "{n}: base 2 fails"),
        Witness::Small => assert!(n < 2 || (n > 2 && n.is_multiple_of(2)), "{n}: not small"),
    }
}

/// Checks that `got` is the answer for n with the given primality, with a valid witness when composite.
fn check_answer(n: u128, prime: bool, got: &Primality) {
    match got {
        Primality::Probable(ProbableTest::Bpsw2021) => assert!(prime, "{n}: composite called probable"),
        Primality::Composite(witness) => {
            assert!(!prime, "{n}: prime called composite");
            check_witness(n, witness);
        }
        other => panic!("{n}: {other:?}"),
    }
}

/// Both functions' answers for a 64-bit n, which must agree.
fn both(n: u64) -> Primality {
    let a = is_prime_u64(n, &mut Unmetered);
    assert_eq!(is_prime_u128(u128::from(n), &mut Unmetered), a, "{n}");
    a
}

#[test]
fn small_cases() {
    for n in 0..=10_000u64 {
        let expected = if n < 2 || (n > 2 && n.is_multiple_of(2)) {
            Primality::Composite(Witness::Small)
        } else if smallest_factor(n) == n {
            PROBABLE
        } else {
            Primality::Composite(Witness::Factor(BigInt::from(smallest_factor(n))))
        };
        assert_eq!(both(n), expected, "{n}");
    }
}

#[test]
fn spsp2_all_composite() {
    let (mut lucas, mut squares, mut count) = (0, 0, 0);
    for n in SPSP2.lines().map(|line| line.parse::<u64>().unwrap()) {
        count += 1;
        let got = both(n);
        check_answer(n.into(), false, &got);
        // Every one passes the base-2 strong test, so none may be rejected by it.
        assert_ne!(got, Primality::Composite(Witness::Base(2)), "{n}");
        if got == Primality::Composite(Witness::Lucas) {
            lucas += 1;
        }
        // The squares of the Wieferich primes 1093 and 3511 pass base 2 and trial division to 2^10.
        if [1093u64 * 1093, 3511 * 3511].contains(&n) {
            assert_eq!(
                got,
                Primality::Composite(Witness::Factor(BigInt::from(n.isqrt()))),
                "{n}"
            );
            squares += 1;
        }
    }
    assert_eq!(count, 2314);
    assert_eq!(squares, 2);
    assert!(lucas > 0, "the Lucas part never decided");
}

#[test]
fn frozen_isprime() {
    let mut checked = 0;
    for data in [U64_RANDOM, U64_SMALL_RANDOM, U64_BOUNDARY] {
        for (n, cols) in rows(data).step_by(10) {
            let n64 = u64::try_from(n).unwrap();
            check_answer(n, frozen_prime(&cols), &both(n64));
            checked += 1;
        }
    }
    for data in [U128_RANDOM, U128_BOUNDARY] {
        for (n, cols) in rows(data).step_by(10) {
            check_answer(n, frozen_prime(&cols), &is_prime_u128(n, &mut Unmetered));
            checked += 1;
        }
    }
    assert_eq!(checked, 500 + 500 + 301 + 100 + 121);
}

/// Every semiprime row is composite, and its two factors (proved prime by PARI) are probable.
#[test]
fn frozen_semiprimes() {
    let mut primes = 0;
    for data in [U64_SEMIPRIMES, U96_SEMIPRIMES, U128_SEMIPRIMES] {
        for (n, cols) in rows(data) {
            check_answer(n, false, &is_prime_u128(n, &mut Unmetered));
            for factor in cols {
                let p: u64 = factor.parse().unwrap();
                assert_eq!(both(p), PROBABLE, "{p}");
                primes += 1;
            }
        }
    }
    assert_eq!(primes, 2 * (5000 + 1000 + 1000));
}

#[test]
fn carmichaels() {
    for n in [
        561u64,
        41041,
        825265,
        321197185,
        5394826801,
        232250619601,
        9746347772161,
    ] {
        let got = both(n);
        check_answer(n.into(), false, &got);
        assert_eq!(
            got,
            Primality::Composite(Witness::Factor(BigInt::from(smallest_factor(n)))),
            "{n}"
        );
    }
}

#[test]
fn bounds() {
    assert_eq!(both(u64::MAX - 58), PROBABLE);
    assert_eq!(
        both(u64::MAX),
        Primality::Composite(Witness::Factor(BigInt::from(3u64)))
    );
    assert_eq!(is_prime_u128((1 << 127) - 1, &mut Unmetered), PROBABLE);
    assert_eq!(
        is_prime_u128(u128::MAX, &mut Unmetered),
        Primality::Composite(Witness::Factor(BigInt::from(3u64)))
    );
    // u128::MAX − 158 is the largest prime below 2^128.
    assert_eq!(is_prime_u128(u128::MAX - 158, &mut Unmetered), PROBABLE);
    assert_eq!(
        is_prime_u128(1 << 64, &mut Unmetered),
        Primality::Composite(Witness::Small)
    );
    for n in [0u64, 1, 4, 6, u64::MAX - 1] {
        assert_eq!(both(n), Primality::Composite(Witness::Small), "{n}");
    }
    for n in [2u64, 3, 5, 1021, 1031] {
        assert_eq!(both(n), PROBABLE, "{n}");
    }
    // Squares of primes near 2^32 and 2^64 are composite by the square check.
    let p32 = 4_294_967_291u64;
    assert_eq!(
        both(p32 * p32),
        Primality::Composite(Witness::Factor(BigInt::from(p32)))
    );
    let p64 = u128::from(u64::MAX - 58);
    assert_eq!(
        is_prime_u128(p64 * p64, &mut Unmetered),
        Primality::Composite(Witness::Factor(BigInt::from(p64)))
    );
}

#[test]
fn sorenson_webster_cross_check() {
    let (mut checked64, mut checked128) = (0, 0);
    for data in [U64_RANDOM, U64_SMALL_RANDOM, U64_BOUNDARY, U64_SEMIPRIMES] {
        for (n, _) in rows(data) {
            let expected = sorenson_webster(n);
            assert_eq!(both(u64::try_from(n).unwrap()) == PROBABLE, expected, "{n}");
            checked64 += 1;
        }
    }
    for data in [U128_RANDOM, U128_BOUNDARY, U128_SEMIPRIMES, U96_SEMIPRIMES] {
        for (n, _) in rows(data).filter(|&(n, _)| n < PSI_13) {
            let expected = sorenson_webster(n);
            assert_eq!(is_prime_u128(n, &mut Unmetered) == PROBABLE, expected, "{n}");
            checked128 += 1;
        }
    }
    assert_eq!(checked64, 5000 + 5000 + 3007 + 5000);
    // The boundary rows at 2^64 (j ≥ 0), 2^80 and 2^81 lie below ψ₁₃ ≈ 2^81.46; the next set starts at 2^82.
    assert_eq!(checked128, 101 + 2 * 201);
}

/// The frozen sets agree with the 13-base test, so the oracle and the data check each other.
#[test]
fn frozen_data_agrees_with_sorenson_webster() {
    for data in [U64_RANDOM, U64_SMALL_RANDOM, U64_BOUNDARY, U128_BOUNDARY] {
        for (n, cols) in rows(data).filter(|&(n, _)| n < PSI_13).step_by(7) {
            assert_eq!(sorenson_webster(n), frozen_prime(&cols), "{n}");
        }
    }
}

/// What a counting meter records for one call.
fn counted(n: u128) -> (Primality, Counting) {
    let mut meter = Counting::default();
    let got = match u64::try_from(n) {
        Ok(n) => is_prime_u64(n, &mut meter),
        Err(_) => is_prime_u128(n, &mut meter),
    };
    (got, meter)
}

fn run_with(n: u128, mut budget: Budget) -> Primality {
    match u64::try_from(n) {
        Ok(n) => is_prime_u64(n, &mut budget),
        Err(_) => is_prime_u128(n, &mut budget),
    }
}

#[test]
fn work_counts() {
    // (n, work, words): 2·bits(n) products before the base-2 test and 6·bits(n) before the Lucas test, at 1 unit
    // per 64-bit product and 4 per 128-bit product; nothing for trial division or the square check.
    let cases: [(u128, u64, u64); 9] = [
        (561, 0, 0),
        (1093 * 1093, 0, 0),
        (1031 * 1033, 2 * 21, 1),
        (2_284_453, 8 * 22, 2),
        (u128::from(u64::MAX - 58), 8 * 64, 2),
        ((1 << 127) - 1, 8 * 127 * 4, 4),
        (u128::from(u64::MAX - 58) * ((1 << 61) - 1), 2 * 125 * 4, 2),
        // Trial division proves primes below 1031^2 = 1,062,961 (the loop stops once p^2 > n): no charge.
        (1_000_003, 0, 0),
        // Above 1021^2 the full test runs.
        (1_048_583, 8 * 21, 2),
    ];
    for (n, work, words) in cases {
        let (got, meter) = counted(n);
        assert_eq!((meter.work, meter.words), (work, words), "{n}: {got:?}");
    }
    // Below 2^64, the 128-bit test runs the 64-bit one, at 64-bit costs.
    let mut meter = Counting::default();
    assert_eq!(is_prime_u128(1_048_583, &mut meter), PROBABLE);
    assert_eq!((meter.work, meter.words), (8 * 21, 2));
    assert_eq!(counted(1031 * 1033).0, Primality::Composite(Witness::Base(2)));
    assert_eq!(counted(2_284_453).0, Primality::Composite(Witness::Lucas));
    assert_eq!(
        counted(u128::from(u64::MAX - 58) * ((1 << 61) - 1)).0,
        Primality::Composite(Witness::Base(2))
    );
}

#[test]
fn budgets_stop_cleanly_at_every_point() {
    let cases: [u128; 10] = [
        561,
        1031 * 1033,
        2_284_453,
        1_000_003,
        1_048_583,
        u128::from(u64::MAX - 58),
        (1 << 127) - 1,
        u128::MAX - 158,
        u128::from(u64::MAX - 58) * ((1 << 61) - 1),
        1 << 100,
    ];
    for n in cases {
        let (answer, full) = counted(n);
        // A budget of exactly the counted work and words completes with the same answer.
        let exact = Budget {
            work_left: full.work,
            words_left: full.words,
        };
        assert_eq!(run_with(n, exact), answer, "{n}");
        // The charges are 2·bits(n) and 6·bits(n) products (one word each at 64 bits, two at 128), so a run with two
        // charges spent a quarter of its work on the first. Every smaller work budget stops with an effort record
        // holding exactly the charges it accepted, which never falls as the budget grows.
        let words_per_charge = if n >> 64 == 0 { 1 } else { 2 };
        let first = if full.words == 2 * words_per_charge {
            full.work / 4
        } else {
            full.work
        };
        let mut last_work = 0;
        for work_left in 0..full.work {
            let budget = Budget {
                work_left,
                words_left: u64::MAX,
            };
            let expected = if work_left >= first { first } else { 0 };
            match run_with(n, budget) {
                Primality::Undecided(Effort {
                    stop: Some(Stop::Work),
                    work,
                    ledger,
                }) => {
                    assert_eq!(work, expected, "{n} {work_left}");
                    assert!(work >= last_work && ledger.is_empty(), "{n} {work_left}");
                    last_work = work;
                }
                other => panic!("{n} with {work_left} work: {other:?}"),
            }
        }
        // One word less stops on memory at the last charge, with the work of the charges before it.
        let before_last = if full.words == 2 * words_per_charge { first } else { 0 };
        if full.words > 0 {
            let short = Budget {
                work_left: u64::MAX,
                words_left: full.words - 1,
            };
            match run_with(n, short) {
                Primality::Undecided(Effort {
                    stop: Some(Stop::Memory),
                    work,
                    ledger,
                }) => assert!(work == before_last && ledger.is_empty(), "{n}: {work}"),
                other => panic!("{n} one word short: {other:?}"),
            }
        }
    }
}
