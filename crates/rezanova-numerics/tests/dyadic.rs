// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exact numbers m·2^e (gate N1; `docs/architecture/numerics/n1-spec.md`). Small numbers are checked against machine
//! integers, so nothing here trusts the code it tests. Large ones are in the golden files, with answers from Python.

use core::cmp::Ordering;
use rezanova_bigint::BigInt;
use rezanova_numerics::cost::Cost;
use rezanova_numerics::{Budget, Counting, Dyadic, EXP_LIMIT, MAX_BITS, Refusal, Unmetered};

/// Small numbers are compared as whole multiples of 2^−40.
const SCALE: u32 = 40;

fn make(m: i64, e: i64) -> Dyadic {
    Dyadic::new(BigInt::from(m), e, &mut Unmetered).unwrap()
}

/// The value times 2^SCALE, and a check that the form is the shortest one.
fn scaled(x: &Dyadic) -> i128 {
    let m = i128::from(x.mantissa().to_i64().expect("a small mantissa"));
    if m == 0 {
        assert_eq!(x.exponent(), 0, "zero is 0·2^0");
        return 0;
    }
    assert!(m % 2 != 0, "the mantissa {m} is odd");
    let shift = x.exponent() + i64::from(SCALE);
    m << u32::try_from(shift).expect("not below 2^-40")
}

fn power(e: i64) -> i128 {
    1 << u32::try_from(e + i64::from(SCALE)).unwrap()
}

/// Every m·2^e with |m| ≤ 9 and |e| ≤ 5, in every form it can be written.
fn small() -> Vec<(i64, i64)> {
    (-9..=9).flat_map(|m| (-5..=5).map(move |e| (m, e))).collect()
}

fn counted<T>(run: impl FnOnce(&mut Counting) -> Result<T, Refusal>) -> (T, Cost) {
    let mut meter = Counting::default();
    let value = run(&mut meter).unwrap();
    (
        value,
        Cost {
            work: meter.work,
            words: meter.words,
        },
    )
}

#[test]
fn every_number_has_one_form() {
    for (m, e) in small() {
        let x = make(m, e);
        assert_eq!(scaled(&x), i128::from(m) * power(e), "{m}·2^{e}");
        for (n, f) in small() {
            let same = i128::from(m) * power(e) == i128::from(n) * power(f);
            assert_eq!(x == make(n, f), same, "{m}·2^{e} against {n}·2^{f}");
        }
    }
    assert_eq!(make(0, 77), Dyadic::ZERO);
    assert_eq!(make(0, i64::MIN), Dyadic::ZERO);
    assert_eq!(make(8, -3), Dyadic::ONE);
}

#[test]
fn small_arithmetic_is_exact() {
    for (m, e) in small() {
        let (a, va) = (make(m, e), i128::from(m) * power(e));
        for (n, f) in small() {
            let (b, vb) = (make(n, f), i128::from(n) * power(f));
            let u = &mut Unmetered;
            assert_eq!(scaled(&a.add(&b, u).unwrap()), va + vb, "{m}·2^{e} + {n}·2^{f}");
            assert_eq!(
                scaled(&a.midpoint(&b, u).unwrap()) * 2,
                va + vb,
                "between {m}·2^{e} and {n}·2^{f}"
            );
            assert_eq!(scaled(&a.sub(&b, u).unwrap()), va - vb, "{m}·2^{e} − {n}·2^{f}");
            assert_eq!(
                scaled(&a.mul(&b, u).unwrap()) << SCALE,
                va * vb,
                "{m}·2^{e} · {n}·2^{f}"
            );
            assert_eq!(a.compare(&b, u).unwrap(), va.cmp(&vb), "{m}·2^{e} against {n}·2^{f}");
        }
        for k in -12..=12 {
            let u = &mut Unmetered;
            assert_eq!(scaled(&a.mul_int(k, u).unwrap()), va * i128::from(k), "{m}·2^{e} · {k}");
            assert_eq!(
                scaled(&a.mul_pow2(k, u).unwrap()) << 20,
                ((va << 20) * power(k)) >> SCALE
            );
        }
        assert_eq!(a.is_zero(), va == 0);
        assert_eq!(i128::from(a.signum()), va.signum());
        let log = a.floor_log2_abs();
        if va == 0 {
            assert_eq!(log, None);
        } else {
            let k = log.unwrap();
            assert!(
                power(k) <= va.abs() && va.abs() < power(k + 1),
                "⌊log₂|{m}·2^{e}|⌋ = {k}"
            );
        }
    }
}

#[test]
fn machine_integers_at_their_ends() {
    let u = &mut Unmetered;
    for k in [i64::MIN, i64::MIN + 1, -1, 1, i64::MAX - 1, i64::MAX] {
        let x = make(3, -7).mul_int(k, u).unwrap();
        let expected = Dyadic::new(BigInt::from(3 * i128::from(k)), -7, u).unwrap();
        assert_eq!(x, expected, "3·2^−7 · {k}");
    }
    assert_eq!(make(3, 5).mul_pow2(i64::MIN, u), Err(Refusal::Range));
    assert_eq!(make(-3, -5).mul_pow2(i64::MAX, u), Err(Refusal::Range));
    assert_eq!(Dyadic::ZERO.mul_pow2(i64::MIN, u), Ok(Dyadic::ZERO));
}

#[test]
fn fractions_need_not_be_in_lowest_terms() {
    let u = &mut Unmetered;
    for n in -60_i64..=60 {
        for d in -40_i64..=40 {
            let got = Dyadic::from_ratio(&BigInt::from(n), &BigInt::from(d), u).unwrap();
            // n/d is dyadic exactly when d divides n·2^6, for |d| ≤ 40.
            let dyadic = d != 0 && (n << 6) % d == 0;
            assert_eq!(got.is_some(), dyadic, "{n}/{d}");
            if let Some(x) = got {
                assert_eq!(scaled(&x) * i128::from(d), i128::from(n) << SCALE, "{n}/{d}");
            }
        }
    }
    for (m, e) in small() {
        let x = make(m, e);
        let (n, d) = x.to_ratio(u).unwrap();
        assert!(d.is_positive() && n.gcd(&d).is_one(), "lowest terms of {m}·2^{e}");
        assert_eq!(Dyadic::from_ratio(&n, &d, u), Ok(Some(x)));
    }
}

/// The limits of the range, from both sides.
#[test]
fn the_range_is_checked_from_both_sides() {
    let u = &mut Unmetered;
    let top = EXP_LIMIT - 1;
    let new = |m: i64, e: i64| Dyadic::new(BigInt::from(m), e, &mut Unmetered);
    // An odd mantissa needs only its own exponent; an even one is refused when its zeros might push it over.
    assert!(new(1, top).is_ok() && new(-7, top).is_ok() && new(1, -top).is_ok());
    assert_eq!(new(1, EXP_LIMIT), Err(Refusal::Range));
    assert_eq!(new(1, -EXP_LIMIT), Err(Refusal::Range));
    assert_eq!(new(2, top), Err(Refusal::Range));
    assert!(new(2, top - 1).is_ok() && new(6, top - 2).is_ok());
    assert_eq!(new(6, top - 1), Err(Refusal::Range), "three bits, so up to two zeros");
    assert_eq!(new(3, i64::MAX), Err(Refusal::Range));
    assert_eq!(new(4, i64::MIN), Err(Refusal::Range));

    let (high, low) = (make(1, top), make(1, -top));
    assert_eq!(high.add(&high, u), Err(Refusal::Range));
    assert_eq!(
        high.sub(&high, u),
        Err(Refusal::Range),
        "by sizes alone, though the answer is 0"
    );
    assert!(make(1, top - 1).add(&make(1, top - 1), u).is_ok());
    assert_eq!(high.add(&low, u), Err(Refusal::Range));
    // The lowest exponent has nothing below it, so its midpoints are refused; one above it is fine.
    assert_eq!(low.midpoint(&Dyadic::ZERO, u), Err(Refusal::Range));
    assert_eq!(make(1, 1 - top).midpoint(&Dyadic::ZERO, u), Ok(low.clone()));
    assert_eq!(
        high.add(&Dyadic::ZERO, u),
        Ok(high.clone()),
        "zero has no exponent to align"
    );
    assert_eq!(Dyadic::ZERO.sub(&high, u), Ok(make(-1, top)));
    assert_eq!(high.mul(&make(1, 1), u), Err(Refusal::Range));
    assert_eq!(low.mul(&make(5, -1), u), Err(Refusal::Range));
    assert_eq!(high.mul(&low, u), Ok(Dyadic::ONE));
    assert_eq!(high.mul(&Dyadic::ZERO, u), Ok(Dyadic::ZERO));
    assert_eq!(make(1, top - 62).mul_int(1, u), Err(Refusal::Range));
    assert!(make(1, top - 63).mul_int(i64::MIN, u).is_ok());
    assert_eq!(high.mul_pow2(1, u), Err(Refusal::Range));
    assert_eq!(low.mul_pow2(-1, u), Err(Refusal::Range));
    assert_eq!(high.mul_pow2(-2 * top, u), Ok(low.clone()));
    assert_eq!(
        high.compare(&low, u),
        Ok(Ordering::Greater),
        "comparison never leaves the range"
    );
    assert_eq!(high.to_ratio(u), Err(Refusal::Range));
    assert_eq!(low.to_ratio(u), Err(Refusal::Range));

    // Never printed: on a failure these numbers have 2^28 bits.
    let limit = i64::try_from(MAX_BITS).unwrap();
    let refused = |x: Result<Dyadic, Refusal>| x.err() == Some(Refusal::Range);
    let no_fraction = |x: &Dyadic| x.to_ratio(&mut Unmetered).err() == Some(Refusal::Range);
    let one = make(1, 0);
    assert!(make(1, limit - 2).add(&one, u).is_ok(), "one bit less than the limit");
    assert!(refused(make(1, limit - 1).add(&one, u)));
    assert!(!no_fraction(&make(1, limit - 1)) && !no_fraction(&make(1, 1 - limit)));
    assert!(no_fraction(&make(1, limit)) && no_fraction(&make(1, -limit)));
}

/// Each operation charges what its twin says, once, and a budget one unit short refuses it.
#[test]
fn the_cost_is_charged_once_and_before_the_work() {
    type Op = fn(&Dyadic, &Dyadic, &mut Budget) -> Result<(), Refusal>;
    type Price = fn(&Dyadic, &Dyadic) -> Cost;
    let ops: [(Op, Price); 8] = [
        (|a, b, m| a.add(b, m).map(drop), |a, b| a.add_cost(b).unwrap()),
        (|a, b, m| a.sub(b, m).map(drop), |a, b| a.add_cost(b).unwrap()),
        (|a, b, m| a.midpoint(b, m).map(drop), |a, b| a.midpoint_cost(b).unwrap()),
        (|a, b, m| a.mul(b, m).map(drop), |a, b| a.mul_cost(b).unwrap()),
        (|a, b, m| a.compare(b, m).map(drop), |a, b| a.compare_cost(b)),
        (
            |a, _, m| a.mul_int(-20, m).map(drop),
            |a, _| a.mul_int_cost(-20).unwrap(),
        ),
        (|a, _, m| a.mul_pow2(9, m).map(drop), |a, _| a.mul_pow2_cost(9).unwrap()),
        (|a, _, m| a.to_ratio(m).map(drop), |a, _| a.to_ratio_cost().unwrap()),
    ];
    for (a, b) in [
        (make(5, 3), make(-7, 0)),
        (make(5, 3), make(9, 3)),
        (make(3, 70), make(1, 0)),
        (Dyadic::ZERO, make(3, 9)),
    ] {
        for (i, (op, cost)) in ops.iter().enumerate() {
            let c = cost(&a, &b);
            assert!(c.work >= 16, "operation {i}");
            let budget = |work, words| Budget {
                work_left: work,
                words_left: words,
            };
            let mut exact = budget(c.work, c.words);
            assert_eq!(op(&a, &b, &mut exact), Ok(()), "operation {i}");
            assert_eq!(
                (exact.work_left, exact.words_left),
                (0, 0),
                "operation {i} charges its cost once"
            );
            let mut short = budget(c.work - 1, c.words);
            assert_eq!(op(&a, &b, &mut short), Err(Refusal::Work), "operation {i}");
            assert_eq!((short.work_left, short.words_left), (c.work - 1, c.words));
            if c.words > 0 {
                let mut short = budget(c.work, c.words - 1);
                assert_eq!(op(&a, &b, &mut short), Err(Refusal::Memory), "operation {i}");
            }
        }
    }
}

/// The figures of n1-spec §4, written out by hand.
#[test]
fn the_costs_are_the_published_ones() {
    let cost = |work, words| Cost { work, words };
    let wide = |bits: i64| make(1, bits - 1).add(&Dyadic::ONE, &mut Unmetered).unwrap();
    assert_eq!(counted(|m| Dyadic::new(BigInt::from(12), 0, m)).1, cost(17, 1));
    assert_eq!(counted(|m| Dyadic::new(BigInt::ZERO, i64::MAX, m)).1, cost(17, 1));
    // 5·2^3 + 9: 40 and 9 in at most 7 bits.
    assert_eq!(counted(|m| make(5, 3).add(&make(9, 0), m)).1, cost(18, 2));
    // The aligned sum of 2^64 and 1 may take 66 bits.
    assert_eq!(counted(|m| make(1, 64).add(&Dyadic::ONE, m)).1, cost(20, 4));
    assert_eq!(
        counted(|m| Dyadic::ZERO.add(&make(1, 1 << 40), m)).1,
        cost(17, 1),
        "no charge for the gap"
    );
    assert_eq!(counted(|m| wide(130).mul(&wide(65), m)).1, cost(16 + 6, 5));
    assert_eq!(counted(|m| wide(130).mul_int(3, m)).1, cost(16 + 3, 4));
    assert_eq!(counted(|m| wide(130).mul_pow2(3, m)).1, cost(16 + 3, 3));
    assert_eq!(counted(|m| make(3, 0).compare(&make(-3, 0), m)).1, cost(16, 0), "signs");
    assert_eq!(
        counted(|m| make(3, 1 << 40).compare(&make(3, 0), m)).1,
        cost(16, 0),
        "top bits"
    );
    assert_eq!(
        counted(|m| wide(130).compare(&wide(130), m)).1,
        cost(16 + 3, 0),
        "digits"
    );
    assert_eq!(
        counted(|m| wide(130).compare(&make(1, 129), m)).1,
        cost(16 + 6, 3),
        "digits after a shift"
    );
    assert_eq!(counted(|m| make(3, 100).to_ratio(m)).1, cost(16 + 3, 3));
    assert_eq!(counted(|m| make(3, -100).to_ratio(m)).1, cost(16 + 3, 3));
    let ratio = |m: &mut Counting| Dyadic::from_ratio(&BigInt::from(6), &BigInt::from(3), m);
    assert_eq!(counted(ratio).1, cost(16 + 1 + 1 + 2, 4));
    // Products of 56, 57 and 1,875 words: words², then 15·a·⌊√(256·b)⌋/32, then the transform's figure.
    assert_eq!(wide(56 * 64).mul_cost(&wide(56 * 64)), Ok(cost(16 + 3136, 112)));
    assert_eq!(
        wide(57 * 64).mul_cost(&wide(57 * 64)),
        Ok(cost(16 + 15 * 57 * 120 / 32, 114))
    );
    assert_eq!(
        wide(120_000).mul_cost(&wide(120_000)),
        Ok(cost(16 + 33 * 3750 * 12 / 4, 3750))
    );
}
