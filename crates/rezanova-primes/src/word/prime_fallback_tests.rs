// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Tests of what `word/prime.rs` does when Selfridge's search finds no D (tests only, never built into the library).
//! No known input reaches that case, so the tests call `strong_bases` directly and cut the search short with a bound
//! of 2^[`NO_D`], below its first candidate, D = 5.

use super::*;
use crate::meter::{Budget, Counting};
use alloc::string::ToString;

/// A search bound that finds no D for any n: |D| starts at 5, which is not below 2^2.
const NO_D: u32 = 2;

/// The largest prime below 2^64, 2^64 − 59.
const P64: u64 = u64::MAX - 58;

/// ψ12, the smallest strong pseudoprime to the twelve prime bases 2 to 37 (Sorenson and Webster, Theorem 1.1): the
/// composite that base 41 is there for.
const PSI_12: u128 = 318_665_857_834_031_151_167_461;

/// The smallest strong pseudoprimes to the first 4, 5, 6, 8 and 11 prime bases (ψ4, ψ5, ψ6, ψ7 = ψ8 and
/// ψ9 = ψ10 = ψ11), each with the first prime base it fails.
const PSI: [(u64, u64); 5] = [
    (3_215_031_751, 11),
    (2_152_302_898_747, 13),
    (3_474_749_660_383, 17),
    (341_550_071_728_321, 23),
    (3_825_123_056_546_413_051, 37),
];

const SPSP2: &str = include_str!("../../tests/data/spsp2-below-2^32.txt");

fn spsp2() -> impl Iterator<Item = u64> {
    SPSP2.lines().map(|line| line.trim().parse().unwrap())
}

/// The thirteen-base test on its own, for odd n > 41: base 2, then `strong_bases`.
fn thirteen_bases<W: Word>(n: W) -> Option<Witness> {
    let ring = n.ring().unwrap();
    if !strong_probable_prime(&ring, n, ring.residue(W::from(2))) {
        return Some(Witness::Base(2));
    }
    strong_bases(&ring, n, 0, &mut Unmetered).unwrap()
}

/// The odd numbers within 3000 of `centre`.
fn around(centre: u64) -> impl Iterator<Item = u64> {
    (centre.saturating_sub(3000)..=centre.saturating_add(3000)).filter(|n| n % 2 == 1)
}

fn is_prime(answer: &Primality) -> bool {
    match answer {
        Primality::Probable(_) => true,
        Primality::Composite(_) => false,
        other => panic!("not decided: {other:?}"),
    }
}

#[test]
fn the_constants_are_the_published_ones() {
    // ψ13 is between 2^81 and 2^82, above ψ12 and above every u64 (which the build also checks).
    assert_eq!((PSI_13.bits(), PSI_12.bits()), (82, 79));
    assert_eq!(PSI_13.to_string(), "3317044064679887385961981");
    assert_eq!(ODD_BASES.len(), 12);
    assert!(ODD_BASES.iter().all(|&b| odd_primes().contains(&(b as u16))));
}

#[test]
fn the_bases_agree_with_bpsw_near_the_boundaries() {
    let mut primes = 0;
    for centre in [1 << 32, 1 << 40, 1 << 63, u64::MAX] {
        for n in around(centre) {
            let want = bpsw64(n);
            assert_eq!(thirteen_bases(n).is_none(), want, "{n}");
            assert_eq!(thirteen_bases(u128::from(n)).is_none(), want, "{n} at 128 bits");
            primes += u32::from(want);
        }
    }
    assert!(primes > 400);
    for p in [4_294_967_291, 4_294_967_311, (1 << 61) - 1, (1 << 63) - 25, P64] {
        assert_eq!(thirteen_bases(p), None, "{p}");
    }
    for n in [P64 + 2, u64::MAX, 4_294_967_291 * 4_294_967_279, 1031 * 1033] {
        assert!(thirteen_bases(n).is_some(), "{n}");
    }
}

#[test]
fn the_bases_reject_every_base_2_pseudoprime_below_2_32() {
    let mut count = 0;
    for n in spsp2() {
        let ring = n.ring().unwrap();
        assert!(strong_probable_prime(&ring, n, ring.residue(2)), "{n}");
        let witness = strong_bases(&ring, n, 0, &mut Unmetered).unwrap();
        assert!(
            matches!(witness, Some(Witness::Base(b)) if ODD_BASES.contains(&b)),
            "{n}"
        );
        count += 1;
    }
    assert_eq!(count, 2314);
}

#[test]
fn the_bases_reject_the_pseudoprimes_to_several_bases() {
    for (n, base) in PSI {
        assert_eq!(thirteen_bases(n), Some(Witness::Base(base)), "{n}");
        assert_eq!(thirteen_bases(u128::from(n)), Some(Witness::Base(base)), "{n}");
        assert!(!bpsw64(n), "{n}");
    }
    // Bases 2 to 37 pass ψ12, and base 41 does not.
    assert_eq!(thirteen_bases(PSI_12), Some(Witness::Base(41)));
    assert!(!bpsw128(PSI_12));
    // ψ13 passes all thirteen: from there up the bases prove nothing, and BPSW's Lucas part is what rejects it.
    assert_eq!(thirteen_bases(PSI_13), None);
    assert_eq!(
        is_prime_u128(PSI_13, &mut Unmetered),
        Primality::Composite(Witness::Lucas)
    );
}

#[test]
fn the_bases_accept_primes_above_2_64() {
    // The primes among the 2000 odd numbers from 2^64, from 2^80 and below ψ13, by BPSW with its search.
    let mut primes = 0;
    for start in [1 << 64, 1 << 80, PSI_13 - 4000] {
        for n in ((start | 1)..start + 4000).step_by(2) {
            let want = bpsw128(n);
            assert_eq!(thirteen_bases(n).is_none(), want, "{n}");
            primes += u32::from(want);
        }
    }
    assert!(primes > 60);
}

#[test]
fn without_a_d_the_u64_answer_is_still_exact() {
    for centre in [1 << 21, 1 << 32, 1 << 40, 1 << 63, u64::MAX] {
        for n in around(centre) {
            let want = is_prime_u64(n, &mut Unmetered);
            let got = is_prime_u64_within(n, &mut Unmetered, NO_D);
            assert_eq!(is_prime(&got), is_prime(&want), "{n}");
            // Only the Lucas witness has no counterpart; every other answer is the same.
            if want != Primality::Composite(Witness::Lucas) {
                assert_eq!(got, want, "{n}");
            }
            assert_eq!(bpsw64_within(n, NO_D), bpsw64(n), "{n}");
            assert_eq!(prime_u64_within(n, &mut Unmetered, NO_D), Ok(bpsw64(n)), "{n}");
            assert_eq!(is_prime_u128_within(u128::from(n), &mut Unmetered, NO_D), got, "{n}");
        }
    }
    for p in [1021 * 1021 + 10, (1 << 61) - 1, P64] {
        assert_eq!(is_prime_u64_within(p, &mut Unmetered, NO_D), PROBABLE, "{p}");
        assert!(bpsw64_within(p, NO_D), "{p}");
    }
    for (n, base) in PSI {
        let got = is_prime_u64_within(n, &mut Unmetered, NO_D);
        // ψ4 = 151·751·28351 goes in trial division; the others reach the bases.
        if n == PSI[0].0 {
            assert_eq!(got, Primality::Composite(Witness::Factor(BigInt::from(151u64))));
        } else {
            assert_eq!(got, Primality::Composite(Witness::Base(base)), "{n}");
        }
        assert!(!bpsw64_within(n, NO_D), "{n}");
    }
    // The base-2 pseudoprimes are all composite, and those that pass trial division are caught by an odd base.
    let mut by_base = 0;
    for n in spsp2() {
        match is_prime_u64_within(n, &mut Unmetered, NO_D) {
            Primality::Composite(Witness::Base(b)) => {
                assert!(ODD_BASES.contains(&b), "{n}");
                by_base += 1;
            }
            Primality::Composite(Witness::Factor(_)) => {}
            other => panic!("{n}: {other:?}"),
        }
        assert!(!bpsw64_within(n, NO_D), "{n}");
    }
    assert!(by_base > 0);
}

#[test]
fn without_a_d_the_bases_are_charged_before_they_run() {
    // A prime, and a composite that the first odd base it meets would reject at once.
    let composite = spsp2()
        .find(|&n| is_prime_u64_within(n, &mut Unmetered, NO_D) == Primality::Composite(Witness::Base(3)))
        .unwrap();
    for (n, want) in [
        (P64, PROBABLE),
        ((1 << 61) - 1, PROBABLE),
        (PSI[4].0, Primality::Composite(Witness::Base(37))),
        (composite, Primality::Composite(Witness::Base(3))),
    ] {
        let bits = u64::from(n.bits());
        let (first, bases) = (2 * bits, 24 * bits);
        let mut counted = Counting::default();
        assert_eq!(is_prime_u64_within(n, &mut counted, NO_D), want, "{n}");
        // The whole charge, whichever base ends the test.
        assert_eq!((counted.work, counted.words), (first + bases, 2), "{n}");
        let mut exact = Budget {
            work_left: first + bases,
            words_left: 2,
        };
        assert_eq!(is_prime_u64_within(n, &mut exact, NO_D), want, "{n}");
        assert_eq!((exact.work_left, exact.words_left), (0, 0));
        // One unit short: no base runs, so even the composite that base 3 rejects is left open.
        let mut short = Budget {
            work_left: first + bases - 1,
            words_left: 2,
        };
        assert_eq!(
            is_prime_u64_within(n, &mut short, NO_D),
            undecided(Some(Stop::Work), first),
            "{n}"
        );
        assert_eq!((short.work_left, short.words_left), (bases - 1, 1));
        let mut short = Budget {
            work_left: first + bases - 1,
            words_left: 2,
        };
        assert_eq!(prime_u64_within(n, &mut short, NO_D), Err(Stop::Work), "{n}");
        let mut no_memory = Budget {
            work_left: u64::MAX,
            words_left: 1,
        };
        assert_eq!(
            is_prime_u64_within(n, &mut no_memory, NO_D),
            undecided(Some(Stop::Memory), first),
            "{n}"
        );
    }
}

#[test]
fn without_a_d_u128_is_exact_below_psi_13_and_open_from_there() {
    // Below ψ13: exact, at the 128-bit cost of 4 units a product.
    let prime = (PSI_13 - 4000..PSI_13).rev().find(|&n| bpsw128(n)).unwrap();
    for (n, want) in [(prime, PROBABLE), (PSI_12, Primality::Composite(Witness::Base(41)))] {
        let bits = u64::from(n.bits());
        let (first, bases) = (4 * 2 * bits, 4 * 24 * bits);
        let mut counted = Counting::default();
        assert_eq!(is_prime_u128_within(n, &mut counted, NO_D), want, "{n}");
        assert_eq!(counted.work, first + bases, "{n}");
        let mut short = Budget {
            work_left: first + bases - 1,
            words_left: u64::MAX,
        };
        assert_eq!(
            is_prime_u128_within(n, &mut short, NO_D),
            undecided(Some(Stop::Work), first),
            "{n}"
        );
    }
    for n in (PSI_13 - 4001..PSI_13).step_by(2) {
        let got = is_prime_u128_within(n, &mut Unmetered, NO_D);
        assert_eq!(is_prime(&got), bpsw128(n), "{n}");
    }
    // From ψ13: the answer stays open, with the base-2 test's charge and no other. ψ13 itself is composite and
    // 2^127 − 1 is prime, and neither is called either.
    let next_prime = (PSI_13..PSI_13 + 4000).find(|&n| bpsw128(n)).unwrap();
    for n in [PSI_13, next_prime, (1 << 127) - 1, u128::MAX - 158] {
        let first = 4 * 2 * u64::from(n.bits());
        let mut counted = Counting::default();
        assert_eq!(
            is_prime_u128_within(n, &mut counted, NO_D),
            undecided(None, first),
            "{n}"
        );
        assert_eq!(counted.work, first, "{n}");
    }
    // A composite that fails base 2 is still composite there.
    assert_eq!(
        is_prime_u128_within(PSI_13 + 2, &mut Unmetered, NO_D),
        is_prime_u128(PSI_13 + 2, &mut Unmetered)
    );
}
