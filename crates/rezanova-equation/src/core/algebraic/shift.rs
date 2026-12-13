// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Integer Taylor shifts (port of `algebraic/shift.ts`).

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, imul};
use crate::core::execution::{Ctx, Res};

/// `Q(x + t)` for an integer `t`, by repeated synthetic division (O(n²)).
pub fn taylor_shift(ctx: &mut Ctx, coefficients: &[BigInt], t: &BigInt) -> Res<Vec<BigInt>> {
    let mut a = coefficients.to_vec();
    let n = a.len();
    ctx.allocate(n as u64)?;
    for i in 0..n.saturating_sub(1) {
        for j in (i..=n - 2).rev() {
            let p = imul(ctx, t, &a[j + 1])?;
            a[j] = iadd(ctx, &a[j], &p)?;
        }
    }
    Ok(a)
}
