// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2a: a multiprecision binary float of our own, and closed intervals of it with outward rounding
//! (`docs/architecture/equation/w2-spec.md` §3.2). L² runs on [`Float`]; the certified cut runs on [`Ball`].
//!
//! A [`Float`] is `m·2^e` with a big-integer mantissa. Every operation takes a precision `prec` (bits of mantissa)
//! and a rounding direction, and returns the exact result rounded once: to nearest (ties to even), down or up. No
//! hardware floating point is used anywhere, so results are the same natively and in WebAssembly, with both digit
//! sizes. Every operation charges the context through the metered integer operations.
//!
//! A [`Ball`] is a closed interval `[lo, hi]` of floats whose ends are rounded outward, so it always contains the
//! exact value of the expression it was computed from.

use std::cmp::Ordering;

use rezanova_bigint::{BigInt, Round, cost};

use crate::core::algebra::integer::{iadd, idivmod, imul};
use crate::core::execution::{Code, Ctx, Res, demand};

/// `m·2^e`. Zero is `m = 0, e = 0`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Float {
    /// The mantissa.
    pub m: BigInt,
    /// The binary exponent.
    pub e: i64,
}

/// Bits below the result's precision that an operand may sit at and still be added exactly; an operand further
/// below is replaced by a power of two that bounds it (see [`add`]).
const GUARD: u64 = 64;

impl Float {
    /// Zero.
    pub const ZERO: Float = Float { m: BigInt::ZERO, e: 0 };

    /// An integer, exactly.
    pub fn from_int(n: &BigInt) -> Float {
        Float { m: n.clone(), e: 0 }
    }

    /// Whether this is zero.
    pub fn is_zero(&self) -> bool {
        self.m.is_zero()
    }

    /// −1, 0 or 1.
    pub fn signum(&self) -> i32 {
        self.m.signum()
    }

    /// The position just above the highest set bit: `|x| < 2^top`, and `|x| ≥ 2^(top−1)` for nonzero x.
    fn top(&self) -> i64 {
        self.e + self.m.bit_len() as i64
    }

    /// −x, exactly.
    pub fn neg(&self) -> Float {
        Float { m: -&self.m, e: self.e }
    }

    /// |x|, exactly.
    pub fn abs(&self) -> Float {
        Float {
            m: self.m.abs(),
            e: self.e,
        }
    }
}

/// Rounds `m·2^e` to `prec` bits in direction `dir`.
fn round(ctx: &mut Ctx, m: BigInt, e: i64, prec: u64, dir: Round) -> Res<Float> {
    if m.is_zero() {
        return Ok(Float::ZERO);
    }
    let len = m.bit_len();
    if len <= prec {
        return Ok(Float { m, e });
    }
    let shift = len - prec;
    ctx.charge(cost::shift(&m, shift))?;
    let (q, _) = m.shr_round(shift, dir);
    Ok(Float {
        m: q,
        e: e + shift as i64,
    })
}

/// `x` rounded to `prec` bits.
pub fn rounded(ctx: &mut Ctx, x: &Float, prec: u64, dir: Round) -> Res<Float> {
    round(ctx, x.m.clone(), x.e, prec, dir)
}

/// `m·2^shift`, metered.
fn shl(ctx: &mut Ctx, m: &BigInt, shift: u64) -> Res<BigInt> {
    if shift == 0 || m.is_zero() {
        return Ok(m.clone());
    }
    ctx.charge(cost::shift(m, shift))?;
    Ok(m.shl(shift))
}

/// `a + b`, rounded once.
///
/// When one operand lies more than `prec + GUARD` bits below the other's top, it is replaced by a power of two of
/// its sign that bounds it, `2^(top(big) − prec − GUARD)`, which is still exact enough to round correctly toward
/// that operand's side; dropping it altogether when it pushes the other way. For round-to-nearest the error this
/// adds is below 2^−GUARD of a unit in the last place. For directed rounding the result is still a correct bound:
/// the replacement only moves the sum further in the rounding direction or not at all, so a lower bound stays a
/// lower bound and an upper bound an upper bound.
pub fn add(ctx: &mut Ctx, a: &Float, b: &Float, prec: u64, dir: Round) -> Res<Float> {
    if a.is_zero() {
        return rounded(ctx, b, prec, dir);
    }
    if b.is_zero() {
        return rounded(ctx, a, prec, dir);
    }
    let (big, small) = if a.top() >= b.top() { (a, b) } else { (b, a) };
    let floor = big.top() - prec as i64 - GUARD as i64;
    let small = if small.top() < floor {
        // Whether the small operand pushes the sum the way the rounding goes (then it must be kept, as a bound).
        let toward = match dir {
            Round::Down => small.signum() < 0,
            Round::Up => small.signum() > 0,
            Round::TowardZero => small.signum() != big.signum(),
            Round::Nearest => false,
        };
        if !toward {
            return rounded(ctx, big, prec, dir);
        }
        Float {
            m: BigInt::from(small.signum()),
            e: floor,
        }
    } else {
        small.clone()
    };
    let e = big.e.min(small.e);
    let x = shl(ctx, &big.m, (big.e - e) as u64)?;
    let y = shl(ctx, &small.m, (small.e - e) as u64)?;
    let s = iadd(ctx, &x, &y)?;
    round(ctx, s, e, prec, dir)
}

/// `a − b`, rounded once.
pub fn sub(ctx: &mut Ctx, a: &Float, b: &Float, prec: u64, dir: Round) -> Res<Float> {
    add(ctx, a, &b.neg(), prec, dir)
}

/// `a · b`, rounded once.
pub fn mul(ctx: &mut Ctx, a: &Float, b: &Float, prec: u64, dir: Round) -> Res<Float> {
    let m = imul(ctx, &a.m, &b.m)?;
    round(ctx, m, a.e + b.e, prec, dir)
}

/// `a / b`, rounded once; `b ≠ 0`.
///
/// The quotient of the magnitudes is computed to at least `prec + 2` bits with a sticky bit for a nonzero
/// remainder, then rounded with the sign applied: the exact quotient and the sticky stand-in lie strictly between
/// the same two integers at that scale, so they round the same way in every direction.
pub fn div(ctx: &mut Ctx, a: &Float, b: &Float, prec: u64, dir: Round) -> Res<Float> {
    demand(!b.is_zero(), Code::DivisionByZero, "float division by zero")?;
    if a.is_zero() {
        return Ok(Float::ZERO);
    }
    let (am, bm) = (a.m.abs(), b.m.abs());
    let k = (prec + 2 + bm.bit_len()).saturating_sub(am.bit_len());
    let num = shl(ctx, &am, k)?;
    let (q, r) = idivmod(ctx, &num, &bm)?;
    let mut m = q.shl(1);
    if !r.is_zero() {
        m = &m + &BigInt::ONE;
    }
    if (a.signum() < 0) != (b.signum() < 0) {
        m = -&m;
    }
    round(ctx, m, a.e - b.e - k as i64 - 1, prec, dir)
}

/// Exact comparison.
pub fn cmp(ctx: &mut Ctx, a: &Float, b: &Float) -> Res<Ordering> {
    ctx.tick(1)?;
    let (sa, sb) = (a.signum(), b.signum());
    if sa != sb {
        return Ok(sa.cmp(&sb));
    }
    if sa == 0 {
        return Ok(Ordering::Equal);
    }
    // Same sign: compare magnitudes, flipping for negatives.
    let magnitude = if a.top() != b.top() {
        a.top().cmp(&b.top())
    } else {
        let e = a.e.min(b.e);
        let x = shl(ctx, &a.m.abs(), (a.e - e) as u64)?;
        let y = shl(ctx, &b.m.abs(), (b.e - e) as u64)?;
        x.cmp(&y)
    };
    Ok(if sa > 0 { magnitude } else { magnitude.reverse() })
}

/// The integer nearest to `x` (ties to even).
pub fn round_to_integer(ctx: &mut Ctx, x: &Float) -> Res<BigInt> {
    if x.e >= 0 {
        return shl(ctx, &x.m, x.e as u64);
    }
    let shift = x.e.unsigned_abs();
    ctx.charge(cost::shift(&x.m, shift.min(x.m.bit_len() + 1)))?;
    if shift > x.m.bit_len() + 1 {
        return Ok(BigInt::ZERO);
    }
    Ok(x.m.shr_round(shift, Round::Nearest).0)
}

/// `n/d` rounded once (`d ≠ 0`).
pub fn from_ratio(ctx: &mut Ctx, n: &BigInt, d: &BigInt, prec: u64, dir: Round) -> Res<Float> {
    div(ctx, &Float::from_int(n), &Float::from_int(d), prec, dir)
}

/// A closed interval `[lo, hi]` with `lo ≤ hi`, ends rounded outward.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ball {
    /// The lower end.
    pub lo: Float,
    /// The upper end.
    pub hi: Float,
}

impl Ball {
    /// The one-point interval of an exact float.
    pub fn exact(x: Float) -> Ball {
        Ball { lo: x.clone(), hi: x }
    }

    /// The one-point interval of an integer.
    pub fn int(n: &BigInt) -> Ball {
        Ball::exact(Float::from_int(n))
    }
}

/// `a + b`.
pub fn ball_add(ctx: &mut Ctx, a: &Ball, b: &Ball, prec: u64) -> Res<Ball> {
    Ok(Ball {
        lo: add(ctx, &a.lo, &b.lo, prec, Round::Down)?,
        hi: add(ctx, &a.hi, &b.hi, prec, Round::Up)?,
    })
}

/// `a − b`.
pub fn ball_sub(ctx: &mut Ctx, a: &Ball, b: &Ball, prec: u64) -> Res<Ball> {
    Ok(Ball {
        lo: sub(ctx, &a.lo, &b.hi, prec, Round::Down)?,
        hi: sub(ctx, &a.hi, &b.lo, prec, Round::Up)?,
    })
}

/// `a · b`: the least and greatest of the four end products, each rounded outward.
pub fn ball_mul(ctx: &mut Ctx, a: &Ball, b: &Ball, prec: u64) -> Res<Ball> {
    let pairs = [(&a.lo, &b.lo), (&a.lo, &b.hi), (&a.hi, &b.lo), (&a.hi, &b.hi)];
    let mut lo: Option<Float> = None;
    let mut hi: Option<Float> = None;
    for (x, y) in pairs {
        let down = mul(ctx, x, y, prec, Round::Down)?;
        let up = mul(ctx, x, y, prec, Round::Up)?;
        lo = Some(match lo {
            Some(l) if cmp(ctx, &l, &down)? != Ordering::Greater => l,
            _ => down,
        });
        hi = Some(match hi {
            Some(h) if cmp(ctx, &h, &up)? != Ordering::Less => h,
            _ => up,
        });
    }
    Ok(Ball {
        lo: lo.unwrap_or(Float::ZERO),
        hi: hi.unwrap_or(Float::ZERO),
    })
}

/// `a / b`, or `None` when `b` contains zero (the caller falls back to exact arithmetic).
pub fn ball_div(ctx: &mut Ctx, a: &Ball, b: &Ball, prec: u64) -> Res<Option<Ball>> {
    if b.lo.signum() <= 0 && b.hi.signum() >= 0 {
        return Ok(None);
    }
    let pairs = [(&a.lo, &b.lo), (&a.lo, &b.hi), (&a.hi, &b.lo), (&a.hi, &b.hi)];
    let mut lo: Option<Float> = None;
    let mut hi: Option<Float> = None;
    for (x, y) in pairs {
        let down = div(ctx, x, y, prec, Round::Down)?;
        let up = div(ctx, x, y, prec, Round::Up)?;
        lo = Some(match lo {
            Some(l) if cmp(ctx, &l, &down)? != Ordering::Greater => l,
            _ => down,
        });
        hi = Some(match hi {
            Some(h) if cmp(ctx, &h, &up)? != Ordering::Less => h,
            _ => up,
        });
    }
    Ok(Some(Ball {
        lo: lo.unwrap_or(Float::ZERO),
        hi: hi.unwrap_or(Float::ZERO),
    }))
}

#[cfg(test)]
#[path = "bigfloat_tests.rs"]
mod tests;
