// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The factoring cascade to 128 bits (PRIMES1 §3, `word/factor.rs`).
//!
//! The steps, each bounded, with thresholds fixed in bits and the order measured in Task 11 (each constant gives its
//! measurement):
//! 1. powers of 2, then trial division by the odd primes below 2^12 ([`TRIAL_BITS`]), which stops early once p²
//!    exceeds what is left;
//! 2. a part below the square of the first untried prime ([`TRIAL_NEXT`], 4099) is prime with no test; otherwise
//!    perfect powers (`perfect_power_above`: only the exponents the part's size allows, with residue filters), going
//!    on with the root;
//! 3. strengthened BPSW: a probable prime ends the branch;
//! 4. the splitting methods that come before tiny ECM:
//!    - below 2^32 ([`RHO_FIRST_BITS`]), Pollard–Brent rho first, as in step 6;
//!    - micro-ECM for cofactors of at most 64 bits (`word/ecm.rs`);
//!    - below 2^62 ([`HART_SQUFOF_BITS`]), as fallbacks after the curves: SQUFOF (Gower and Wagstaff 2008), racing the
//!      16 multipliers round-robin, at most 2^16 steps each; then Hart's one-line method (Hart 2012) with the
//!      multiplier 480, at most 2^16 steps;
//! 5. tiny ECM for every cofactor (`word/ecm.rs`), going on from the σ after micro-ECM's last curve on the part;
//! 6. from 2^32 up, Pollard–Brent rho with f(x) = x² + c for c = 1, 2, 3, 4, from x₀ = 2, a gcd every 128 products,
//!    at most 2^20 iterations per c (below 2^32 it ran first, in step 4);
//! 7. a composite that survives every step stays [`FactorStatus::Composite`] with every attempt in its ledger;
//! 8. last, each prime factor, smallest first, gets its certificate (`word/pratt.rs`): [`FactorStatus::Prime`].
//!
//! Every part a step splits off goes back through steps 2–7: a part may be composite (a perfect square's root, an
//! ECM gcd holding two primes). Parts below 2^64 use 64-bit arithmetic at 1 unit per product, larger parts 128-bit
//! arithmetic at 4, so [`factor_u64`] and [`factor_u128`] give the same answer and work for the same n.
//!
//! **Charges**, each before the step it pays for: trial division per block of 1,024 primes (one product per prime
//! at the width of what is left); BPSW as [`crate::is_prime_u128`] charges it; Hart's method and SQUFOF per batch of
//! 1,024 steps ([`HART_STEP_UNITS`], [`SQUFOF_STEP_UNITS`] per step); rho per batch of at most 128 iterations (one
//! product per iteration while y runs ahead, two while the differences are multiplied, plus a gcd); ECM per curve and
//! per plan (`word/ecm.rs`); each certificate as `word/pratt.rs` charges it.
//!
//! **A prime whose proof does not finish**, because a charge is refused or a part of p − 1 is left open, keeps
//! [`FactorStatus::Probable`] (`Bpsw2021`): BPSW did pass. Certifying p factors p − 1, which certifies its primes in
//! turn; each is at most half of p, so the recursion ends (see `word/pratt.rs`).
//!
//! **A refused charge** stops that part's branch, and the factors found so far are kept. The part keeps `stop` set
//! and the attempts made on it, under one of two labels:
//! - [`FactorStatus::Composite`] when BPSW had shown it composite (a base, Lucas or small witness) before the stop;
//! - [`FactorStatus::Undecided`] when its prime test never finished: the refusal came in trial division or in BPSW.
//!   Such a part may be prime.
//!
//! `Undecided` with no `stop` is the other way a part ends unproved: Selfridge's search in BPSW ran out for a part
//! from ψ13 ≈ 3.317·10^24 up, and every splitting method then failed too. `Composite` is for parts known composite.
//!
//! **Ledgers.** An open part's record holds the attempts made on that value: trial division on the input (only for
//! the part left after it), and the methods tried after it. A part split off from another starts a fresh record.
//! The parameters of each attempt:
//! - `TrialDivision`: [2^12 (2^[`TRIAL_BITS`], the bound below which odd primes are tried), odd primes tried, 0];
//! - `Hart`: [480, steps, 0];
//! - `Squfof`: [multipliers raced, steps over all of them, 0];
//! - `Ecm`: [B1, B2, first σ], with `runs` the curves run;
//! - `Rho`: [c, x₀ = 2, iterations].
//!
//! `runs` is 1 unless stated.

use alloc::vec;
use alloc::vec::Vec;
use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;

use super::arith::{Modular, Mont64, Mont128, gcd64, isqrt64, perfect_power_above};
use super::ecm;
use super::pratt::{self, Unproved};
use super::prime::is_prime_u128;
use crate::factored::{Factor, FactorStatus, Factorization};
use crate::meter::{Meter, Stop, mulmod64_cost, mulmod128_cost};
use crate::outcome::{Attempt, Effort, Method, Primality, ProbableTest, Witness};

/// The number of odd primes below 2^16.
pub(super) const TRIAL_COUNT: usize = 6541;

/// The odd primes below 2^16, ascending: 3, 5, …, 65521 (13 KiB).
pub(super) static TRIAL_PRIMES: [u16; TRIAL_COUNT] = odd_primes_below_2_16();

/// Trial division tries the odd primes below 2^`TRIAL_BITS`; the cascade finds larger factors.
///
/// Task 11 (native, release): trying all the primes below 2^16, as the first version did, cost about 11 µs on every
/// input; 2^12 is 564 primes and about 0.37 µs. Over 2,500 frozen rows each of 2^11, 2^12 and 2^13 was within the
/// machine's noise on 64-bit semiprimes (43.4, 44.1 and — by work — 6 % more), while 2^12 was the best of them on
/// random 64-bit input (14.9 µs against 15.7 at 2^11) and on `prove_u64` (16.3 against 17.2), because a prime that
/// trial division leaves behind costs a BPSW test and a pass of the cascade.
const TRIAL_BITS: u32 = 12;

/// How many odd primes are below 2^[`TRIAL_BITS`].
const TRIAL_USED: usize = {
    let mut count = 0;
    // At most one pass per odd prime below 2^16.
    while count < TRIAL_COUNT && (TRIAL_PRIMES[count] as u64) < 1 << TRIAL_BITS {
        count += 1;
    }
    count
};

/// The smallest prime above the trial primes: a part with no trial prime factor that is below its square is prime.
const TRIAL_NEXT: u64 = if TRIAL_USED < TRIAL_COUNT {
    TRIAL_PRIMES[TRIAL_USED] as u64
} else {
    65_537
};

/// For each trial prime p: p⁻¹ mod 2^64, and ⌊(2^64 − 1)/p⌋.
static TRIAL_DIVISORS: [(u64, u64); TRIAL_USED] = trial_divisors();

/// Trial division is charged per block of this many primes.
const TRIAL_BLOCK: usize = 1 << 10;

/// Trial primes tested together, with one branch for the group (see [`first_divisor`]).
const TRIAL_GROUP: usize = 8;

/// Hart's method and SQUFOF run on parts below 2^`HART_SQUFOF_BITS`, where k·n still fits a `u64` for the smaller
/// multipliers. They run after the curves, which Task 11 measured as much the faster method at every band: at 60 bits
/// the median balanced semiprime took 33 µs of micro-ECM, 503 µs of SQUFOF and 3.8 ms of Hart's method, and Hart's
/// 2^16 steps split only 47 % of them (14 % of the unbalanced ones), which was the 3.4 ms tail of `factor_u64` on
/// random input before this task.
const HART_SQUFOF_BITS: u32 = 62;

/// Hart's multiplier: the method runs on 480·n.
const HART_MULTIPLIER: u64 = 480;

/// Hart's step bound.
const HART_STEPS: u64 = 1 << 16;

/// Hart's method and SQUFOF are charged per batch of this many steps.
const BATCH: u64 = 1 << 10;

/// Work units per step of Hart's method: an integer square root and a square test, about 10 modular products' time.
const HART_STEP_UNITS: u64 = 10;

/// SQUFOF's multipliers, Gower and Wagstaff's: the products of distinct primes from {3, 5, 7, 11}, 1 included, in
/// the order they are raced.
const SQUFOF_MULTIPLIERS: [u64; 16] = [1, 3, 5, 7, 11, 15, 21, 33, 35, 55, 77, 105, 165, 231, 385, 1155];

/// SQUFOF's step bound per multiplier.
const SQUFOF_STEPS: u64 = 1 << 16;

/// Work units per SQUFOF step: one division and a square test, about 2 modular products' time.
const SQUFOF_STEP_UNITS: u64 = 2;

/// Rho runs before the curves on a part below 2^`RHO_FIRST_BITS`, where its few iterations beat a curve: Task 11
/// measured, per method alone on 100 semiprimes a band (native, release), medians of 0.42 µs for rho against 1.4 µs
/// for a curve at 24 bits, 0.68 against 1.4 at 28 bits and 0.75 against 1.5 at 32 bits for the unbalanced shape, with
/// the balanced shape even at 32 bits (3.7 µs against 2.8); from 36 bits the curves win (6.2 against 2.8).
const RHO_FIRST_BITS: u32 = 32;

/// Rho's values of c in f(x) = x² + c, in order.
const RHO_CS: [u64; 4] = [1, 2, 3, 4];

/// Rho's start x₀.
const RHO_START: u64 = 2;

/// Rho's iteration bound per c, the backtracking included.
const RHO_ITERATIONS: u64 = 1 << 20;

/// The bounds the splitting steps run under. The cascade always passes [`Limits::DEFAULT`]; a test cuts them down to
/// reach step 7, where every method fails and the part is left `Composite` with no refusal.
pub(super) struct Limits {
    /// Tiny ECM's curve cap.
    tiny_curves: u32,
    /// Rho's iteration bound per c.
    rho_iterations: u64,
}

impl Limits {
    /// The bounds of the cascade (`word/ecm.rs` and the constants above).
    const DEFAULT: Limits = Limits {
        tiny_curves: ecm::TINY_CURVES,
        rho_iterations: RHO_ITERATIONS,
    };
}

/// Rho takes a gcd every this many products, and is charged per batch of at most this many iterations.
const RHO_BATCH: u64 = 128;

/// The most passes of the cascade over its parts. The part trial division leaves has prime factors of at least
/// [`TRIAL_NEXT`] = 4099 only, so at most 10 counted with multiplicity (4099^11 > 2^128); each pass finishes a part,
/// splits one in two, or replaces a perfect power by its root, which together take at most 10 + 9 + 9 = 28 passes,
/// under this bound.
const MAX_PASSES: usize = 64;

/// Factors `n`. The factors are in ascending order with merged exponents. Every prime factor is
/// [`FactorStatus::Prime`] with its certificate, unless its proof did not finish (a refused charge, or a part of
/// p − 1 left open): it then stays [`FactorStatus::Probable`] (`Bpsw2021`). A part known composite that every step
/// fails to split, or that a refused charge leaves unsplit, is [`FactorStatus::Composite`] with its effort; a part
/// whose prime test a refused charge left unfinished is [`FactorStatus::Undecided`], and may be prime (see the module
/// documentation of the cascade). The factors always multiply back to `n`.
///
/// `n = 0` has no factorization and `n = 1` is the empty product: both give no factors.
pub fn factor_u64(n: u64, m: &mut dyn Meter) -> Factorization {
    factor(u128::from(n), m)
}

/// Factors `n`, as [`factor_u64`] does; below 2^64 the answer and the work are those of [`factor_u64`].
pub fn factor_u128(n: u128, m: &mut dyn Meter) -> Factorization {
    factor(n, m)
}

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

/// The inverse of each trial prime modulo 2^64, by Newton's iteration (see `inverse_mod_2_64` in `arith.rs`), and
/// ⌊(2^64 − 1)/p⌋.
const fn trial_divisors() -> [(u64, u64); TRIAL_USED] {
    let mut divisors = [(0u64, 0u64); TRIAL_USED];
    let mut i = 0;
    while i < TRIAL_USED {
        let p = TRIAL_PRIMES[i] as u64;
        let mut y = p;
        let mut step = 0;
        // Five steps: the correct low bits double from 3 to 96 ≥ 64.
        while step < 5 {
            y = y.wrapping_mul(2u64.wrapping_sub(p.wrapping_mul(y)));
            step += 1;
        }
        divisors[i] = (y, u64::MAX / p);
        i += 1;
    }
    divisors
}

/// The cost of `count` modular products at the width of `M`.
pub(super) fn products<M: Modular>(count: u64) -> Cost {
    if M::BITS == u64::BITS {
        mulmod64_cost(count)
    } else {
        mulmod128_cost(count)
    }
}

/// How a splitting method ended.
pub(super) enum Split {
    /// A factor of the part, possibly trivial (the cascade checks it).
    Found(u128),
    /// The method ran to its bounds without a factor.
    Failed,
    /// The meter refused a charge.
    Stopped(Stop),
}

/// A meter that passes every charge on and adds up the work accepted, for one part's effort record.
struct Counted<'a> {
    inner: &'a mut dyn Meter,
    work: u64,
}

impl Meter for Counted<'_> {
    fn charge(&mut self, cost: Cost) -> Result<(), Stop> {
        self.inner.charge(cost)?;
        self.work = self.work.saturating_add(cost.work);
        Ok(())
    }
}

/// A part of n still to be factored, with the effort spent on it so far.
struct Part {
    value: u128,
    exponent: u32,
    work: u64,
    ledger: Vec<Attempt>,
}

impl Part {
    fn new(value: u128, exponent: u32) -> Part {
        Part {
            value,
            exponent,
            work: 0,
            ledger: Vec::new(),
        }
    }
}

/// A prime factor, labelled with the test it passed until [`certify_primes`] proves it.
fn prime_factor(value: u128, exponent: u32) -> Factor {
    Factor {
        value: BigInt::from(value),
        exponent,
        status: FactorStatus::Probable(ProbableTest::Bpsw2021),
    }
}

/// A part left open, with its effort: [`FactorStatus::Composite`] if it is known composite, else
/// [`FactorStatus::Undecided`]. The ledger is sorted, as [`Factorization::new`] sorts merged ledgers.
fn open_factor(part: Part, stop: Option<Stop>, composite: bool) -> Factor {
    let mut ledger = part.ledger;
    ledger.sort();
    let effort = Effort {
        stop,
        work: part.work,
        ledger,
    };
    Factor {
        value: BigInt::from(part.value),
        exponent: part.exponent,
        status: if composite {
            FactorStatus::Composite(effort)
        } else {
            FactorStatus::Undecided(effort)
        },
    }
}

/// The whole cascade, then the certificates.
fn factor(n: u128, meter: &mut dyn Meter) -> Factorization {
    let mut factorization = split(n, meter);
    certify_primes(&mut factorization, meter);
    factorization
}

/// Factors p − 1 for a certificate of p: as [`factor_u128`], except that no prime is certified when a part stays
/// open, since the certificate cannot be finished then.
pub(super) fn factor_for_proof(n: u128, meter: &mut dyn Meter) -> Factorization {
    let mut factorization = split(n, meter);
    let open = factorization
        .factors
        .iter()
        .any(|f| matches!(f.status, FactorStatus::Composite(_) | FactorStatus::Undecided(_)));
    if !open {
        certify_primes(&mut factorization, meter);
    }
    factorization
}

/// Gives each probable prime its certificate, smallest first. A prime whose proof does not finish stays probable.
fn certify_primes(factorization: &mut Factorization, meter: &mut dyn Meter) {
    // One pass per factor.
    for factor in &mut factorization.factors {
        if !matches!(factor.status, FactorStatus::Probable(_)) {
            continue;
        }
        // Every factor of n < 2^128 fits a `u128`.
        let Some(p) = factor.value.to_u128() else {
            continue;
        };
        match pratt::certify(p, meter) {
            Ok(c) => factor.status = FactorStatus::Prime(c),
            Err(Unproved::Open(_)) => {}
            // a^(p−1) ≢ 1 (mod p): BPSW was wrong, which no input is known to make it. The part is shown composite
            // and is left unsplit.
            Err(Unproved::Fermat(_)) => {
                factor.status = FactorStatus::Composite(Effort {
                    stop: None,
                    work: 0,
                    ledger: Vec::new(),
                });
            }
        }
    }
}

/// Steps 1–7: the factors, every prime among them [`FactorStatus::Probable`].
fn split(n: u128, meter: &mut dyn Meter) -> Factorization {
    let mut out = Vec::new();
    if n < 2 {
        return Factorization::new(out);
    }
    let twos = n.trailing_zeros();
    if twos > 0 {
        out.push(prime_factor(2, twos));
    }
    let mut rest = n >> twos;
    if rest > 1 {
        let mut counted = Counted { inner: meter, work: 0 };
        let (end, tried) = trial_division(&mut rest, &mut out, &mut counted);
        let mut part = Part::new(rest, 1);
        part.work = counted.work;
        let attempt = Attempt {
            method: Method::TrialDivision,
            params: [1 << TRIAL_BITS, tried, 0],
            runs: 1,
        };
        match end {
            Trial::Prime if rest > 1 => out.push(prime_factor(rest, 1)),
            Trial::Prime => {}
            // What is left was never tested: it may be prime.
            Trial::Stopped(stop) => {
                part.ledger.push(attempt);
                out.push(open_factor(part, Some(stop), false));
            }
            Trial::Exhausted => {
                part.ledger.push(attempt);
                cascade(part, &mut out, meter);
            }
        }
    }
    Factorization::new(out)
}

/// How trial division ended.
enum Trial {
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
fn divide(m: u128, p: u16, inverse: u64) -> Option<u128> {
    if let Ok(small) = u64::try_from(m) {
        let q = small.wrapping_mul(inverse);
        q.checked_mul(u64::from(p)).map(|_| u128::from(q))
    } else {
        let (p, y) = (u128::from(p), u128::from(inverse));
        let q = m.wrapping_mul(y.wrapping_mul(2u128.wrapping_sub(p.wrapping_mul(y))));
        q.checked_mul(p).map(|_| q)
    }
}

/// The index of the first trial prime from `from` up to `end` that divides `m`, if any. Below 2^64 a group of
/// [`TRIAL_GROUP`] primes is tested with one branch (m·p⁻¹ mod 2^64 ≤ ⌊(2^64 − 1)/p⌋, as in [`divide`]): the
/// products are independent, and a dividing prime is rare.
fn first_divisor(m: u128, from: usize, end: usize) -> Option<usize> {
    let divisors = TRIAL_DIVISORS.get(from..end)?;
    let Ok(small) = u64::try_from(m) else {
        let hit = TRIAL_PRIMES[from..end]
            .iter()
            .zip(divisors)
            .position(|(&p, &(inverse, _))| divide(m, p, inverse).is_some());
        return hit.map(|i| from + i);
    };
    // One pass per group.
    for (g, group) in divisors.chunks(TRIAL_GROUP).enumerate() {
        let hit = group
            .iter()
            .fold(false, |hit, &(inverse, max)| hit | (small.wrapping_mul(inverse) <= max));
        if hit {
            let i = group
                .iter()
                .position(|&(inverse, max)| small.wrapping_mul(inverse) <= max)?;
            return Some(from + g * TRIAL_GROUP + i);
        }
    }
    None
}

/// Divides the odd `m > 1` by the odd primes below 2^[`TRIAL_BITS`], pushing each prime found; returns how it ended
/// and how many primes were tried.
fn trial_division(m: &mut u128, out: &mut Vec<Factor>, meter: &mut dyn Meter) -> (Trial, u64) {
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
            let (p, inverse) = (TRIAL_PRIMES[i], TRIAL_DIVISORS[i].0);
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

/// What became of a part after one pass.
enum Next {
    /// The part is finished: a prime, or left open.
    Finished(Factor),
    /// The part is a·b, both above 1.
    Split(u128, u128),
    /// The part is root^k.
    Power(u128, u32),
}

/// Steps 2–7 on the part trial division left, and on every part split from it.
fn cascade(first: Part, out: &mut Vec<Factor>, meter: &mut dyn Meter) {
    let mut tiny_plan = None;
    let mut parts = vec![first];
    for _ in 0..MAX_PASSES {
        let Some(part) = parts.pop() else { return };
        let exponent = part.exponent;
        match pass(part, &mut tiny_plan, meter) {
            Next::Finished(factor) => out.push(factor),
            Next::Split(a, b) => {
                parts.push(Part::new(a, exponent));
                parts.push(Part::new(b, exponent));
            }
            // root^k divides n < 2^128 with root ≥ 3, so exponent·k < 128.
            Next::Power(root, k) => parts.push(Part::new(root, exponent * k)),
        }
    }
    // Not reached (see `MAX_PASSES`); anything left stays open, undecided, rather than lost.
    for part in parts {
        out.push(open_factor(part, None, false));
    }
}

/// How the splitting steps ended for one part.
enum Outcome {
    /// BPSW passed.
    Prime,
    /// A proper factor.
    Found(u128),
    /// Left open: stopped by a refusal (`Some`) or with every method exhausted (`None`); `composite` when BPSW had
    /// shown the part composite.
    Open { stop: Option<Stop>, composite: bool },
}

/// One pass over a part: its perfect power, its BPSW test, or its splitting steps.
fn pass(mut part: Part, tiny_plan: &mut Option<ecm::OwnedPlan>, meter: &mut dyn Meter) -> Next {
    let v = part.value;
    // Every prime factor of a part is at least `TRIAL_NEXT`: below its square the part is prime (trial division
    // proves it, as for the part trial division leaves), and a perfect power's root is above 2^TRIAL_BITS.
    if v < u128::from(TRIAL_NEXT) * u128::from(TRIAL_NEXT) {
        return Next::Finished(prime_factor(v, part.exponent));
    }
    if let Some((root, k)) = perfect_power_above(v, TRIAL_BITS) {
        return Next::Power(root, k);
    }
    let mut counted = Counted { inner: meter, work: 0 };
    let outcome = attempt(v, &mut part.ledger, tiny_plan, &Limits::DEFAULT, &mut counted);
    part.work = part.work.saturating_add(counted.work);
    match outcome {
        Outcome::Prime => Next::Finished(prime_factor(v, part.exponent)),
        Outcome::Found(d) => Next::Split(d, v / d),
        Outcome::Open { stop, composite } => Next::Finished(open_factor(part, stop, composite)),
    }
}

/// BPSW, then the splitting methods in order, on the odd part `v`: no prime factor below 2^[`TRIAL_BITS`], not a
/// perfect power.
fn attempt(
    v: u128,
    ledger: &mut Vec<Attempt>,
    tiny_plan: &mut Option<ecm::OwnedPlan>,
    limits: &Limits,
    meter: &mut dyn Meter,
) -> Outcome {
    let composite = match is_prime_u128(v, meter) {
        Primality::Probable(_) | Primality::Prime(_) => return Outcome::Prime,
        // The test never finished: the part may be prime.
        Primality::Undecided(Effort { stop: Some(stop), .. }) => {
            return Outcome::Open {
                stop: Some(stop),
                composite: false,
            };
        }
        // A factor witness may itself be composite; it goes back through the cascade like any other part.
        Primality::Composite(Witness::Factor(f)) => {
            if let Some(d) = f.to_u128().filter(|&d| proper_divisor(d, v)) {
                return Outcome::Found(d);
            }
            true
        }
        Primality::Composite(_) => true,
        // Selfridge's search ran out for a part from ψ13 up (below it the prime test decides): not shown composite,
        // so the part stays undecided unless a method splits it.
        Primality::Undecided(Effort { stop: None, .. }) => false,
    };
    // Each method's result: a proper factor ends the pass, a refused charge ends the branch.
    macro_rules! step {
        ($split:expr) => {
            match $split {
                Split::Found(d) if proper_divisor(d, v) => return Outcome::Found(d),
                Split::Stopped(stop) => {
                    return Outcome::Open {
                        stop: Some(stop),
                        composite,
                    };
                }
                Split::Found(_) | Split::Failed => {}
            }
        };
    }
    // Rho first on a small part, where its few iterations beat a curve (see `RHO_FIRST_BITS`).
    let rho_first = v >> RHO_FIRST_BITS == 0;
    if rho_first {
        for c in RHO_CS {
            step!(rho_at_width(v, c, limits, meter, ledger));
        }
    }
    // Tiny ECM goes on from the σ after micro-ECM's last curve on this part.
    let mut sigma = ecm::FIRST_SIGMA;
    if let Ok(small) = u64::try_from(v) {
        let before = ledger.len();
        step!(micro_ecm(small, meter, ledger));
        sigma += ledger[before..].iter().map(|a| a.runs).sum::<u64>();
    }
    if v >> HART_SQUFOF_BITS == 0 {
        step!(squfof(v as u64, meter, ledger));
        step!(hart(v as u64, meter, ledger));
    }
    step!(tiny_ecm(v, tiny_plan, sigma, limits, meter, ledger));
    if !rho_first {
        for c in RHO_CS {
            step!(rho_at_width(v, c, limits, meter, ledger));
        }
    }
    Outcome::Open { stop: None, composite }
}

/// Whether 1 < d < v and d divides v.
fn proper_divisor(d: u128, v: u128) -> bool {
    d > 1 && d < v && v.is_multiple_of(d)
}

/// Squares modulo `m` ≤ 128, as a bit mask: bit r is set when r ≡ x² (mod m) for some x.
const fn square_mask(m: u32) -> u128 {
    let mut mask = 0u128;
    let mut x = 0;
    while x < m {
        mask |= 1 << (x * x % m);
        x += 1;
    }
    mask
}

/// The squares modulo 64, 63, 65 and 11: together they let through about 1 in 120 non-squares.
const SQUARES_64: u128 = square_mask(64);
const SQUARES_63: u128 = square_mask(63);
const SQUARES_65: u128 = square_mask(65);
const SQUARES_11: u128 = square_mask(11);

/// √m if `m` is a perfect square.
fn square_root(m: u64) -> Option<u64> {
    let passes = |squares: u128, modulus: u64| (squares >> (m % modulus)) & 1 == 1;
    if !(passes(SQUARES_64, 64) && passes(SQUARES_63, 63) && passes(SQUARES_65, 65) && passes(SQUARES_11, 11)) {
        return None;
    }
    let root = isqrt64(m);
    (root * root == m).then_some(root)
}

/// ⌊√x⌋ for x < 2^126, with one division above 2^64.
fn isqrt_wide(x: u128) -> u128 {
    if let Ok(small) = u64::try_from(x) {
        return u128::from(isqrt64(small));
    }
    // With k = ⌈(bits − 64)/2⌉, y = ⌊x/2^2k⌋ lies in [2^62, 2^64), so a = ⌊√y⌋ ≥ 2^31 and r₀ = a·2^k ≤ √x with
    // √x − r₀ < 2^k·(1 + 2^−31). One Newton step r₁ = ⌊(r₀ + ⌊x/r₀⌋)/2⌋ is at least ⌊√x⌋ and above √x by less than
    // (√x − r₀)²/(2·r₀) < 2^(k−32) ≤ 1/2 for k ≤ 31: so r₁ is ⌊√x⌋ or one more.
    let bits = u128::BITS - x.leading_zeros();
    let k = (bits - 63) / 2;
    let r0 = u128::from(isqrt64((x >> (2 * k)) as u64)) << k;
    let r1 = (r0 + x / r0) / 2;
    if r1 * r1 > x { r1 - 1 } else { r1 }
}

/// Hart's one-line method on 480·n, for odd composite n < 2^62: s = ⌈√(480·n·i)⌉ for i = 1, 2, …; when
/// s² − 480·n·i = t² is a square, gcd(n, s − t) may be a factor.
fn hart(n: u64, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
    let multiple = u128::from(n) * u128::from(HART_MULTIPLIER);
    let mut steps = 0u64;
    let mut outcome = Split::Failed;
    'run: for _ in 0..HART_STEPS / BATCH {
        if let Err(stop) = meter.charge(mulmod64_cost(BATCH * HART_STEP_UNITS)) {
            outcome = Split::Stopped(stop);
            break;
        }
        for _ in 0..BATCH {
            steps += 1;
            // 480·n·i < 2^9·2^62·2^16 = 2^87, s < 2^44 and s² − 480·n·i < 2s + 1.
            let x = multiple * u128::from(steps);
            let root = isqrt_wide(x);
            let s = if root * root == x { root } else { root + 1 };
            if let Some(t) = square_root((s * s - x) as u64) {
                let g = gcd64(n, (s - u128::from(t)) as u64);
                if g > 1 && g < n {
                    outcome = Split::Found(u128::from(g));
                    break 'run;
                }
            }
        }
    }
    if steps > 0 {
        ledger.push(Attempt {
            method: Method::Hart,
            params: [HART_MULTIPLIER, steps, 0],
            runs: 1,
        });
    }
    outcome
}

/// Where one SQUFOF multiplier stands.
#[derive(Clone, Copy)]
enum Phase {
    /// Walking the principal cycle, looking for a square Q at an even index.
    Forward,
    /// Walking back from the square's root to the symmetry point.
    Reverse { p: u64, q: u64, q_prev: u64 },
    /// The cycle ended, or the step bound was reached.
    Done,
}

/// One SQUFOF multiplier k: the continued fraction of √(k·n), as in Gower and Wagstaff's algorithm.
///
/// A multiplier is used only when k·n fits a `u64`. Then P < √(k·n) < 2^32 and Q < 2√(k·n) < 2^33, so every quotient,
/// product b·Q and difference fits; the update Q' = Q₋₁ + b·(P₋₁ − P) is computed with wrapping arithmetic, since
/// its true value is small even when b·(P₋₁ − P) is not.
#[derive(Clone, Copy)]
struct Racer {
    kn: u64,
    /// ⌊√(k·n)⌋.
    p0: u64,
    /// The forward walk: P, Q, the previous Q and the index i, kept while a reverse walk runs.
    p: u64,
    q: u64,
    q_prev: u64,
    i: u64,
    phase: Phase,
    steps: u64,
}

impl Racer {
    /// The racer for multiplier `k`, or `None` when k·n does not fit a `u64` or is a square.
    fn new(n: u64, k: u64) -> Option<Racer> {
        let kn = k.checked_mul(n)?;
        let p0 = isqrt64(kn);
        let q = kn - p0 * p0;
        (q != 0).then_some(Racer {
            kn,
            p0,
            p: p0,
            q,
            q_prev: 1,
            i: 1,
            phase: Phase::Forward,
            steps: 0,
        })
    }

    fn done(&self) -> bool {
        matches!(self.phase, Phase::Done) || self.steps >= SQUFOF_STEPS
    }

    /// Runs up to `budget` steps; a factor of n (possibly trivial) when a reverse walk ends.
    fn run(&mut self, n: u64, budget: u64) -> Option<u64> {
        for _ in 0..budget {
            if self.done() {
                return None;
            }
            self.steps += 1;
            match self.phase {
                Phase::Done => return None,
                Phase::Forward => self.forward(),
                Phase::Reverse { p, q, q_prev } => {
                    let factor = self.reverse(n, p, q, q_prev);
                    if factor.is_some() {
                        return factor;
                    }
                }
            }
        }
        None
    }

    /// One forward step; a square Q at an even index starts the reverse walk.
    fn forward(&mut self) {
        let Some(b) = self.p0.checked_add(self.p).and_then(|top| top.checked_div(self.q)) else {
            self.phase = Phase::Done;
            return;
        };
        let p = (b * self.q).wrapping_sub(self.p);
        let q = self.q_prev.wrapping_add(b.wrapping_mul(self.p.wrapping_sub(p)));
        (self.p, self.q_prev, self.q) = (p, self.q, q);
        self.i += 1;
        if self.i % 2 == 1 {
            return;
        }
        match square_root(q) {
            None => {}
            // Q = 1 at an even index closes the cycle: every square in it has been tried.
            Some(0 | 1) => self.phase = Phase::Done,
            Some(r) => {
                // P ≤ ⌊√(k·n)⌋ throughout; checked all the same, as are the sums and divisions here, so that no
                // input can make a step panic.
                let Some(top) = self.p0.checked_sub(p) else {
                    self.phase = Phase::Done;
                    return;
                };
                // The new P is at most ⌊√(k·n)⌋ again, so k·n − P² does not underflow.
                let p = top / r * r + p;
                self.phase = Phase::Reverse {
                    p,
                    q: (self.kn - p * p) / r,
                    q_prev: r,
                };
            }
        }
    }

    /// One reverse step; at the symmetry point P' = P, gcd(n, Q) is the candidate factor and the forward walk
    /// resumes.
    fn reverse(&mut self, n: u64, p: u64, q: u64, q_prev: u64) -> Option<u64> {
        let Some(b) = self.p0.checked_add(p).and_then(|top| top.checked_div(q)) else {
            self.phase = Phase::Done;
            return None;
        };
        let next_p = (b * q).wrapping_sub(p);
        if next_p == p {
            self.phase = Phase::Forward;
            return Some(gcd64(n, q));
        }
        let next_q = q_prev.wrapping_add(b.wrapping_mul(p.wrapping_sub(next_p)));
        self.phase = Phase::Reverse {
            p: next_p,
            q: next_q,
            q_prev: q,
        };
        None
    }
}

/// SQUFOF on odd composite n < 2^62, racing the multipliers round-robin in batches of 1,024 steps.
fn squfof(n: u64, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
    let mut racers = SQUFOF_MULTIPLIERS.map(|k| Racer::new(n, k));
    let raced = racers.iter().flatten().count() as u64;
    let mut steps = 0;
    let mut outcome = Split::Failed;
    // Each round gives every live racer one batch, and a racer stops after 2^16 steps: at most 64 rounds.
    'race: for _ in 0..SQUFOF_STEPS / BATCH {
        let mut live = false;
        for racer in racers.iter_mut().flatten() {
            if racer.done() {
                continue;
            }
            live = true;
            if let Err(stop) = meter.charge(mulmod64_cost(BATCH * SQUFOF_STEP_UNITS)) {
                outcome = Split::Stopped(stop);
                break 'race;
            }
            let before = racer.steps;
            let found = racer.run(n, BATCH);
            steps += racer.steps - before;
            if let Some(g) = found.filter(|&g| g > 1 && g < n) {
                outcome = Split::Found(u128::from(g));
                break 'race;
            }
        }
        if !live {
            break;
        }
    }
    if steps > 0 {
        ledger.push(Attempt {
            method: Method::Squfof,
            params: [raced, steps, 0],
            runs: 1,
        });
    }
    outcome
}

/// The micro-ECM band of `n`: the first whose bit length covers it, else the last.
fn micro_band(n: u64) -> &'static ecm::MicroPlan {
    let bits = u64::BITS - n.leading_zeros();
    let band = ecm::MICRO_PLANS.iter().find(|band| bits <= band.bits);
    // `MICRO_PLANS` holds one plan per band, so the last band always answers.
    band.or(ecm::MICRO_PLANS.last()).unwrap_or(&ecm::MICRO_PLANS[0])
}

/// Micro-ECM on odd composite n < 2^64, with its bit band's plan and curve cap (built with the crate: nothing to
/// charge before the curves).
fn micro_ecm(n: u64, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
    let micro = micro_band(n);
    match Mont64::new(n) {
        Some(ar) => ecm::run_micro(&ar, micro, meter, ledger),
        None => Split::Failed,
    }
}

/// Tiny ECM on odd composite n from the curve `sigma`, at 64 bits below 2^64; its plan is built once per
/// factorization.
fn tiny_ecm(
    n: u128,
    tiny_plan: &mut Option<ecm::OwnedPlan>,
    sigma: u64,
    limits: &Limits,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Split {
    let (b1, b2) = (ecm::TINY_B1, ecm::TINY_B2_PER_B1 * ecm::TINY_B1);
    if tiny_plan.is_none() {
        if let Err(stop) = meter.charge(ecm::plan_cost(b1, b2)) {
            return Split::Stopped(stop);
        }
        *tiny_plan = Some(ecm::OwnedPlan::new(b1, b2));
    }
    let Some(owned) = tiny_plan.as_ref() else {
        return Split::Failed;
    };
    let (plan, curves) = (owned.plan(), limits.tiny_curves);
    match u64::try_from(n) {
        Ok(small) => Mont64::new(small).map_or(Split::Failed, |ar| {
            ecm::run::<_, { ecm::TINY_LANES }>(&ar, &plan, curves, sigma, meter, ledger)
        }),
        Err(_) => Mont128::new(n).map_or(Split::Failed, |ar| {
            ecm::run::<_, { ecm::TINY_LANES }>(&ar, &plan, curves, sigma, meter, ledger)
        }),
    }
}

/// One splitting step alone, for the measurement hooks (`word/bench.rs`).
#[cfg(feature = "bench")]
pub(super) fn probe(
    probe: super::bench::Probe,
    n: u128,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Option<u128> {
    use super::bench::Probe;
    let narrow = u64::try_from(n).ok();
    let split = match (probe, narrow) {
        (Probe::Hart, Some(v)) if v >> HART_SQUFOF_BITS == 0 => hart(v, meter, ledger),
        (Probe::Squfof, Some(v)) if v >> HART_SQUFOF_BITS == 0 => squfof(v, meter, ledger),
        (Probe::MicroEcm, Some(v)) => micro_ecm(v, meter, ledger),
        (Probe::TinyEcm, _) => tiny_ecm(n, &mut None, ecm::FIRST_SIGMA, &Limits::DEFAULT, meter, ledger),
        (Probe::Rho, _) => rho_at_width(n, 1, &Limits::DEFAULT, meter, ledger),
        _ => Split::Failed,
    };
    match split {
        Split::Found(d) => Some(d),
        Split::Failed | Split::Stopped(_) => None,
    }
}

/// Rho on odd composite n, at 64 bits below 2^64.
fn rho_at_width(n: u128, c: u64, limits: &Limits, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
    match u64::try_from(n) {
        Ok(small) => Mont64::new(small).map_or(Split::Failed, |ar| rho(&ar, c, limits, meter, ledger)),
        Err(_) => Mont128::new(n).map_or(Split::Failed, |ar| rho(&ar, c, limits, meter, ledger)),
    }
}

/// Pollard's rho with Brent's cycle search: y runs ahead r steps, then the differences x − y over the next r steps
/// are multiplied together with a gcd every 128; r doubles each round. A gcd of n backtracks one step at a time
/// over the last batch.
fn rho<M: Modular>(ar: &M, c: u64, limits: &Limits, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
    let n = ar.modulus();
    let one = M::W::from(1);
    // The residues of c and of x₀ by additions, so that every product rho runs is one it is charged for.
    let small = |k: u64| (0..k).fold(M::W::from(0), |acc, _| ar.add(acc, ar.one()));
    let c_m = small(c);
    let f = |y: M::W| ar.add(ar.sqr(y), c_m);
    let gcd_units = ecm::gcd_products(M::BITS);
    let mut y = small(RHO_START);
    let (mut x, mut ys, mut q, mut g) = (y, y, ar.one(), one);
    let mut last = 0;
    let mut iterations = 0;
    // The main loop leaves one batch of the bound for backtracking.
    let bound = limits.rho_iterations.saturating_sub(RHO_BATCH);
    let mut r = 1;
    let mut outcome = Split::Failed;
    // At most 2^20 rounds: each runs at least one iteration, or ends the loop.
    'search: for _ in 0..limits.rho_iterations {
        x = y;
        let mut ahead = r;
        // At most 2^13 passes per round: r < 2^20 and each pass runs up to 128 iterations, or ends the search.
        while ahead > 0 {
            let len = ahead.min(RHO_BATCH).min(bound - iterations);
            if len == 0 {
                break 'search;
            }
            if let Err(stop) = meter.charge(products::<M>(len)) {
                outcome = Split::Stopped(stop);
                break 'search;
            }
            for _ in 0..len {
                y = f(y);
            }
            ahead -= len;
            iterations += len;
        }
        let mut k = 0;
        // As above, at most 2^13 passes.
        while k < r {
            let len = (r - k).min(RHO_BATCH).min(bound - iterations);
            if len == 0 {
                break 'search;
            }
            if let Err(stop) = meter.charge(products::<M>(2 * len + gcd_units)) {
                outcome = Split::Stopped(stop);
                break 'search;
            }
            ys = y;
            for _ in 0..len {
                y = f(y);
                q = ar.mul(q, ar.sub(x, y));
            }
            iterations += len;
            k += len;
            last = len;
            g = ar.gcd(q);
            if g != one {
                break 'search;
            }
        }
        r *= 2;
    }
    if g == n && last > 0 {
        // The batch's product reached 0 mod n; walk it again one step at a time (one batch, within the bound).
        match meter.charge(products::<M>(last * (1 + gcd_units))) {
            Err(stop) => outcome = Split::Stopped(stop),
            Ok(()) => {
                for _ in 0..last {
                    ys = f(ys);
                    iterations += 1;
                    g = ar.gcd(ar.sub(x, ys));
                    if g != one {
                        break;
                    }
                }
            }
        }
    }
    if g != one && g != n {
        outcome = Split::Found(g.into());
    }
    if iterations > 0 {
        ledger.push(Attempt {
            method: Method::Rho,
            params: [c, RHO_START, iterations],
            runs: 1,
        });
    }
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::meter::{Budget, Counting, Unmetered};
    use crate::rng::Stream;
    use crate::word::arith::isqrt128;
    use crate::word::arith::tally::Tallied;
    use crate::word::prime::{bpsw64, bpsw128};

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
        assert_eq!(
            TRIAL_PRIMES[TRIAL_USED - 1] < 1 << TRIAL_BITS,
            TRIAL_NEXT > 1 << TRIAL_BITS
        );
        assert!(
            naive
                .iter()
                .all(|&p| (u64::from(p) < 1 << TRIAL_BITS) || u64::from(p) >= TRIAL_NEXT)
        );
        for (&p, &(inverse, max)) in TRIAL_PRIMES.iter().zip(&TRIAL_DIVISORS) {
            assert_eq!(u64::from(p).wrapping_mul(inverse), 1, "{p}");
            assert_eq!(max, u64::MAX / u64::from(p), "{p}");
        }
    }

    #[test]
    fn division_by_inverses_matches_the_remainder() {
        let mut s = Stream::new(&[8], 1, 0);
        for i in 0..20_000 {
            let index = s.below(TRIAL_USED as u64) as usize;
            let (p, inverse) = (TRIAL_PRIMES[index], TRIAL_DIVISORS[index].0);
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
        let three = TRIAL_DIVISORS[0].0;
        assert_eq!(divide(0, 3, three), Some(0));
        assert_eq!(divide(u128::MAX, 3, three), Some(u128::MAX / 3));
        assert_eq!(divide(u64::MAX.into(), 3, three), Some((u64::MAX / 3).into()));
    }

    #[test]
    fn the_first_dividing_trial_prime_is_found_at_either_width() {
        let naive =
            |m: u128, from: usize, end: usize| (from..end).find(|&i| m.is_multiple_of(u128::from(TRIAL_PRIMES[i])));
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
        for (mask, modulus) in [(SQUARES_64, 64), (SQUARES_63, 63), (SQUARES_65, 65), (SQUARES_11, 11)] {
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
        ledger.sort();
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
        expected.sort();
        assert_eq!(ledger, expected);
        // The work is charged for what ran: one curve and rho's batches at 128 bits.
        assert!(counted.work > 0);
        // The same part under the cascade's own bounds splits, so the ledger above is the bounds' doing.
        let mut split_ledger = Vec::new();
        let outcome = attempt(n, &mut split_ledger, &mut None, &Limits::DEFAULT, &mut Unmetered);
        assert!(matches!(outcome, Outcome::Found(_)), "{n}");
    }

    #[test]
    #[ignore = "tiny ECM's whole cap at 128 bits: run by the optimized CI steps for primes, frozen data (--release --include-ignored)"]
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
}
