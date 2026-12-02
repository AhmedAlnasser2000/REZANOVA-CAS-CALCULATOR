//! The execution context: the only ways a computation stops early are the typed resource stops (port of
//! `core/execution.ts`). There is deliberately no degree, depth, size, branch or count limit: cost is charged in
//! work and allocation units, and integer operations are charged from the size-based cost model before they run.
//! Cancellation is by terminating the worker (W0C), so the context has no cancellation hook.

use std::collections::BTreeMap;

use crate::rational::Rational;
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

/// Work and allocation budgets with their running usage.
#[derive(Debug)]
pub struct Ctx {
    work_budget: u64,
    allocation_budget: u64,
    work: u64,
    allocation: u64,
    /// The narrowest refinement reached for each real algebraic number (by its identity), as TypeScript keeps
    /// per context.
    pub(crate) refined: BTreeMap<u64, (Rational, Rational)>,
    next_root_id: u64,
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
            next_root_id: 0,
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

    /// A fresh identity for a real algebraic number.
    pub(crate) fn root_id(&mut self) -> u64 {
        self.next_root_id += 1;
        self.next_root_id
    }
}
