// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The cheap proof for machine words (PRIMES2 Task 7c): thirteen strong tests, to the prime bases 2 to 41, decide
//! primality below ψ13 ≈ 3.317·10^24 (J. Sorenson and J. Webster, "Strong pseudoprimes to twelve prime bases", Math.
//! Comp. 86, 2017, Theorem 1.1). The certificate is one `strong-bases` step, which costs no factorization of n − 1.
//!
//! The tests run as [`crate::is_prime_u128`] runs them when its Selfridge search finds no D: trial division, the
//! perfect-square check and the base-2 strong test, then the bases 3 to 41 in place of the Lucas part. So a prime costs
//! the thirteen tests alone, 2·bits(n) modular products each, charged before they run.

use alloc::vec::Vec;

use super::pratt::prove_u128;
use super::prime::{PSI_13, TRIAL_PROVED, is_prime_u128, is_prime_u128_within, thirteen_bases};
use crate::cert::{Certificate, Node};
use crate::meter::{Counted, Meter};
use crate::outcome::{Effort, Primality, Witness};

use rezanova_bigint::BigInt;

/// Below this, [`crate::prove_u64`] answers a prime with a `small` step, and so do the functions here.
const SMALL_BOUND: u128 = 1 << 16;

/// A bound on Selfridge's search that leaves it no D to try, so that strong tests stand in for the Lucas part.
const NO_D: u32 = 0;

/// Proves `n` prime by thirteen strong tests, or shows it composite: a proved answer that is cheaper than the Pratt
/// certificate of [`crate::prove_u64`].
///
/// The proof rests on Sorenson and Webster (2017): no composite below ψ13 ≈ 3.317·10^24, so none below 2^64, is a
/// strong probable prime to all of the prime bases 2 to 41. That theorem is a published exhaustive computation.
///
/// The answers:
/// - `Prime` with a one-step certificate: `small n` below 2^16, as [`crate::prove_u64`] gives, and `strong-bases n`
///   above;
/// - `Composite` with the witness [`crate::is_prime_u64`] gives;
/// - `Undecided` with the stop and the work charged when the meter refuses a charge.
///
/// A `Prime(c)` result counts as proved only once [`check(&c)`](fn@crate::check) is true and `c.prime()` is n. This
/// function does not call `check`, so checking belongs to the caller, at the trust boundary.
///
/// A composite that passes base 2 but fails a later base pays for two passes: 25,326,001 costs 850 work here, against
/// 200 for [`crate::is_prime_u64`].
pub fn prove_bases_u64(n: u64, m: &mut dyn Meter) -> Primality {
    prove(u128::from(n), m)
}

/// Proves `n` prime or shows it composite, as [`prove_bases_u64`] does, by thirteen strong tests, cheaper than a
/// Pratt certificate, for every n below ψ13 ≈ 3.317·10^24 (Sorenson and Webster, 2017). From ψ13 up, where the thirteen
/// bases prove nothing, the answer and the work are those of [`crate::prove_u128`].
///
/// A `Prime(c)` result counts as proved only once [`check(&c)`](fn@crate::check) is true and `c.prime()` is n. This
/// function does not call `check`, so checking belongs to the caller, at the trust boundary.
pub fn prove_bases_u128(n: u128, m: &mut dyn Meter) -> Primality {
    if n >= PSI_13 {
        return prove_u128(n, m);
    }
    prove(n, m)
}

/// The answer for n < ψ13.
fn prove(n: u128, meter: &mut dyn Meter) -> Primality {
    let mut tally = Counted::new(meter);
    let mut answer = is_prime_u128_within(n, &mut tally, NO_D);
    // A composite that passes base 2 is refused by another base here, but by the Lucas part in the prime test, whose
    // witness is the one to give. Such inputs are rare, and only they pay for both.
    if let Primality::Composite(Witness::Base(b)) = answer
        && b != 2
    {
        answer = match is_prime_u128(n, &mut tally) {
            // BPSW passing what a base refuses would be its first known counterexample: the base stands.
            Primality::Probable(_) | Primality::Prime(_) => Primality::Composite(Witness::Base(b)),
            other => other,
        };
    }
    // Below TRIAL_PROVED, trial division answered before any strong test ran.
    if matches!(answer, Primality::Probable(_))
        && n >= SMALL_BOUND
        && let Ok(narrow) = u64::try_from(n)
        && narrow < TRIAL_PROVED
    {
        answer = thirteen_bases(narrow, &mut tally);
    }
    match answer {
        Primality::Probable(_) | Primality::Prime(_) => {
            let p = BigInt::from(n);
            let node = if n < SMALL_BOUND {
                Node::Small { p }
            } else {
                Node::StrongBases { p }
            };
            Primality::Prime(Certificate {
                nodes: alloc::vec![node],
            })
        }
        composite @ Primality::Composite(_) => composite,
        // Below ψ13 only a refusal leaves n open; the work is that of every pass.
        Primality::Undecided(_) => Primality::Undecided(Effort {
            stop: tally.stop,
            work: tally.work,
            ledger: Vec::new(),
        }),
    }
}
