// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The work meter's contract (gate N0): work is charged before a step runs, a refused charge takes nothing, a budget
//! never goes below zero, and totals never wrap around.

use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;
use rezanova_numerics::cost::{COST_MODEL_VERSION, plus, words, words_of_bits};
use rezanova_numerics::{Budget, Counting, Meter, Stop, Unmetered};

fn cost(work: u64, words: u64) -> Cost {
    Cost { work, words }
}

#[test]
fn the_model_is_provisional_until_gate_n4() {
    assert_eq!(COST_MODEL_VERSION, 0);
}

#[test]
fn sizes_are_64_bit_words_and_at_least_one() {
    for (bits, expected) in [
        (0, 1),
        (1, 1),
        (63, 1),
        (64, 1),
        (65, 2),
        (128, 2),
        (129, 3),
        (u64::MAX - 63, (1 << 58) - 1),
        (u64::MAX - 62, 1 << 58),
        (u64::MAX, 1 << 58),
    ] {
        assert_eq!(words_of_bits(bits), expected, "{bits} bits");
    }
}

#[test]
fn sizes_of_integers_agree_with_bigints_own_model_at_every_digit_size() {
    for bits in [0u64, 1, 31, 32, 33, 63, 64, 65, 95, 96, 97, 127, 128, 129, 1000, 4096] {
        let x = if bits == 0 {
            BigInt::ZERO
        } else {
            BigInt::ONE.shl(bits - 1)
        };
        assert_eq!(x.bit_len(), bits);
        assert_eq!(words(&x), rezanova_bigint::cost::words(&x), "{bits} bits");
        assert_eq!(words(&-&x), words(&x), "the sign costs nothing");
    }
}

#[test]
fn a_sum_of_costs_never_wraps() {
    assert_eq!(plus(cost(2, 3), cost(5, 7)), cost(7, 10));
    assert_eq!(plus(cost(u64::MAX, 1), cost(1, u64::MAX)), cost(u64::MAX, u64::MAX));
}

#[test]
fn a_budget_pays_exactly_down_to_zero() {
    let mut budget = Budget {
        work_left: 10,
        words_left: 4,
    };
    assert_eq!(budget.charge(cost(7, 4)), Ok(()));
    assert_eq!((budget.work_left, budget.words_left), (3, 0));
    assert_eq!(budget.charge(cost(3, 0)), Ok(()));
    assert_eq!((budget.work_left, budget.words_left), (0, 0));
    assert_eq!(budget.charge(cost(0, 0)), Ok(()));
    assert_eq!(budget.charge(cost(1, 0)), Err(Stop::Work));
    assert_eq!(budget.charge(cost(0, 1)), Err(Stop::Memory));
}

#[test]
fn a_refused_charge_takes_nothing_from_either_amount() {
    // Work refused with enough memory, memory refused with enough work, and both short (work is named first).
    for (charge, stop) in [
        (cost(11, 1), Stop::Work),
        (cost(1, 5), Stop::Memory),
        (cost(11, 5), Stop::Work),
        (cost(u64::MAX, u64::MAX), Stop::Work),
    ] {
        let mut budget = Budget {
            work_left: 10,
            words_left: 4,
        };
        assert_eq!(budget.charge(charge), Err(stop));
        assert_eq!((budget.work_left, budget.words_left), (10, 4), "{charge:?}");
    }
}

#[test]
fn counting_adds_up_and_stays_at_the_top() {
    let mut meter = Counting::default();
    assert_eq!(meter.charge(cost(3, 1)), Ok(()));
    assert_eq!(meter.charge(cost(4, 2)), Ok(()));
    assert_eq!((meter.work, meter.words), (7, 3));
    assert_eq!(meter.charge(cost(u64::MAX, u64::MAX)), Ok(()));
    assert_eq!((meter.work, meter.words), (u64::MAX, u64::MAX));
}

#[test]
fn unmetered_accepts_everything_and_meters_can_be_passed_on() {
    fn step(meter: &mut dyn Meter) -> Result<u32, Stop> {
        meter.charge(cost(5, 1))?;
        Ok(42)
    }
    assert_eq!(step(&mut Unmetered), Ok(42));
    let mut budget = Budget {
        work_left: 4,
        words_left: 1,
    };
    assert_eq!(step(&mut budget), Err(Stop::Work));
}
