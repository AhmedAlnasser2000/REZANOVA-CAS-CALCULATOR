// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L0: the execution context (port of `core/execution.ts`).
//!
//! A computation stops early only through a typed resource stop. Work and allocation are the only budgets (owner
//! decision, 2026-12-03): there is no integer-size or degree cap. Integer operations are charged from
//! `rezanova-bigint`'s size-based cost model before they run, so WebAssembly and native builds stop at the same
//! point. Cancellation is by ending the worker, so the context has no cancellation hook.

use alloc::string::String;
use core::fmt;

use rezanova_bigint::cost::Cost;

/// Which budget ran out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// The work budget.
    Work,
    /// The allocation budget.
    Allocation,
}

/// The kind of a failure (the TypeScript kernel's `AlgebraErrorCode`, minus its size caps).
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
    /// Valid input outside what this slice of the port decides (for example exponentials before PORT2).
    Unsupported,
    /// A failed good-reduction hypothesis (TypeScript's `RejectedAlgebraicReduction`): the only failure a
    /// deterministic search for a good prime may skip past.
    Rejected,
}

/// A typed failure with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The failure kind.
    pub code: Code,
    /// What failed.
    pub reason: String,
}

impl Code {
    /// The TypeScript kernel's name for this kind (`AlgebraErrorCode`).
    pub fn name(self) -> &'static str {
        match self {
            Code::InvalidInput => "invalid-input",
            Code::DomainMismatch => "domain-mismatch",
            Code::DivisionByZero => "division-by-zero",
            Code::NonexactDivision => "nonexact-division",
            Code::Resource(_) => "resource-limit",
            Code::VerificationFailed => "verification-failed",
            Code::Unsupported => "unsupported",
            Code::Rejected => "rejected-reduction",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.code.name(), self.reason)
    }
}

/// Every fallible kernel operation returns this.
pub type Res<T> = Result<T, Error>;

/// A failure of kind `code`.
pub fn fail<T>(code: Code, reason: &str) -> Res<T> {
    Err(Error {
        code,
        reason: String::from(reason),
    })
}

/// Fails with `code` unless `condition` holds (the TypeScript `demand`).
pub fn demand(condition: bool, code: Code, reason: &str) -> Res<()> {
    if condition { Ok(()) } else { fail(code, reason) }
}

/// The two budgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Limits {
    /// Work units (word operations).
    pub work: u64,
    /// Allocation units (64-bit words and record slots).
    pub allocation: u64,
}

/// Work and allocation used so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Usage {
    /// Work units charged.
    pub work: u64,
    /// Allocation units charged.
    pub allocation: u64,
}

/// The metered context of one computation. After a stop, every further charge fails with the same stop.
#[derive(Debug)]
pub struct Ctx {
    limits: Limits,
    used: Usage,
    stopped: Option<Error>,
    replay: bool,
}

impl Ctx {
    /// A fresh context with `limits`.
    pub fn new(limits: Limits) -> Ctx {
        Ctx {
            limits,
            used: Usage::default(),
            stopped: None,
            replay: false,
        }
    }

    /// Replay (PORT3 G5): from now on every producer refuses to run, so a proof is checked without searching. It
    /// charges nothing.
    pub fn forbid_producers(&mut self) {
        self.replay = true;
    }

    /// Whether producers are forbidden.
    pub fn replaying(&self) -> bool {
        self.replay
    }

    /// Called first by every producer (a search, a solver, a differentiation): fails during replay. It charges
    /// nothing, so budgets and metering are unchanged.
    pub fn producer(&self, name: &str) -> Res<()> {
        if self.replay {
            return Err(Error {
                code: Code::VerificationFailed,
                reason: alloc::format!("producer {name} invoked during replay"),
            });
        }
        Ok(())
    }

    /// The budgets.
    pub fn limits(&self) -> Limits {
        self.limits
    }

    /// Work and allocation charged so far.
    pub fn usage(&self) -> Usage {
        self.used
    }

    fn alive(&self) -> Res<()> {
        match &self.stopped {
            Some(error) => Err(error.clone()),
            None => Ok(()),
        }
    }

    fn stop(&mut self, which: Stop) -> Res<()> {
        let reason = match which {
            Stop::Work => "work",
            Stop::Allocation => "allocation",
        };
        let error = Error {
            code: Code::Resource(which),
            reason: String::from(reason),
        };
        self.stopped = Some(error.clone());
        Err(error)
    }

    /// Charges `units` of work.
    pub fn tick(&mut self, units: u64) -> Res<()> {
        self.alive()?;
        if units > self.limits.work - self.used.work {
            return self.stop(Stop::Work);
        }
        self.used.work += units;
        Ok(())
    }

    /// Charges one unit of work and `units` of allocation.
    pub fn allocate(&mut self, units: u64) -> Res<()> {
        self.tick(1)?;
        if units > self.limits.allocation - self.used.allocation {
            return self.stop(Stop::Allocation);
        }
        self.used.allocation += units;
        Ok(())
    }

    /// Charges a known sum of steps at once and answers whether it did: only when both budgets cover all of it.
    /// Otherwise nothing is charged, and the caller runs the steps one by one, so that they stop where they always did.
    #[inline]
    pub fn charge_sum(&mut self, work: u64, allocation: u64) -> bool {
        let covered = self.stopped.is_none()
            && work <= self.limits.work - self.used.work
            && allocation <= self.limits.allocation - self.used.allocation;
        if covered {
            self.used.work += work;
            self.used.allocation += allocation;
        }
        covered
    }

    /// Charges an integer operation's cost: its work, and its result size as allocation.
    pub fn charge(&mut self, cost: Cost) -> Res<()> {
        self.tick(cost.work)?;
        self.allocate(cost.words)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn limits(work: u64, allocation: u64) -> Limits {
        Limits { work, allocation }
    }

    #[test]
    fn charges_until_the_budget_and_then_stays_stopped() {
        let mut ctx = Ctx::new(limits(5, 100));
        assert!(ctx.tick(5).is_ok());
        let error = ctx.tick(1).unwrap_err();
        assert_eq!(error.code, Code::Resource(Stop::Work));
        assert_eq!(ctx.allocate(0).unwrap_err().code, Code::Resource(Stop::Work));
        assert_eq!(ctx.usage(), Usage { work: 5, allocation: 0 });
    }

    #[test]
    fn allocation_has_its_own_budget() {
        let mut ctx = Ctx::new(limits(100, 3));
        assert!(ctx.allocate(3).is_ok());
        assert_eq!(ctx.allocate(1).unwrap_err().code, Code::Resource(Stop::Allocation));
    }

    #[test]
    fn demand_and_display() {
        assert!(demand(true, Code::InvalidInput, "x").is_ok());
        let error = demand(false, Code::NonexactDivision, "rational exact division").unwrap_err();
        assert_eq!(alloc::format!("{error}"), "nonexact-division: rational exact division");
    }
}
