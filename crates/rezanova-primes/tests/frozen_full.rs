// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Every row of every frozen data file (`tests/data/`, formats in its README) through the public functions:
//! `is_prime_*`, `factor_*` (each prime proved and checked) and `prove_*`. The other test files use every 10th
//! row; this one uses all of them, so it is ignored in the unoptimized run and the optimized CI step runs it
//! (`cargo test --release -p rezanova-primes -- --include-ignored`, "primes, frozen data, optimized").
//!
//! Every row factors completely at the tuned caps (Task 11). [`UNSPLIT`] pins the rows that do not: it is empty, and
//! the test checks that the computed list equals it, so a row that stops splitting shows up here rather than being
//! skipped. Whatever the list, each row's answer is checked for honesty first (the factors multiply back to n, every
//! proved factor's certificate checks, and a part left over is `Composite` with no refusal).

use rezanova_bigint::BigInt;
use rezanova_primes::{
    Counting, FactorStatus, Factorization, Primality, ProbableTest, Unmetered, Witness, check, factor_u64, factor_u128,
    is_prime_u64, is_prime_u128, prove_u64, prove_u128,
};

const SPSP2: &str = include_str!("data/spsp2-below-2^32.txt");
const U64_RANDOM: &str = include_str!("data/u64-random.tsv");
const U64_SMALL_RANDOM: &str = include_str!("data/u64-small-random.tsv");
const U64_BOUNDARY: &str = include_str!("data/u64-boundary.tsv");
const U64_SEMIPRIMES: &str = include_str!("data/u64-semiprimes.tsv");
const U96_SEMIPRIMES: &str = include_str!("data/u96-semiprimes.tsv");
const U128_RANDOM: &str = include_str!("data/u128-random.tsv");
const U128_BOUNDARY: &str = include_str!("data/u128-boundary.tsv");
const U128_SEMIPRIMES: &str = include_str!("data/u128-semiprimes.tsv");

/// The frozen rows whose factorization the cascade leaves unsplit, ascending. Empty since Task 11 raised tiny ECM's
/// cap to 384 curves: the five 128-bit semiprimes a cap of 200 left unsplit need 237 to 353 curves. The cascade is
/// deterministic, so the list is the same on every platform.
const UNSPLIT: [u128; 0] = [];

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

/// The answer's honesty, whatever else: the factors multiply back to n, each proved factor has a certificate for
/// that factor which the checker accepts, no part is labelled probable (this run has no budget), and an open part
/// is `Composite` with no refusal. Whether n is fully factored is returned.
fn honest(n: u128, f: &Factorization) -> bool {
    assert_eq!(f.product(), BigInt::from(n), "{n}: the factors do not multiply back");
    let mut complete = true;
    for x in &f.factors {
        match &x.status {
            FactorStatus::Prime(c) => {
                assert_eq!(c.prime(), Some(&x.value), "{n}");
                assert!(check(c), "{n}: {}", c.to_text());
            }
            FactorStatus::Composite(effort) => {
                assert_eq!(effort.stop, None, "{n}: {}", x.value);
                assert!(!effort.ledger.is_empty(), "{n}: {}", x.value);
                // Left unsplit, so it must really be composite.
                let value = x.value.to_u128().unwrap();
                assert!(
                    matches!(is_prime_u128(value, &mut Unmetered), Primality::Composite(_)),
                    "{n}: {value} is labelled composite"
                );
                complete = false;
            }
            other => panic!("{n}: {} is {other:?}", x.value),
        }
    }
    complete
}

/// Factors n with both functions when it fits a `u64` (answers and work must agree).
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

/// The prime test with both functions when n fits a `u64`; they must agree.
fn is_prime(n: u128) -> Primality {
    let answer = is_prime_u128(n, &mut Unmetered);
    if let Ok(small) = u64::try_from(n) {
        assert_eq!(is_prime_u64(small, &mut Unmetered), answer, "{n}");
    }
    answer
}

/// `prove_*` on a prime n: a certificate that names n and checks.
fn prove_prime(n: u128) {
    let answer = prove_u128(n, &mut Unmetered);
    if let Ok(small) = u64::try_from(n) {
        assert_eq!(prove_u64(small, &mut Unmetered), answer, "{n}");
    }
    let Primality::Prime(c) = answer else {
        panic!("{n}: {answer:?}");
    };
    assert_eq!(c.prime(), Some(&BigInt::from(n)), "{n}");
    assert!(check(&c), "{n}: {}", c.to_text());
}

/// The answers for a composite n: not prime, by the prime test and by the proof, with the same witness.
fn composite(n: u128) {
    let Primality::Composite(witness) = is_prime(n) else {
        panic!("{n}: composite called prime");
    };
    if let Witness::Factor(p) = &witness {
        let p = p.to_u128().unwrap();
        assert!(1 < p && p < n && n.is_multiple_of(p), "{n}: factor {p}");
    }
    assert_eq!(prove_u128(n, &mut Unmetered), Primality::Composite(witness), "{n}");
}

/// Runs the rows of a frozen file in the format `n isprime factorization`: every row through the three functions.
/// The rows whose factorization is left unsplit are appended to `unsplit`.
fn primality_rows(text: &str, unsplit: &mut Vec<u128>) -> usize {
    let mut rows = 0;
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let n: u128 = cols[0].parse().unwrap();
        let prime = match cols[1] {
            "1" => true,
            "0" => false,
            other => panic!("{n}: bad isprime column {other}"),
        };
        if prime {
            assert_eq!(is_prime(n), Primality::Probable(ProbableTest::Bpsw2021), "{n}");
            prove_prime(n);
        } else {
            composite(n);
        }
        let f = factor(n);
        if honest(n, &f) {
            assert_eq!(render(&f), cols[2], "{n}");
        } else {
            unsplit.push(n);
        }
        rows += 1;
    }
    rows
}

/// Runs the rows of a semiprime file (`n p q`): composite, and factored into p and q (p² when p = q).
fn semiprime_rows(text: &str, unsplit: &mut Vec<u128>) -> usize {
    let mut rows = 0;
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let n: u128 = cols[0].parse().unwrap();
        let (p, q): (u128, u128) = (cols[1].parse().unwrap(), cols[2].parse().unwrap());
        assert_eq!(p * q, n, "{n}");
        composite(n);
        let f = factor(n);
        if honest(n, &f) {
            let expected = if p == q { format!("{p}^2") } else { format!("{p}*{q}") };
            assert_eq!(render(&f), expected, "{n}");
        } else {
            unsplit.push(n);
        }
        rows += 1;
    }
    rows
}

/// The 2,314 base-2 strong pseudoprimes below 2^32: composite, and factored completely.
fn spsp2_rows(unsplit: &mut Vec<u128>) -> usize {
    let mut rows = 0;
    for line in SPSP2.lines() {
        let n: u128 = line.parse().unwrap();
        composite(n);
        let f = factor(n);
        if !honest(n, &f) {
            unsplit.push(n);
        }
        rows += 1;
    }
    rows
}

#[test]
#[ignore = "every frozen row, 128-bit factoring included: run by the optimized CI step (--release --include-ignored)"]
fn frozen_full() {
    let mut unsplit = Vec::new();
    let mut rows = 0;
    for (text, count) in [
        (U64_RANDOM, 5000),
        (U64_SMALL_RANDOM, 5000),
        (U64_BOUNDARY, 3007),
        (U128_RANDOM, 1000),
        (U128_BOUNDARY, 1206),
    ] {
        let done = primality_rows(text, &mut unsplit);
        assert_eq!(done, count);
        rows += done;
    }
    for (text, count) in [(U64_SEMIPRIMES, 5000), (U96_SEMIPRIMES, 1000), (U128_SEMIPRIMES, 1000)] {
        let done = semiprime_rows(text, &mut unsplit);
        assert_eq!(done, count);
        rows += done;
    }
    let done = spsp2_rows(&mut unsplit);
    assert_eq!(done, 2314);
    rows += done;
    assert_eq!(rows, 5000 + 5000 + 3007 + 1000 + 1206 + 5000 + 1000 + 1000 + 2314);
    unsplit.sort_unstable();
    assert_eq!(
        unsplit, UNSPLIT,
        "the rows left unsplit changed: update UNSPLIT if the caps changed on purpose"
    );
}
