// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The operations whose result is always a value of the format: rounding to
//! a whole number, the exact remainder, and from it the floored `mod`.

use super::arith::add;
use super::format::{Bounds, Format, canonical, plus_zero, zero};

/// `⌊x⌋`.
pub fn floor<F: Format>(x: F) -> F {
    plus_zero(x.floor_exact())
}

/// `⌈x⌉`.
pub fn ceil<F: Format>(x: F) -> F {
    plus_zero(x.ceil_exact())
}

/// `x` without its fraction.
pub fn trunc<F: Format>(x: F) -> F {
    plus_zero(x.trunc_exact())
}

/// The whole number nearest to `x`; a tie goes to the even one.
pub fn round<F: Format>(x: F) -> F {
    plus_zero(x.round_ties_even_exact())
}

/// The truncated remainder `x − y·trunc(x/y)`, which is always a value of the
/// format and has the sign of `x`; `None` when `y` is zero.
///
/// Whole-number long division on the significands: with `x = mx·2^qx` and
/// `y = my·2^qy`, the remainder of `mx·2^(qx−qy)` by `my` is built a few bits
/// at a time, `r ← (r·2^s) mod my`, where `r < my < 2^P` keeps `r·2^s` below
/// `2^64` for `s ≤ 64 − P`.
pub fn rem<F: Format>(x: F, y: F) -> Option<F> {
    let px = x.parts().expect("the operands of a remainder are finite");
    let py = y.parts().expect("the operands of a remainder are finite");
    if py.m == 0 {
        return None;
    }
    if px.m == 0 {
        return Some(zero());
    }
    let (m, q) = if px.q >= py.q {
        let mut r = px.m % py.m;
        let mut left = (px.q - py.q) as u32;
        while left > 0 && r != 0 {
            let s = left.min(64 - F::P);
            r = (r << s) % py.m;
            left -= s;
        }
        (r, py.q)
    } else {
        // y's last place is above x's. If y still exceeds x the remainder is x.
        let shift = (py.q - px.q) as u32;
        let scaled = if shift < F::P {
            u128::from(py.m) << shift
        } else {
            u128::MAX
        };
        if scaled > u128::from(px.m) {
            (px.m, px.q)
        } else {
            (px.m % scaled as u64, px.q)
        }
    };
    Some(F::from_parts(canonical::<F>(px.neg, m, q)))
}

/// Both bounds of the floored remainder `x − y·⌊x/y⌋`, which has the sign of
/// `y`; `None` when `y` is zero.
///
/// It is the truncated remainder `r` when `r` is zero or has the sign of `y`,
/// and `r + y` otherwise. That sum is not always a value of the format, so it
/// is a rounded addition.
pub fn modulo<F: Format>(x: F, y: F) -> Option<Bounds<F>> {
    let r = rem(x, y)?;
    if r == zero() || (r < zero()) == (y < zero()) {
        Some(Bounds::exact(r))
    } else {
        Some(add(r, y))
    }
}
