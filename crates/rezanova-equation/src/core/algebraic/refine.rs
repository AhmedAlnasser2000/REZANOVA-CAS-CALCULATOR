// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Narrowing a real algebraic number's isolating interval (W0A-6 SIGNREFINE1;
//! `docs/architecture/equation/w0a6-signrefine1-spec.md`).
//!
//! Both refinements work on one integer form: the interval `[lo/s, hi/s]` with a common scale `s > 0`, around the
//! only root of an irreducible integer polynomial `f` in it, with `f` of opposite signs at the ends.
//! - [`quadratic`] is Abbott's quadratic interval refinement (QIR; J. Abbott, "Quadratic interval refinement for
//!   real roots", 2006; analysed by M. Kerber and M. Sagraloff, 2011). A secant guess picks one cell of a grid of
//!   `N` cells; two exact signs confirm the root is in it, and then the interval is that cell and `N` squares.
//!   Otherwise one bisection step runs and `N` falls back to its square root. Once the guesses land, the width
//!   squares every step.
//! - [`bisection`] is the one-bit-per-step loop it replaced, unchanged: the reference and the measurement baseline.
//!
//! An interval is only ever replaced by a part of it across which `f` changes sign, so both return an isolating
//! interval of the same root. Signs and values come from exact homogeneous Horner evaluation.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{bit_length, idivmod, imul};
use crate::core::algebra::rational::Rational;
use crate::core::execution::{Code, Ctx, Res, demand};

/// The cap on QIR's grid exponent, far beyond any precision reached (so doubling it never overflows).
const MAX_LOG_N: u32 = 1 << 24;

/// QIR's starting grid exponent (`N = 4`).
pub const START_LOG_N: u32 = 2;

/// `qᵈ·f(p/q)` for `f` of degree `d` (ascending coefficients), by homogeneous integer Horner. Its sign is the sign
/// of `f(p/q)` when `q > 0`, and two values at one `q` are in the same ratio as `f`'s.
pub fn value_scaled(ctx: &mut Ctx, f: &[BigInt], p: &BigInt, q: &BigInt) -> Res<BigInt> {
    let mut acc = f[f.len() - 1].clone();
    let mut q_power = BigInt::ONE;
    for i in (0..f.len() - 1).rev() {
        q_power = imul(ctx, &q_power, q)?;
        let x = imul(ctx, &acc, p)?;
        let y = imul(ctx, &f[i], &q_power)?;
        acc = &x + &y;
    }
    Ok(acc)
}

fn nonzero(v: &BigInt) -> Res<()> {
    demand(
        !v.is_zero(),
        Code::VerificationFailed,
        "irreducible polynomial vanished at a rational point",
    )
}

/// An interval in the common-scale form.
pub struct Scaled {
    /// Start, in units of `1/scale`.
    pub lo: BigInt,
    /// End, in units of `1/scale`.
    pub hi: BigInt,
    /// The common scale, positive.
    pub scale: BigInt,
}

/// `(hi − lo)·width.den` and `width.num·scale`: the interval is narrow enough when the first is at most the second.
fn gap_and_limit(ctx: &mut Ctx, s: &Scaled, width: &Rational) -> Res<(BigInt, BigInt)> {
    let gap = imul(ctx, &(&s.hi - &s.lo), &width.den)?;
    let limit = imul(ctx, &width.num, &s.scale)?;
    Ok((gap, limit))
}

/// Bisection until the width is at most `width`: one sign evaluation, one bit, per step.
pub fn bisection(ctx: &mut Ctx, f: &[BigInt], mut s: Scaled, width: &Rational) -> Res<Scaled> {
    let s_lo = value_scaled(ctx, f, &s.lo, &s.scale)?.signum();
    demand(
        s_lo != 0,
        Code::VerificationFailed,
        "irreducible polynomial vanished at a rational point",
    )?;
    loop {
        let (gap, limit) = gap_and_limit(ctx, &s, width)?;
        if gap <= limit {
            return Ok(s);
        }
        ctx.tick(1)?;
        ctx.count_refinement_step();
        let mid = &s.lo + &s.hi;
        s.lo = s.lo.shl(1);
        s.hi = s.hi.shl(1);
        s.scale = s.scale.shl(1);
        let v = value_scaled(ctx, f, &mid, &s.scale)?;
        nonzero(&v)?;
        if v.signum() == s_lo {
            s.lo = mid;
        } else {
            s.hi = mid;
        }
    }
}

/// QIR until the width is at most `width`, starting from the grid exponent `log_n` (`N = 2^log_n`). Returns the
/// interval and the exponent to start from next time.
pub fn quadratic(ctx: &mut Ctx, f: &[BigInt], mut s: Scaled, width: &Rational, mut log_n: u32) -> Res<(Scaled, u32)> {
    let d = (f.len() - 1) as u64;
    let mut v_lo = value_scaled(ctx, f, &s.lo, &s.scale)?;
    let mut v_hi = value_scaled(ctx, f, &s.hi, &s.scale)?;
    nonzero(&v_lo)?;
    nonzero(&v_hi)?;
    let s_lo = v_lo.signum();
    demand(
        v_hi.signum() != s_lo,
        Code::VerificationFailed,
        "isolating interval without a sign change",
    )?;
    log_n = log_n.clamp(1, MAX_LOG_N);
    loop {
        let (gap, limit) = gap_and_limit(ctx, &s, width)?;
        if gap <= limit {
            return Ok((s, log_n));
        }
        ctx.tick(1)?;
        ctx.count_refinement_step();
        // N need not exceed the power of two that reaches the width in one success: gap/limit < 2^need.
        let need = (bit_length(&gap) - bit_length(&limit) + 1).max(1);
        let shift = u64::from(log_n).min(need);
        // The secant guess: k = round(N·f(lo)/(f(lo) − f(hi))), in 0..=N (the ratio lies strictly between 0 and 1).
        let (mut num, mut den) = (v_lo.shl(shift), &v_lo - &v_hi);
        if den.is_negative() {
            num = -num;
            den = -den;
        }
        let n = BigInt::ONE.shl(shift);
        let (k, _) = idivmod(ctx, &(&num.shl(1) + &den), &den.shl(1))?;
        let k = if k > n { n } else { k };
        // The grid at the finer scale: its cells are hi − lo wide, from lo·N to hi·N.
        let w = &s.hi - &s.lo;
        let (lo_n, hi_n, scale_n) = (s.lo.shl(shift), s.hi.shl(shift), s.scale.shl(shift));
        let m = &lo_n + &imul(ctx, &k, &w)?;
        let v_m = if m == lo_n {
            v_lo.shl(d * shift)
        } else if m == hi_n {
            v_hi.shl(d * shift)
        } else {
            value_scaled(ctx, f, &m, &scale_n)?
        };
        nonzero(&v_m)?;
        // The cell beside m on the root's side, and whether f changes sign across it.
        let cell = if v_m.signum() == s_lo {
            let e = &m + &w;
            let v_e = if e == hi_n {
                v_hi.shl(d * shift)
            } else {
                value_scaled(ctx, f, &e, &scale_n)?
            };
            nonzero(&v_e)?;
            (v_e.signum() != s_lo).then_some((m, e, v_m, v_e))
        } else {
            let e = &m - &w;
            let v_e = if e == lo_n {
                v_lo.shl(d * shift)
            } else {
                value_scaled(ctx, f, &e, &scale_n)?
            };
            nonzero(&v_e)?;
            (v_e.signum() == s_lo).then_some((e, m, v_e, v_m))
        };
        match cell {
            Some((a, b, v_a, v_b)) => {
                s = Scaled {
                    lo: a,
                    hi: b,
                    scale: scale_n,
                };
                (v_lo, v_hi) = (v_a, v_b);
                log_n = (log_n * 2).min(MAX_LOG_N);
            }
            None => {
                log_n = (log_n / 2).max(START_LOG_N);
                let mid = &s.lo + &s.hi;
                s = Scaled {
                    lo: s.lo.shl(1),
                    hi: s.hi.shl(1),
                    scale: s.scale.shl(1),
                };
                let v_mid = value_scaled(ctx, f, &mid, &s.scale)?;
                nonzero(&v_mid)?;
                v_lo = v_lo.shl(d);
                v_hi = v_hi.shl(d);
                if v_mid.signum() == s_lo {
                    (s.lo, v_lo) = (mid, v_mid);
                } else {
                    (s.hi, v_hi) = (mid, v_mid);
                }
            }
        }
    }
}
