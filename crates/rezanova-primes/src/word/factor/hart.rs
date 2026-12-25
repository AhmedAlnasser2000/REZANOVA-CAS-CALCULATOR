// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Hart's one-line method (Hart 2012), a fallback of step 4 for parts below 2^62.

use alloc::vec::Vec;

use super::BATCH;
use crate::meter::{Meter, mulmod64_cost};
use crate::outcome::{Attempt, Method};
use crate::word::arith::{gcd64, isqrt64, square_root};
use crate::word::split::Split;

/// Hart's multiplier: the method runs on 480·n.
pub(super) const HART_MULTIPLIER: u64 = 480;

/// Hart's step bound.
pub(super) const HART_STEPS: u64 = 1 << 16;

/// Work units per step of Hart's method: an integer square root and a square test, about 10 modular products' time.
pub(super) const HART_STEP_UNITS: u64 = 10;

/// ⌊√x⌋ for x < 2^126, with one division above 2^64.
pub(super) fn isqrt_wide(x: u128) -> u128 {
    if let Ok(small) = u64::try_from(x) {
        return u128::from(isqrt64(small));
    }
    // With k = ⌈(bits − 64)/2⌉, y = ⌊x/2^2k⌋ lies in [2^62, 2^64), so a = ⌊√y⌋ ≥ 2^31 and r₀ = a·2^k ≤ √x with
    // √x − r₀ < 2^k·(1 + 2^−31). One Newton step r₁ = ⌊(r₀ + ⌊x/r₀⌋)/2⌋ is at least ⌊√x⌋ and above √x by at most
    // (√x − r₀)²/(2·r₀) < 2^(k−32)·(1 + 2^−31)², which is below 1 for k ≤ 31: so r₁ is ⌊√x⌋ or one more.
    let bits = u128::BITS - x.leading_zeros();
    let k = (bits - 63) / 2;
    let r0 = u128::from(isqrt64((x >> (2 * k)) as u64)) << k;
    let r1 = (r0 + x / r0) / 2;
    if r1 * r1 > x { r1 - 1 } else { r1 }
}

/// Hart's one-line method on 480·n, for odd composite n < 2^62: s = ⌈√(480·n·i)⌉ for i = 1, 2, …; when
/// s² − 480·n·i = t² is a square, gcd(n, s − t) may be a factor.
pub(super) fn hart(n: u64, meter: &mut dyn Meter, ledger: &mut Vec<Attempt>) -> Split {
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
