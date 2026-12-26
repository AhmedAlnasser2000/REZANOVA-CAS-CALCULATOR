// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The execution context: the only ways a computation stops early are the typed resource stops (port of
//! `core/execution.ts`). There is deliberately no degree, depth, size, branch or count limit: cost is charged in
//! work and allocation units, and integer operations are charged from the size-based cost model before they run.
//! Cancellation is by terminating the worker (W0C), so the context has no cancellation hook.

use std::collections::BTreeMap;

use crate::core::algebra::factor::{Factoring, Factorization};
use crate::core::algebra::rational::Rational;
use rezanova_bigint::BigInt;
use rezanova_bigint::cost::Cost;

/// A resource stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The work budget ran out.
    Work,
    /// The allocation budget ran out.
    Allocation,
}

/// Why a computation failed (mirrors TypeScript's `EquationErrorCode`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Code {
    /// Malformed input.
    InvalidInput,
    /// A value from the wrong domain.
    DomainMismatch,
    /// Division by zero.
    DivisionByZero,
    /// An exact division that does not divide.
    NonexactDivision,
    /// A resource stop.
    Resource(Stop),
    /// A self-check failed: the answer or a certificate contradicts the problem (never expected; it means a bug).
    VerificationFailed,
    /// The checker has no method for this answer (EQUATION-CHECK1): neither proven, nor tested, nor refuted.
    NotChecked,
}

/// The error of a stop.
pub(crate) fn stopped(stop: Stop) -> EqError {
    EqError {
        code: Code::Resource(stop),
        reason: match stop {
            Stop::Work => "stopped: work",
            Stop::Allocation => "stopped: allocation",
        },
    }
}

/// A typed failure with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EqError {
    /// The failure kind.
    pub code: Code,
    /// What failed.
    pub reason: &'static str,
}

/// Results of the core.
pub type Res<T> = Result<T, EqError>;

/// A mathematical or input failure unless `condition` holds.
#[inline]
pub fn demand(condition: bool, code: Code, reason: &'static str) -> Res<()> {
    if condition {
        Ok(())
    } else {
        Err(EqError { code, reason })
    }
}

/// How isolating intervals are narrowed (W0A-6 SIGNREFINE1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Refinement {
    /// Quadratic interval refinement (the default).
    #[default]
    Quadratic,
    /// Bisection, one bit per step: TypeScript's method, kept as the reference and the measurement baseline.
    Bisection,
}

/// The narrowest refinement reached for a real algebraic number, and QIR's grid exponent to resume from.
#[derive(Clone, Debug)]
pub(crate) struct Refined {
    /// The refined number object's own identity (TypeScript caches the object it returned).
    pub(crate) id: u64,
    pub(crate) lo: Rational,
    pub(crate) hi: Rational,
    pub(crate) log_n: u32,
}

/// Work and allocation budgets with their running usage.
#[derive(Debug)]
pub struct Ctx {
    work_budget: u64,
    allocation_budget: u64,
    work: u64,
    allocation: u64,
    /// The stop raised, kept: every later charge raises it again, as TypeScript's context does (`#stopped`).
    stopped: Option<Stop>,
    /// The narrowest refinement reached for each real algebraic number (by its identity), as TypeScript keeps
    /// per context.
    pub(crate) refined: BTreeMap<u64, Refined>,
    refinement: Refinement,
    refinement_steps: u64,
    next_root_id: u64,
    /// π enclosures by precision step (TypeScript's per-context `PI_CACHE`).
    pub(crate) pi_cache: BTreeMap<u64, (Rational, Rational)>,
    /// W2a: how factoring over ℤ recombines (`core::algebra::factor`).
    factoring: Factoring,
    /// W2a: the factorizations over ℚ made in this context, by the polynomial's coefficients (user decision
    /// 2026-12-11). A repeated factorization is read back instead of made again.
    pub(crate) factor_cache: BTreeMap<Vec<(BigInt, BigInt)>, Factorization>,
    /// W2d: the decomposition's settings.
    cad: crate::core::cad::CadSettings,
    /// EQUATION-CHECK1: expressions in the letters as signed products of irreducible factors, by expression. The
    /// prover reads the same conditions many times over; each is factored once.
    pub(crate) signed: BTreeMap<u32, Option<std::rc::Rc<crate::core::parameters::signs::Signed>>>,
    /// EQUATION-CHECK1: the exact values at which a checker found the answer and the problem to disagree.
    refutation: Option<String>,
}

impl Ctx {
    /// A context with the given budgets.
    pub fn new(work: u64, allocation: u64) -> Ctx {
        Ctx {
            work_budget: work,
            allocation_budget: allocation,
            work: 0,
            allocation: 0,
            stopped: None,
            refined: BTreeMap::new(),
            refinement: Refinement::default(),
            refinement_steps: 0,
            next_root_id: 0,
            pi_cache: BTreeMap::new(),
            factoring: Factoring::default(),
            factor_cache: BTreeMap::new(),
            cad: crate::core::cad::CadSettings::default(),
            signed: BTreeMap::new(),
            refutation: None,
        }
    }

    /// W2d Gate 0 (measurements only): the last root identity handed out.
    #[cfg(feature = "profile")]
    pub fn root_ids(&self) -> u64 {
        self.next_root_id
    }

    /// W2d Gate 0 (measurements only): new root identities start above `id`, so values made on another context keep
    /// identities of their own here.
    #[cfg(feature = "profile")]
    pub fn skip_root_ids_to(&mut self, id: u64) {
        self.next_root_id = self.next_root_id.max(id);
    }

    /// A context whose budgets are never reached (benchmarks and tests); it still meters every operation.
    pub fn unbounded() -> Ctx {
        Ctx::new(u64::MAX, u64::MAX)
    }

    /// Work and allocation used so far.
    pub fn usage(&self) -> (u64, u64) {
        (self.work, self.allocation)
    }

    /// The stop raised so far, if any.
    pub fn stopped(&self) -> Option<Stop> {
        self.stopped
    }

    /// Raises `stop` and keeps it.
    #[cold]
    fn stop<T>(&mut self, stop: Stop) -> Res<T> {
        self.stopped = Some(stop);
        Err(stopped(stop))
    }

    /// Charges `units` of work. A context that has stopped stays stopped: every later charge raises the same stop
    /// (TypeScript's `checkCancelled`), so nothing after a stop runs on the budget left over.
    #[inline]
    #[cfg_attr(feature = "profile", track_caller)]
    pub fn tick(&mut self, units: u64) -> Res<()> {
        if let Some(stop) = self.stopped {
            return Err(stopped(stop));
        }
        if units > self.work_budget - self.work {
            return self.stop(Stop::Work);
        }
        // W2e (decision 81): a measurement's wall-clock ceiling (feature `profile` only, never in the product).
        #[cfg(feature = "profile")]
        if crate::core::profile::past_deadline(units) {
            return self.stop(Stop::Work);
        }
        self.work += units;
        #[cfg(feature = "profile")]
        crate::core::profile::charge(std::panic::Location::caller().file(), units);
        Ok(())
    }

    /// Charges `units` of allocation (and one unit of work).
    #[inline]
    #[cfg_attr(feature = "profile", track_caller)]
    pub fn allocate(&mut self, units: u64) -> Res<()> {
        self.tick(1)?;
        if units > self.allocation_budget - self.allocation {
            return self.stop(Stop::Allocation);
        }
        self.allocation += units;
        Ok(())
    }

    /// Charges an integer operation from the cost model, before it runs.
    #[inline]
    #[cfg_attr(feature = "profile", track_caller)]
    pub fn charge(&mut self, c: Cost) -> Res<()> {
        self.tick(c.work.max(1))?;
        self.allocate(c.words)
    }

    /// Charges a known sum of steps at once and answers whether it did: only when both budgets cover all of it.
    /// Otherwise nothing is charged, and the caller runs the steps one by one, so that they stop where they always did.
    #[inline]
    pub fn charge_sum(&mut self, work: u64, allocation: u64) -> bool {
        // A measurement attributes each step to its caller, so it always runs the steps.
        let covered = !cfg!(feature = "profile")
            && self.stopped.is_none()
            && work <= self.work_budget - self.work
            && allocation <= self.allocation_budget - self.allocation;
        if covered {
            self.work += work;
            self.allocation += allocation;
        }
        covered
    }

    /// Charges an operation of `work` units producing `limbs` new limbs, as TypeScript's `ctx.charge(work, limbs)`:
    /// at least one unit of work.
    #[cfg_attr(feature = "profile", track_caller)]
    pub fn charge_units(&mut self, work: u64, limbs: u64) -> Res<()> {
        self.tick(work.max(1))?;
        self.allocate(limbs)
    }

    /// Runs `f` with at most `cap` further units of work (W2c's absolute cap, `review-evaluation.md` A3). A work stop
    /// caused by the cap is cleared and gives `None`, so the caller keeps its other path on the budget left; a stop
    /// of the context's own budgets is kept and returned.
    pub fn capped<T>(&mut self, cap: u64, f: impl FnOnce(&mut Ctx) -> Res<T>) -> Res<Option<T>> {
        let outer = self.open_cap(cap);
        let r = f(self);
        self.close_cap(outer, r)
    }

    /// The first half of [`Ctx::capped`], for a caller that holds the context inside a larger value: narrows the work
    /// budget and gives back the outer one for [`Ctx::close_cap`].
    pub(crate) fn open_cap(&mut self, cap: u64) -> u64 {
        let outer = self.work_budget;
        self.work_budget = self.work.saturating_add(cap).min(outer);
        outer
    }

    /// The second half of [`Ctx::capped`].
    pub(crate) fn close_cap<T>(&mut self, outer: u64, r: Res<T>) -> Res<Option<T>> {
        let limit = std::mem::replace(&mut self.work_budget, outer);
        match r {
            Ok(v) => Ok(Some(v)),
            Err(e) if e.code == Code::Resource(Stop::Work) && limit < outer && self.stopped == Some(Stop::Work) => {
                self.stopped = None;
                Ok(None)
            }
            Err(e) => Err(e),
        }
    }

    /// Chooses how isolating intervals are narrowed (tests and measurements; the default is quadratic).
    pub fn set_refinement(&mut self, r: Refinement) {
        self.refinement = r;
    }

    /// How isolating intervals are narrowed.
    pub fn refinement(&self) -> Refinement {
        self.refinement
    }

    /// Refinement steps taken so far, by either method (a measurement; it is not charged as work).
    pub fn refinement_steps(&self) -> u64 {
        self.refinement_steps
    }

    /// Chooses how factoring over ℤ recombines (tests and measurements; the default is the measured one).
    pub fn set_factoring(&mut self, f: Factoring) {
        self.factoring = f;
    }

    /// How factoring over ℤ recombines.
    pub fn factoring(&self) -> Factoring {
        self.factoring
    }

    /// Chooses the decomposition's settings (tests and measurements; the defaults are the user's decisions).
    pub fn set_cad(&mut self, c: crate::core::cad::CadSettings) {
        self.cad = c;
    }

    /// The decomposition's settings.
    pub fn cad(&self) -> crate::core::cad::CadSettings {
        self.cad
    }

    /// Keeps the exact values of a contradiction, written beside the failure's fixed reason (EQUATION-CHECK1).
    pub fn refute(&mut self, values: String) {
        self.refutation = Some(values);
    }

    /// The exact values of the contradiction found, if any.
    pub fn refutation(&self) -> Option<&str> {
        self.refutation.as_deref()
    }

    pub(crate) fn count_refinement_step(&mut self) {
        self.refinement_steps += 1;
    }

    /// A fresh identity for a real algebraic number.
    pub(crate) fn root_id(&mut self) -> u64 {
        self.next_root_id += 1;
        self.next_root_id
    }
}

/// W2d Gate 0: evaluates `body` (an expression, often a `Res`) and, with the `profile` feature only, records its work
/// on `ctx` as one call of the section `name` (exclusive of sections opened inside it). Without the feature it is
/// just `body`.
macro_rules! measured {
    ($name:literal, $ctx:expr, $body:expr) => {{
        #[cfg(feature = "profile")]
        crate::core::profile::open();
        #[cfg(feature = "profile")]
        let start = $ctx.usage().0;
        let r = $body;
        #[cfg(feature = "profile")]
        crate::core::profile::close($name, $ctx.usage().0 - start);
        r
    }};
}
pub(crate) use measured;
