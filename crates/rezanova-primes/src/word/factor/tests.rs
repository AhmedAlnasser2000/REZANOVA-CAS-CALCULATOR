// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The cascade's unit tests (tests only, never built into the library).

use super::hart::*;
use super::rho::*;
use super::squfof::*;
use super::trial::*;
use super::*;
use crate::meter::{Budget, Counting, Unmetered};
use crate::rng::Stream;
use crate::word::arith::tally::Tallied;
use crate::word::arith::{Mont64, SQUARE_FILTERS, isqrt64, isqrt128, square_root};
use crate::word::prime::{bpsw64, bpsw128};
use crate::word::small_primes::TRIAL_PRIMES;

/// The smallest prime at least `x`, below 2^64.
fn prime_from(x: u64) -> u64 {
    // Prime gaps below 2^64 are under 1,600.
    (x | 1..).step_by(2).take(1000).find(|&p| bpsw64(p)).unwrap()
}

/// The smallest prime at least `x`, below 2^128.
fn prime_from_128(x: u128) -> u128 {
    (x | 1..).step_by(2).take(10_000).find(|&p| bpsw128(p)).unwrap()
}

fn wide(s: &mut Stream) -> u128 {
    (u128::from(s.next_u64()) << 64) | u128::from(s.next_u64())
}

#[test]
fn the_trial_table_holds_the_odd_primes_below_2_16() {
    let naive: Vec<u16> = (3..1u32 << 16)
        .step_by(2)
        .filter(|&p| (3..).step_by(2).take_while(|d| d * d <= p).all(|d| p % d != 0))
        .map(|p| p as u16)
        .collect();
    assert_eq!(TRIAL_PRIMES.as_slice(), naive.as_slice());
    assert!(TRIAL_PRIMES[TRIAL_USED - 1] < 1 << TRIAL_BITS);
    const { assert!(TRIAL_NEXT > 1 << TRIAL_BITS) };
    assert!(
        naive
            .iter()
            .all(|&p| (u64::from(p) < 1 << TRIAL_BITS) || u64::from(p) >= TRIAL_NEXT)
    );
    for (&p, d) in TRIAL_PRIMES.iter().zip(&TRIAL_DIVISORS) {
        assert_eq!(u64::from(p).wrapping_mul(d.inv), 1, "{p}");
        assert_eq!(d.max, u64::MAX / u64::from(p), "{p}");
    }
}

#[test]
fn division_by_inverses_matches_the_remainder() {
    let mut s = Stream::new(&[8], 1, 0);
    for i in 0..20_000 {
        let index = s.below(TRIAL_USED as u64) as usize;
        let (p, inverse) = (TRIAL_PRIMES[index], TRIAL_DIVISORS[index].inv);
        let wide_p = u128::from(p);
        let x = wide(&mut s) >> s.below(128);
        // Multiples too, the largest of each width among them.
        let m = match i % 4 {
            0 => x,
            1 => x / wide_p * wide_p,
            2 => u128::from(u64::MAX / u64::from(p) * u64::from(p)),
            _ => u128::MAX / wide_p * wide_p,
        };
        let want = m.is_multiple_of(wide_p).then(|| m / wide_p);
        assert_eq!(divide(m, p, inverse), want, "{m} {p}");
        let next = m.wrapping_add(1);
        assert_eq!(
            divide(next, p, inverse).is_some(),
            next.is_multiple_of(wide_p),
            "{m} {p}"
        );
    }
    let three = TRIAL_DIVISORS[0].inv;
    assert_eq!(divide(0, 3, three), Some(0));
    assert_eq!(divide(u128::MAX, 3, three), Some(u128::MAX / 3));
    assert_eq!(divide(u64::MAX.into(), 3, three), Some((u64::MAX / 3).into()));
}

#[test]
fn the_first_dividing_trial_prime_is_found_at_either_width() {
    let naive = |m: u128, from: usize, end: usize| (from..end).find(|&i| m.is_multiple_of(u128::from(TRIAL_PRIMES[i])));
    let mut s = Stream::new(&[8], 4, 0);
    for i in 0..20_000u32 {
        // Numbers of both widths, and multiples of a chosen trial prime so that a hit lands at every index.
        let index = s.below(TRIAL_USED as u64) as usize;
        let base = wide(&mut s) >> s.below(128);
        let m = match i % 3 {
            0 => base,
            1 => base / u128::from(TRIAL_PRIMES[index]).max(1) * u128::from(TRIAL_PRIMES[index]),
            _ => u128::from(base as u64),
        };
        if m < 2 {
            continue;
        }
        let (from, end) = {
            let a = s.below(TRIAL_USED as u64) as usize;
            let b = s.below(TRIAL_USED as u64) as usize;
            (a.min(b), a.max(b))
        };
        assert_eq!(
            first_divisor(m, from, end),
            naive(m, from, end),
            "{m} in [{from}, {end})"
        );
    }
    // The whole range, and an empty one.
    assert_eq!(first_divisor(3 * 4091, 0, TRIAL_USED), Some(0));
    assert_eq!(first_divisor(4091, 0, TRIAL_USED), naive(4091, 0, TRIAL_USED));
    assert_eq!(first_divisor(4091, 7, 7), None);
    assert_eq!(first_divisor(4091, 0, TRIAL_USED + 1), None);
}

#[test]
fn trial_division_is_charged_per_prime_tried() {
    // 15 and 105 try only the primes up to their square roots, and stop once p² passes what is left.
    // The cascade's work alone, before the certificates.
    let used = TRIAL_USED as u64;
    let next = u128::from(TRIAL_NEXT);
    // A product of two primes just below the trial bound: every prime up to √n is tried, in one block.
    let two_trial_primes = u128::from(TRIAL_PRIMES[TRIAL_USED - 2]) * u128::from(TRIAL_PRIMES[TRIAL_USED - 1]);
    let up_to_root = TRIAL_PRIMES.partition_point(|&p| u128::from(p) * u128::from(p) <= two_trial_primes) as u64;
    for (n, work) in [
        (15u128, 1),
        (105, 3),
        (1 << 20, 0),
        (two_trial_primes, up_to_root),
        // The square of the first prime above the bound: trial division is exhausted, and the perfect-power step
        // then finishes the part with no further charge.
        (next * next, used),
    ] {
        let mut meter = Counting::default();
        let f = split(n, &mut meter);
        assert_eq!(f.product(), BigInt::from(n));
        assert_eq!(meter.work, work, "{n}");
    }
    // The rest after trial division is prime: BPSW is charged at the rest's width, 8 products per bit.
    let m61 = (1u128 << 61) - 1;
    let m89 = (1u128 << 89) - 1;
    for (n, work) in [
        (3 * m61, used + 8 * 61),
        (m61 << 66, used + 8 * 61),
        (3 * m89, 4 * used + 4 * 8 * 89),
    ] {
        let mut meter = Counting::default();
        split(n, &mut meter);
        assert_eq!(meter.work, work, "{n}");
    }
}

#[test]
fn wide_square_roots_are_exact() {
    for k in [
        1u128 << 32,
        (1 << 32) + 1,
        (1 << 40) - 1,
        1 << 43,
        1 << 62,
        (1 << 63) - 1,
    ] {
        let square = k * k;
        for x in [square - 1, square, square + 1] {
            assert_eq!(isqrt_wide(x), isqrt128(x), "{x}");
        }
    }
    for x in [
        u64::MAX.into(),
        1 << 64,
        (1 << 64) + 1,
        1 << 125,
        3 << 100,
        (1 << 126) - 1,
    ] {
        assert_eq!(isqrt_wide(x), isqrt128(x), "{x}");
    }
    let mut s = Stream::new(&[8], 2, 0);
    for _ in 0..10_000 {
        let x = wide(&mut s) >> (2 + s.below(126));
        assert_eq!(isqrt_wide(x), isqrt128(x), "{x}");
    }
}

#[test]
fn the_square_test_matches_the_root() {
    for k in [0u64, 1, 2, 3, 63, 64, 65, 1 << 20, (1 << 32) - 1] {
        assert_eq!(square_root(k * k), Some(k));
        if k > 1 {
            assert_eq!(square_root(k * k - 1), None);
            assert_eq!(square_root(k * k + 1), None);
        }
    }
    let mut s = Stream::new(&[8], 3, 0);
    for _ in 0..20_000 {
        let m = s.next_u64() >> s.below(64);
        let r = isqrt64(m);
        assert_eq!(square_root(m), (r * r == m).then_some(r), "{m}");
    }
    assert_eq!(SQUARE_FILTERS.map(|(modulus, _)| modulus), [64, 63, 65, 11]);
    for (modulus, mask) in SQUARE_FILTERS {
        for r in 0..modulus {
            let square = (0..modulus).any(|x| x * x % modulus == r);
            assert_eq!((mask >> r) & 1 == 1, square, "{r} mod {modulus}");
        }
    }
}

#[test]
fn hart_splits_and_is_charged_per_batch() {
    for (a, b) in [
        (65_537, 70_001),
        (1 << 20, 3 << 20),
        (1 << 24, (1 << 24) + 99_999),
        (1 << 27, 5 << 27),
    ] {
        let (p, q) = (prime_from(a), prime_from(b));
        let mut meter = Counting::default();
        let mut ledger = Vec::new();
        let Split::Found(f) = hart(p * q, &mut meter, &mut ledger) else {
            panic!("{p}·{q}");
        };
        assert!(f == p.into() || f == q.into(), "{p}·{q}");
        let steps = ledger[0].params[1];
        let attempt = Attempt {
            method: Method::Hart,
            params: [480, steps, 0],
            runs: 1,
        };
        assert_eq!(ledger, [attempt]);
        assert_eq!(meter.work, steps.div_ceil(BATCH) * BATCH * HART_STEP_UNITS);
    }
    // A prime runs to the bound; a budget of two batches stops in the third.
    let p = prime_from(1 << 45);
    let mut ledger = Vec::new();
    assert!(matches!(hart(p, &mut Unmetered, &mut ledger), Split::Failed));
    assert_eq!(ledger[0].params[1], HART_STEPS);
    let mut budget = Budget {
        work_left: 3 * BATCH * HART_STEP_UNITS - 1,
        words_left: u64::MAX,
    };
    let mut ledger = Vec::new();
    assert!(matches!(hart(p, &mut budget, &mut ledger), Split::Stopped(Stop::Work)));
    assert_eq!(ledger[0].params[1], 2 * BATCH);
}

/// How many SQUFOF multipliers keep k·n below 2^64.
fn fitting(n: u64) -> u64 {
    SQUFOF_MULTIPLIERS.iter().filter(|k| k.checked_mul(n).is_some()).count() as u64
}

#[test]
fn squfof_races_the_multipliers_that_fit() {
    let mut found = 0;
    for i in 0..20 {
        let (p, q) = (
            prime_from((1 << 29) + i * 7_919_993),
            prime_from((1 << 31) - i * 9_999_991),
        );
        let mut meter = Counting::default();
        let mut ledger = Vec::new();
        if let Split::Found(f) = squfof(p * q, &mut meter, &mut ledger) {
            assert!(f == p.into() || f == q.into(), "{p}·{q}");
            found += 1;
        }
        // The multipliers with k·n below 2^64 race.
        assert_eq!(ledger[0].params[0], fitting(p * q));
        assert!(meter.work.is_multiple_of(BATCH * SQUFOF_STEP_UNITS));
    }
    assert!(found >= 19, "{found}");
    // Just below 2^62 only k = 1 and k = 3 keep k·n below 2^64.
    let (p, q) = (prime_from(3 << 30), prime_from((1 << 62) / (3 << 30) - 1000));
    assert!(p * q < 1 << 62);
    assert_eq!(fitting(p * q), 2);
    let mut ledger = Vec::new();
    let outcome = squfof(p * q, &mut Unmetered, &mut ledger);
    assert_eq!(ledger[0].params[0], 2);
    if let Split::Found(f) = outcome {
        assert!(f == p.into() || f == q.into());
    }
    // A prime: every racer ends its cycle or reaches its bound without a factor.
    let mut ledger = Vec::new();
    assert!(matches!(
        squfof(prime_from(1 << 50), &mut Unmetered, &mut ledger),
        Split::Failed
    ));
    assert!(ledger[0].params[1] <= 16 * SQUFOF_STEPS);
}

#[test]
fn rho_splits_at_both_widths_and_counts_its_products() {
    let p = prime_from(1 << 20);
    for n in [
        u128::from(p) * u128::from(prime_from(1 << 40)),
        u128::from(p) * prime_from_128(1 << 100),
    ] {
        let mut meter = Counting::default();
        let mut ledger = Vec::new();
        let outcome = match u64::try_from(n) {
            Ok(small) => rho(
                &Mont64::new(small).unwrap(),
                1,
                &Limits::DEFAULT,
                &mut meter,
                &mut ledger,
            ),
            Err(_) => rho(&Mont128::new(n).unwrap(), 1, &Limits::DEFAULT, &mut meter, &mut ledger),
        };
        assert!(matches!(outcome, Split::Found(f) if f == u128::from(p)), "{n}");
        assert_eq!(ledger[0].method, Method::Rho);
        assert_eq!(ledger[0].params[..2], [1, RHO_START]);
    }
    // A prime modulus runs to the bound, and is charged exactly for the products and gcds it runs.
    let tallied = Tallied::new(Mont64::new(prime_from(1 << 62)).unwrap());
    let mut meter = Counting::default();
    let mut ledger = Vec::new();
    assert!(matches!(
        rho(&tallied, 3, &Limits::DEFAULT, &mut meter, &mut ledger),
        Split::Failed
    ));
    assert_eq!(ledger[0].params, [3, RHO_START, RHO_ITERATIONS - RHO_BATCH]);
    assert_eq!(meter.work, tallied.products.get() + 16 * tallied.gcds.get());
}

#[test]
fn rho_stops_on_a_refused_batch() {
    let n = prime_from(1 << 62);
    let mut budget = Budget {
        work_left: 1000,
        words_left: u64::MAX,
    };
    let mut ledger = Vec::new();
    let outcome = rho(&Mont64::new(n).unwrap(), 1, &Limits::DEFAULT, &mut budget, &mut ledger);
    assert!(matches!(outcome, Split::Stopped(Stop::Work)));
    assert!(ledger[0].params[2] > 0 && budget.work_left < 2 * RHO_BATCH + 16);
}

#[test]
fn an_open_part_keeps_its_attempts() {
    // A 64-bit semiprime that micro-ECM needs at least two curves for, with a budget that covers trial division,
    // BPSW's base-2 test (2 products per bit; the composite fails it, so its Lucas part is never charged), the
    // plan and one curve less than it needs.
    let semiprimes = [
        (3_596_218_603u64, 3_689_862_217u64),
        (2_939_272_027, 3_876_648_143),
        (2_526_895_081, 3_851_080_769),
    ];
    let micro = ecm::MICRO_PLANS.last().unwrap().plan();
    let (b1, b2) = (micro.b1, micro.b2);
    let curve = micro.curve_products(64);
    let mut checked = false;
    for (p, q) in semiprimes {
        let n = p * q;
        // The curves one at a time until one splits n: a budget one curve short of that leaves the part open,
        // whatever the lane count.
        let ar = Mont64::new(n).unwrap();
        let needed = (0..u64::from(micro_band(n).curves))
            .position(|c| {
                let mut ledger = Vec::new();
                let split = ecm::run::<_, 1>(&ar, &micro, 1, ecm::FIRST_SIGMA + c, &mut Unmetered, &mut ledger);
                matches!(split, Split::Found(_))
            })
            .map(|c| c as u64 + 1)
            .expect("micro-ECM splits the semiprime");
        if needed < 2 {
            continue;
        }
        let budget = TRIAL_USED as u64 + 2 * 64 + (needed - 1) * curve;
        let mut meter = Budget {
            work_left: budget,
            words_left: u64::MAX,
        };
        let f = factor_u64(n, &mut meter);
        let trial = Attempt {
            method: Method::TrialDivision,
            params: [1 << TRIAL_BITS, TRIAL_USED as u64, 0],
            runs: 1,
        };
        let ecm = Attempt {
            method: Method::Ecm,
            params: [b1, b2, ecm::FIRST_SIGMA],
            runs: needed - 1,
        };
        let effort = Effort {
            stop: Some(Stop::Work),
            work: budget,
            ledger: vec![trial, ecm],
        };
        assert_eq!(f.factors.len(), 1);
        assert_eq!(f.factors[0].value, BigInt::from(n));
        assert_eq!(f.factors[0].status, FactorStatus::Composite(effort));
        checked = true;
    }
    assert!(checked);
}

#[test]
fn an_unfinished_prime_test_is_undecided_never_composite() {
    let m61 = (1u64 << 61) - 1;
    let used = TRIAL_USED as u64;
    let trial = |tried| Attempt {
        method: Method::TrialDivision,
        params: [1 << TRIAL_BITS, tried, 0],
        runs: 1,
    };
    let open = |n: u64, budget: u64| {
        let mut meter = Budget {
            work_left: budget,
            words_left: u64::MAX,
        };
        let f = factor_u64(n, &mut meter);
        assert_eq!(f.product(), BigInt::from(n));
        f.factors.last().unwrap().status.clone()
    };
    let effort = |work, tried| Effort {
        stop: Some(Stop::Work),
        work,
        ledger: vec![trial(tried)],
    };
    // 3·M61 with a budget for trial division only: BPSW on the prime M61 is refused.
    assert_eq!(open(3 * m61, used), FactorStatus::Undecided(effort(used, used)));
    // M61 with no budget: trial division itself is refused.
    assert_eq!(open(m61, 0), FactorStatus::Undecided(effort(0, 0)));
    // A 64-bit semiprime: refused in BPSW's base-2 charge, it is not yet shown composite; refused after BPSW
    // fails (at micro-ECM's first curve), it is composite with the stop.
    let n = 3_596_218_603 * 3_689_862_217;
    assert_eq!(open(n, used + 2 * 64 - 1), FactorStatus::Undecided(effort(used, used)));
    assert_eq!(
        open(n, used + 2 * 64),
        FactorStatus::Composite(effort(used + 2 * 64, used))
    );
}

/// The methods the splitting steps try on `v` until one splits it, unmetered.
fn methods_tried(v: u128) -> Vec<(Method, u64)> {
    let mut ledger = Vec::new();
    let outcome = attempt(v, &mut ledger, &mut None, &Limits::DEFAULT, &mut Unmetered);
    assert!(matches!(outcome, Outcome::Found(_)), "{v}");
    ledger.iter().map(|a| (a.method.clone(), a.params[0])).collect()
}

#[test]
fn the_cascade_tries_the_methods_in_order() {
    // Rho first below 2^32.
    let small = u128::from(prime_from(1 << 10)) * u128::from(prime_from(1 << 20));
    assert_eq!(small >> RHO_FIRST_BITS, 0);
    assert_eq!(methods_tried(small), [(Method::Rho, 1)]);
    // Micro-ECM first from 2^32 to 2^64, with its band's B1.
    let band = u128::from(prime_from(1 << 20)) * u128::from(prime_from(3 << 20));
    assert!(band >> RHO_FIRST_BITS > 0);
    assert_eq!(methods_tried(band), [(Method::Ecm, micro_band(band as u64).plan().b1)]);
    let top = 3_596_218_603 * 3_689_862_217;
    assert_eq!(
        methods_tried(top),
        [(Method::Ecm, ecm::MICRO_BANDS[ecm::MICRO_BANDS.len() - 1].1)]
    );
    // Tiny ECM above 2^64.
    assert_eq!(
        methods_tried(263_269_037_556_253 * 281_413_938_486_539),
        [(Method::Ecm, ecm::TINY_B1)]
    );
}

#[test]
fn every_method_failing_leaves_the_part_composite_with_its_ledger() {
    // Step 7: with tiny ECM cut to one curve and rho to one batch, nothing splits this 128-bit semiprime of two
    // 64-bit primes (a frozen row), and the part is left `Composite` with no refusal and every attempt recorded.
    // Above 2^64 the other methods do not take the part's size, so these two bounds are all it takes.
    let n = 211_978_304_996_673_437_159_366_382_594_967_497_163;
    let limits = Limits {
        tiny_curves: 1,
        rho_iterations: 2 * RHO_BATCH,
    };
    let mut ledger = Vec::new();
    let mut counted = Counting::default();
    let outcome = attempt(n, &mut ledger, &mut None, &limits, &mut counted);
    assert!(
        matches!(
            outcome,
            Outcome::Open {
                stop: None,
                composite: true
            }
        ),
        "{n} was split or left undecided"
    );
    // In the order they were attempted: tiny ECM, then rho for c = 1, 2, 3, 4.
    let ecm = Attempt {
        method: Method::Ecm,
        params: [ecm::TINY_B1, ecm::TINY_B2_PER_B1 * ecm::TINY_B1, ecm::FIRST_SIGMA],
        runs: 1,
    };
    let rho = |c| Attempt {
        method: Method::Rho,
        params: [c, RHO_START, limits.rho_iterations - RHO_BATCH],
        runs: 1,
    };
    let mut expected = vec![ecm];
    expected.extend(RHO_CS.map(rho));
    assert_eq!(ledger, expected);
    // The work is charged for what ran: one curve and rho's batches at 128 bits.
    assert!(counted.work > 0);
    // The same part under the cascade's own bounds splits, so the ledger above is the bounds' doing.
    let mut split_ledger = Vec::new();
    let outcome = attempt(n, &mut split_ledger, &mut None, &Limits::DEFAULT, &mut Unmetered);
    assert!(matches!(outcome, Outcome::Found(_)), "{n}");
}

#[test]
#[ignore = "tiny ECM's whole cap at 128 bits: run by the CI steps \"primes, frozen data, optimized (64-bit digits)\" and \"(32-bit digits)\" (--release --include-ignored)"]
fn the_hardest_frozen_semiprime_splits_within_the_cap() {
    // The frozen 128-bit semiprime that needs the most curves (353 of the 384 the cap allows; a cap of 200 left
    // it, and four others, unsplit before Task 11). Above 2^64 only tiny ECM and rho run, so the curves are what
    // splits it.
    let n = 126_269_537_441_757_396_691_151_465_588_044_092_169;
    let mut ledger = Vec::new();
    let outcome = attempt(n, &mut ledger, &mut None, &Limits::DEFAULT, &mut Unmetered);
    let Outcome::Found(d) = outcome else {
        panic!("{n} was not split");
    };
    assert!(proper_divisor(d, n));
    assert_eq!(ledger.len(), 1);
    assert_eq!(ledger[0].method, Method::Ecm);
    assert_eq!(ledger[0].params[0], ecm::TINY_B1);
    assert!(ledger[0].runs <= u64::from(ecm::TINY_CURVES), "{}", ledger[0].runs);
    // The whole answer and its work, which the golden files pinned until Task 11's fix round moved the case here:
    // it alone took about 10 s of the debug golden test.
    let mut meter = Counting::default();
    let f = factor_u128(n, &mut meter);
    let values: Vec<BigInt> = f.factors.iter().map(|x| x.value.clone()).collect();
    let primes = [10_070_951_521_602_495_737u128, 12_537_994_763_543_982_737];
    assert_eq!(values, primes.map(BigInt::from));
    let proved = |x: &Factor| matches!(x.status, FactorStatus::Prime(_)) && x.exponent == 1;
    assert!(f.factors.iter().all(proved));
    assert_eq!(meter.work, 409_941_407);
}

#[test]
fn micro_ecm_takes_its_band_from_the_bit_length() {
    // Each band's top and the bit length after it, and a length below the first band.
    let mut lengths = vec![(33, ecm::MICRO_BANDS[0])];
    for (i, &band) in ecm::MICRO_BANDS.iter().enumerate() {
        lengths.push((band.0, band));
        if let Some(&next) = ecm::MICRO_BANDS.get(i + 1) {
            lengths.push((band.0 + 1, next));
        }
    }
    for (bits, (_, b1, b2, _, _)) in lengths {
        // Two primes whose product has exactly `bits` bits.
        let p = prime_from(1 << (bits / 2 - 1));
        let q = prime_from((1u64 << (bits - 1)) / p + 1);
        let n = p * q;
        assert_eq!(u64::BITS - n.leading_zeros(), bits, "{n}");
        let mut ledger = Vec::new();
        assert!(
            matches!(micro_ecm(n, &mut Unmetered, &mut ledger), Split::Found(_)),
            "{n}"
        );
        assert_eq!(ledger[0].params[..2], [b1, b2], "{n}");
    }
}
