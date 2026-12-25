// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Pollard–Brent rho: step 6 of the cascade, and in step 4 for a small part.

use alloc::vec::Vec;

use super::Limits;
use crate::meter::Meter;
use crate::outcome::{Attempt, Method};
use crate::word::arith::{Modular, Mont64, Mont128};
use crate::word::ecm;
use crate::word::split::{Split, products};

/// Rho's values of c in f(x) = x² + c, in order.
pub(super) const RHO_CS: [u64; 4] = [1, 2, 3, 4];

/// Rho's start x₀.
pub(super) const RHO_START: u64 = 2;

/// Rho's iteration bound per c, the backtracking included.
pub(super) const RHO_ITERATIONS: u64 = 1 << 20;

/// Rho takes a gcd every this many products, and is charged per batch of at most this many iterations.
pub(super) const RHO_BATCH: u64 = 128;

/// Rho on odd composite n, at 64 bits below 2^64.
pub(super) fn rho_at_width(
    n: u128,
    c: u64,
    limits: &Limits,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Split {
    match u64::try_from(n) {
        Ok(small) => Mont64::new(small).map_or(Split::Failed, |ar| rho(&ar, c, limits, meter, ledger)),
        Err(_) => Mont128::new(n).map_or(Split::Failed, |ar| rho(&ar, c, limits, meter, ledger)),
    }
}

/// Pollard's rho with Brent's cycle search: y runs ahead r steps, then the differences x − y over the next r steps
/// are multiplied together with a gcd every 128; r doubles each round. A gcd of n backtracks one step at a time
/// over the last batch.
pub(super) fn rho<M: Modular>(
    ar: &M,
    c: u64,
    limits: &Limits,
    meter: &mut dyn Meter,
    ledger: &mut Vec<Attempt>,
) -> Split {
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
