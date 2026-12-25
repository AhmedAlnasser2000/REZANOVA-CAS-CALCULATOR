// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Strengthened BPSW on `BigInt` (PRIMES2, `big/prime.rs`), against PARI's frozen `ispseudoprime` verdicts, the word
//! test across the 2^128 boundary, and the meter. The three Lucas checks are tested one by one beside their code.

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;
use rezanova_primes::{
    Budget, Counting, Meter, Primality, ProbableTest, Stop, Unmetered, Witness, is_prime, is_prime_u128,
};

const BPSW_150: &str = include_str!("data/big/bpsw-150.tsv");
const BPSW_300: &str = include_str!("data/big/bpsw-300.tsv");
const BPSW_600: &str = include_str!("data/big/bpsw-600.tsv");
const BPSW_1000: &str = include_str!("data/big/bpsw-1000.tsv");
const SPECIAL: &str = include_str!("data/big/special.tsv");

const PROBABLE: Primality = Primality::Probable(ProbableTest::Bpsw2021);
const SMALL: Primality = Primality::Composite(Witness::Small);

fn int(text: &str) -> BigInt {
    BigInt::from_str_decimal(text).unwrap()
}

/// 2^k + j.
fn power_plus(k: u64, j: i64) -> BigInt {
    &BigInt::ONE.shl(k) + &BigInt::from(j)
}

fn answer(n: &BigInt) -> Primality {
    is_prime(n, &mut Unmetered)
}

/// A witness `Factor(f)` must be a non-trivial factor.
fn check_witness(n: &BigInt, got: &Primality) {
    if let Primality::Composite(Witness::Factor(f)) = got {
        assert!(*f > BigInt::ONE && f < n && (n % f).is_zero(), "{f} of {n}");
    }
}

/// Every row's answer matches PARI's `ispseudoprime`, and a number PARI shows composite is never passed.
fn frozen(text: &str) {
    let mut rows = 0;
    for line in text.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        let (n, kind) = (int(cols[0]), cols[1]);
        let got = answer(&n);
        match cols[2] {
            "1" => assert_eq!(got, PROBABLE, "{kind} {n}"),
            "0" => assert!(matches!(got, Primality::Composite(_)), "{kind} {n}: {got:?}"),
            other => panic!("bad ispseudoprime column {other}"),
        }
        if cols[3] == "0" {
            assert!(matches!(got, Primality::Composite(_)), "{kind} {n}: {got:?}");
        }
        check_witness(&n, &got);
        rows += 1;
    }
    assert_eq!(rows, 150);
}

#[test]
fn frozen_big_bpsw() {
    frozen(BPSW_150);
    frozen(BPSW_300);
}

#[test]
#[ignore = "600 and 1,000 digits: run by the optimized CI step"]
fn frozen_big_bpsw_large() {
    frozen(BPSW_600);
    frozen(BPSW_1000);
}

#[test]
fn boundary_answers() {
    // Below 2^128: the word test, with its work and words.
    for n in [
        u128::MAX,
        u128::MAX - 158,
        u128::MAX - 172,
        u128::MAX - 2,
        u128::MAX - 1,
    ] {
        let (mut big, mut word) = (Counting::default(), Counting::default());
        let got = is_prime(&BigInt::from(n), &mut big);
        assert_eq!(got, is_prime_u128(n, &mut word), "{n}");
        assert_eq!((big.work, big.words), (word.work, word.words), "{n}");
    }
    // 2^128 − 159 is the largest prime below 2^128; 2^128 − 1 = 3·5·17·….
    assert_eq!(answer(&power_plus(128, -159)), PROBABLE);
    assert_eq!(
        answer(&power_plus(128, -1)),
        Primality::Composite(Witness::Factor(int("3")))
    );
    // Above it: 2^128 + 51 is the smallest prime, and 2^128 + 1 = F7 is a base-2 strong pseudoprime.
    assert_eq!(answer(&power_plus(128, 51)), PROBABLE);
    assert_eq!(answer(&power_plus(128, 1)), Primality::Composite(Witness::Lucas));
    // Every other number from 2^128 to 2^128 + 50 is composite (PARI's `nextprime(2^128)` is 2^128 + 51).
    for j in 0..51 {
        let n = power_plus(128, j);
        let got = answer(&n);
        assert!(matches!(got, Primality::Composite(_)), "2^128 + {j}: {got:?}");
        check_witness(&n, &got);
    }
}

#[test]
fn degenerate_inputs() {
    for n in [
        BigInt::ZERO,
        BigInt::ONE,
        int("-7"),
        -&power_plus(128, 51),
        power_plus(200, 0),
        power_plus(200, 2),
    ] {
        assert_eq!(answer(&n), SMALL, "{n}");
    }
    let n = power_plus(130, 1);
    let got = answer(&n);
    assert!(matches!(got, Primality::Composite(_)), "{got:?}");
    check_witness(&n, &got);
    // The square and cube of the frozen 70-digit prime.
    let row = SPECIAL
        .lines()
        .find(|line| line.split('\t').nth(1) == Some("random(70)"))
        .unwrap();
    let p = int(row.split('\t').next().unwrap());
    assert_eq!(answer(&p), PROBABLE);
    assert_eq!(answer(&(&p * &p)), Primality::Composite(Witness::Factor(p.clone())));
    // The test has no perfect-power step, so a cube is rejected by the base-2 test.
    assert_eq!(answer(&(&(&p * &p) * &p)), Primality::Composite(Witness::Base(2)));
}

/// Above 2^128 trial division takes the primes below 2^10 only: 1021 is found, and 1031 is left to the strong test.
#[test]
fn trial_division_witnesses_above_2_128() {
    // PARI's `nextprime(2^130)`.
    let q = int("1361129467683753853853498429727072845993");
    let factor = |f: &str| Primality::Composite(Witness::Factor(int(f)));
    assert_eq!(answer(&(&int("3") * &power_plus(128, 51))), factor("3"));
    assert_eq!(answer(&(&int("1021") * &q)), factor("1021"));
    assert_eq!(answer(&(&int("1031") * &q)), Primality::Composite(Witness::Base(2)));
}

/// The first frozen 150-digit row of the kind with the given `ispseudoprime` verdict.
fn first(kind: &str, verdict: &str) -> BigInt {
    let row = BPSW_150.lines().find(|line| {
        let cols: Vec<&str> = line.split('\t').collect();
        cols[1] == kind && cols[2] == verdict
    });
    int(row.unwrap().split('\t').next().unwrap())
}

#[test]
fn big_work_repeats() {
    for n in [
        power_plus(128, 51),
        first("prime", "1"),
        first("semiprime", "0"),
        first("spsp2", "0"),
    ] {
        let runs: Vec<(Primality, u64, u64)> = (0..3)
            .map(|_| {
                let mut meter = Counting::default();
                let got = is_prime(&n, &mut meter);
                (got, meter.work, meter.words)
            })
            .collect();
        assert!(runs[0].1 > 0 && runs[0].2 > 0);
        assert_eq!(runs[0], runs[1]);
        assert_eq!(runs[0], runs[2]);
    }
    // The same figures on both digit sizes. n = 2^128 + 51 has 3 words and D = 5: trial division 171·3, the square
    // root 162, the base-2 power 259·9, two Jacobi symbols 9 each, and a chain of 393 products at 18
    // (n + 1 = 4·(2^126 + 13), P = 5).
    let mut meter = Counting::default();
    assert_eq!(is_prime(&power_plus(128, 51), &mut meter), PROBABLE);
    assert_eq!(meter.work, 513 + 162 + 2331 + 2 * 9 + 393 * 18);
    assert_eq!(meter.words, 1 + 4 + 12 + 2 + 12);
}

/// 1021# + 1, a 428-digit probable prime (PARI's `ispseudoprime`): (n/q) = 1 for every odd prime q ≤ 1021, so no
/// |D| below 1031 has (D/n) = −1, and D = −1031.
#[test]
fn a_primorial_prime_needs_d_past_1024() {
    let mut n = BigInt::ONE;
    for p in 2..=1021u64 {
        if (2..).take_while(|d| d * d <= p).all(|d| p % d != 0) {
            n = &n * &BigInt::from(p);
        }
    }
    let n = &n + &BigInt::ONE;
    assert_eq!(n.bit_len(), 1420);
    let mut meter = Counting::default();
    assert_eq!(is_prime(&n, &mut meter), PROBABLE);
    // 23 words: trial division 171·23, the square root 23·23·2·12, the base-2 power 2841·529, 515 Jacobi symbols of
    // 529 (514 tries and Euler's), and a chain of 5,726 products at 1,058 (P = 1, Q = 258).
    assert_eq!(
        meter.work,
        171 * 23 + 23 * 23 * 2 * 12 + 2841 * 529 + 515 * 529 + 5726 * 1058
    );
    assert_eq!(meter.work, 7_850_061);
    assert_eq!(meter.words, 735);
}

/// Records every charge.
#[derive(Default)]
struct Charges(Vec<Cost>);

impl Meter for Charges {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        self.0.push(cost);
        Ok(())
    }
}

/// A budget short at any one charge gives `Undecided` with that stop and the work paid before it, never a verdict.
#[test]
fn refusal_is_never_a_verdict() {
    for n in [power_plus(128, 51), first("prime", "1"), power_plus(128, 1)] {
        let mut charges = Charges::default();
        let full = is_prime(&n, &mut charges);
        let (mut work, mut words) = (0, 0);
        for cost in &charges.0 {
            for (budget, stop) in [
                (
                    Budget {
                        work_left: work + cost.work - 1,
                        words_left: u64::MAX,
                    },
                    Stop::Work,
                ),
                (
                    Budget {
                        work_left: u64::MAX,
                        words_left: words + cost.words - 1,
                    },
                    Stop::Memory,
                ),
            ] {
                let mut budget = budget;
                match is_prime(&n, &mut budget) {
                    Primality::Undecided(effort) => assert_eq!((effort.stop, effort.work), (Some(stop), work)),
                    other => panic!("{n}: {other:?}"),
                }
            }
            work += cost.work;
            words += cost.words;
        }
        let mut budget = Budget {
            work_left: work,
            words_left: words,
        };
        assert_eq!(is_prime(&n, &mut budget), full);
    }
}
