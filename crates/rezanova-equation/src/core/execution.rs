//! The execution context: the only ways a computation stops early are the typed resource stops (port of
//! `core/execution.ts`). There is deliberately no degree, depth, size, branch or count limit: cost is charged in
//! work and allocation units, and integer operations are charged from the size-based cost model before they run.
//! Cancellation is by terminating the worker (W0C), so the context has no cancellation hook.

use std::collections::BTreeMap;

use crate::core::algebra::rational::Rational;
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
    /// A self-check failed (never expected; it means a bug).
    VerificationFailed,
    /// Work a later part of W0C-1 ports (`docs/architecture/equation/w0c1-port-spec.md` §12): the reason names the
    /// route or check. The service answers such a run with "Not solved by the Rust engine yet."; nothing in the core
    /// catches it.
    NotPorted,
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
    /// The narrowest refinement reached for each real algebraic number (by its identity), as TypeScript keeps
    /// per context.
    pub(crate) refined: BTreeMap<u64, Refined>,
    refinement: Refinement,
    refinement_steps: u64,
    next_root_id: u64,
    /// π enclosures by precision step (TypeScript's per-context `PI_CACHE`).
    pub(crate) pi_cache: BTreeMap<u64, (Rational, Rational)>,
}

impl Ctx {
    /// A context with the given budgets.
    pub fn new(work: u64, allocation: u64) -> Ctx {
        Ctx {
            work_budget: work,
            allocation_budget: allocation,
            work: 0,
            allocation: 0,
            refined: BTreeMap::new(),
            refinement: Refinement::default(),
            refinement_steps: 0,
            next_root_id: 0,
            pi_cache: BTreeMap::new(),
        }
    }

    /// A context whose budgets are never reached (benchmarks and tests); it still meters every operation.
    pub fn unbounded() -> Ctx {
        Ctx::new(u64::MAX, u64::MAX)
    }

    /// Work and allocation used so far.
    pub fn usage(&self) -> (u64, u64) {
        (self.work, self.allocation)
    }

    /// Charges `units` of work.
    #[inline]
    pub fn tick(&mut self, units: u64) -> Res<()> {
        if units > self.work_budget - self.work {
            return Err(EqError {
                code: Code::Resource(Stop::Work),
                reason: "stopped: work",
            });
        }
        self.work += units;
        Ok(())
    }

    /// Charges `units` of allocation (and one unit of work).
    #[inline]
    pub fn allocate(&mut self, units: u64) -> Res<()> {
        self.tick(1)?;
        if units > self.allocation_budget - self.allocation {
            return Err(EqError {
                code: Code::Resource(Stop::Allocation),
                reason: "stopped: allocation",
            });
        }
        self.allocation += units;
        Ok(())
    }

    /// Charges an integer operation from the cost model, before it runs.
    #[inline]
    pub fn charge(&mut self, c: Cost) -> Res<()> {
        self.tick(c.work.max(1))?;
        self.allocate(c.words)
    }

    /// Charges an operation of `work` units producing `limbs` new limbs, as TypeScript's `ctx.charge(work, limbs)`:
    /// at least one unit of work.
    pub fn charge_units(&mut self, work: u64, limbs: u64) -> Res<()> {
        self.tick(work.max(1))?;
        self.allocate(limbs)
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

    pub(crate) fn count_refinement_step(&mut self) {
        self.refinement_steps += 1;
    }

    /// A fresh identity for a real algebraic number.
    pub(crate) fn root_id(&mut self) -> u64 {
        self.next_root_id += 1;
        self.next_root_id
    }
}
