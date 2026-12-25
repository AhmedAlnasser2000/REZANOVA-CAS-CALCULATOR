// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The probable-prime test for machine words (PRIMES1 §3, `word/prime.rs`): strengthened BPSW (Baillie, Fiori and
//! Wagstaff, "Strengthening the Baillie-PSW primality test", Math. Comp. 90, 2021) for `u64` and `u128`.
//!
//! The test, in order:
//! 1. trial division by the primes below 2^10, which also proves the primes below 1021² (it stops at the first
//!    table prime p with p² > n, and 1021 is the last; a prime from 1021² up goes through the steps below, charged);
//! 2. a perfect-square check, since Selfridge's search below never ends for a square;
//! 3. a base-2 strong probable-prime test;
//! 4. Selfridge's method A*: the first D in 5, −7, 9, −11, … with (D/n) = −1, P = 1 and Q = (1 − D)/4, except
//!    that Q = −1 becomes P = Q = 5;
//! 5. the strong Lucas test on n + 1 = k·2^s;
//! 6. V_{n+1} ≡ 2Q (mod n);
//! 7. Q^{(n+1)/2} ≡ Q·(Q/n) (mod n), Euler's criterion on Q.
//!
//! No composite is known to pass; a pass is still reported as [`ProbableTest::Bpsw2021`], never as proved. Work is
//! charged in two parts, each before the steps it pays for: before step 3 (2·bits(n) modular products) and before
//! step 5 (6·bits(n)), at 1 unit per 64-bit product and 4 per 128-bit product. Numbers below 2^64 always run on
//! 64-bit arithmetic.
//!
//! **When step 4 finds no D** (see `D_BITS`: no input is known that does), the Lucas part cannot run. Below
//! ψ13 = 3,317,044,064,679,887,385,961,981, which is every n below 2^64, strong tests to the twelve prime bases 3 to 41
//! then decide n exactly: with the base-2 test of step 3 they are the thirteen-base test that has no exception below
//! ψ13 (`strong_bases`). They are charged before they run, 24·bits(n) products. A prime found this way is still
//! reported as `Probable(Bpsw2021)`, so that the answer does not depend on which path found it; there the label stands
//! for a proof. From ψ13 up nothing proved replaces the Lucas part, and the answer is `Undecided` with no stop.

use core::ops::{Add, BitAnd, Shr, Sub};

use alloc::vec::Vec;
use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;

use super::arith::{Mont64, Mont128, isqrt64, isqrt128};
use super::small_primes::{self, Divisor, TRIAL_PRIMES};
use crate::meter::{Meter, Stop, Unmetered, mulmod64_cost, mulmod128_cost};
use crate::outcome::{Effort, Primality, ProbableTest, Witness};

/// The number of odd primes below 2^10.
const ODD_PRIME_COUNT: usize = small_primes::count_below(1 << 10);

/// The odd primes below 2^10, ascending: 3, 5, …, 1021.
fn odd_primes() -> &'static [u16] {
    &TRIAL_PRIMES[..ODD_PRIME_COUNT]
}

/// The [`Divisor`]s of [`odd_primes`] at 64 bits.
static DIVISORS_64: [Divisor<u64>; ODD_PRIME_COUNT] = small_primes::divisors64();

/// The [`Divisor`]s of [`odd_primes`] at 128 bits.
static DIVISORS_128: [Divisor<u128>; ODD_PRIME_COUNT] = small_primes::divisors128();

/// Selfridge's search tries |D| = 5, 7, 9, … below 2^`D_BITS`.
///
/// Every |D| tried, and every |Q| ≤ 256 that follows from it, is below the smallest prime factor trial division
/// leaves (1031), so gcd(n, 2QD) = 1 and (D/n) is never 0. The bound is reached only if (n/q) = +1 for every odd
/// prime q < 2^10: a prime 5 ≤ q < 2^10 with (n/q) = −1 gives D = ±q ≡ 1 (mod 4) with (D/n) = (n/q) = −1, and
/// (n/3) = −1 gives D = 5 or D = −15. A non-square meets each of those 171 conditions about half the time, so about
/// 2^128·2^−171 = 2^−43 such n are expected below 2^128 and about 2^−107 below 2^64. That is an expectation and
/// not a proof that there is none (the pseudosquare bounds prove it below 2^64 only for n ≡ 1 (mod 8)), so the
/// case is answered: exactly below ψ13 by [`strong_bases`], and as `Undecided` from there up.
const D_BITS: u32 = 10;

/// The prime bases from 3 to 41. With base 2 they are the first thirteen primes.
const ODD_BASES: [u64; 12] = [3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];

/// ψ13, the smallest composite that is a strong probable prime to each of the first thirteen prime bases, 2 to 41:
/// about 3.317·10^24, between 2^81 and 2^82 (J. Sorenson and J. Webster, "Strong pseudoprimes to twelve prime
/// bases", Math. Comp. 86, 2017, Theorem 1.1). An n below it that passes all thirteen strong tests is prime.
pub(super) const PSI_13: u128 = 3_317_044_064_679_887_385_961_981;

// Every n below 2^64 is below ψ13, which `exact_u64` relies on; a smaller constant fails the build.
const _: () = assert!(PSI_13 > u64::MAX as u128);

/// Montgomery arithmetic, as the test uses it: residues in `[0, n)` modulo an odd n > 1.
trait Ring {
    /// The residue type.
    type W: Copy + Eq;
    /// The residue of 1.
    fn one(&self) -> Self::W;
    /// The residue of any value.
    fn residue(&self, a: Self::W) -> Self::W;
    /// The product of two residues.
    fn mul(&self, a: Self::W, b: Self::W) -> Self::W;
    /// The square of a residue.
    fn sqr(&self, a: Self::W) -> Self::W;
    /// The sum of two residues.
    fn add(&self, a: Self::W, b: Self::W) -> Self::W;
    /// The difference of two residues.
    fn sub(&self, a: Self::W, b: Self::W) -> Self::W;
    /// A residue to the power `e`.
    fn pow(&self, base: Self::W, e: Self::W) -> Self::W;
}

macro_rules! impl_ring {
    ($mont:ty, $w:ty) => {
        impl Ring for $mont {
            type W = $w;
            fn one(&self) -> $w {
                <$mont>::one(self)
            }
            fn residue(&self, a: $w) -> $w {
                self.to_m(a)
            }
            fn mul(&self, a: $w, b: $w) -> $w {
                <$mont>::mul(self, a, b)
            }
            fn sqr(&self, a: $w) -> $w {
                <$mont>::sqr(self, a)
            }
            fn add(&self, a: $w, b: $w) -> $w {
                <$mont>::add(self, a, b)
            }
            fn sub(&self, a: $w, b: $w) -> $w {
                <$mont>::sub(self, a, b)
            }
            fn pow(&self, base: $w, e: $w) -> $w {
                <$mont>::pow(self, base, e)
            }
        }
    };
}

impl_ring!(Mont64, u64);
impl_ring!(Mont128, u128);

/// A machine word the test runs on, `u64` or `u128`, with its Montgomery arithmetic and its cost per product.
trait Word:
    'static
    + Copy
    + Ord
    + From<u64>
    + Into<BigInt>
    + Shr<u32, Output = Self>
    + Add<Output = Self>
    + Sub<Output = Self>
    + BitAnd<Output = Self>
{
    /// The [`Divisor`]s of [`odd_primes`] at this width.
    const DIVISORS: &'static [Divisor<Self>];
    /// The Montgomery arithmetic for this width.
    type Ring: Ring<W = Self>;
    /// The arithmetic modulo `self`, or `None` unless `self` is odd and above 1.
    fn ring(self) -> Option<Self::Ring>;
    /// The cost of `count` modular products at this width.
    fn cost(count: u64) -> Cost;
    /// The bit length; 0 for 0.
    fn bits(self) -> u32;
    /// The number of trailing zero bits.
    fn zeros(self) -> u32;
    /// The value modulo 2^64.
    fn low(self) -> u64;
    /// The value modulo a nonzero m.
    fn rem_small(self, m: u64) -> u64;
    /// Whether `d`'s prime divides the value.
    fn divisible_by(self, d: &Divisor<Self>) -> bool;
    /// ⌊√self⌋ if an odd `self` is a perfect square, else `None`.
    fn odd_square_root(self) -> Option<Self>;

    /// Bit `i`.
    fn bit(self, i: u32) -> bool {
        (self >> i) & Self::from(1) == Self::from(1)
    }

    /// The residue a/2 mod n, for a residue a < n and odd n: a/2 for even a, (a + n)/2 for odd a, both below n.
    fn half_mod(self, n: Self) -> Self {
        if self & Self::from(1) == Self::from(0) {
            self >> 1
        } else {
            // (a + n)/2 = ⌊a/2⌋ + ⌊n/2⌋ + 1 for odd a and n, without overflow.
            (self >> 1) + (n >> 1) + Self::from(1)
        }
    }
}

impl Word for u64 {
    const DIVISORS: &'static [Divisor<u64>] = &DIVISORS_64;
    type Ring = Mont64;
    fn ring(self) -> Option<Mont64> {
        Mont64::new(self)
    }
    fn cost(count: u64) -> Cost {
        mulmod64_cost(count)
    }
    fn bits(self) -> u32 {
        u64::BITS - self.leading_zeros()
    }
    fn zeros(self) -> u32 {
        self.trailing_zeros()
    }
    fn low(self) -> u64 {
        self
    }
    fn rem_small(self, m: u64) -> u64 {
        self % m
    }
    fn divisible_by(self, d: &Divisor<u64>) -> bool {
        self.wrapping_mul(d.inv) <= d.max
    }
    fn odd_square_root(self) -> Option<u64> {
        // Odd squares are 1 modulo 8.
        if self % 8 != 1 {
            return None;
        }
        let root = isqrt64(self);
        (root * root == self).then_some(root)
    }
}

impl Word for u128 {
    const DIVISORS: &'static [Divisor<u128>] = &DIVISORS_128;
    type Ring = Mont128;
    fn ring(self) -> Option<Mont128> {
        Mont128::new(self)
    }
    fn cost(count: u64) -> Cost {
        mulmod128_cost(count)
    }
    fn bits(self) -> u32 {
        u128::BITS - self.leading_zeros()
    }
    fn zeros(self) -> u32 {
        self.trailing_zeros()
    }
    fn low(self) -> u64 {
        self as u64
    }
    fn rem_small(self, m: u64) -> u64 {
        (self % u128::from(m)) as u64
    }
    fn divisible_by(self, d: &Divisor<u128>) -> bool {
        self.wrapping_mul(d.inv) <= d.max
    }
    fn odd_square_root(self) -> Option<u128> {
        if self % 8 != 1 {
            return None;
        }
        let root = isqrt128(self);
        (root * root == self).then_some(root)
    }
}

/// The answer for a prime.
const PROBABLE: Primality = Primality::Probable(ProbableTest::Bpsw2021);

/// Is `n` prime? `Probable(Bpsw2021)` for every prime, including 2 and 3 (proving is `prove_u64`'s job), or
/// `Composite` with a witness:
/// - `Small` for 0, 1 and even n > 2;
/// - `Factor(p)` for the smallest prime factor p < n when it is below 2^10, or ⌊√n⌋ for a perfect square;
/// - `Base(2)` when the base-2 strong test fails;
/// - `Lucas` when only the Lucas part fails.
///
/// `Undecided` only when the meter refuses a charge, with `stop: Some(_)` and the work charged before it. Every n
/// below 2^64 is otherwise decided.
///
/// If Selfridge's search finds no D below its bound of 2^10, which no known input does, the Lucas part gives way to
/// strong tests to the prime bases 3 to 41, charged before they run (24·bits(n) products). A failing base b gives
/// `Composite(Base(b))`. A pass is still `Probable(Bpsw2021)`: in that one case the label stands for the
/// thirteen-base strong test, which is a proof below ψ13 ≈ 3.317·10^24 (Sorenson and Webster, 2017).
pub fn is_prime_u64(n: u64, m: &mut dyn Meter) -> Primality {
    is_prime_u64_within(n, m, D_BITS)
}

/// Is `n` prime? The same test and answers as [`is_prime_u64`]; n below 2^64 runs the 64-bit test, at its cost.
///
/// One more answer exists here. When Selfridge's search finds no D (about 2^−43 such numbers are expected below
/// 2^128, and none has been seen), n below ψ13 ≈ 3.317·10^24 is decided by the strong tests, as [`is_prime_u64`]
/// describes. From ψ13 up no small set of bases is proved to decide n, and the answer is `Undecided` with `stop: None`,
/// the meter having refused nothing. That is an open answer and not a refusal or "composite", and a caller must handle
/// it.
pub fn is_prime_u128(n: u128, m: &mut dyn Meter) -> Primality {
    is_prime_u128_within(n, m, D_BITS)
}

/// [`is_prime_u64`] with Selfridge's search bounded by 2^`d_bits`; the tests pass a bound that finds no D.
fn is_prime_u64_within(n: u64, m: &mut dyn Meter, d_bits: u32) -> Primality {
    answer(exact_u64(n, m, d_bits))
}

/// [`is_prime_u128`] with Selfridge's search bounded by 2^`d_bits`.
///
/// `prove_bases_*` relies on this: with a D-search bound of 0, `Probable` means trial division proved n or all thirteen
/// bases passed, as the search then finds no D and the Lucas part never runs.
pub(super) fn is_prime_u128_within(n: u128, m: &mut dyn Meter, d_bits: u32) -> Primality {
    let Ok(small) = u64::try_from(n) else {
        return match search(n, m, d_bits) {
            Search::Exhausted(ring, work) if n < PSI_13 => answer(strong_bases(&ring, n, work, m)),
            // Nothing proved decides n here, so the answer stays open.
            Search::Exhausted(_, work) => undecided(None, work),
            Search::Prime => PROBABLE,
            Search::Composite(witness) => Primality::Composite(witness),
            Search::Refused(stop, work) => undecided(Some(stop), work),
        };
    };
    is_prime_u64_within(small, m, d_bits)
}

/// Whether `n` is prime, or the refusal if the meter refuses a charge. Exact for every n below 2^64: this is
/// [`is_prime_u64`] without an open answer, which it cannot give without a refusal.
pub(crate) fn prime_u64(n: u64, m: &mut dyn Meter) -> Result<bool, Stop> {
    prime_u64_within(n, m, D_BITS)
}

/// [`prime_u64`] with Selfridge's search bounded by 2^`d_bits`.
pub(crate) fn prime_u64_within(n: u64, m: &mut dyn Meter, d_bits: u32) -> Result<bool, Stop> {
    match exact_u64(n, m, d_bits) {
        Ok(witness) => Ok(witness.is_none()),
        Err((stop, _)) => Err(stop),
    }
}

/// Whether `n` is prime, unmetered: exact for every n below 2^64.
pub(crate) fn bpsw64(n: u64) -> bool {
    bpsw64_within(n, D_BITS)
}

/// [`bpsw64`] with Selfridge's search bounded by 2^`d_bits`.
fn bpsw64_within(n: u64, d_bits: u32) -> bool {
    // `Unmetered` refuses nothing, so there is no `Err`.
    matches!(prime_u64_within(n, &mut Unmetered, d_bits), Ok(true))
}

/// Whether `n` passes strengthened BPSW, unmetered: `true` for a prime and `false` for a composite.
///
/// # Panics
///
/// If the answer is open, which is Selfridge's search running out for an n from ψ13 up: `false` would call a number
/// composite that was not shown to be.
// Only the tests use it: the factoring cascade runs the metered test.
#[cfg(test)]
pub(crate) fn bpsw128(n: u128) -> bool {
    match is_prime_u128(n, &mut Unmetered) {
        Primality::Probable(_) | Primality::Prime(_) => true,
        Primality::Composite(_) => false,
        Primality::Undecided(effort) => panic!("{n} is undecided: {effort:?}"),
    }
}

/// An open answer, with the work charged before it stopped.
fn undecided(stop: Option<Stop>, work: u64) -> Primality {
    Primality::Undecided(Effort {
        stop,
        work,
        ledger: Vec::new(),
    })
}

/// Where strengthened BPSW ends at one width.
enum Search<W: Word> {
    /// Prime: by trial division, or passing every step.
    Prime,
    /// Composite, with the reason.
    Composite(Witness),
    /// The meter refused a charge, with the work charged before it.
    Refused(Stop, u64),
    /// Selfridge's search found no D. n has no prime factor below 2^10, is not a square and passes the base-2 strong
    /// test; the arithmetic modulo n and the work charged so far come with it.
    Exhausted(W::Ring, u64),
}

/// An exact answer: `Ok(None)` for a prime, `Ok(Some(_))` for a composite with its witness, or the meter's refusal
/// with the work charged before it. It has no open answer.
type Exact = Result<Option<Witness>, (Stop, u64)>;

/// The public form of an exact answer.
fn answer(exact: Exact) -> Primality {
    match exact {
        Ok(None) => PROBABLE,
        Ok(Some(witness)) => Primality::Composite(witness),
        Err((stop, work)) => undecided(Some(stop), work),
    }
}

/// The exact answer for n below 2^64: strengthened BPSW, and [`strong_bases`] if Selfridge's search finds no D
/// below 2^`d_bits`.
fn exact_u64(n: u64, meter: &mut dyn Meter, d_bits: u32) -> Exact {
    match search(n, meter, d_bits) {
        Search::Prime => Ok(None),
        Search::Composite(witness) => Ok(Some(witness)),
        Search::Refused(stop, work) => Err((stop, work)),
        // Every n here is below 2^64 < ψ13.
        Search::Exhausted(ring, work) => strong_bases(&ring, n, work, meter),
    }
}

/// Decides an n that Selfridge's search gave no D for, without the Lucas part: strong tests to the prime bases 3 to
/// 41, charged before they run at 2·bits(n) products a base, as the base-2 test is.
/// [`thirteen_bases`] runs it too.
///
/// n is odd with no prime factor below 2^10 (so it is coprime to every base) and has passed the base-2 strong test.
/// A failing base shows n composite, whatever its size. Passing all of them shows n prime **only for n below
/// [`PSI_13`]**, which the caller ensures: the thirteen prime bases 2 to 41 have no strong pseudoprime below it
/// (Sorenson and Webster, 2017). `work` is the work charged before the call, returned with a refusal.
fn strong_bases<W: Word>(ring: &W::Ring, n: W, work: u64, meter: &mut dyn Meter) -> Exact {
    let cost = W::cost(2 * u64::from(n.bits()) * ODD_BASES.len() as u64);
    meter.charge(cost).map_err(|stop| (stop, work))?;
    // Twelve bases.
    for &base in &ODD_BASES {
        if !strong_probable_prime(ring, n, ring.residue(W::from(base))) {
            return Ok(Some(Witness::Base(base)));
        }
    }
    Ok(None)
}

/// Trial division up to 1021 alone proves every prime below this, 1021²: [`search`] runs no strong test on one.
pub(super) const TRIAL_PROVED: u64 = 1021 * 1021;

/// All thirteen strong tests, to the prime bases 2 to 41: base 2, then [`strong_bases`], each charged before it runs.
/// It may be called with any n; even n gives `Small`, as do 0 and 1. The answer means something for odd n > 41, where
/// a prime passes them all (an odd prime up to 41 is one of the bases). The caller has one that trial division has
/// proved prime, so that no test has run yet.
pub(super) fn thirteen_bases(n: u64, meter: &mut dyn Meter) -> Primality {
    // `ring` is `None` only for 0, 1 and even n.
    let Some(ring) = n.ring() else {
        return Primality::Composite(Witness::Small);
    };
    let first = <u64 as Word>::cost(2 * u64::from(n.bits()));
    if let Err(stop) = meter.charge(first) {
        return undecided(Some(stop), 0);
    }
    if !strong_probable_prime(&ring, n, ring.add(ring.one(), ring.one())) {
        return Primality::Composite(Witness::Base(2));
    }
    answer(strong_bases(&ring, n, first.work, meter))
}

/// Strengthened BPSW at one width (see the module documentation), with Selfridge's search bounded by 2^`d_bits`.
fn search<W: Word>(n: W, meter: &mut dyn Meter, d_bits: u32) -> Search<W> {
    let two = W::from(2);
    if n == two {
        return Search::Prime;
    }
    if n < two || n.low().is_multiple_of(2) {
        return Search::Composite(Witness::Small);
    }
    // 1. Trial division, which stops once p² > n: then n has no factor up to √n and is prime.
    for (&p, divisor) in odd_primes().iter().zip(W::DIVISORS) {
        let p = u64::from(p);
        if W::from(p * p) > n {
            return Search::Prime;
        }
        if n.divisible_by(divisor) {
            return Search::Composite(Witness::Factor(BigInt::from(p)));
        }
    }
    // 2. n has no prime factor below 2^10, so a square root is a factor between 2^10 and n.
    if let Some(root) = n.odd_square_root() {
        return Search::Composite(Witness::Factor(root.into()));
    }
    // `ring` is `None` only for 0, 1 and even n, answered above.
    let Some(ring) = n.ring() else {
        return Search::Composite(Witness::Small);
    };
    let bits = u64::from(n.bits());
    // 3. The base-2 strong test.
    let first = W::cost(2 * bits);
    if let Err(stop) = meter.charge(first) {
        return Search::Refused(stop, 0);
    }
    if !strong_probable_prime(&ring, n, ring.add(ring.one(), ring.one())) {
        return Search::Composite(Witness::Base(2));
    }
    // 4. Selfridge's parameters; finding no D is an exhausted bound (see `D_BITS`), which the caller answers.
    let Some(params) = selfridge(n, d_bits) else {
        return Search::Exhausted(ring, first.work);
    };
    // 5–7. The Lucas part.
    let second = W::cost(6 * bits);
    if let Err(stop) = meter.charge(second) {
        return Search::Refused(stop, first.work);
    }
    if lucas_checks(&ring, n, params).pass() {
        Search::Prime
    } else {
        Search::Composite(Witness::Lucas)
    }
}

/// Whether odd n > 2 is a strong probable prime to the base a, given as a residue: with n − 1 = k·2^s and k odd,
/// a^k ≡ ±1 or a^(k·2^r) ≡ −1 for some 0 < r < s.
fn strong_probable_prime<W: Word>(ring: &W::Ring, n: W, base: W) -> bool {
    let one = ring.one();
    let minus_one = ring.sub(W::from(0), one);
    let n_minus_1 = n - W::from(1);
    let s = n_minus_1.zeros();
    let mut x = ring.pow(base, n_minus_1 >> s);
    if x == one || x == minus_one {
        return true;
    }
    // At most s − 1 < 128 squarings.
    for _ in 1..s {
        x = ring.sqr(x);
        if x == minus_one {
            return true;
        }
    }
    false
}

/// The Jacobi symbol (a/n) for odd n > 1 and a small signed a.
///
/// With |a| = 2^z·b and b odd: (a/n) = (−1/n)^\[a < 0\] · (2/n)^z · (b/n), and by reciprocity
/// (b/n) = (n mod b / b), negated when b ≡ n ≡ 3 (mod 4).
fn jacobi<W: Word>(a: i64, n: W) -> i32 {
    let n8 = n.low() % 8;
    let mut b = a.unsigned_abs();
    if b == 0 {
        return 0;
    }
    let mut sign = 1;
    if a < 0 && n8 % 4 == 3 {
        sign = -sign;
    }
    let z = b.trailing_zeros();
    b >>= z;
    if z % 2 == 1 && (n8 == 3 || n8 == 5) {
        sign = -sign;
    }
    if b % 4 == 3 && n8 % 4 == 3 {
        sign = -sign;
    }
    sign * jacobi64(n.rem_small(b), b)
}

/// The Jacobi symbol (a/n) for an odd n > 1 and a small a, at either width.
pub(super) fn jacobi_small(a: u64, n: u128) -> i32 {
    let a = a as i64;
    match u64::try_from(n) {
        Ok(narrow) => jacobi(a, narrow),
        Err(_) => jacobi(a, n),
    }
}

/// The Jacobi symbol (a/m) for odd m ≥ 1, by the binary method.
pub(crate) fn jacobi64(mut a: u64, mut m: u64) -> i32 {
    let mut sign = 1;
    a %= m;
    // Each pass maps (a, m) to (m mod a', a'), with a' = a without its factors of 2, and a' ≤ a < m. So two passes
    // take the modulus from m to at most m mod a', which is below m/2 (x mod y < x/2 when y ≤ x): 128 passes always
    // reach a = 0.
    for _ in 0..2 * u64::BITS {
        if a == 0 {
            break;
        }
        let z = a.trailing_zeros();
        a >>= z;
        if z % 2 == 1 && (m % 8 == 3 || m % 8 == 5) {
            sign = -sign;
        }
        if a % 4 == 3 && m % 4 == 3 {
            sign = -sign;
        }
        (a, m) = (m % a, a);
    }
    if m == 1 { sign } else { 0 }
}

/// Selfridge's method A*: (D, P, Q) for the first D in 5, −7, 9, −11, … below 2^`d_bits` in size with (D/n) = −1,
/// with P = 1 and Q = (1 − D)/4, except that D = 5 (Q = −1) gives P = Q = 5. `None` if no such D is that small.
fn selfridge<W: Word>(n: W, d_bits: u32) -> Option<(i64, i64, i64)> {
    debug_assert!(d_bits < 63, "1 << {d_bits} overflows i64");
    // At most 2^(d_bits − 1) − 2 candidates.
    for (i, size) in (5..1i64 << d_bits).step_by(2).enumerate() {
        let d = if i % 2 == 0 { size } else { -size };
        if jacobi(d, n) == -1 {
            return Some(if d == 5 { (5, 5, 5) } else { (d, 1, (1 - d) / 4) });
        }
    }
    None
}

/// The residue of a small signed value.
fn signed_residue<W: Word>(ring: &W::Ring, v: i64) -> W {
    let r = ring.residue(W::from(v.unsigned_abs()));
    if v < 0 { ring.sub(W::from(0), r) } else { r }
}

/// (U_k, V_k, Q^k) mod n as residues, for k ≥ 1 and the Lucas sequences of (P, Q) with D = P² − 4Q, given as residues.
///
/// The binary chain starts at (U_1, V_1, Q^1) = (1, P, Q) and reads k's bits below the top one:
/// - doubling: U_2j = U_j·V_j, V_2j = V_j² − 2Q^j, Q^2j = (Q^j)²;
/// - adding one: U_{2j+1} = (P·U_2j + V_2j)/2, V_{2j+1} = (D·U_2j + P·V_2j)/2, Q^{2j+1} = Q^2j·Q.
///
/// The numerators are even as integers, so halving modulo the odd n is exact.
fn lucas_sequences<W: Word>(ring: &W::Ring, n: W, k: W, d: W, p: W, q: W) -> (W, W, W) {
    let one = ring.one();
    let times_p = |x: W| if p == one { x } else { ring.mul(p, x) };
    let (mut u, mut v, mut qk) = (one, p, q);
    // One pass per bit of k below its top bit: at most 127.
    for i in (0..k.bits().saturating_sub(1)).rev() {
        u = ring.mul(u, v);
        v = ring.sub(ring.sqr(v), ring.add(qk, qk));
        qk = ring.sqr(qk);
        if k.bit(i) {
            let (pu, pv, du) = (times_p(u), times_p(v), ring.mul(d, u));
            u = ring.add(pu, v).half_mod(n);
            v = ring.add(du, pv).half_mod(n);
            qk = ring.mul(qk, q);
        }
    }
    (u, v, qk)
}

/// The results of steps 5–7, each on its own, so that each check can be tested alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LucasChecks {
    /// Step 5, the strong Lucas condition: U_k ≡ 0, or V_{k·2^r} ≡ 0 for some 0 ≤ r < s.
    strong: bool,
    /// Step 6: V_{n+1} ≡ 2Q.
    v: bool,
    /// Step 7, Euler's criterion on Q: Q^{(n+1)/2} ≡ Q·(Q/n).
    euler: bool,
}

impl LucasChecks {
    /// Whether all three hold: the Lucas part passes.
    fn pass(self) -> bool {
        self.strong && self.v && self.euler
    }
}

/// Steps 5–7 for odd n > 1 with gcd(n, 2QD) = 1: the strong Lucas test, V_{n+1} ≡ 2Q and Q^{(n+1)/2} ≡ Q·(Q/n).
fn lucas_checks<W: Word>(ring: &W::Ring, n: W, (d, p, q): (i64, i64, i64)) -> LucasChecks {
    let zero = W::from(0);
    let (d_m, p_m, q_m) = (
        signed_residue(ring, d),
        signed_residue(ring, p),
        signed_residue(ring, q),
    );
    // n + 1 = k·2^s with k odd; (n + 1)/2 = ⌊n/2⌋ + 1 does not overflow.
    let half = (n >> 1) + W::from(1);
    let s = 1 + half.zeros();
    let k = half >> (s - 1);
    let (u, mut v, mut qk) = lucas_sequences(ring, n, k, d_m, p_m, q_m);
    // Strong: U_k ≡ 0, or V_{k·2^r} ≡ 0 for some 0 ≤ r < s.
    let mut strong = u == zero || v == zero;
    // At most s − 1 < 128 doublings, to V_{(n+1)/2} and Q^{(n+1)/2}.
    for _ in 1..s {
        v = ring.sub(ring.sqr(v), ring.add(qk, qk));
        qk = ring.sqr(qk);
        strong |= v == zero;
    }
    let v_n_plus_1 = ring.sub(ring.sqr(v), ring.add(qk, qk));
    let euler = match jacobi(q, n) {
        1 => q_m,
        -1 => ring.sub(zero, q_m),
        _ => zero,
    };
    LucasChecks {
        strong,
        v: v_n_plus_1 == ring.add(q_m, q_m),
        euler: qk == euler,
    }
}

/// Selfridge's parameters and the three checks (strong, V, Euler) at 128 bits, for odd non-square n > 1: what the
/// big-number checks are compared with.
#[cfg(test)]
pub(crate) fn lucas_triple(n: u128) -> Option<((i64, i64, i64), [bool; 3])> {
    let params = selfridge(n, D_BITS)?;
    let got = lucas_checks(&n.ring()?, n, params);
    Some((params, [got.strong, got.v, got.euler]))
}

#[cfg(test)]
#[path = "prime_fallback_tests.rs"]
mod fallback_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::word::arith::{mulmod64, mulmod128, powmod64, powmod128};
    use alloc::vec;

    fn is_prime_naive(n: u64) -> bool {
        n >= 2 && (2..).take_while(|d| d * d <= n).all(|d| !n.is_multiple_of(d))
    }

    #[test]
    fn odd_primes_below_2_10() {
        let naive: Vec<u16> = (3..1024u16).filter(|&p| is_prime_naive(u64::from(p))).collect();
        assert_eq!(odd_primes(), naive.as_slice());
        assert_eq!(odd_primes()[ODD_PRIME_COUNT - 1], 1021);
    }

    #[test]
    fn divisibility_by_multiplication() {
        let mut values64: Vec<u64> = (0..3000).collect();
        values64.extend((0..3000).map(|k| u64::MAX - k));
        values64.extend([1 << 63, 3u64.pow(40), 1021 * 1019 * 1013, 4_294_967_291 * 3]);
        let mut values128: Vec<u128> = values64.iter().map(|&v| u128::from(v)).collect();
        values128.extend((0..3000).map(|k| u128::MAX - k));
        values128.extend((0..3000).map(|k| (1u128 << 64) + k));
        values128.extend([1 << 127, 3u128.pow(80), u128::from(u64::MAX) * 1021]);
        for ((&p, d), wide) in odd_primes().iter().zip(&DIVISORS_64).zip(&DIVISORS_128) {
            for &n in &values64 {
                assert_eq!(n.divisible_by(d), n % u64::from(p) == 0, "{n} {p}");
            }
            for &n in &values128 {
                assert_eq!(n.divisible_by(wide), n % u128::from(p) == 0, "{n} {p}");
            }
        }
    }

    /// (a/n) from n's factorization and Euler's criterion for each prime factor.
    fn jacobi_naive(a: i64, mut n: u64) -> i32 {
        let mut result = 1;
        let mut p = 3;
        while n > 1 {
            while n.is_multiple_of(p) {
                let r = a.rem_euclid(p as i64) as u64;
                result *= match powmod64(r, (p - 1) / 2, p) {
                    0 => 0,
                    1 => 1,
                    _ => -1,
                };
                n /= p;
            }
            p += 2;
        }
        result
    }

    #[test]
    fn jacobi_matches_euler() {
        for n in (3..600u64).step_by(2) {
            for a in -1100..1100i64 {
                let expected = jacobi_naive(a, n);
                assert_eq!(jacobi(a, n), expected, "({a}/{n})");
                assert_eq!(jacobi(a, u128::from(n)), expected, "({a}/{n})");
            }
        }
        // Large primes, by Euler's criterion: (a/n) ≡ a^((n−1)/2) (mod n), through the plain powmod oracles.
        let euler = |v: u128, n: u128| match v {
            0 => 0,
            1 => 1,
            v if v == n - 1 => -1,
            _ => panic!("not a symbol"),
        };
        for a in -300..300i64 {
            for n in [u64::MAX - 58, (1 << 61) - 1, 1_000_000_007] {
                let r = if a < 0 { n - a.unsigned_abs() } else { a as u64 };
                let expected = euler(u128::from(powmod64(r, (n - 1) / 2, n)), u128::from(n));
                assert_eq!(jacobi(a, n), expected, "({a}/{n})");
                assert_eq!(jacobi(a, u128::from(n)), expected, "({a}/{n})");
            }
            for n in [(1u128 << 127) - 1, u128::MAX - 158] {
                let r = if a < 0 {
                    n - u128::from(a.unsigned_abs())
                } else {
                    a as u128
                };
                assert_eq!(jacobi(a, n), euler(powmod128(r, (n - 1) / 2, n), n), "({a}/{n})");
            }
        }
        assert_eq!(jacobi64(0, 1), 1);
        assert_eq!(jacobi64(5, 1), 1);
    }

    #[test]
    fn half_mod_halves() {
        for n in [3u64, 5, 7, 1021, u64::MAX, u64::MAX - 58] {
            for a in [0, 1, 2, n / 2, n / 2 + 1, n - 2, n - 1] {
                let h = a.half_mod(n);
                assert!(h < n);
                assert_eq!(mulmod64(h, 2, n), a, "{a}/2 mod {n}");
            }
        }
        for n in [u128::MAX, (1 << 127) - 1, (1 << 64) + 1] {
            for a in [0, 1, 2, n / 2, n / 2 + 1, n - 2, n - 1] {
                let h = a.half_mod(n);
                assert!(h < n);
                assert_eq!(mulmod128(h, 2, n), a, "{a}/2 mod {n}");
            }
        }
    }

    /// (U_k, V_k, Q^k) mod n from the recurrences X_{j+1} = P·X_j − Q·X_{j−1}, for k = 1 … `upto`.
    fn naive_sequences(n: u128, p: i64, q: i64, upto: usize) -> Vec<(u128, u128, u128)> {
        let r = |v: i64| {
            if v < 0 {
                (n - u128::from(v.unsigned_abs()) % n) % n
            } else {
                u128::from(v as u64) % n
            }
        };
        let (p, q) = (r(p), r(q));
        let mul = |a: u128, b: u128| mulmod128(a, b, n);
        let sub = |x: u128, y: u128| if x >= y { x - y } else { (n - y) + x };
        let step = |prev: u128, cur: u128| sub(mul(p, cur), mul(q, prev));
        let (mut u0, mut u1, mut v0, mut v1, mut qk) = (0, 1 % n, 2 % n, p, q);
        let mut out = vec![(u1, v1, qk)];
        for _ in 1..upto {
            (u0, u1) = (u1, step(u0, u1));
            (v0, v1) = (v1, step(v0, v1));
            qk = mul(qk, q);
            out.push((u1, v1, qk));
        }
        out
    }

    fn check_chain<W: Word + TryFrom<u128> + Into<u128>>(n: W, d: i64, p: i64, q: i64) {
        let ring = n.ring().unwrap();
        let (d_m, p_m, q_m) = (
            signed_residue(&ring, d),
            signed_residue(&ring, p),
            signed_residue(&ring, q),
        );
        // Compared in Montgomery form.
        let to_m = |x: u128| ring.residue(W::try_from(x).ok().unwrap());
        let naive = naive_sequences(n.into(), p, q, 200);
        for (i, &(u, v, qk)) in naive.iter().enumerate() {
            let k = W::try_from(i as u128 + 1).ok().unwrap();
            let got = lucas_sequences(&ring, n, k, d_m, p_m, q_m);
            assert!(got == (to_m(u), to_m(v), to_m(qk)), "k = {}", i + 1);
        }
    }

    #[test]
    fn lucas_chain_matches_recurrence() {
        for (d, p, q) in [
            (5, 5, 5),
            (-7, 1, 2),
            (9, 1, -2),
            (-11, 1, 3),
            (13, 1, -3),
            (5, 1, -1),
            (-15, 1, 4),
        ] {
            assert_eq!(d, p * p - 4 * q);
            for n in [3u64, 7, 9, 11, 101, 1001, 65_537, u64::MAX, u64::MAX - 58] {
                check_chain(n, d, p, q);
            }
            for n in [(1u128 << 64) + 13, (1 << 127) - 1, u128::MAX, u128::MAX - 158] {
                check_chain(n, d, p, q);
            }
        }
    }

    /// A bound of 0 leaves Selfridge's search nothing to try, which `prove_bases_*` relies on.
    #[test]
    fn selfridge_with_no_bound_finds_nothing() {
        for n in [1_031u64, 65_537, 25_326_001, u64::MAX] {
            assert_eq!(selfridge(n, 0), None, "{n}");
        }
        assert_eq!(selfridge(u128::MAX - 158, 0), None);
    }

    #[test]
    fn selfridge_takes_the_first_d() {
        for n in (1031..20_000u64).step_by(2).filter(|&n| n.odd_square_root().is_none()) {
            let (d, p, q) = selfridge(n, D_BITS).unwrap();
            assert_eq!(jacobi_naive(d, n), -1, "{n}");
            assert_eq!(d, p * p - 4 * q, "{n}");
            assert_eq!((p, q) == (5, 5), d == 5, "{n}");
            let size = d.unsigned_abs() as i64;
            for earlier in (5..size).step_by(2) {
                let earlier = if (earlier - 5) % 4 == 0 { earlier } else { -earlier };
                assert_ne!(jacobi_naive(earlier, n), -1, "{n}: {earlier} before {d}");
            }
            assert_eq!(selfridge(u128::from(n), D_BITS), Some((d, p, q)));
        }
        // A square has no D; a bound too small for n's first D is exhausted.
        assert_eq!(selfridge(1031u64 * 1031, D_BITS), None);
        // The bound 2^3 allows only D = 5 and −7: the first n whose D is larger exhausts it.
        let n = (1031..20_000u64)
            .step_by(2)
            .find(|&n| n.odd_square_root().is_none() && selfridge(n, D_BITS).unwrap().0.abs() > 8)
            .unwrap();
        assert_eq!(selfridge(n, 3), None);
        assert_eq!(selfridge(u128::from(n), 3), None);
    }

    /// The three Lucas checks for odd n that reaches them, at the width of `n`.
    fn checks<W: Word>(n: W) -> ((i64, i64, i64), LucasChecks) {
        let params = selfridge(n, D_BITS).unwrap();
        (params, lucas_checks(&n.ring().unwrap(), n, params))
    }

    /// Whether n gets past trial division, the square check and the base-2 test, so that the Lucas part decides.
    fn reaches_lucas<W: Word>(n: W) -> bool {
        let ring = n.ring().unwrap();
        W::DIVISORS.iter().all(|d| !n.divisible_by(d))
            && n.odd_square_root().is_none()
            && strong_probable_prime(&ring, n, ring.residue(W::from(2)))
    }

    const ONLY_STRONG: LucasChecks = LucasChecks {
        strong: true,
        v: false,
        euler: false,
    };

    #[test]
    fn lucas_passes_only_when_all_three_hold() {
        for bits in 0..8u8 {
            let got = LucasChecks {
                strong: bits & 1 != 0,
                v: bits & 2 != 0,
                euler: bits & 4 != 0,
            };
            assert_eq!(got.pass(), bits == 7, "{got:?}");
        }
    }

    #[test]
    fn strong_lucas_pseudoprimes_fail_the_v_and_euler_checks() {
        // 5459 = 53·103 and 5777 = 53·109 are strong Lucas pseudoprimes for Selfridge's parameters (5777, with
        // D = 5, stays one under A*'s P = Q = 5): only steps 6 and 7 reject them. Trial division would stop them
        // first, so the checks are called directly.
        for (n, params) in [(5459u64, (-7, 1, 2)), (5777, (5, 5, 5))] {
            assert_eq!(checks(n), (params, ONLY_STRONG), "{n}");
            assert_eq!(checks(u128::from(n)), (params, ONLY_STRONG), "{n}");
        }
    }

    #[test]
    fn base_2_pseudoprimes_fail_the_strong_and_v_checks() {
        let data = include_str!("../../tests/data/spsp2-below-2^32.txt");
        let mut reached = 0;
        for n in data.lines().map(|line| line.parse::<u64>().unwrap()) {
            if !reaches_lucas(n) {
                continue;
            }
            reached += 1;
            for got in [checks(n).1, checks(u128::from(n)).1] {
                assert!(!got.strong && !got.v, "{n}: {got:?}");
            }
        }
        assert_eq!(reached, 1760);
        // From the boundary sets: 2^47 − 1 = 2351·4513·13264529 and 2^64 + 1 = 274177·67280421310721.
        let n = (1u64 << 47) - 1;
        assert!(reaches_lucas(n));
        let got = checks(n).1;
        assert!(!got.strong && !got.v, "{n}: {got:?}");
        let n = (1u128 << 64) + 1;
        assert!(reaches_lucas(n));
        let got = checks(n).1;
        assert!(!got.strong && !got.v, "{n}: {got:?}");
    }

    #[test]
    fn primes_pass_all_three_lucas_checks() {
        const ALL: LucasChecks = LucasChecks {
            strong: true,
            v: true,
            euler: true,
        };
        // The first 30 primes of the frozen u64-random set (PARI-proved), and primes near the bounds.
        let data = include_str!("../../tests/data/u64-random.tsv");
        let mut primes: Vec<u64> = data
            .lines()
            .filter(|line| line.split('\t').nth(1) == Some("1"))
            .map(|line| line.split('\t').next().unwrap().parse().unwrap())
            .take(30)
            .collect();
        primes.extend([1_048_583, 4_294_967_291, (1 << 61) - 1, u64::MAX - 58]);
        let mut p_is_5 = 0;
        for &p in &primes {
            let (params, got) = checks(p);
            assert_eq!(got, ALL, "{p}");
            assert_eq!(checks(u128::from(p)), (params, ALL), "{p}");
            p_is_5 += usize::from(params == (5, 5, 5));
        }
        // Both parameter shapes are covered.
        assert!(p_is_5 > 0 && p_is_5 < primes.len());
        for p in [
            (1u128 << 89) - 1,
            (1 << 107) - 1,
            (1 << 127) - 1,
            u128::MAX - 158,
            u128::MAX - 172,
        ] {
            assert_eq!(checks(p).1, ALL, "{p}");
        }
    }

    #[test]
    fn helpers_agree_with_the_public_tests() {
        for n in 0..5000u64 {
            assert_eq!(bpsw64(n), is_prime_naive(n), "{n}");
            assert_eq!(bpsw128(u128::from(n)), is_prime_naive(n), "{n}");
        }
        for n in (0..5000).map(|k| u64::MAX - k) {
            let probable = matches!(is_prime_u64(n, &mut Unmetered), Primality::Probable(_));
            assert_eq!(bpsw64(n), probable, "{n}");
            assert_eq!(bpsw128(u128::from(n)), probable, "{n}");
        }
        assert!(bpsw128((1 << 127) - 1));
        assert!(!bpsw128(u128::MAX));
        assert!(!bpsw128(u128::from(u64::MAX - 58) * ((1 << 61) - 1)));
    }

    #[test]
    fn odd_square_roots() {
        for r in [1u64, 3, 1031, 4_294_967_291, u64::from(u32::MAX)] {
            assert_eq!((r * r).odd_square_root(), Some(r));
            assert_eq!((r * r + 2).odd_square_root(), None);
            if r > 1 {
                assert_eq!((r * r - 2).odd_square_root(), None);
            }
        }
        for r in [1u128, 3, 1031, u128::from(u64::MAX), u128::from(u64::MAX - 58)] {
            assert_eq!((r * r).odd_square_root(), Some(r));
            assert_eq!((r * r + 2).odd_square_root(), None);
        }
        assert_eq!(u64::MAX.odd_square_root(), None);
        assert_eq!(u128::MAX.odd_square_root(), None);
    }
}
