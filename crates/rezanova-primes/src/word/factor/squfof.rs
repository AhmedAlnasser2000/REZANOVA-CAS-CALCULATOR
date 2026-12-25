// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! SQUFOF (Gower and Wagstaff 2008), a fallback of step 4 for parts below 2^62.

use alloc::vec::Vec;

use super::BATCH;
use crate::meter::{Meter, mulmod64_cost};
use crate::outcome::{Attempt, Method};
use crate::word::arith::{gcd64, isqrt64, square_root};
use crate::word::split::Split;

/// SQUFOF's multipliers, Gower and Wagstaff's: the products of distinct primes from {3, 5, 7, 11}, 1 included, in
/// the order they are raced.
pub(super) const SQUFOF_MULTIPLIERS: [u64; 16] = [1, 3, 5, 7, 11, 15, 21, 33, 35, 55, 77, 105, 165, 231, 385, 1155];

/// SQUFOF's step bound per multiplier.
pub(super) const SQUFOF_STEPS: u64 = 1 << 16;

/// Work units per SQUFOF step: one division and a square test, about 2 modular products' time.
pub(super) const SQUFOF_STEP_UNITS: u64 = 2;

/// Where one SQUFOF multiplier stands.
#[derive(Clone, Copy)]
pub(super) enum Phase {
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
pub(super) struct Racer {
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
pub(super) fn squfof(n: u64, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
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
