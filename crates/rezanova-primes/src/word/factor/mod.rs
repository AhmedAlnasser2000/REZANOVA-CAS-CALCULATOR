// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The factoring cascade to 128 bits (PRIMES1 §3, `word/factor/`): this file holds the cascade, and `trial.rs`,
//! `squfof.rs`, `hart.rs` and `rho.rs` its steps (ECM is `word/ecm.rs`).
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
//! 1,024 steps ([`hart::HART_STEP_UNITS`], [`squfof::SQUFOF_STEP_UNITS`] per step); rho per batch of at most 128 iterations (one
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
//! the part left after it), and the methods tried after it. A part split off from another starts a fresh record, and
//! so does the root of a perfect power.
//! The parameters of each attempt:
//! - `TrialDivision`: [2^12 (2^[`TRIAL_BITS`], the bound below which odd primes are tried), odd primes tried, 0];
//! - `Hart`: [480, steps, 0];
//! - `Squfof`: [multipliers raced, steps over all of them, 0];
//! - `Ecm`: [B1, B2, first σ], with `runs` the curves run;
//! - `Rho`: [c, x₀ = 2, iterations].
//!
//! `runs` is 1 unless stated.

mod hart;
mod rho;
mod squfof;
mod trial;

use alloc::vec;
use alloc::vec::Vec;
use rezanova_bigint::BigInt;

use super::arith::{Mont64, Mont128, perfect_power_above};
use super::ecm;
use super::pratt::{self, Unproved};
use super::prime::is_prime_u128;
use super::split::Split;
use crate::factored::{Factor, FactorStatus, Factorization};
use crate::meter::{Counted, Meter, Stop};
use crate::outcome::{Attempt, Effort, Method, Primality, ProbableTest, Witness};
use hart::hart;
use rho::{RHO_CS, RHO_ITERATIONS, rho_at_width};
use squfof::squfof;
use trial::{TRIAL_BITS, TRIAL_NEXT, Trial, trial_division};

/// Hart's method and SQUFOF run on parts below 2^`HART_SQUFOF_BITS`, where k·n still fits a `u64` for the smaller
/// multipliers. They run after the curves, which Task 11 measured as much the faster method at every band: at 60 bits
/// the median balanced semiprime took 33 µs of micro-ECM, 503 µs of SQUFOF and 3.8 ms of Hart's method, and Hart's
/// 2^16 steps split only 47 % of them (14 % of the unbalanced ones), which was the 3.4 ms tail of `factor_u64` on
/// random input before this task.
const HART_SQUFOF_BITS: u32 = 62;

/// Hart's method and SQUFOF are charged per batch of this many steps.
const BATCH: u64 = 1 << 10;

/// Rho runs before the curves on a part below 2^`RHO_FIRST_BITS`, where its few iterations beat a curve: Task 11
/// measured, per method alone on 100 semiprimes a band (native, release), medians of 0.42 µs for rho against 1.4 µs
/// for a curve at 24 bits, 0.68 against 1.4 at 28 bits and 0.75 against 1.5 at 32 bits for the unbalanced shape, with
/// the balanced shape even at 32 bits (3.7 µs against 2.8); from 36 bits the curves win (6.2 against 2.8).
const RHO_FIRST_BITS: u32 = 32;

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
///
/// A [`FactorStatus::Prime`]`(c)` counts as proved only once [`check(&c)`](fn@crate::check) is true and `c.prime()` is
/// that factor's value. This function does not call `check`, so checking belongs to the caller, at the trust boundary.
pub fn factor_u64(n: u64, m: &mut dyn Meter) -> Factorization {
    factor(u128::from(n), m)
}

/// Factors `n`, as [`factor_u64`] does; below 2^64 the answer and the work are those of [`factor_u64`].
///
/// A [`FactorStatus::Prime`]`(c)` counts as proved only once [`check(&c)`](fn@crate::check) is true and `c.prime()` is
/// that factor's value. This function does not call `check`, so checking belongs to the caller, at the trust boundary.
pub fn factor_u128(n: u128, m: &mut dyn Meter) -> Factorization {
    factor(n, m)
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
            // and is left unsplit. No method ran on it, so its record is empty, with no stop, and the witness `a` is
            // not kept.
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
        let mut counted = Counted::new(meter);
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
    let mut counted = Counted::new(meter);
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

#[cfg(test)]
mod tests;
