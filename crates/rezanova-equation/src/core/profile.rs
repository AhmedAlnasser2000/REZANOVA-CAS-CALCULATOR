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

use rezanova_bigint::BigInt;

use crate::core::algebra::finite_field::{fp_distinct_degree, fp_from_big, fp_is_square_free, fp_monic};
use crate::core::algebra::integer::irem;
use crate::core::algebra::modular::word_prime;
use crate::core::execution::{Ctx, Res};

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
    /// The largest k with f(x) = g(x^k) (1 when f cannot be deflated).
    pub deflation: u64,
    /// The modular factor counts at the first ten suitable primes (observed on a separate context).
    pub counts: Vec<usize>,
    /// The degrees a factor over ℤ could have, by Musser's intersection of the degree sets at those primes (0 and n
    /// included): 2 means irreducibility is proved by them.
    pub possible_degrees: usize,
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
    /// Set while the profile observes on its own context, so that work is not tallied as the run's.
    static OBSERVING: RefCell<bool> = const { RefCell::new(false) };
    /// Factoring settings every new context of this thread takes instead of the default (measurements only).
    static FACTORING: RefCell<Option<crate::core::algebra::factor::Factoring>> = const { RefCell::new(None) };
}

/// Makes every new context on this thread use `f` (or the default again with `None`), so a whole service run can be
/// measured with other factoring settings.
pub fn set_factoring_override(f: Option<crate::core::algebra::factor::Factoring>) {
    FACTORING.with(|o| *o.borrow_mut() = f);
}

/// The override, if any.
pub fn factoring_override() -> Option<crate::core::algebra::factor::Factoring> {
    FACTORING.with(|o| *o.borrow())
}

/// Records `units` of work charged from `file`.
pub fn charge(file: &'static str, units: u64) {
    if OBSERVING.with(|o| *o.borrow()) {
        return;
    }
    PROFILE.with(|p| *p.borrow_mut().work_by_file.entry(file).or_default() += units);
}

/// A factorization of `f` (primitive, square-free, degree ≥ 1) begins. What deflation and more primes would give is
/// observed here on a separate context, so the run's own work is not touched.
pub fn factor_begin(f: &[BigInt]) {
    let degree = f.len().saturating_sub(1);
    let deflation = f
        .iter()
        .enumerate()
        .skip(1)
        .filter(|(_, c)| !c.is_zero())
        .fold(0u64, |g, (i, _)| gcd(g, i as u64))
        .max(1);
    OBSERVING.with(|o| *o.borrow_mut() = true);
    let (counts, possible_degrees) = observe_primes(f).unwrap_or_default();
    OBSERVING.with(|o| *o.borrow_mut() = false);
    OPEN.with(|o| {
        o.borrow_mut().push(FactorRecord {
            degree,
            deflation,
            counts,
            possible_degrees,
            ..FactorRecord::default()
        })
    });
}

fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Modular factor counts at the first ten suitable primes, and the size of Musser's degree-set intersection.
fn observe_primes(f: &[BigInt]) -> Res<(Vec<usize>, usize)> {
    let n = f.len() - 1;
    let mut ctx = Ctx::new(u64::MAX / 4, u64::MAX / 4);
    let lc = &f[n];
    let mut possible = vec![true; n + 1];
    let mut counts = Vec::new();
    let mut index = 0;
    while counts.len() < 10 {
        let Some(p) = word_prime(&mut ctx, index)? else { break };
        index += 1;
        if irem(&mut ctx, lc, &BigInt::from(p))?.is_zero() {
            continue;
        }
        let raw = fp_from_big(&mut ctx, f, p)?;
        let fp = fp_monic(&mut ctx, &raw, p)?;
        if fp.len() - 1 != n || !fp_is_square_free(&mut ctx, &fp, p)? {
            continue;
        }
        let mut sums = vec![false; n + 1];
        sums[0] = true;
        let mut count = 0;
        for (poly, d) in fp_distinct_degree(&mut ctx, &fp, p)? {
            for _ in 0..(poly.len() - 1) / d {
                count += 1;
                for s in (d..=n).rev() {
                    sums[s] = sums[s] || sums[s - d];
                }
            }
        }
        for (k, ok) in possible.iter_mut().enumerate() {
            *ok = *ok && sums[k];
        }
        counts.push(count);
    }
    Ok((counts, possible.iter().filter(|&&b| b).count()))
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
