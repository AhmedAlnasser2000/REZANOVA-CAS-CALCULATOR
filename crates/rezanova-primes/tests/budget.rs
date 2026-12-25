// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The budget sweep (PRIMES1 §4–§5): for 30 inputs (primes, semiprimes and powers of both widths) and each public
//! answer (`is_prime_*`, `prove_*`, `factor_*`), the counted work W is found with `Counting`, and the function is
//! run again with `Budget { work_left: k, .. }` for k in {0, 1, W/3, W/2, W − 1, W}. A budget is honoured exactly:
//! k = W gives the unmetered answer, every k < W gives a different answer that records the stop, nothing panics,
//! and the counted work repeats.
//!
//! `budget_sweep_big` does the same for `is_prime` and `prove` on 10 inputs above 2^128, and also checks that nothing
//! is charged after a refusal.

use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;
use rezanova_primes::{
    Budget, Counting, Effort, Factor, FactorStatus, Factorization, Meter, Primality, ProbableTest, Stop, Unmetered,
    check, factor_u64, factor_u128, is_prime, is_prime_u64, is_prime_u128, prove, prove_u64, prove_u128,
};

const P32: u128 = 4_294_967_311;
const P64: u128 = (1 << 64) - 59;

/// The first rows of the frozen semiprime files: n, then its two primes.
const U64_SEMIPRIMES: &str = include_str!("data/u64-semiprimes.tsv");
const U96_SEMIPRIMES: &str = include_str!("data/u96-semiprimes.tsv");
const U128_SEMIPRIMES: &str = include_str!("data/u128-semiprimes.tsv");
const SPECIAL: &str = include_str!("data/big/special.tsv");
const COVERAGE: &str = include_str!("data/big/coverage.tsv");
const BPSW_150: &str = include_str!("data/big/bpsw-150.tsv");

/// The n of the first `rows` rows of a frozen file.
fn first_rows(text: &str, rows: usize) -> Vec<u128> {
    text.lines()
        .take(rows)
        .map(|line| line.split('\t').next().unwrap().parse().unwrap())
        .collect()
}

/// 30 inputs: primes, semiprimes and powers of both widths, and numbers that pass through several steps.
fn inputs() -> Vec<u128> {
    let mut list = vec![
        // Primes.
        2,
        65_537,
        1_000_000_007,
        P32,
        (1 << 61) - 1,
        P64,
        (1 << 89) - 1,
        (1 << 107) - 1,
        (1 << 127) - 1,
        u128::MAX - 158,
        // Powers.
        1 << 63,
        3u128.pow(40),
        P32 * P32,
        P32.pow(3),
        65_537u128.pow(7),
        P64 * P64,
        1 << 127,
        3u128.pow(80),
        // Several small factors and a large prime; trial division only; a Carmichael number.
        (1 << 10) * 3 * 5 * 7 * 1_000_000_007,
        720_720,
        9_746_347_772_161,
        // Semiprimes that Hart's method or SQUFOF split.
        1_000_003 * 1_000_000_007,
    ];
    list.extend(first_rows(U64_SEMIPRIMES, 3));
    list.extend(first_rows(U96_SEMIPRIMES, 2));
    list.extend(first_rows(U128_SEMIPRIMES, 3));
    assert_eq!(list.len(), 30);
    list
}

/// The budgets to try for counted work `w`: 0, 1, w/3, w/2, w − 1 and w, each once, ascending.
fn budgets(w: u64) -> Vec<u64> {
    let mut ks: BTreeSet<u64> = [0, 1, w / 3, w / 2, w.saturating_sub(1), w].into();
    ks.retain(|&k| k <= w);
    ks.into_iter().collect()
}

/// Runs `run` counted three times (the work, the words and the answer must repeat), then at each budget k. At
/// k = W the answer is the unmetered one and the budget is spent exactly; at k < W `refused(unmetered, got)` must
/// hold and the answer must differ from the unmetered one. Returns W and the number of k < W cases checked.
fn sweep<R: PartialEq + std::fmt::Debug>(
    label: &str,
    run: impl Fn(&mut dyn Meter) -> R,
    refused: impl Fn(&R, &R) -> bool,
) -> (u64, usize) {
    let unmetered = run(&mut Unmetered);
    let mut first = Counting::default();
    let counted = run(&mut first);
    assert_eq!(counted, unmetered, "{label}: counting changes the answer");
    for _ in 0..2 {
        let mut again = Counting::default();
        assert_eq!(run(&mut again), unmetered, "{label}");
        assert_eq!(
            (again.work, again.words),
            (first.work, first.words),
            "{label}: the count differs"
        );
    }
    let w = first.work;
    let mut short = 0;
    for k in budgets(w) {
        let mut budget = Budget {
            work_left: k,
            words_left: u64::MAX,
        };
        let got = run(&mut budget);
        if k == w {
            assert_eq!(got, unmetered, "{label}: a budget of exactly W = {w}");
            assert_eq!(budget.work_left, 0, "{label}");
        } else {
            assert_ne!(got, unmetered, "{label}: {k} of {w}");
            assert!(refused(&unmetered, &got), "{label}: {k} of {w}: {got:?}");
            short += 1;
        }
    }
    (w, short)
}

/// A prime test that ran out of work: `Undecided` with the refusal recorded.
fn undecided_on_work(_: &Primality, got: &Primality) -> bool {
    matches!(
        got,
        Primality::Undecided(Effort {
            stop: Some(Stop::Work),
            ..
        })
    )
}

/// Every part of a budgeted factorization is sound: the factors multiply back to n and each certificate checks.
fn sound(n: u128, f: &Factorization) {
    assert_eq!(f.product(), BigInt::from(n), "{n}: the factors do not multiply back");
    for x in &f.factors {
        if let FactorStatus::Prime(c) = &x.status {
            assert!(check(c) && c.prime() == Some(&x.value), "{n}: {}", x.value);
        }
    }
}

/// A budgeted factorization of n, against the unmetered one. It must be sound, and every factor must be one of:
/// proved (its certificate checked by [`sound`]); probable where the unmetered answer proves the same value (the
/// proof was refused); left open with the work budget as the stop; or exactly the unmetered answer's factor. At
/// least one factor must record the stop: an open part stopped on work, or a proof that was refused.
fn factorization_refused(n: u128, unmetered: &Factorization, got: &Factorization) -> bool {
    sound(n, got);
    let open = |x: &Factor| match &x.status {
        FactorStatus::Composite(e) | FactorStatus::Undecided(e) => e.stop == Some(Stop::Work),
        _ => false,
    };
    let unproved = |x: &Factor| {
        x.status == FactorStatus::Probable(ProbableTest::Bpsw2021)
            && unmetered
                .factors
                .iter()
                .any(|u| u.value == x.value && matches!(u.status, FactorStatus::Prime(_)))
    };
    let allowed = |x: &Factor| {
        matches!(x.status, FactorStatus::Prime(_)) || unproved(x) || open(x) || unmetered.factors.contains(x)
    };
    got.factors.iter().all(allowed) && got.factors.iter().any(|x| open(x) || unproved(x))
}

/// The predicate above rejects a part that is neither sound nor the unmetered answer's, even beside a part that
/// does show the stop.
#[test]
fn factorization_predicate_rejects_a_stray_part() {
    let part = |value: u64, stop| Factor {
        value: BigInt::from(value),
        exponent: 1,
        status: FactorStatus::Composite(Effort {
            stop,
            work: 0,
            ledger: Vec::new(),
        }),
    };
    let unmetered = factor_u128(105, &mut Unmetered);
    let stopped = Factorization::new(vec![part(105, Some(Stop::Work))]);
    assert!(factorization_refused(105, &unmetered, &stopped));
    let stray = Factorization::new(vec![part(7, Some(Stop::Work)), part(15, None)]);
    assert!(!factorization_refused(105, &unmetered, &stray));
}

/// The (function, width, input) triples whose counted work is 0, so that their sweeps have no k < W case.
const ZERO_WORK: [(&str, u32, u128); 39] = [
    ("factor", 64, 2),
    ("factor", 64, 1 << 63),
    ("factor", 128, 2),
    ("factor", 128, 1 << 63),
    ("factor", 128, 1 << 127),
    ("is_prime", 64, 2),
    ("is_prime", 64, 65_537),
    ("is_prime", 64, 720_720),
    ("is_prime", 64, 9_746_347_772_161),
    ("is_prime", 64, 107_520_000_752_640),
    ("is_prime", 64, 1 << 63),
    ("is_prime", 64, 12_157_665_459_056_928_801),
    ("is_prime", 128, 2),
    ("is_prime", 128, 65_537),
    ("is_prime", 128, 720_720),
    ("is_prime", 128, 9_746_347_772_161),
    ("is_prime", 128, 107_520_000_752_640),
    ("is_prime", 128, 1 << 63),
    ("is_prime", 128, 12_157_665_459_056_928_801),
    ("is_prime", 128, 18_446_744_202_558_570_721),
    ("is_prime", 128, 147_808_829_414_345_923_316_083_210_206_383_297_601),
    ("is_prime", 128, 1 << 127),
    ("is_prime", 128, 340_282_366_920_938_461_286_658_806_734_041_124_249),
    ("prove", 64, 2),
    ("prove", 64, 720_720),
    ("prove", 64, 9_746_347_772_161),
    ("prove", 64, 107_520_000_752_640),
    ("prove", 64, 1 << 63),
    ("prove", 64, 12_157_665_459_056_928_801),
    ("prove", 128, 2),
    ("prove", 128, 720_720),
    ("prove", 128, 9_746_347_772_161),
    ("prove", 128, 107_520_000_752_640),
    ("prove", 128, 1 << 63),
    ("prove", 128, 12_157_665_459_056_928_801),
    ("prove", 128, 18_446_744_202_558_570_721),
    ("prove", 128, 147_808_829_414_345_923_316_083_210_206_383_297_601),
    ("prove", 128, 1 << 127),
    ("prove", 128, 340_282_366_920_938_461_286_658_806_734_041_124_249),
];

#[test]
fn budget_sweep() {
    let mut zero_work = Vec::new();
    let mut zero_triples = BTreeSet::new();
    // The k < W cases checked, per (function, width).
    let mut short_cases = BTreeMap::new();
    for n in inputs() {
        let mut total = 0;
        let mut tally = |function: &'static str, width: u32, (w, short): (u64, usize)| {
            *short_cases.entry((function, width)).or_insert(0) += short;
            if w == 0 {
                zero_triples.insert((function, width, n));
            }
            total += w;
            w
        };
        let is_prime = tally(
            "is_prime",
            128,
            sweep(
                &format!("is_prime_u128({n})"),
                |m| is_prime_u128(n, m),
                undecided_on_work,
            ),
        );
        let prove = tally(
            "prove",
            128,
            sweep(&format!("prove_u128({n})"), |m| prove_u128(n, m), undecided_on_work),
        );
        let factor = tally(
            "factor",
            128,
            sweep(
                &format!("factor_u128({n})"),
                |m| factor_u128(n, m),
                |unmetered, got| factorization_refused(n, unmetered, got),
            ),
        );
        // For n below 2^64 the 64-bit functions too, which must charge the same work.
        if let Ok(small) = u64::try_from(n) {
            let narrow = tally(
                "is_prime",
                64,
                sweep(
                    &format!("is_prime_u64({small})"),
                    |m| is_prime_u64(small, m),
                    undecided_on_work,
                ),
            );
            assert_eq!(narrow, is_prime, "{n}: is_prime work differs by width");
            let narrow = tally(
                "prove",
                64,
                sweep(
                    &format!("prove_u64({small})"),
                    |m| prove_u64(small, m),
                    undecided_on_work,
                ),
            );
            assert_eq!(narrow, prove, "{n}: prove work differs by width");
            let narrow = tally(
                "factor",
                64,
                sweep(
                    &format!("factor_u64({small})"),
                    |m| factor_u64(small, m),
                    |unmetered, got| factorization_refused(n, unmetered, got),
                ),
            );
            assert_eq!(narrow, factor, "{n}: factor work differs by width");
        }
        if total == 0 {
            zero_work.push(n);
        }
    }
    // Only the powers of 2 cost nothing in any answer (their sweeps collapse to k = 0 = W); the rest are swept.
    assert_eq!(zero_work, [2, 1 << 63, 1 << 127]);
    assert_eq!(zero_triples, BTreeSet::from(ZERO_WORK));
    // Each function at each width has its budgets run short.
    assert_eq!(short_cases.len(), 6);
    for (combination, short) in short_cases {
        assert!(short >= 10, "{combination:?}: only {short} k < W cases");
    }
}

/// The first column of the zero-based row `row` of a frozen file, as an integer of any size.
fn big_row(text: &str, row: usize) -> BigInt {
    text.lines()
        .nth(row)
        .and_then(|line| line.split('\t').next())
        .unwrap()
        .parse()
        .unwrap()
}

/// 10 inputs above 2^128, by name.
fn big_inputs() -> [(&'static str, BigInt); 10] {
    let int = |text: &str| text.parse::<BigInt>().unwrap();
    [
        ("2^128 + 51", &BigInt::ONE.shl(128) + &BigInt::from(51)),
        // `big_prove.rs`'s hand-built primes: a recursive proof, the word cascade inside `split`, and Theorem 20.
        ("recursive", int("159252147718999200900859316278067522985277")),
        ("cascade", int("742688839615052616117838990356119572493")),
        ("combined", int("5444517870735015415419091642112415269341")),
        // special.tsv: k·2^n + 1, k·2^n − 1, smooth N − 1 and a random 70-digit prime.
        ("k·2^n + 1", big_row(SPECIAL, 0)),
        ("k·2^n − 1", big_row(SPECIAL, 11)),
        ("smooth N − 1", big_row(SPECIAL, 20)),
        ("random(70)", big_row(SPECIAL, 25)),
        // A 150-digit composite that passes the base-2 strong test, and a 60-digit prime the prover leaves open.
        ("spsp2", big_row(BPSW_150, 130)),
        ("open", big_row(COVERAGE, 74)),
    ]
}

/// A budget that also counts the charges made after its first refusal.
struct Latch {
    budget: Budget,
    refused: bool,
    late: u64,
}

impl Meter for Latch {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        self.late += u64::from(self.refused);
        let answer = self.budget.charge(cost);
        self.refused |= answer.is_err();
        answer
    }
}

/// [`sweep`] for a big input: at every k < W the answer is `Undecided` with the stop, and nothing is charged after the
/// refusal. Returns W, the number of k < W cases and the unmetered answer.
fn sweep_big(label: &str, run: impl Fn(&mut dyn Meter) -> Primality) -> (u64, usize, Primality) {
    let unmetered = run(&mut Unmetered);
    let mut first = Counting::default();
    assert_eq!(run(&mut first), unmetered, "{label}: counting changes the answer");
    let mut again = Counting::default();
    assert_eq!(run(&mut again), unmetered, "{label}");
    assert_eq!((again.work, again.words), (first.work, first.words), "{label}");
    let w = first.work;
    let mut short = 0;
    for k in budgets(w) {
        let mut meter = Latch {
            budget: Budget {
                work_left: k,
                words_left: u64::MAX,
            },
            refused: false,
            late: 0,
        };
        let got = run(&mut meter);
        assert_eq!(meter.late, 0, "{label}: {k} of {w}: charged after the refusal");
        if k == w {
            assert_eq!(got, unmetered, "{label}: a budget of exactly W = {w}");
            assert_eq!((meter.budget.work_left, meter.refused), (0, false), "{label}");
        } else {
            assert_ne!(got, unmetered, "{label}: {k} of {w}");
            assert!(
                meter.refused && undecided_on_work(&unmetered, &got),
                "{label}: {k} of {w}: {got:?}"
            );
            short += 1;
        }
    }
    (w, short, unmetered)
}

#[test]
fn budget_sweep_big() {
    // The unmetered answers, to show the sweep covers each kind: (proved, composite, left open).
    let mut kinds = (0, 0, 0);
    for (name, n) in big_inputs() {
        assert!(n.bit_len() > 128, "{name}");
        let (w_test, short_test, _) = sweep_big(&format!("is_prime({name})"), |m| is_prime(&n, m));
        let (w_prove, short_prove, answer) = sweep_big(&format!("prove({name})"), |m| prove(&n, m));
        println!("{name}: is_prime W = {w_test} ({short_test} short), prove W = {w_prove} ({short_prove} short)");
        assert!(short_test >= 5 && short_prove >= 5, "{name}");
        match answer {
            Primality::Prime(c) => {
                assert!(check(&c) && c.prime() == Some(&n), "{name}");
                kinds.0 += 1;
            }
            Primality::Composite(_) => kinds.1 += 1,
            Primality::Undecided(_) => kinds.2 += 1,
            other => panic!("{name}: {other:?}"),
        }
    }
    assert_eq!(kinds, (8, 1, 1));
}

/// One meter across crates: `rezanova-primes`' `Budget`, `Counting`, `Unmetered` and `Stop` are `rezanova-bigint`'s
/// types. This fails to compile if one of the four becomes a type of its own, or if a `rezanova-primes` budget stops
/// serving as a `rezanova-bigint` meter.
#[test]
fn meter_is_bigints() {
    let _: fn(rezanova_primes::Budget) -> rezanova_bigint::cost::Budget = |x| x;
    let _: fn(rezanova_primes::Counting) -> rezanova_bigint::cost::Counting = |x| x;
    let _: fn(rezanova_primes::Unmetered) -> rezanova_bigint::cost::Unmetered = |x| x;
    let _: fn(rezanova_primes::Stop) -> rezanova_bigint::cost::Stop = |x| x;

    fn bigint_meter(_: &mut dyn rezanova_bigint::cost::Meter) {}

    bigint_meter(&mut rezanova_primes::Budget {
        work_left: 0,
        words_left: 0,
    });
    let mut budget = rezanova_bigint::cost::Budget {
        work_left: u64::MAX,
        words_left: u64::MAX,
    };
    assert_eq!(
        is_prime_u64(P64 as u64, &mut budget),
        Primality::Probable(ProbableTest::Bpsw2021)
    );
    assert!(budget.work_left < u64::MAX);
}
