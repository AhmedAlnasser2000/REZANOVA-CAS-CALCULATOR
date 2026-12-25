// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! `prove_bases_u64` and `prove_bases_u128` (PRIMES2 Task 7c) and the checker's `strong-bases` step, which rests on
//! Sorenson and Webster, "Strong pseudoprimes to twelve prime bases", *Math. Comp.* 86 (2017): below ψ13 the strong
//! tests to the thirteen prime bases 2 to 41 decide primality.

use std::collections::BTreeSet;

use rezanova_bigint::BigInt;
use rezanova_primes::cert::{Certificate, NMinus1, Node};
use rezanova_primes::{
    Budget, Counting, Primality, Stop, Stream, Unmetered, Witness, check, is_prime_u64, is_prime_u128, prove_bases_u64,
    prove_bases_u128, prove_u64, prove_u128,
};

const SPSP2: &str = include_str!("data/spsp2-below-2^32.txt");

/// The smallest composite that passes the strong test to all thirteen bases.
const PSI_13: u128 = 3_317_044_064_679_887_385_961_981;

/// The smallest composite that passes it to the twelve bases 2 to 37; it fails base 41 (confirmed with PARI/GP:
/// 399165290221 · 798330580441).
const PSI_12: u128 = 318_665_857_834_031_151_167_461;

/// The smallest prime above ψ13 (PARI/GP).
const PRIME_ABOVE_PSI_13: u128 = 3_317_044_064_679_887_385_962_123;

fn strong_bases(p: u128) -> Certificate {
    Certificate {
        nodes: vec![Node::StrongBases { p: BigInt::from(p) }],
    }
}

fn trial_prime(n: u64) -> bool {
    n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
}

fn is_prime_verdict(answer: &Primality, n: u128) -> bool {
    match answer {
        Primality::Prime(c) => {
            assert!(check(c), "{n}: certificate refused");
            assert_eq!(c.prime(), Some(&BigInt::from(n)), "{n}");
            true
        }
        Primality::Composite(_) => false,
        other => panic!("{n}: {other:?}"),
    }
}

fn agrees_u64(n: u64) {
    let got = prove_bases_u64(n, &mut Unmetered);
    let prime = is_prime_verdict(&got, n.into());
    assert_eq!(prime, is_prime_verdict(&prove_u64(n, &mut Unmetered), n.into()), "{n}");
    match &got {
        // One step: `small` below 2^16, `strong-bases` above.
        Primality::Prime(c) if n < 1 << 16 => assert_eq!(*c, prove_u64_certificate(n), "{n}"),
        Primality::Prime(c) => assert_eq!(*c, strong_bases(n.into()), "{n}"),
        _ => assert_eq!(got, is_prime_u64(n, &mut Unmetered), "{n}"),
    }
}

fn prove_u64_certificate(n: u64) -> Certificate {
    match prove_u64(n, &mut Unmetered) {
        Primality::Prime(c) => c,
        other => panic!("{n}: {other:?}"),
    }
}

/// A seeded value of a seeded bit length up to `bits`, odd for three draws in four.
fn seeded(s: &mut Stream, bits: u64) -> u128 {
    let wide = (u128::from(s.next_u64()) << 64) | u128::from(s.next_u64());
    let n = wide >> (128 - (1 + s.below(bits)));
    if s.below(4) == 0 { n } else { n | 1 }
}

#[test]
fn bases_agree_with_pratt() {
    for n in (0..100_000).filter(|&n| trial_prime(n)) {
        agrees_u64(n);
    }
    let mut s = Stream::new(&[0x5EED], 7, 0);
    let mut primes = 0;
    for _ in 0..20_000 {
        let n = seeded(&mut s, 64) as u64;
        agrees_u64(n);
        primes += u32::from(matches!(prove_bases_u64(n, &mut Unmetered), Primality::Prime(_)));
    }
    assert!(primes > 1000, "{primes}");
    let mut s = Stream::new(&[0x5EED], 7, 1);
    let mut primes = 0;
    for _ in 0..2000 {
        // Below 2^81 < ψ13.
        let n = seeded(&mut s, 81);
        let got = prove_bases_u128(n, &mut Unmetered);
        let prime = is_prime_verdict(&got, n);
        assert_eq!(prime, is_prime_verdict(&prove_u128(n, &mut Unmetered), n), "{n}");
        match &got {
            Primality::Prime(c) if n >= 1 << 16 => {
                assert_eq!(*c, strong_bases(n), "{n}");
                primes += 1;
            }
            Primality::Prime(_) => {}
            _ => assert_eq!(got, is_prime_u128(n, &mut Unmetered), "{n}"),
        }
    }
    assert!(primes > 40, "{primes}");
}

#[test]
fn bases_edges() {
    // Around 41, 2^16 and 1021², the bounds of trial division, and the largest inputs of each width.
    for n in (0..200)
        .chain((1 << 16) - 200..(1 << 16) + 200)
        .chain(1021 * 1021 - 200..1021 * 1021 + 200)
        .chain(u64::MAX - 200..=u64::MAX)
    {
        agrees_u64(n);
    }
    for n in PSI_13 - 400..PSI_13 {
        let got = prove_bases_u128(n, &mut Unmetered);
        if is_prime_verdict(&got, n) {
            assert_eq!(got, Primality::Prime(strong_bases(n)));
        } else {
            assert_eq!(got, is_prime_u128(n, &mut Unmetered), "{n}");
        }
    }
}

#[test]
fn bases_composites() {
    let mut inputs: Vec<u64> = vec![561, 1105, 1729, 2465, 2821, 6601, 8911, 41_041, 825_265, 321_197_185];
    inputs.extend(SPSP2.lines().map(|line| line.parse::<u64>().unwrap()));
    // p·(2p − 1), with both prime, from below 1021² up to 64 bits.
    for start in [3u64, 1000, 100_000, 3_000_000_000] {
        let found: Vec<u64> = (start..)
            .filter(|&p| trial_prime(p) && trial_prime(2 * p - 1))
            .take(10)
            .map(|p| p * (2 * p - 1))
            .collect();
        inputs.extend(found);
    }
    for n in inputs {
        let expected = is_prime_u64(n, &mut Unmetered);
        assert!(matches!(expected, Primality::Composite(_)), "{n}");
        assert_eq!(prove_bases_u64(n, &mut Unmetered), expected, "{n}");
        assert_eq!(prove_bases_u128(n.into(), &mut Unmetered), expected, "{n}");
        assert!(!check(&strong_bases(n.into())), "{n}");
    }
    // ψ12 passes base 2 and the Lucas part refuses it, while base 41 is the first of the thirteen that does.
    let expected = is_prime_u128(PSI_12, &mut Unmetered);
    assert_eq!(expected, Primality::Composite(Witness::Lucas));
    assert_eq!(prove_bases_u128(PSI_12, &mut Unmetered), expected);
}

#[test]
fn checker_agrees_with_trial_division() {
    // The `strong-bases` step alone, for every p below 20,000: accepted exactly for the primes above 41.
    for n in 0..20_000 {
        assert_eq!(check(&strong_bases(n.into())), n > 41 && trial_prime(n), "{n}");
    }
}

#[test]
fn bases_forgeries() {
    // ψ13 passes all thirteen tests: only the bound refuses it, and likewise the primes from ψ13 up.
    for p in [
        PSI_13,
        PSI_13 + 2,
        PRIME_ABOVE_PSI_13,
        (1 << 89) - 1,
        (1 << 127) - 1,
        u128::MAX - 158,
        u128::MAX,
    ] {
        assert!(!check(&strong_bases(p)), "{p}");
    }
    for p in [
        PSI_12,
        41,
        37,
        9,
        2,
        1,
        0,
        44,
        65_536,
        43 * 47,
        3 * 1_000_003,
        PSI_12 - 1,
    ] {
        assert!(!check(&strong_bases(p)), "{p}");
    }
    let negative = Node::StrongBases {
        p: &BigInt::ZERO - &BigInt::from(43u64),
    };
    assert!(!check(&Certificate { nodes: vec![negative] }));
    // The same step shape on primes is accepted.
    for p in [43u128, 47, 65_537, (1 << 61) - 1, (1 << 81) - 51] {
        let prime = matches!(is_prime_u128(p, &mut Unmetered), Primality::Probable(_));
        assert_eq!(check(&strong_bases(p)), prime, "{p}");
    }
}

#[test]
fn later_steps_cite_strong_bases() {
    // q ≥ 2^16 with p = 2q + 1 prime: a `pocklington` step on p cites the `strong-bases` step for q.
    let q = (65_537u64..)
        .find(|&q| trial_prime(q) && trial_prime(2 * q + 1))
        .unwrap();
    let p = BigInt::from(2 * q + 1);
    let cited = Node::StrongBases { p: BigInt::from(q) };
    let step = |a: u64| Node::Pocklington {
        p: p.clone(),
        minus: NMinus1 {
            factors: vec![(BigInt::from(2u64), 1), (BigInt::from(q), 1)],
            witnesses: vec![BigInt::from(a); 2],
            bound: None,
        },
    };
    let a = (2..50)
        .find(|&a| {
            check(&Certificate {
                nodes: vec![cited.clone(), step(a)],
            })
        })
        .expect("a witness");
    // Without the cited step, q has no proof.
    assert!(!check(&Certificate { nodes: vec![step(a)] }));
    // A `strong-bases` step that no later step cites is refused, as any uncited step is.
    let other = Node::StrongBases { p: BigInt::from(43u64) };
    assert!(!check(&Certificate {
        nodes: vec![other, cited, step(a)],
    }));
}

#[test]
fn bases_above_psi13() {
    for n in [
        PRIME_ABOVE_PSI_13,
        (1 << 89) - 1,
        (1 << 127) - 1,
        u128::MAX - 158,
        PSI_13,
        PSI_13 + 2,
        u128::MAX,
    ] {
        let (mut by_bases, mut by_pratt) = (Counting::default(), Counting::default());
        let expected = prove_u128(n, &mut by_pratt);
        assert_eq!(prove_bases_u128(n, &mut by_bases), expected, "{n}");
        assert_eq!((by_bases.work, by_bases.words), (by_pratt.work, by_pratt.words), "{n}");
    }
}

/// The first `count` seeded primes with the top bit of 64 set.
fn seeded_primes(count: usize) -> BTreeSet<u64> {
    let mut s = Stream::new(&[0x5EED], 7, 2);
    let mut primes = BTreeSet::new();
    while primes.len() < count {
        let n = s.next_u64() | (1 << 63) | 1;
        if matches!(is_prime_u64(n, &mut Unmetered), Primality::Probable(_)) {
            primes.insert(n);
        }
    }
    primes
}

#[test]
fn bases_refusal() {
    // A prime below 1021², one of 64 bits, one of 81, and two base-2 strong pseudoprimes, 2251·11251 and ψ12.
    for n in [65_537u128, (1 << 64) - 59, (1 << 81) - 51, 25_326_001, PSI_12] {
        let mut total = Counting::default();
        let answer = prove_bases_u128(n, &mut total);
        for work_left in [0, total.work / 2, total.work - 1] {
            let mut budget = Budget {
                work_left,
                words_left: u64::MAX,
            };
            match prove_bases_u128(n, &mut budget) {
                Primality::Undecided(effort) => {
                    assert_eq!(effort.stop, Some(Stop::Work), "{n}");
                    assert!(effort.work <= work_left, "{n}");
                }
                other => panic!("{n} with {work_left} of {}: {other:?}", total.work),
            }
        }
        let mut budget = Budget {
            work_left: total.work,
            words_left: u64::MAX,
        };
        assert_eq!(prove_bases_u128(n, &mut budget), answer, "{n}");
    }
    let mut none = Budget {
        work_left: 0,
        words_left: u64::MAX,
    };
    assert!(matches!(prove_bases_u64(65_537, &mut none), Primality::Undecided(_)));
}

#[test]
fn bases_work() {
    // Thirteen strong tests of 2·bits products each, at 1 unit a product at 64 bits and 4 at 128; no Lucas part.
    for (n, work) in [
        (65_537u128, 13 * 2 * 17),
        ((1 << 61) - 1, 13 * 2 * 61),
        ((1 << 64) - 59, 13 * 2 * 64),
        ((1 << 81) - 51, 4 * 13 * 2 * 81),
    ] {
        let mut meter = Counting::default();
        assert_eq!(
            prove_bases_u128(n, &mut meter),
            Primality::Prime(strong_bases(n)),
            "{n}"
        );
        assert_eq!(meter.work, work, "{n}");
    }
}

#[test]
fn bases_work_repeats() {
    for n in [65_537u128, (1 << 64) - 59, (1 << 81) - 51, PSI_12, 25_326_001] {
        let run = || {
            let mut meter = Counting::default();
            let answer = prove_bases_u128(n, &mut meter);
            (answer, meter.work, meter.words)
        };
        let first = run();
        assert_eq!(run(), first, "{n}");
        assert_eq!(run(), first, "{n}");
    }
}

#[test]
fn bases_cheaper_than_pratt() {
    let (mut by_bases, mut by_pratt) = (Counting::default(), Counting::default());
    for n in seeded_primes(100) {
        assert_eq!(
            prove_bases_u64(n, &mut by_bases),
            Primality::Prime(strong_bases(n.into()))
        );
        assert!(matches!(prove_u64(n, &mut by_pratt), Primality::Prime(_)));
    }
    println!(
        "prove_bases_u64 {} work, prove_u64 {} work",
        by_bases.work, by_pratt.work
    );
    assert!(by_bases.work < by_pratt.work, "{} {}", by_bases.work, by_pratt.work);
}
