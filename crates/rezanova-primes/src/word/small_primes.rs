// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The one table of small odd primes, built at compile time, and division by them by multiplication. Trial division
//! in the BPSW test and in the factoring cascade, ECM's plans and the sieve's sieving primes all read it.

use super::arith::{inverse_mod_2_64, inverse_mod_2_128};

/// The number of odd primes below 2^16.
pub(crate) const TRIAL_COUNT: usize = 6541;

/// The odd primes below 2^16, ascending: 3, 5, …, 65521 (13 KiB).
pub(crate) static TRIAL_PRIMES: [u16; TRIAL_COUNT] = odd_primes_below_2_16();

/// The odd primes below 2^16, by a sieve of Eratosthenes run at compile time.
const fn odd_primes_below_2_16() -> [u16; TRIAL_COUNT] {
    let mut composite = [false; 1 << 16];
    let mut primes = [0u16; TRIAL_COUNT];
    let mut count = 0;
    let mut i = 3;
    // At most 2^15 passes, one per odd i below 2^16; crossing off runs only for i < 2^8, at most 2^15 times each.
    while i < 1 << 16 {
        if !composite[i] {
            // A 6542nd prime would index out of bounds, which fails the build.
            primes[count] = i as u16;
            count += 1;
            if i < 1 << 8 {
                let mut j = i * i;
                while j < 1 << 16 {
                    composite[j] = true;
                    j += 2 * i;
                }
            }
        }
        i += 2;
    }
    assert!(count == TRIAL_COUNT);
    primes
}

/// How many odd primes are below `bound`; every one of [`TRIAL_PRIMES`] for a bound of 2^16 or more.
pub(crate) const fn count_below(bound: u64) -> usize {
    let mut count = 0;
    // At most one pass per odd prime below 2^16.
    while count < TRIAL_COUNT && (TRIAL_PRIMES[count] as u64) < bound {
        count += 1;
    }
    count
}

/// Division by an odd prime p at the width of `W`, by multiplication: multiplying by p⁻¹ modulo 2^w permutes the
/// w-bit words and sends each multiple k·p to k, so n is a multiple of p exactly when n·p⁻¹ mod 2^w ≤ `max`.
pub(crate) struct Divisor<W> {
    /// p⁻¹ mod 2^w.
    pub(crate) inv: W,
    /// ⌊(2^w − 1)/p⌋.
    pub(crate) max: W,
}

/// The 64-bit [`Divisor`]s of the first `N` of [`TRIAL_PRIMES`].
pub(crate) const fn divisors64<const N: usize>() -> [Divisor<u64>; N] {
    let mut table = [const { Divisor { inv: 0, max: 0 } }; N];
    let mut i = 0;
    // `N` passes.
    while i < N {
        let p = TRIAL_PRIMES[i] as u64;
        table[i] = Divisor {
            inv: inverse_mod_2_64(p),
            max: u64::MAX / p,
        };
        i += 1;
    }
    table
}

/// The 128-bit [`Divisor`]s of the first `N` of [`TRIAL_PRIMES`].
pub(crate) const fn divisors128<const N: usize>() -> [Divisor<u128>; N] {
    let mut table = [const { Divisor { inv: 0, max: 0 } }; N];
    let mut i = 0;
    // `N` passes.
    while i < N {
        let p = TRIAL_PRIMES[i] as u128;
        table[i] = Divisor {
            inv: inverse_mod_2_128(p),
            max: u128::MAX / p,
        };
        i += 1;
    }
    table
}
