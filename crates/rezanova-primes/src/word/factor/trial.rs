// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Step 1 of the cascade: trial division by the odd primes below 2^[`TRIAL_BITS`].

use alloc::vec::Vec;

use super::prime_factor;
use crate::factored::Factor;
use crate::meter::{Meter, Stop, mulmod64_cost, mulmod128_cost};
use crate::word::arith::lift_inverse;
use crate::word::small_primes::{self, Divisor, TRIAL_COUNT, TRIAL_PRIMES};

/// Trial division tries the odd primes below 2^`TRIAL_BITS`; the cascade finds larger factors.
///
/// Task 11 (native, release): trying all the primes below 2^16, as the first version did, cost about 11 µs on every
/// input; 2^12 is 564 primes and about 0.37 µs. Over 2,500 frozen rows each of 2^11, 2^12 and 2^13 was within the
/// machine's noise on 64-bit semiprimes (43.4, 44.1 and — by work — 6 % more), while 2^12 was the best of them on
/// random 64-bit input (14.9 µs against 15.7 at 2^11) and on `prove_u64` (16.3 against 17.2), because a prime that
/// trial division leaves behind costs a BPSW test and a pass of the cascade.
pub(super) const TRIAL_BITS: u32 = 12;

/// How many odd primes are below 2^[`TRIAL_BITS`].
pub(super) const TRIAL_USED: usize = small_primes::count_below(1 << TRIAL_BITS);

/// The smallest prime above the trial primes: a part with no trial prime factor that is below its square is prime.
pub(super) const TRIAL_NEXT: u64 = if TRIAL_USED < TRIAL_COUNT {
    TRIAL_PRIMES[TRIAL_USED] as u64
} else {
    65_537
};

/// The 64-bit [`Divisor`]s of the trial primes.
pub(super) static TRIAL_DIVISORS: [Divisor<u64>; TRIAL_USED] = small_primes::divisors64();

/// Trial division is charged per block of this many primes.
pub(super) const TRIAL_BLOCK: usize = 1 << 10;

/// Trial primes tested together, with one branch for the group (see [`first_divisor`]).
pub(super) const TRIAL_GROUP: usize = 8;

/// How trial division ended.
pub(super) enum Trial {
    /// What is left is 1 or a prime: no prime up to its square root divides it.
    Prime,
    /// Every trial prime was tried.
    Exhausted,
    /// The meter refused a block.
    Stopped(Stop),
}

/// Whether the odd prime `p`, with p⁻¹ ≡ `inverse` (mod 2^64), divides `m`, and the quotient if it does.
///
/// Multiplying by p⁻¹ modulo 2^w permutes the w-bit words and sends each multiple k·p to k, so m is a multiple of p
/// exactly when q = m·p⁻¹ mod 2^w has q·p < 2^w, and then q = m/p. At 128 bits the inverse is lifted by one Newton
/// step, which doubles its correct bits from 64 to 128.
pub(super) fn divide(m: u128, p: u16, inverse: u64) -> Option<u128> {
    if let Ok(small) = u64::try_from(m) {
        let q = small.wrapping_mul(inverse);
        q.checked_mul(u64::from(p)).map(|_| u128::from(q))
    } else {
        let p = u128::from(p);
        let q = m.wrapping_mul(lift_inverse(p, inverse));
        q.checked_mul(p).map(|_| q)
    }
}

/// The index of the first trial prime from `from` up to `end` that divides `m`, if any. Below 2^64 a group of
/// [`TRIAL_GROUP`] primes is tested with one branch (m·p⁻¹ mod 2^64 ≤ ⌊(2^64 − 1)/p⌋, as in [`divide`]): the
/// products are independent, and a dividing prime is rare.
pub(super) fn first_divisor(m: u128, from: usize, end: usize) -> Option<usize> {
    let divisors = TRIAL_DIVISORS.get(from..end)?;
    let Ok(small) = u64::try_from(m) else {
        let hit = TRIAL_PRIMES[from..end]
            .iter()
            .zip(divisors)
            .position(|(&p, d)| divide(m, p, d.inv).is_some());
        return hit.map(|i| from + i);
    };
    // One pass per group.
    for (g, group) in divisors.chunks(TRIAL_GROUP).enumerate() {
        let hit = group
            .iter()
            .fold(false, |hit, d| hit | (small.wrapping_mul(d.inv) <= d.max));
        if hit {
            let i = group.iter().position(|d| small.wrapping_mul(d.inv) <= d.max)?;
            return Some(from + g * TRIAL_GROUP + i);
        }
    }
    None
}

/// Divides the odd `m > 1` by the odd primes below 2^[`TRIAL_BITS`], pushing each prime found; returns how it ended
/// and how many primes were tried.
pub(super) fn trial_division(m: &mut u128, out: &mut Vec<Factor>, meter: &mut dyn Meter) -> (Trial, u64) {
    let mut next = 0;
    // At most one pass per block of 1,024 primes, and one more to see that none is left.
    for _ in 0..=TRIAL_USED.div_ceil(TRIAL_BLOCK) {
        // Only the primes with p² ≤ m are worth trying.
        let worth = match u64::try_from(*m) {
            Ok(small) if small < TRIAL_NEXT * TRIAL_NEXT => {
                TRIAL_PRIMES[..TRIAL_USED].partition_point(|&p| u64::from(p) * u64::from(p) <= small)
            }
            _ => TRIAL_USED,
        };
        let end = worth.min(next + TRIAL_BLOCK);
        if end <= next {
            // With every trial prime tried, a composite has a factor of at least `TRIAL_NEXT`.
            let prime = worth < TRIAL_USED || *m < u128::from(TRIAL_NEXT) * u128::from(TRIAL_NEXT);
            return (if prime { Trial::Prime } else { Trial::Exhausted }, next as u64);
        }
        let count = (end - next) as u64;
        let cost = if *m >> 64 == 0 {
            mulmod64_cost(count)
        } else {
            mulmod128_cost(count)
        };
        if let Err(stop) = meter.charge(cost) {
            return (Trial::Stopped(stop), next as u64);
        }
        let mut from = next;
        // Each pass finds a dividing prime at or after `from` and moves past it, or ends the block.
        while let Some(i) = first_divisor(*m, from, end) {
            let (p, inverse) = (TRIAL_PRIMES[i], TRIAL_DIVISORS[i].inv);
            let mut exponent = 0;
            // At most 80 passes: 3^81 > 2^128.
            for _ in 0..u128::BITS {
                let Some(q) = divide(*m, p, inverse) else { break };
                *m = q;
                exponent += 1;
            }
            out.push(prime_factor(u128::from(p), exponent));
            if u128::from(p) * u128::from(p) > *m {
                return (Trial::Prime, i as u64 + 1);
            }
            from = i + 1;
        }
        next = end;
    }
    (Trial::Exhausted, next as u64)
}
