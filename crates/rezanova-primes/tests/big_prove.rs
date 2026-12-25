// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The prover for integers of any size (PRIMES2 Task 10, `big/prove.rs`). Every `Prime(c)` it returns is checked here
//! with [`check`], and `c.prime()` is the number asked about.
//!
//! - `prove_special`: the frozen `special.tsv` primes (k·2^n ± 1, primes with smooth N − 1, a random 70-digit prime);
//! - `pocklington_lists_only_2_n`: the 1,000-digit k·2^n + 1 rows list 2^n alone, within 1.5× BPSW's counted work;
//! - `prove_across_2_128`: the delegation to `prove_u128` below 2^128, and the first prime above;
//! - `prove_powers`: p² and p³ for the frozen 70-digit prime p;
//! - `refusal_in_recursion`: a meter that refuses one charge, at every index from 0 to 300, inside and outside a
//!   recursive factor proof;
//! - `coverage_counts`: the share of the frozen random primes of 40 to 100 digits proved within a fixed budget;
//! - `feasibility_keeps_bounds`: a prime where lcm(F₁, F₂)³ < N, proved by Theorem 20 from trial division alone;
//! - `left_out_primes_lower_the_bound`: a step that leaves small primes in R takes B as the smallest of them.

use std::time::Instant;

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;
use rezanova_primes::cert::{Certificate, Node};
use rezanova_primes::{
    Budget, Counting, Effort, Meter, Method, Primality, Stop, Unmetered, Witness, check, gcd_cost, is_prime,
    modpow_cost, prove, prove_u128,
};

const SPECIAL: &str = include_str!("data/big/special.tsv");
const COVERAGE: &str = include_str!("data/big/coverage.tsv");
const BPSW_150: &str = include_str!("data/big/bpsw-150.tsv");

fn int(text: &str) -> BigInt {
    BigInt::from_str_decimal(text).unwrap()
}

/// 2^k + j.
fn power_plus(k: u64, j: i64) -> BigInt {
    &BigInt::ONE.shl(k) + &BigInt::from(j)
}

/// A budget of `work` units and unlimited words.
fn budget(work: u64) -> Budget {
    Budget {
        work_left: work,
        words_left: u64::MAX,
    }
}

/// The certificate of a `Prime` answer for `n`, after checking it.
fn proved(n: &BigInt, got: Primality) -> Certificate {
    let Primality::Prime(c) = got else {
        panic!("{n}: {got:?}");
    };
    assert!(check(&c), "{n}: a failing certificate\n{}", c.to_text());
    assert_eq!(c.prime(), Some(n));
    c
}

/// The step that proves the certificate's prime, by name.
fn last_step(c: &Certificate) -> &'static str {
    match c.nodes.last() {
        Some(Node::Pratt { .. }) => "pratt",
        Some(Node::Pocklington { .. }) => "pocklington",
        Some(Node::BlsCube { .. }) => "bls-cube",
        Some(Node::Morrison { .. }) => "morrison",
        Some(Node::BlsCubePlus { .. }) => "bls-cube-plus",
        Some(Node::BlsCombined { .. }) => "bls-combined",
        other => panic!("unexpected last node {other:?}"),
    }
}

/// The product of q^e.
fn product(factors: &[(BigInt, u32)]) -> BigInt {
    factors.iter().fold(BigInt::ONE, |f, (q, e)| &f * &q.pow(u64::from(*e)))
}

/// Proves the `special.tsv` rows of at most 301 digits (`small`) or of more, each within `work`, and prints each row's
/// step, work and time, beside BPSW's on the same number.
fn special(small: bool, work: u64) -> usize {
    let mut rows = 0;
    for line in SPECIAL.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if (cols[0].len() <= 301) != small {
            continue;
        }
        let n = int(cols[0]);
        let mut meter = budget(work);
        let start = Instant::now();
        let got = prove(&n, &mut meter);
        let elapsed = start.elapsed();
        let c = proved(&n, got);
        let mut bpsw = Counting::default();
        let start = Instant::now();
        is_prime(&n, &mut bpsw);
        let bpsw_elapsed = start.elapsed();
        let form: String = cols[1].chars().take(32).collect();
        println!(
            "{:>4} digits  {:<13} {:>11} work {:>10.3?}   BPSW {:>10} work {:>10.3?}   {form}",
            cols[0].len(),
            last_step(&c),
            work - meter.work_left,
            elapsed,
            bpsw.work,
            bpsw_elapsed
        );
        rows += 1;
    }
    rows
}

#[test]
fn prove_special() {
    // The 19 rows of up to 301 digits.
    assert_eq!(special(true, 20_000_000_000), 19);
}

#[test]
#[ignore = "1,000 digits: run by the optimized CI step"]
fn prove_special_large() {
    // The 7 rows of about 1,000 digits.
    assert_eq!(special(false, 100_000_000_000), 7);
}

/// The k·2^n + 1 rows of about 1,000 digits list only 2^n, which already gives F₁² > N: one witness, one power.
#[test]
fn pocklington_lists_only_2_n() {
    for form in ["1035*2^3310+1", "7161*2^3300+1", "106957*2^3290+1"] {
        let line = SPECIAL
            .lines()
            .find(|line| line.split('\t').nth(1) == Some(form))
            .unwrap();
        let n = int(line.split('\t').next().unwrap());
        let e: u32 = form.split("2^").nth(1).unwrap().trim_end_matches("+1").parse().unwrap();
        let (mut proving, mut testing) = (Counting::default(), Counting::default());
        let c = proved(&n, prove(&n, &mut proving));
        is_prime(&n, &mut testing);
        let Some(Node::Pocklington { minus, .. }) = c.nodes.last() else {
            panic!("{form}: {}", last_step(&c));
        };
        assert_eq!(minus.factors, [(BigInt::from(2), e)], "{form}");
        assert!(minus.bound.is_none(), "{form}");
        // Counted work, not time: below 1.5 times BPSW's.
        assert!(
            2 * proving.work < 3 * testing.work,
            "{form}: {} against {}",
            proving.work,
            testing.work
        );
        println!("{form}: prove {} work, is_prime {}", proving.work, testing.work);
    }
}

#[test]
fn prove_across_2_128() {
    // Below 2^128: `prove_u128`, with its answer and its work. 2^128 − 159 and 2^128 − 173 are prime, and
    // 2^128 − 3 = 11·6949·4451685225093714772084598273548427.
    for (j, prime) in [(-159, true), (-173, true), (-3, false), (-1, false)] {
        let n = power_plus(128, j);
        let (mut big, mut word) = (Counting::default(), Counting::default());
        let got = prove(&n, &mut big);
        assert_eq!(got, prove_u128(n.to_u128().unwrap(), &mut word), "{n}");
        assert_eq!((big.work, big.words), (word.work, word.words), "{n}");
        if prime {
            assert_eq!(last_step(&proved(&n, got)), "pratt");
        } else {
            assert!(matches!(got, Primality::Composite(_)), "{n}: {got:?}");
        }
    }
    // 2^128 + 51, the smallest prime above, gets a version 2 step, or stays open; it is never composite.
    let n = power_plus(128, 51);
    match prove(&n, &mut Unmetered) {
        got @ Primality::Prime(_) => assert_ne!(last_step(&proved(&n, got)), "pratt"),
        Primality::Undecided(_) => {}
        other => panic!("{other:?}"),
    }
    // Every number from 2^128 to 2^128 + 50 is composite, and a `Factor` witness divides it.
    for j in 0..51 {
        let n = power_plus(128, j);
        let got = prove(&n, &mut Unmetered);
        let Primality::Composite(witness) = got else {
            panic!("2^128 + {j}: {got:?}");
        };
        if let Witness::Factor(f) = witness {
            assert!(f > BigInt::ONE && f < n && (&n % &f).is_zero(), "2^128 + {j}: {f}");
        }
    }
}

#[test]
fn prove_powers() {
    let row = SPECIAL
        .lines()
        .find(|line| line.split('\t').nth(1) == Some("random(70)"))
        .unwrap();
    let p = int(row.split('\t').next().unwrap());
    // The square: BPSW's own square check.
    let square = &p * &p;
    assert_eq!(
        prove(&square, &mut Unmetered),
        Primality::Composite(Witness::Factor(p.clone()))
    );
    // p³ and p⁵ fail BPSW's base-2 test; gcd(2^(n−1) − 1, n) is then a proper factor, as p − 1 divides n − 1. It
    // costs one base-2 power and one gcd more than `is_prime`.
    let cube = &square * &p;
    for n in [&cube, &(&cube * &square)] {
        let (mut proving, mut testing) = (Counting::default(), Counting::default());
        let got = prove(n, &mut proving);
        assert_eq!(is_prime(n, &mut testing), Primality::Composite(Witness::Base(2)));
        let Primality::Composite(Witness::Factor(f)) = got else {
            panic!("{got:?}");
        };
        assert!(
            f > BigInt::ONE && &f < n && n.is_multiple_of(&f) && f.is_multiple_of(&p),
            "{f}"
        );
        let extra = modpow_cost(&(n - &BigInt::ONE), n).work + gcd_cost(n, n).work;
        assert_eq!(proving.work, testing.work + extra);
        println!(
            "p^{}: prove {} work, is_prime {}",
            n.bit_len().div_ceil(p.bit_len()),
            proving.work,
            testing.work
        );
    }
    // Negative numbers and even numbers from 2^128 up.
    for n in [
        BigInt::from(-7),
        -&power_plus(128, 51),
        power_plus(200, 0),
        power_plus(200, 2),
    ] {
        assert_eq!(prove(&n, &mut Unmetered), Primality::Composite(Witness::Small), "{n}");
    }
}

/// Accepts every charge but the one at `refuse` (counting from 0), and counts them all.
struct RefuseOne {
    refuse: u64,
    seen: u64,
}

impl Meter for RefuseOne {
    fn charge(&mut self, _: Cost) -> Result<(), Stop> {
        let index = self.seen;
        self.seen += 1;
        if index == self.refuse { Err(Stop::Work) } else { Ok(()) }
    }
}

/// N = 2·234·q + 1 with q = 2^128 + 51 prime: k = 234 is the first k with 2kq + 1 prime whose N + 1
/// (= 2·11981880227·p, p a 103-bit prime) keeps a larger cofactor than q after trial division, so that N − 1 is split
/// first and N's proof needs a version 2 certificate of q (found with PARI/GP 2.15.4, data README; `check` proves the
/// certificate).
const RECURSIVE: &str = "159252147718999200900859316278067522985277";

/// A 130-bit prime (from the outside review, 2026-12-25) whose N − 1 = 4·67·3628017527·p₈₉ and
/// N + 1 = 2·3²·1733·2246503737773·p₇₄ leave composite parts below 2^128 after trial division: `split` gives them to
/// PRIMES1's word cascade, which certifies their primes and carries on past a refused charge.
const CASCADE: &str = "742688839615052616117838990356119572493";

/// Refuses each charge index of `n`'s proof from 0 to 300 once, which must cover the whole proof: each refusal gives
/// `Undecided` with the stop, and nothing reaches the meter after it.
fn refuse_each(n: &BigInt) {
    let mut all = RefuseOne {
        refuse: u64::MAX,
        seen: 0,
    };
    proved(n, prove(n, &mut all));
    let total = all.seen;
    assert!(total <= 301, "{total}");
    let mut bpsw = RefuseOne {
        refuse: u64::MAX,
        seen: 0,
    };
    is_prime(n, &mut bpsw);
    println!("{n}: {total} charges, the first {} of them BPSW's", bpsw.seen);
    for refuse in 0..=300 {
        let mut meter = RefuseOne { refuse, seen: 0 };
        match prove(n, &mut meter) {
            Primality::Undecided(Effort { stop, ledger, .. }) => {
                assert!(refuse < total, "{refuse}");
                assert_eq!(stop, Some(Stop::Work), "{refuse}");
                // During BPSW its own answer, with no ledger; past it, the partial factorization's entry.
                if refuse < bpsw.seen {
                    assert!(ledger.is_empty(), "{refuse}");
                } else {
                    assert_eq!(ledger.len(), 1, "{refuse}");
                    assert_eq!(ledger[0].method, Method::PartialFactor, "{refuse}");
                    assert_eq!(ledger[0].params[2], n.bit_len());
                }
                // Nothing is charged after the refusal, not even by the word cascade inside `split`.
                assert_eq!(meter.seen, refuse + 1, "{refuse}");
            }
            got @ Primality::Prime(_) => {
                assert!(refuse >= total, "{refuse}: proved past a refusal");
                proved(n, got);
            }
            other => panic!("{refuse}: {other:?}"),
        }
    }
}

#[test]
fn refusal_in_recursion() {
    let n = int(RECURSIVE);
    let q = power_plus(128, 51);
    assert_eq!(&(&n - &BigInt::ONE) % &q, BigInt::ZERO);
    // q's own version 2 step is inside the certificate, so the sweep refuses every charge of a recursive proof.
    let c = proved(&n, prove(&n, &mut Unmetered));
    let inner = c.nodes.iter().find(|node| *node.prime() == q).expect("q's node");
    assert!(!matches!(inner, Node::Pratt { .. }), "{inner:?}");
    refuse_each(&n);
    // Pratt sub-nodes made by the word cascade, which carries on past a refusal: it is stopped all the same.
    let n = int(CASCADE);
    let c = proved(&n, prove(&n, &mut Unmetered));
    assert!(c.nodes.iter().any(|node| matches!(node, Node::Pratt { .. })));
    refuse_each(&n);
}

/// The coverage budget per prime, in work units.
const COVERAGE_WORK: u64 = 1_000_000_000;

/// The primes of `coverage.tsv` with `digits` digits proved within [`COVERAGE_WORK`] each; none is composite.
fn coverage(digits: usize) -> usize {
    let mut count = 0;
    let start = Instant::now();
    for line in COVERAGE.lines().filter(|line| line.len() == digits) {
        let n = int(line);
        match prove(&n, &mut budget(COVERAGE_WORK)) {
            got @ Primality::Prime(_) => {
                proved(&n, got);
                count += 1;
            }
            Primality::Undecided(_) => {}
            other => panic!("{n}: {other:?}"),
        }
    }
    println!("{digits} digits: {count} of 50 proved ({:.3?})", start.elapsed());
    count
}

#[test]
fn coverage_counts() {
    // Every 40-digit prime: N ± 1 are below 2^134, so the word cascade finishes their parts below 2^128.
    assert_eq!(coverage(40), 50);
}

#[test]
#[ignore = "60 to 100 digits: run by the optimized CI step"]
fn coverage_counts_large() {
    // Measured, not targets: what `split`'s rho and P−1 stage 1 leave of N ± 1, and of the factors' own N ± 1, decides.
    assert_eq!(coverage(60), 35);
    assert_eq!(coverage(80), 22);
    assert_eq!(coverage(100), 12);
}

/// N − 1 = F₁R₁ and N + 1 = F₂R₂ with F₁ = 4·3·5·7·11·13·17 and F₂ = 2·19·23·29·31·37 exactly their parts below
/// 2^16 (R₁ and R₂ have no prime factor below 2^16), found with PARI/GP 2.15.4 as the first prime N ≥ 2^132 in the
/// progression N ≡ 1 (mod F₁), N ≡ −1 (mod F₂) from a random start (`setrand(202612250010)`) where Theorem 20 holds
/// with B₁ = B₂ = 2^16 and lcm(F₁, F₂)³ < N (data README). The test checks the shape; `check` proves the certificate.
const FEASIBLE: &str = "5444517870735015415419091642112415269341";

#[test]
fn feasibility_keeps_bounds() {
    let n = int(FEASIBLE);
    let f1 = BigInt::from(4 * 3 * 5 * 7 * 11 * 13 * 17);
    let f2 = BigInt::from(2 * 19 * 23 * 29 * 31 * 37);
    // FLINT's test would give up: lcm(F₁, F₂)³ < N.
    let lcm = &(&f1 * &f2) / &BigInt::from(2);
    assert!(lcm.pow(3) < n);
    for (side, f) in [(&n - &BigInt::ONE, &f1), (&n + &BigInt::ONE, &f2)] {
        let r = side.div_exact(f).unwrap();
        assert!((2..1u64 << 16).all(|d| r.rem_euclid_u64(d) != Some(0)), "{r}");
    }
    let mut meter = Counting::default();
    let c = proved(&n, prove(&n, &mut meter));
    let Some(Node::BlsCombined { minus, plus, m, .. }) = c.nodes.last() else {
        panic!("{}", c.to_text());
    };
    assert_eq!((product(&minus.factors), product(&plus.factors)), (f1, f2));
    assert!(*m > 1, "{m}");
    // Only the bounds' trial division was needed: no factor has a node of its own.
    assert_eq!(c.nodes.len(), 1);
    println!("m = {m}, {} work", meter.work);
}

#[test]
fn left_out_primes_lower_the_bound() {
    // A golden case (line 431): Theorem 20 needs only 2, 53 and 18541 of N − 1 = 2·3·47·53·18541·R₁. 3 and 47 go to R₁,
    // so B₁ is 3, the smallest prime left out, and m grows to make up for it; N + 1 keeps its trial bound.
    let n = int("1256098100152378214924615864126210111143");
    let c = proved(&n, prove(&n, &mut Unmetered));
    let Some(Node::BlsCombined { minus, plus, m, .. }) = c.nodes.last() else {
        panic!("{}", c.to_text());
    };
    let primes = |factors: &[(BigInt, u32)]| factors.iter().map(|(q, _)| q.clone()).collect::<Vec<_>>();
    assert_eq!(primes(&minus.factors), [2, 53, 18_541].map(BigInt::from));
    assert_eq!(minus.bound.as_ref().map(|b| b.b), Some(3));
    assert_eq!(plus.bound.as_ref().map(|b| b.b), Some(1 << 16));
    assert_eq!(*m, 1487);
}

#[test]
fn prove_composites() {
    // Every composite of `bpsw-150.tsv` is `Composite`, and a `Factor` divides it.
    for line in BPSW_150.lines() {
        let cols: Vec<&str> = line.split('\t').collect();
        if cols[2] != "0" {
            continue;
        }
        let n = int(cols[0]);
        let (mut proving, mut testing) = (Counting::default(), Counting::default());
        let got = prove(&n, &mut proving);
        let bpsw = is_prime(&n, &mut testing);
        let Primality::Composite(witness) = got.clone() else {
            panic!("{n}: {got:?}");
        };
        if let Witness::Factor(f) = &witness {
            assert!(*f > BigInt::ONE && f < &n && (&n % f).is_zero(), "{n}: {f}");
        }
        // BPSW's answer and work, but for base 2: one power and one gcd more, and a factor when the gcd gives one.
        if bpsw == Primality::Composite(Witness::Base(2)) {
            assert!(
                matches!(witness, Witness::Base(2) | Witness::Factor(_)),
                "{n}: {witness:?}"
            );
            let extra = modpow_cost(&(&n - &BigInt::ONE), &n).work + gcd_cost(&n, &n).work;
            assert_eq!(proving.work, testing.work + extra, "{n}");
        } else {
            assert_eq!((got, proving.work), (bpsw, testing.work), "{n}");
        }
    }
}

#[test]
fn prove_repeats() {
    // The answer, the work and the words are the same on every run, and on both digit sizes: the figures are pinned.
    for (n, work, words) in [(int(RECURSIVE), 170_917, 1_429), (int(FEASIBLE), 133_327, 1_083)] {
        let runs: Vec<(Primality, u64, u64)> = (0..2)
            .map(|_| {
                let mut meter = Counting::default();
                let got = prove(&n, &mut meter);
                (got, meter.work, meter.words)
            })
            .collect();
        assert_eq!(runs[0], runs[1]);
        assert_eq!((runs[0].1, runs[0].2), (work, words), "{n}");
        proved(&n, runs[0].0.clone());
    }
}
