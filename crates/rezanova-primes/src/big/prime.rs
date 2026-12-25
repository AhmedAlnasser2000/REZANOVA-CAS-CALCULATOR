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
//!    that Q = −1 becomes P = Q = 5. |D| runs up to max(2^10, 3·bits(n)²). A symbol of 0 from |D| = 1031 up, or a Q of
//!    2^10 or more sharing a factor with n, shows n composite;
//! 5. to 7. the Lucas part (`big/lucas.rs`): the strong Lucas test, V_{n+1} ≡ 2Q and Euler's criterion on Q.
//!
//! No composite is known to pass; a pass is reported as [`ProbableTest::Bpsw2021`], never as proved.
//!
//! Every step is charged before it runs: trial division as one block; the square check; the base-2 test as the
//! power a^(n−1), which covers its squarings; each Jacobi symbol and gcd; and the Lucas chain's products, once.
//!
//! **The bound on |D|.** The word test's 2^10 is too small here: (D/n) = (n/|D|) for D ≡ 1 (mod 4), so every n that
//! is a square modulo each odd prime below 2^10 passes it, among them the primes p# + 1 and m! + 1 with p, m ≥ 1021.
//! Under the generalized Riemann hypothesis, Bach's bound for the character x ↦ ((−1)^((x−1)/2)·x / n) modulo 4n,
//! which is not principal for a non-square n, puts a D with (D/n) ≠ 1 below 3·ln²(4n) < 3·bits(n)². So under GRH
//! no non-square n exhausts the search. No answer relies on GRH: it bears only on whether step 4 ends with a D.
//!
//! **When step 4 finds no D** all the same, strong tests to the bases 3 to 37 run instead, each charged before it
//! runs. A failing base shows n composite. Passing them all shows nothing, since n ≥ 2^128 is far above ψ13, so the
//! answer is `Undecided` with no stop.

use alloc::vec::Vec;

use rezanova_bigint::{BigInt, MontgomeryCtx};

use super::lucas::strong_lucas;
use super::symbols::jacobi;
use crate::meter::{Counted, Meter, Stop, gcd_cost, isqrt_cost, jacobi_cost, modpow_cost, trial_cost};
use crate::outcome::{Effort, Primality, ProbableTest, Witness};
use crate::word::prime::is_prime_u128;
use crate::word::small_primes::{self, TRIAL_PRIMES};

/// The number of odd primes below 2^10.
const ODD_PRIME_COUNT: usize = small_primes::count_below(1 << 10);

/// Trial division covers every prime below this, so only from here up can (D/n) be 0 or Q share a factor with n.
/// It is also the least bound of Selfridge's search.
const TRIAL_LIMIT: i64 = 1 << 10;

/// The prime bases from 3 to 37, for when Selfridge's search finds no D.
const FALLBACK_BASES: [u64; 11] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];

/// Is `n` prime? `Probable(Bpsw2021)` for every prime, or `Composite` with a witness:
/// - `Small` for every n below 2 (negatives included) and every even n above 2;
/// - `Factor(p)` for the smallest prime factor p < n when it is below 2^10, ⌊√n⌋ for a perfect square, or a gcd of
///   n with |D| or Q met in Selfridge's search;
/// - `Base(2)` when the base-2 strong test fails;
/// - `Lucas` when only the Lucas part fails.
///
/// Below 2^128 this is [`is_prime_u128`], with the same work. `Undecided` when the meter refuses a charge, with
/// `stop: Some(_)` and the work charged before it. From 2^128 up it is also the answer, with `stop: None`, when
/// Selfridge's search finds no D up to max(2^10, 3·bits(n)²) and n passes strong tests to the bases 3 to 37
/// (`Composite(Base(b))` if one fails); under GRH no non-square n gets there.
pub fn is_prime(n: &BigInt, m: &mut dyn Meter) -> Primality {
    is_prime_within(n, m, d_limit(n))
}

/// The largest |D| Selfridge's search tries for n: max(2^10, 3·bits(n)²), saturating, and held to half of `i64` so
/// that the arithmetic on D, P and Q stays inside it.
pub(crate) fn d_limit(n: &BigInt) -> i64 {
    let bits = n.bit_len();
    let bound = bits.saturating_mul(bits).saturating_mul(3);
    i64::try_from(bound).map_or(i64::MAX / 2, |bound| bound.clamp(TRIAL_LIMIT, i64::MAX / 2))
}

/// [`is_prime`] with Selfridge's search bounded by |D| ≤ `limit` from 2^128 up; the tests pass a bound that finds no
/// D.
fn is_prime_within(n: &BigInt, m: &mut dyn Meter, limit: i64) -> Primality {
    if n.is_negative() {
        return Primality::Composite(Witness::Small);
    }
    if let Some(word) = n.to_u128() {
        return is_prime_u128(word, m);
    }
    let mut meter = Counted::new(m);
    match search(n, &mut meter, limit) {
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
fn search(n: &BigInt, m: &mut dyn Meter, limit: i64) -> Result<Option<Witness>, Open> {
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
    match selfridge(n, limit, m)? {
        Selfridge::Params(p, q) => {
            let checks = strong_lucas(n, &ctx, p, q, m)?;
            return Ok((!checks.pass()).then_some(Witness::Lucas));
        }
        Selfridge::Factor(factor) => return Ok(Some(Witness::Factor(factor))),
        Selfridge::Exhausted => {}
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

/// How Selfridge's search ends.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Selfridge {
    /// (P, Q) for the first D with (D/n) = −1.
    Params(i64, i64),
    /// A proper factor of n met on the way.
    Factor(BigInt),
    /// No D up to the bound.
    Exhausted,
}

/// Selfridge's method A* for odd non-square n: the first D in 5, −7, 9, −11, … with |D| ≤ `limit` and (D/n) = −1,
/// with P = 1 and Q = (1 − D)/4, except that D = 5 (Q = −1) gives P = Q = 5.
///
/// A symbol of 0 at |D| ≥ 2^10 gives gcd(|D|, n), which is proper when |D| < n, as for every n [`is_prime`] sends
/// here; below 2^10 the search passes over it, as the word test does, and trial division has left no such n. A Q of
/// 2^10 or more is checked against n. Each Jacobi symbol and gcd is charged before it is taken.
pub(crate) fn selfridge(n: &BigInt, limit: i64, m: &mut dyn Meter) -> Result<Selfridge, Stop> {
    // At most limit/2 candidates.
    for (i, size) in (5..=limit).step_by(2).enumerate() {
        let d = if i % 2 == 0 { size } else { -size };
        let big_d = BigInt::from(d);
        m.charge(jacobi_cost(&big_d, n))?;
        match jacobi(&big_d, n) {
            Some(-1) => {
                let (p, q) = if d == 5 { (5, 5) } else { (1, (1 - d) / 4) };
                return Ok(match shared_with_q(q, n, m)? {
                    Some(factor) => Selfridge::Factor(factor),
                    None => Selfridge::Params(p, q),
                });
            }
            Some(0) if size >= TRIAL_LIMIT => {
                let size = BigInt::from(size);
                m.charge(gcd_cost(&size, n))?;
                return Ok(Selfridge::Factor(size.gcd(n)));
            }
            _ => {}
        }
    }
    Ok(Selfridge::Exhausted)
}

/// gcd(Q, n) if it is above 1. Below 2^10 in size, Q has no factor trial division has not excluded, and nothing is
/// run or charged.
fn shared_with_q(q: i64, n: &BigInt, m: &mut dyn Meter) -> Result<Option<BigInt>, Stop> {
    if q.unsigned_abs() < TRIAL_LIMIT.unsigned_abs() {
        return Ok(None);
    }
    let q = BigInt::from(q);
    m.charge(gcd_cost(&q, n))?;
    let g = q.gcd(n);
    Ok((g > BigInt::ONE).then_some(g))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::{Budget, Counting, Unmetered, gcd_cost};

    /// A search bound that finds no D for any n: |D| starts at 5.
    const NO_D: i64 = 4;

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

    /// 1031·p, with p prime and chosen by the Chinese remainder theorem so that n ≡ 1 modulo every odd prime below
    /// 1031, so (D/n) = 1 for every |D| below 1031. Built with PARI/GP: M = the product of the odd primes below 1031,
    /// r = 1031⁻¹ mod M made odd, p = the first probable prime r + 2Mk (k = 141).
    const SHARES_1031: &str = "3028845090303438307671563972267373917342289438863092796558338524988398206045954705905554875557496117504689517701857776908787233035412758963663001237047436804790959169625723034999757585513926794517018850870142493038156135537194242072653097230443344268943801978958353310585608295192246363619468283759612801771240635630082806414776406139020824747698932523665070484189839615349399167162865876575994864769287013328361489388349979475096701";

    #[test]
    fn a_zero_symbol_past_trial_division_gives_the_factor() {
        let n = BigInt::from_str_decimal(SHARES_1031).unwrap();
        assert_eq!(n.bit_len(), 1437);
        let mut meter = Counting::default();
        assert_eq!(
            selfridge(&n, d_limit(&n), &mut meter),
            Ok(Selfridge::Factor(BigInt::from(1031)))
        );
        // The sizes 5, 7, …, 1031 are 514 symbols, then one gcd.
        let size = BigInt::from(1031);
        assert_eq!(meter.work, 514 * jacobi_cost(&size, &n).work + gcd_cost(&size, &n).work);
        // The gcd is charged before it is taken.
        let mut budget = Budget {
            work_left: meter.work - 1,
            words_left: u64::MAX,
        };
        assert_eq!(selfridge(&n, d_limit(&n), &mut budget), Err(Stop::Work));
    }

    /// A Q of 1024 or more is checked against n. No search result can reach a shared factor (a prime r dividing Q and
    /// n is at most |Q| < |D|, so |D| = r was tried first and gave a symbol of 0), so the check is called directly.
    #[test]
    fn a_large_q_is_checked_against_n() {
        // 1031·(2^128 + 51).
        let n = &prime() * &BigInt::from(1031);
        for q in [2062i64, -2062] {
            let mut meter = Counting::default();
            assert_eq!(shared_with_q(q, &n, &mut meter), Ok(Some(BigInt::from(1031))));
            assert_eq!(meter.work, gcd_cost(&BigInt::from(q), &n).work);
            let mut budget = Budget {
                work_left: meter.work - 1,
                words_left: u64::MAX,
            };
            assert_eq!(shared_with_q(q, &n, &mut budget), Err(Stop::Work));
        }
        // Coprime: charged, and nothing found. Below 1024, trial division has answered: no charge.
        let mut meter = Counting::default();
        assert_eq!(shared_with_q(1024, &n, &mut meter), Ok(None));
        assert_eq!(meter.work, gcd_cost(&BigInt::from(1024), &n).work);
        for q in [1023, -1023, 5] {
            let mut meter = Counting::default();
            assert_eq!(shared_with_q(q, &n, &mut meter), Ok(None));
            assert_eq!((meter.work, meter.words), (0, 0));
        }
    }

    #[test]
    fn the_search_bound_follows_the_bits() {
        assert_eq!(d_limit(&BigInt::from(15)), 1024);
        assert_eq!(d_limit(&prime()), 3 * 129 * 129);
    }

    #[test]
    fn selfridge_matches_word() {
        for n in (0..200u128).map(|j| u128::MAX - 2 * j) {
            if let Some(((_, p, q), _)) = crate::word::prime::lucas_triple(n) {
                let n = BigInt::from(n);
                let got = selfridge(&n, d_limit(&n), &mut Unmetered);
                assert_eq!(got, Ok(Selfridge::Params(p, q)), "{n}");
            }
        }
    }
}
