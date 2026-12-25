// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Small primes (PRIMES1 §3, `sieve.rs`): a segmented sieve of Eratosthenes, and the next and previous prime.
//!
//! **The sieve.** One byte stands for 30 numbers, a bit for each residue 1, 7, 11, 13, 17, 19, 23, 29; the primes
//! below 30 are listed. The segment size is a function of the range only ([`segment_bytes`]). The sieving primes go
//! up to `isqrt64(hi − 1)`, but no further than [`BASE_LIMIT`] = 2^20: all the primes below 2^32 would be 2·10^8 of
//! them, more memory than a browser gives. Ranges that end above that limit's square (about 2^40) are therefore
//! sieved as far as the limit, and each survivor is confirmed by the strengthened BPSW test, which is exact for
//! every `u64` (the Feitsma–Galway list of base-2 pseudoprimes, verified up to 2^64).

use alloc::vec;
use alloc::vec::Vec;
use core::iter::FusedIterator;

use crate::meter::{Meter, Stop};
use crate::word::arith::isqrt64;
use crate::word::prime::{bpsw64, prime_u64};
use crate::word::small_primes::TRIAL_PRIMES;

/// The largest sieving prime ever used.
const BASE_LIMIT: u64 = 1 << 20;

/// The primes below 30.
const SMALL: [u64; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];

/// The residues modulo 30 coprime to 30: bit `i` of the byte `k` stands for `30k + RESIDUES[i]`.
const RESIDUES: [u64; 8] = [1, 7, 11, 13, 17, 19, 23, 29];

/// From `RESIDUES[i]` to the next number coprime to 30.
const GAPS: [u64; 8] = [6, 4, 2, 4, 2, 4, 6, 2];

/// The byte mask of the number with residue `r` modulo 30; 0 if `r` shares a factor with 30.
const MASKS: [u8; 30] = {
    let mut masks = [0u8; 30];
    let mut i = 0;
    while i < 8 {
        masks[RESIDUES[i] as usize] = 1 << i;
        i += 1;
    }
    masks
};

/// The largest prime below 2^64.
const LAST_PRIME: u64 = u64::MAX - 58;

/// The most integers a stepping search looks at: more than the gap between two neighbouring primes below 2^64, which
/// is at most 1,550. Only those coprime to 30 are tested.
const MAX_STEPS: u32 = 2048;

/// The segment size in bytes for the range `[lo, hi)`: (hi − lo)/30, kept within 2^12 … 2^18.
fn segment_bytes(lo: u64, hi: u64) -> usize {
    (hi.saturating_sub(lo) / 30).clamp(1 << 12, 1 << 18) as usize
}

/// The primes from 7 to `limit` ≤ [`BASE_LIMIT`], by a sieve of the odd numbers with the small-prime table.
fn base_primes(limit: u64) -> Vec<u32> {
    let limit = limit.min(BASE_LIMIT) as usize;
    // Index i stands for 2i + 1.
    let mut composite = vec![false; limit / 2 + 1];
    // Every composite up to the limit has a prime factor of at most √limit ≤ 2^10, which the small-prime table holds.
    // At most one pass per odd prime below 2^16.
    for &p in &TRIAL_PRIMES {
        let p = usize::from(p);
        // p < 2^16, so p·p fits `usize` even on wasm32.
        if p as u64 * p as u64 > limit as u64 {
            break;
        }
        // At most `composite.len()` passes.
        for j in (p * p / 2..composite.len()).step_by(p) {
            composite[j] = true;
        }
    }
    // The odd numbers from 7 to the limit.
    (3..limit.div_ceil(2))
        .filter(|&i| !composite[i])
        .map(|i| 2 * i as u32 + 1)
        .collect()
}

/// A sieving prime p and its next multiple p·m still to cross off, with m coprime to 30.
#[derive(Clone, Copy, Debug)]
struct Crossing {
    m: u64,
    p: u32,
    /// The index of m mod 30 in [`RESIDUES`].
    wheel: u8,
}

impl Crossing {
    /// The first multiple of p that is at least p² and at least `from`.
    fn new(p: u32, from: u64) -> Crossing {
        let mut m = u64::from(p).max(from.div_ceil(u64::from(p)));
        // At most 5 steps: the widest gap between numbers coprime to 30 is 6. m is at most 2^64/7 + 6.
        while MASKS[(m % 30) as usize] == 0 {
            m += 1;
        }
        let wheel = MASKS[(m % 30) as usize].trailing_zeros() as u8;
        Crossing { m, p, wheel }
    }
}

/// The primes in a range, ascending; made by [`primes_in`]. Above (2^20)² they are strengthened BPSW grade, as
/// [`primes_in`] says.
#[derive(Clone, Debug)]
pub struct PrimesIn {
    lo: u64,
    hi: u64,
    /// The index in [`SMALL`] of the next listed prime to look at.
    small: usize,
    crossings: Vec<Crossing>,
    /// Whether the sieving primes stop short of √(hi − 1), so a survivor still needs a test.
    confirm: bool,
    /// The current segment: a set bit is a candidate not yet yielded.
    segment: Vec<u8>,
    /// The size every segment has, except a shorter last one.
    size: usize,
    /// The number of the current segment's first byte.
    first: u64,
    /// The byte of the current segment being read.
    at: usize,
    /// The number of the first byte after the range.
    end: u64,
}

impl PrimesIn {
    /// Sieves the segment after the current one; false if the range is used up.
    fn advance(&mut self) -> bool {
        self.first += self.segment.len() as u64;
        if self.first >= self.end {
            self.segment.clear();
            return false;
        }
        let len = (self.end - self.first).min(self.size as u64) as usize;
        self.segment.clear();
        self.segment.resize(len, 0xFF);
        self.at = 0;
        let end = self.first + len as u64;
        for c in &mut self.crossings {
            // Every crossing's multiple lies at or after this segment. The product leaves `u64` only past the top of
            // every range; each pass raises it by at least 14, so the passes are bounded by the segment's 30·len.
            while let Some(n) = u64::from(c.p).checked_mul(c.m)
                && n / 30 < end
            {
                self.segment[(n / 30 - self.first) as usize] &= !MASKS[(n % 30) as usize];
                c.m += GAPS[usize::from(c.wheel)];
                c.wheel = (c.wheel + 1) % 8;
            }
        }
        true
    }
}

impl Iterator for PrimesIn {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        while self.small < SMALL.len() {
            let p = SMALL[self.small];
            self.small += 1;
            if p >= self.lo && p < self.hi {
                return Some(p);
            }
        }
        // Each pass clears a candidate, moves to the next byte or takes the next segment, all bounded by the range.
        loop {
            let Some(byte) = self.segment.get_mut(self.at) else {
                if !self.advance() {
                    return None;
                }
                continue;
            };
            if *byte == 0 {
                self.at += 1;
                continue;
            }
            let bit = byte.trailing_zeros() as usize;
            *byte &= *byte - 1;
            // The last byte of all reaches past 2^64.
            let n = (30 * (self.first + self.at as u64)).checked_add(RESIDUES[bit]);
            match n {
                Some(n) if n < self.hi => {
                    if n >= self.lo && (!self.confirm || bpsw64(n)) {
                        return Some(n);
                    }
                }
                // Candidates ascend, so none after this one is in the range.
                _ => {
                    self.segment.clear();
                    self.end = self.first;
                    return None;
                }
            }
        }
    }
}

impl FusedIterator for PrimesIn {}

/// The primes in `[lo, hi)`, ascending. `hi = u64::MAX` covers every prime from `lo` up, as `u64::MAX` is composite.
///
/// The sieving primes stop at 2^20, so in a window above (2^20)² the survivors are confirmed with the strengthened
/// BPSW test, which has no exception below 2^64 by the Feitsma–Galway verification of the base-2 pseudoprimes.
/// Results there are BPSW-grade, not proved by the sieve. The confirmation always decides: a survivor that BPSW's
/// parameter search finds no D for (none is known) is settled by strong tests that are exact below 2^64.
///
/// Unmetered. It allocates the sieving primes (at most 82,022, when the range ends above about 2^40) and one segment.
pub fn primes_in(lo: u64, hi: u64) -> PrimesIn {
    // 30 and up is sieved; below it the primes are listed.
    let from = lo.max(30);
    let first = from / 30;
    let (crossings, confirm, end) = if from < hi {
        let root = isqrt64(hi - 1);
        let crossings = base_primes(root)
            .into_iter()
            .map(|p| Crossing::new(p, 30 * first))
            .collect();
        (crossings, root > BASE_LIMIT, (hi - 1) / 30 + 1)
    } else {
        (Vec::new(), false, first)
    };
    PrimesIn {
        lo,
        hi,
        small: 0,
        crossings,
        confirm,
        segment: Vec::new(),
        size: segment_bytes(lo, hi),
        first,
        at: 0,
        end,
    }
}

/// Tests the candidates coprime to 30 in the order given and returns the first prime; the refusal if the meter
/// refuses a charge.
///
/// `is_prime` is [`prime_u64`], which is exact and has no open answer, so a candidate is passed over only when it is
/// composite. (The tests pass the same test with its parameter search cut short.)
fn first_prime(
    candidates: impl Iterator<Item = u64>,
    m: &mut dyn Meter,
    is_prime: impl Fn(u64, &mut dyn Meter) -> Result<bool, Stop>,
) -> Result<Option<u64>, Stop> {
    // As many passes as the caller gives integers: at most `MAX_STEPS`.
    for n in candidates.filter(|n| MASKS[(n % 30) as usize] != 0) {
        if is_prime(n, m)? {
            return Ok(Some(n));
        }
    }
    // Not reached: the callers pass more candidates than the widest prime gap.
    Ok(None)
}

/// The smallest prime above `n`: `Ok(None)` when there is none below 2^64, that is from 2^64 − 59, the largest such
/// prime; `Err` when the meter refuses a charge, which ends the search.
///
/// The answer is probable-prime grade (strengthened BPSW, which has no exception below 2^64); [`crate::prove_u64`]
/// certifies it on request. Each candidate coprime to 30 is charged exactly as [`crate::is_prime_u64`] charges it.
pub fn next_prime_u64(n: u64, m: &mut dyn Meter) -> Result<Option<u64>, Stop> {
    match n {
        0..2 => Ok(Some(2)),
        2 => Ok(Some(3)),
        3..5 => Ok(Some(5)),
        LAST_PRIME.. => Ok(None),
        // n < LAST_PRIME, so n + 1 does not overflow and a prime comes before the range saturates.
        _ => first_prime((n + 1..=u64::MAX).take(MAX_STEPS as usize), m, prime_u64),
    }
}

/// The largest prime below `n`: `Ok(None)` for n ≤ 2, which has none; `Err` when the meter refuses a charge.
///
/// Probable-prime grade and metered as [`next_prime_u64`] is.
pub fn prev_prime_u64(n: u64, m: &mut dyn Meter) -> Result<Option<u64>, Stop> {
    match n {
        0..3 => Ok(None),
        3 => Ok(Some(2)),
        4..6 => Ok(Some(3)),
        6..8 => Ok(Some(5)),
        _ => first_prime((7..n).rev().take(MAX_STEPS as usize), m, prime_u64),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::{Budget, Counting, Stop, Unmetered};
    use crate::word::prime::{bpsw64, is_prime_u64, prime_u64_within};
    use alloc::vec::Vec;

    /// The largest prime below 2^64.
    const P_MAX: u64 = u64::MAX - 58;

    fn by_bpsw(lo: u64, hi: u64) -> Vec<u64> {
        (lo..hi).filter(|&n| bpsw64(n)).collect()
    }

    fn check(lo: u64, hi: u64) {
        assert_eq!(primes_in(lo, hi).collect::<Vec<_>>(), by_bpsw(lo, hi), "[{lo}, {hi})");
    }

    fn count_below(k: u32, want: usize) {
        assert_eq!(primes_in(0, 10u64.pow(k)).count(), want, "10^{k}");
    }

    #[test]
    fn counts() {
        for (k, want) in (1..).zip([4, 25, 168, 1229, 9592, 78498, 664579]) {
            count_below(k, want);
        }
    }

    // Slow unoptimised: the optimised CI steps "primes, frozen data, optimized (64-bit digits)" and "(32-bit digits)"
    // run it (`cargo test --release -p rezanova-primes -- --include-ignored`).
    #[test]
    #[ignore]
    fn counts_large() {
        count_below(8, 5_761_455);
        count_below(9, 50_847_534);
    }

    /// The golden `count` cases run the same sieve through WebAssembly, where `usize` is 32 bits.
    #[test]
    fn base_primes_are_the_primes_from_7() {
        let want: Vec<u32> = (7..BASE_LIMIT).filter(|&n| bpsw64(n)).map(|n| n as u32).collect();
        assert_eq!(base_primes(BASE_LIMIT), want);
    }

    #[test]
    fn small_ranges() {
        for lo in 0..80 {
            for hi in 0..80 {
                check(lo, hi);
            }
        }
    }

    #[test]
    fn segment_edges() {
        assert_eq!(segment_bytes(0, 1), 1 << 12);
        assert_eq!(segment_bytes(0, 3_000_000), 100_000);
        assert_eq!(segment_bytes(0, u64::MAX), 1 << 18);
        // Several segments of the smallest size, starting inside a byte.
        for lo in [29, 30, 31, 1_000_003, (1 << 32) - 50_000] {
            check(lo, lo + 30 * (1 << 12) * 3 + 17);
        }
    }

    #[test]
    fn windows_where_sieving_stops_being_enough() {
        let square = (BASE_LIMIT + 1) * (BASE_LIMIT + 1);
        check(square - 3000, square);
        check(square - 3000, square + 3000);
        // 1048583 is the first prime above 2^20, so its square is the first composite that survives the sieve.
        let q = 1_048_583 * 1_048_583;
        assert!(primes_in(q - 3000, q + 3000).all(|n| n != q));
        check(q - 3000, q + 3000);
        check((1 << 63) - 3000, (1 << 63) + 3000);
    }

    #[test]
    fn window_near_top() {
        // u64::MAX = 3·5·17·257·641·65537·6700417, so the excluded end loses no prime below 2^64.
        let lo = u64::MAX - 99_999;
        let found: Vec<u64> = primes_in(lo, u64::MAX).collect();
        let want: Vec<u64> = (lo..=u64::MAX).filter(|&n| n % 2 == 1 && bpsw64(n)).collect();
        assert_eq!(found, want);
        assert_eq!(found.last(), Some(&P_MAX));
        let mut rest = primes_in(P_MAX, u64::MAX);
        assert_eq!((rest.next(), rest.next(), rest.next()), (Some(P_MAX), None, None));
    }

    #[test]
    fn next_prev() {
        let m = &mut Unmetered;
        assert_eq!(next_prime_u64(P_MAX, m), Ok(None));
        assert_eq!(next_prime_u64(u64::MAX, m), Ok(None));
        assert_eq!(next_prime_u64(P_MAX - 1, m), Ok(Some(P_MAX)));
        assert_eq!(next_prime_u64(0, m), Ok(Some(2)));
        for n in 0..=2 {
            assert_eq!(prev_prime_u64(n, m), Ok(None), "{n}");
        }
        assert_eq!(prev_prime_u64(3, m), Ok(Some(2)));
        assert_eq!(prev_prime_u64(u64::MAX, m), Ok(Some(P_MAX)));
        for n in 0..3000u64 {
            assert_eq!(next_prime_u64(n, m), Ok((n + 1..).find(|&c| bpsw64(c))), "after {n}");
            assert_eq!(
                prev_prime_u64(n, m),
                Ok((0..n).rev().find(|&c| bpsw64(c))),
                "before {n}"
            );
        }
    }

    #[test]
    fn a_refusal_is_not_the_absence_of_a_prime() {
        let empty = || Budget {
            work_left: 0,
            words_left: 100,
        };
        let no_memory = || Budget {
            work_left: u64::MAX,
            words_left: 0,
        };
        let n = 1 << 62;
        assert_eq!(next_prime_u64(n, &mut empty()), Err(Stop::Work));
        assert_eq!(prev_prime_u64(n, &mut empty()), Err(Stop::Work));
        assert_eq!(next_prime_u64(n, &mut no_memory()), Err(Stop::Memory));
        assert_eq!(prev_prime_u64(n, &mut no_memory()), Err(Stop::Memory));
        // Where there is no such prime, nothing is charged, so nothing is refused.
        assert_eq!(next_prime_u64(P_MAX, &mut empty()), Ok(None));
        assert_eq!(prev_prime_u64(2, &mut empty()), Ok(None));
    }

    /// BPSW's parameter search cut short so that it finds no D (see `word/prime_fallback_tests.rs`): the stepping
    /// functions' search must still land on the same primes, and still report a refusal.
    #[test]
    fn first_prime_is_exact_when_the_search_finds_no_d() {
        let no_d = |n: u64, m: &mut dyn Meter| prime_u64_within(n, m, 2);
        for n in [
            1 << 21,
            1 << 32,
            3_215_031_751,
            3_825_123_056_546_413_051,
            1 << 63,
            P_MAX - 1000,
        ] {
            let mut counted = Counting::default();
            let up = first_prime((n + 1..=u64::MAX).take(MAX_STEPS as usize), &mut counted, no_d);
            assert_eq!(up, next_prime_u64(n, &mut Unmetered), "after {n}");
            let mut usual = Counting::default();
            next_prime_u64(n, &mut usual).unwrap();
            // The prime itself costs 26·bits there against 8·bits.
            assert!(counted.work > usual.work, "after {n}");
            let down = first_prime((7..n).rev().take(MAX_STEPS as usize), &mut Unmetered, no_d);
            assert_eq!(down, prev_prime_u64(n, &mut Unmetered), "before {n}");
            let mut short = Budget {
                work_left: counted.work - 1,
                words_left: u64::MAX,
            };
            let up = first_prime((n + 1..=u64::MAX).take(MAX_STEPS as usize), &mut short, no_d);
            assert_eq!(up, Err(Stop::Work), "after {n}");
        }
        // The pseudoprimes themselves are stepped over: ψ9 is not the prime after ψ9 − 1.
        let psi_9 = 3_825_123_056_546_413_051;
        let after = first_prime((psi_9..=u64::MAX).take(MAX_STEPS as usize), &mut Unmetered, no_d);
        assert!(after.unwrap().unwrap() > psi_9);
    }

    #[test]
    fn stepping_charges_each_candidate_tested() {
        let coprime = |c: &u64| !c.is_multiple_of(2) && !c.is_multiple_of(3) && !c.is_multiple_of(5);
        let n = 1 << 62;
        let next = next_prime_u64(n, &mut Unmetered).unwrap().unwrap();
        let prev = prev_prime_u64(n, &mut Unmetered).unwrap().unwrap();
        for (candidates, step) in [
            ((n + 1..=next).filter(coprime).collect::<Vec<_>>(), true),
            ((prev..n).rev().filter(coprime).collect(), false),
        ] {
            let mut want = Counting::default();
            for c in candidates {
                is_prime_u64(c, &mut want);
            }
            let run = |m: &mut dyn Meter| {
                if step {
                    next_prime_u64(n, m)
                } else {
                    prev_prime_u64(n, m)
                }
            };
            let mut got = Counting::default();
            let answer = run(&mut got);
            assert_eq!((got.work, got.words), (want.work, want.words));
            assert!(got.work > 0);
            let mut exact = Budget {
                work_left: want.work,
                words_left: want.words,
            };
            assert_eq!(run(&mut exact), answer);
            let mut short = Budget {
                work_left: want.work - 1,
                words_left: want.words,
            };
            assert_eq!(run(&mut short), Err(Stop::Work));
        }
    }
}
