// SPDX-License-Identifier: MIT
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: a profile of the work meter for measurements (feature `profile`, never in the product). The slow-runs plan
//! (user, 2026-12-09) has each wave profile the runs it claims at its start; W2 claims L430 over ℂ.
//!
//! - **Work by file:** every unit charged to a context, by the source file that called the charge (`Ctx::tick` and
//!   the charges built on it are `#[track_caller]` under this feature).
//! - **Factorizations over ℤ:** each square-free factorization's degree, number of modular factors, the subsets
//!   Zassenhaus's recombination tried, and the work it took.
//!
//! The records are kept per thread; [`take`] returns and clears them. Without the feature nothing here is compiled,
//! and with it no result and no work count changes: the profile only observes.

use std::cell::RefCell;
use std::collections::BTreeMap;

/// One square-free factorization over ℤ.
#[derive(Clone, Debug, Default)]
pub struct FactorRecord {
    /// The polynomial's degree.
    pub degree: usize,
    /// The number of modular factors at the chosen prime (1 when the polynomial is irreducible there).
    pub modular: usize,
    /// The subsets Zassenhaus's recombination tried.
    pub subsets: u64,
    /// The work the whole factorization took.
    pub work: u64,
    /// Whether it finished (false when the budget stopped it).
    pub finished: bool,
}

/// The records taken by [`take`].
#[derive(Debug, Default)]
pub struct Profile {
    /// Work by the source file of the charge's caller.
    pub work_by_file: BTreeMap<&'static str, u64>,
    /// Every factorization over ℤ, in order.
    pub factors: Vec<FactorRecord>,
}

thread_local! {
    static PROFILE: RefCell<Profile> = RefCell::new(Profile::default());
    static OPEN: RefCell<Vec<FactorRecord>> = const { RefCell::new(Vec::new()) };
}

/// Records `units` of work charged from `file`.
pub fn charge(file: &'static str, units: u64) {
    PROFILE.with(|p| *p.borrow_mut().work_by_file.entry(file).or_default() += units);
}

/// A factorization of the given degree begins.
pub fn factor_begin(degree: usize) {
    OPEN.with(|o| {
        o.borrow_mut().push(FactorRecord {
            degree,
            ..FactorRecord::default()
        })
    });
}

/// The open factorization found `count` modular factors.
pub fn factor_modular(count: usize) {
    OPEN.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.modular = count;
        }
    });
}

/// The open factorization's recombination tried one more subset.
pub fn factor_subset() {
    OPEN.with(|o| {
        if let Some(r) = o.borrow_mut().last_mut() {
            r.subsets += 1;
        }
    });
}

/// The open factorization ends, after `work` units, finished or stopped.
pub fn factor_end(work: u64, finished: bool) {
    let Some(mut record) = OPEN.with(|o| o.borrow_mut().pop()) else {
        return;
    };
    record.work = work;
    record.finished = finished;
    PROFILE.with(|p| p.borrow_mut().factors.push(record));
}

/// Returns this thread's records and clears them.
pub fn take() -> Profile {
    OPEN.with(|o| o.borrow_mut().clear());
    PROFILE.with(|p| std::mem::take(&mut *p.borrow_mut()))
}
