// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The probable-prime test for integers of any size (PRIMES2): strengthened BPSW (Baillie, Fiori and Wagstaff,
//! "Strengthening the Baillie-PSW primality test", Math. Comp. 90, 2021), as `word/prime.rs` runs it on words.
//!
//! Below 2^128 [`is_prime`] is the word test, with its answers and its work. From 2^128 up, in order:
//! 1. trial division by the primes below 2^10;
//! 2. a perfect-square check, since Selfridge's search below never ends for a square;
//! 3. a base-2 strong probable-prime test;
//! 4. Selfridge's method A*: the first D in 5, −7, 9, −11, … with (D/n) = −1, P = 1 and Q = (1 − D)/4, except
//!    that Q = −1 becomes P = Q = 5;
//! 5. to 7. the Lucas part (`big/lucas.rs`): the strong Lucas test, V_{n+1} ≡ 2Q and Euler's criterion on Q.
//!
//! No composite is known to pass; a pass is reported as [`ProbableTest::Bpsw2021`], never as proved.
//!
//! Every step is charged before it runs: trial division as one block; the square check; the base-2 test as the
//! power a^(n−1), which covers its squarings; each Jacobi symbol; and the Lucas chain's products, once.
//!
//! **When step 4 finds no D** (see the word test's `D_BITS`; no input is known that does), strong tests to the bases
//! 3 to 37 run instead, each charged before it runs. A failing base shows n composite. Passing them all shows
//! nothing, since n ≥ 2^128 is far above ψ13, so the answer is `Undecided` with no stop.

use alloc::vec::Vec;

use rezanova_bigint::{BigInt, MontgomeryCtx};

use super::lucas::strong_lucas;
use super::symbols::jacobi;
use crate::meter::{Counted, Meter, Stop, isqrt_cost, jacobi_cost, modpow_cost, trial_cost};
use crate::outcome::{Effort, Primality, ProbableTest, Witness};
use crate::word::prime::is_prime_u128;
use crate::word::small_primes::{self, TRIAL_PRIMES};

/// The number of odd primes below 2^10.
const ODD_PRIME_COUNT: usize = small_primes::count_below(1 << 10);

/// Selfridge's search tries |D| = 5, 7, 9, … below 2^`D_BITS`, as the word test does. Every |D| tried is below the
/// smallest prime factor trial division leaves, so (D/n) is never 0.
pub(crate) const D_BITS: u32 = 10;

/// The prime bases from 3 to 37, for when Selfridge's search finds no D.
const FALLBACK_BASES: [u64; 11] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// Is `n` prime? `Probable(Bpsw2021)` for every prime, or `Composite` with a witness:
/// - `Small` for every n below 2 (negatives included) and every even n above 2;
/// - `Factor(p)` for the smallest prime factor p < n when it is below 2^10, or ⌊√n⌋ for a perfect square;
/// - `Base(2)` when the base-2 strong test fails;
/// - `Lucas` when only the Lucas part fails.
///
/// Below 2^128 this is [`is_prime_u128`], with the same work. `Undecided` when the meter refuses a charge, with
/// `stop: Some(_)` and the work charged before it. From 2^128 up it is also the answer, with `stop: None`, when
/// Selfridge's search finds no D below 2^10 and n passes strong tests to the bases 3 to 37 (`Composite(Base(b))` if
/// one fails), which no known input does.
pub fn is_prime(n: &BigInt, m: &mut dyn Meter) -> Primality {
    is_prime_within(n, m, D_BITS)
}

/// [`is_prime`] with Selfridge's search bounded by 2^`d_bits` from 2^128 up; the tests pass a bound that finds no D.
fn is_prime_within(n: &BigInt, m: &mut dyn Meter, d_bits: u32) -> Primality {
    if n.is_negative() {
        return Primality::Composite(Witness::Small);
    }
    if let Some(word) = n.to_u128() {
        return is_prime_u128(word, m);
    }
    let mut meter = Counted::new(m);
    match search(n, &mut meter, d_bits) {
        Ok(Some(witness)) => Primality::Composite(witness),
        Ok(None) => Primality::Probable(ProbableTest::Bpsw2021),
        // `Open::Exhausted` leaves the meter's stop at `None`; a refusal has recorded it.
        Err(Open) => Primality::Undecided(Effort {
            stop: meter.stop,
            work: meter.work,
            ledger: Vec::new(),
        }),
    }
}

/// The question stays open: the meter refused a charge, or no step left can decide.
struct Open;

impl From<Stop> for Open {
    fn from(_: Stop) -> Open {
        Open
    }
}

/// The test for n ≥ 2^128: `Ok(None)` for a pass, `Ok(Some(_))` for a composite with its witness.
fn search(n: &BigInt, m: &mut dyn Meter, d_bits: u32) -> Result<Option<Witness>, Open> {
    if n.is_even() {
        return Ok(Some(Witness::Small));
    }
    // 1. Trial division.
    m.charge(trial_cost(n, ODD_PRIME_COUNT as u64))?;
    for &p in &TRIAL_PRIMES[..ODD_PRIME_COUNT] {
        let p = u64::from(p);
        if n.rem_euclid_u64(p) == Some(0) {
            return Ok(Some(Witness::Factor(BigInt::from(p))));
        }
    }
    // 2. n has no prime factor below 2^10, so a square root is a factor between 2^10 and n.
    m.charge(isqrt_cost(n))?;
    // n > 0, so there is a root.
    if let Some(root) = n.isqrt()
        && &root * &root == *n
    {
        return Ok(Some(Witness::Factor(root)));
    }
    // 3. The base-2 strong test.
    let n_minus_1 = n - &BigInt::ONE;
    let power = modpow_cost(&n_minus_1, n);
    m.charge(power)?;
    // `None` only for 1 and even n, which do not come here.
    let Some(ctx) = MontgomeryCtx::new(n) else {
        return Ok(Some(Witness::Small));
    };
    if !strong_probable_prime(&ctx, &n_minus_1, 2) {
        return Ok(Some(Witness::Base(2)));
    }
    // 4. Selfridge's parameters, and 5–7, the Lucas part.
    if let Some((p, q)) = selfridge(n, d_bits, m)? {
        let checks = strong_lucas(n, &ctx, p, q, m)?;
        return Ok((!checks.pass()).then_some(Witness::Lucas));
    }
    for base in FALLBACK_BASES {
        m.charge(power)?;
        if !strong_probable_prime(&ctx, &n_minus_1, base) {
            return Ok(Some(Witness::Base(base)));
        }
    }
    Err(Open)
}

/// Whether odd n > 2, prepared in `ctx`, is a strong probable prime to `base`: with n − 1 = k·2^s and k odd,
/// a^k ≡ ±1 or a^(k·2^r) ≡ −1 for some 0 < r < s.
fn strong_probable_prime(ctx: &MontgomeryCtx, n_minus_1: &BigInt, base: u64) -> bool {
    // n − 1 > 0 has a lowest set bit.
    let s = n_minus_1.trailing_zeros().unwrap_or(0);
    // The exponent is not negative, so there is a power.
    let Some(mut x) = ctx.mod_pow(&BigInt::from(base), &n_minus_1.shr_floor(s)) else {
        return false;
    };
    if x.is_one() || x == *n_minus_1 {
        return true;
    }
    // Below bits(n) squarings.
    for _ in 1..s {
        x = ctx.mod_mul(&x, &x);
        if x == *n_minus_1 {
            return true;
        }
    }
    false
}

/// Selfridge's method A* for odd n above 2^`d_bits`: (P, Q) for the first D in 5, −7, 9, −11, … below 2^`d_bits` in
/// size with (D/n) = −1, with P = 1 and Q = (1 − D)/4, except that D = 5 (Q = −1) gives P = Q = 5. `None` if no such
/// D is that small. Each Jacobi symbol is charged before it is taken.
pub(crate) fn selfridge(n: &BigInt, d_bits: u32, m: &mut dyn Meter) -> Result<Option<(i64, i64)>, Stop> {
    // At most 2^(d_bits − 1) − 2 candidates.
    for (i, size) in (5..1i64 << d_bits).step_by(2).enumerate() {
        let d = if i % 2 == 0 { size } else { -size };
        let big_d = BigInt::from(d);
        m.charge(jacobi_cost(&big_d, n))?;
        if jacobi(&big_d, n) == Some(-1) {
            return Ok(Some(if d == 5 { (5, 5) } else { (1, (1 - d) / 4) }));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::{Budget, Counting, Unmetered};

    /// A search bound that finds no D for any n: |D| starts at 5, which is not below 2^2.
    const NO_D: u32 = 2;

    /// 2^128 + 51, the smallest prime above 2^128.
    fn prime() -> BigInt {
        &BigInt::ONE.shl(128) + &BigInt::from(51)
    }

    #[test]
    fn an_exhausted_search_leaves_a_prime_open() {
        let n = prime();
        let power = modpow_cost(&(&n - &BigInt::ONE), &n).work;
        let before = trial_cost(&n, 171).work + isqrt_cost(&n).work;
        let mut meter = Counting::default();
        let Primality::Undecided(effort) = is_prime_within(&n, &mut meter, NO_D) else {
            panic!("decided");
        };
        assert_eq!((effort.stop, effort.work), (None, meter.work));
        // Base 2 and the eleven bases 3 to 37.
        assert_eq!(meter.work, before + 12 * power);
        // Each base is charged before it runs.
        let mut budget = Budget {
            work_left: before + 12 * power - 1,
            words_left: u64::MAX,
        };
        let Primality::Undecided(effort) = is_prime_within(&n, &mut budget, NO_D) else {
            panic!("decided");
        };
        assert_eq!((effort.stop, effort.work), (Some(Stop::Work), before + 11 * power));
    }

    #[test]
    fn an_exhausted_search_still_rejects_by_a_base() {
        // 2^128 + 1 = F7 = 59649589127497217·5704689200685129054721 passes base 2 and fails base 3.
        let n = &BigInt::ONE.shl(128) + &BigInt::ONE;
        assert_eq!(
            is_prime_within(&n, &mut Unmetered, NO_D),
            Primality::Composite(Witness::Base(3))
        );
    }

    #[test]
    fn selfridge_matches_word() {
        for n in (0..200u128).map(|j| u128::MAX - 2 * j) {
            if let Some(((_, p, q), _)) = crate::word::prime::lucas_triple(n) {
                let got = selfridge(&BigInt::from(n), D_BITS, &mut Unmetered);
                assert_eq!(got, Ok(Some((p, q))), "{n}");
            }
        }
    }
}
