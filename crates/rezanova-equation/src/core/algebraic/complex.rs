// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Gaussian integers and fixed-point complex numbers (port of `algebraic/complex.ts`). Fixed-point values only
//! produce approximations; every claim about roots is certified exactly.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iadd, imul, isub};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A Gaussian integer `re + im·i`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gaussian {
    /// Real part.
    pub re: BigInt,
    /// Imaginary part.
    pub im: BigInt,
}

/// `a + b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn g_add(ctx: &mut Ctx, a: &Gaussian, b: &Gaussian) -> Res<Gaussian> {
    Ok(Gaussian {
        re: iadd(ctx, &a.re, &b.re)?,
        im: iadd(ctx, &a.im, &b.im)?,
    })
}

/// `a − b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn g_sub(ctx: &mut Ctx, a: &Gaussian, b: &Gaussian) -> Res<Gaussian> {
    Ok(Gaussian {
        re: isub(ctx, &a.re, &b.re)?,
        im: isub(ctx, &a.im, &b.im)?,
    })
}

/// `a · b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn g_mul(ctx: &mut Ctx, a: &Gaussian, b: &Gaussian) -> Res<Gaussian> {
    let rr = imul(ctx, &a.re, &b.re)?;
    let ii = imul(ctx, &a.im, &b.im)?;
    let ri = imul(ctx, &a.re, &b.im)?;
    let ir = imul(ctx, &a.im, &b.re)?;
    Ok(Gaussian {
        re: isub(ctx, &rr, &ii)?,
        im: iadd(ctx, &ri, &ir)?,
    })
}

/// `|a|²`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn g_norm(ctx: &mut Ctx, a: &Gaussian) -> Res<BigInt> {
    let rr = imul(ctx, &a.re, &a.re)?;
    let ii = imul(ctx, &a.im, &a.im)?;
    iadd(ctx, &rr, &ii)
}

/// A fixed-point complex number `(re + im·i) / 2^precision`.
pub type Fixed = Gaussian;

/// `a · b` in fixed point (floored shifts, as JavaScript's `>>` on BigInt).
#[cfg_attr(feature = "profile", track_caller)]
pub fn fx_mul(ctx: &mut Ctx, a: &Fixed, b: &Fixed, precision: u64) -> Res<Fixed> {
    let p = g_mul(ctx, a, b)?;
    Ok(Fixed {
        re: p.re.shr_floor(precision),
        im: p.im.shr_floor(precision),
    })
}

/// `a / b` in fixed point (truncated quotients, as JavaScript's BigInt division); `None` when `b` is zero at this
/// precision.
#[cfg_attr(feature = "profile", track_caller)]
pub fn fx_div(ctx: &mut Ctx, a: &Fixed, b: &Fixed, precision: u64) -> Res<Option<Fixed>> {
    let den = g_norm(ctx, b)?;
    if den.is_zero() {
        return Ok(None);
    }
    ctx.tick(1)?;
    let rr = imul(ctx, &a.re, &b.re)?;
    let ii = imul(ctx, &a.im, &b.im)?;
    let re_num = iadd(ctx, &rr, &ii)?;
    let ir = imul(ctx, &a.im, &b.re)?;
    let ri = imul(ctx, &a.re, &b.im)?;
    let im_num = isub(ctx, &ir, &ri)?;
    Ok(Some(Fixed {
        re: re_num.shl(precision).div_rem_trunc(&den).0,
        im: im_num.shl(precision).div_rem_trunc(&den).0,
    }))
}

/// `max(|re|, |im|)`.
pub fn fx_abs_bound(a: &Fixed) -> BigInt {
    let (r, i) = (a.re.abs(), a.im.abs());
    if r > i { r } else { i }
}

/// `p(z)` and `p′(z)` in fixed point by Horner; the coefficients are integers.
#[cfg_attr(feature = "profile", track_caller)]
pub fn fx_evaluate(ctx: &mut Ctx, coefficients: &[BigInt], z: &Fixed, precision: u64) -> Res<(Fixed, Fixed)> {
    demand(!coefficients.is_empty(), Code::InvalidInput, "evaluation of zero")?;
    let zero = || Fixed {
        re: BigInt::ZERO,
        im: BigInt::ZERO,
    };
    let (mut value, mut derivative) = (zero(), zero());
    for c in coefficients.iter().rev() {
        derivative = fx_mul(ctx, &derivative, z, precision)?;
        derivative = Fixed {
            re: &derivative.re + &value.re,
            im: &derivative.im + &value.im,
        };
        value = fx_mul(ctx, &value, z, precision)?;
        value = Fixed {
            re: &value.re + &c.shl(precision),
            im: value.im,
        };
    }
    Ok((value, derivative))
}

/// The Taylor shift `F(t) → F(Z + t)` for a Gaussian integer `Z` (O(n²) Gaussian operations).
#[cfg_attr(feature = "profile", track_caller)]
pub fn gaussian_taylor_shift(ctx: &mut Ctx, coefficients: &[Gaussian], shift: &Gaussian) -> Res<Vec<Gaussian>> {
    let mut a = coefficients.to_vec();
    let n = a.len();
    ctx.allocate(n as u64)?;
    for i in 0..n.saturating_sub(1) {
        for j in (i..=n - 2).rev() {
            let p = g_mul(ctx, shift, &a[j + 1])?;
            a[j] = g_add(ctx, &a[j], &p)?;
        }
    }
    Ok(a)
}
