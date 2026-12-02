//! Metered integer operations (port of `algebra/integer.ts`): each charges the size-based cost model, then runs.

use rezanova_bigint::{BigInt, cost};

use crate::execution::{Code, Ctx, Res, demand};

/// Exact bit length of `|v|` (0 for zero).
pub fn bit_length(v: &BigInt) -> u64 {
    v.bit_len()
}

/// `a + b`.
pub fn iadd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::add(a, b))?;
    Ok(a + b)
}

/// `a − b`.
pub fn isub(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::add(a, b))?;
    Ok(a - b)
}

/// `a · b`.
pub fn imul(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    if a.is_zero() || b.is_zero() {
        ctx.tick(1)?;
        return Ok(BigInt::ZERO);
    }
    ctx.charge(cost::mul(a, b))?;
    Ok(a * b)
}

/// Truncated quotient and remainder (the remainder takes the dividend's sign).
pub fn idivmod(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<(BigInt, BigInt)> {
    demand(!b.is_zero(), Code::DivisionByZero, "integer division")?;
    ctx.charge(cost::div_rem(a, b))?;
    Ok(a.div_rem_trunc(b))
}

/// Truncated quotient.
pub fn iquot(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    Ok(idivmod(ctx, a, b)?.0)
}

/// Truncated remainder.
pub fn irem(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    Ok(idivmod(ctx, a, b)?.1)
}

/// The exact quotient; a nonzero remainder is a `NonexactDivision` failure.
pub fn iexact(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let (q, r) = idivmod(ctx, a, b)?;
    demand(r.is_zero(), Code::NonexactDivision, "integer exact division")?;
    Ok(q)
}

/// Non-negative gcd; `gcd(0, 0) = 0`.
pub fn igcd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::gcd(a, b))?;
    Ok(a.gcd(b))
}

/// `base^e`.
pub fn ipow(ctx: &mut Ctx, base: &BigInt, e: u64) -> Res<BigInt> {
    ctx.charge(cost::pow(base, e))?;
    Ok(base.pow(e))
}

/// `⌊√n⌋` of a non-negative integer.
pub fn isqrt(ctx: &mut Ctx, n: &BigInt) -> Res<BigInt> {
    demand(
        !n.is_negative(),
        Code::InvalidInput,
        "square root of a negative integer",
    )?;
    ctx.charge(cost::nth_root(n, 2))?;
    n.isqrt().ok_or(crate::execution::EqError {
        code: Code::InvalidInput,
        reason: "square root",
    })
}

/// `|v|`.
pub fn iabs(v: &BigInt) -> BigInt {
    v.abs()
}

/// A small integer as a `BigInt`.
#[inline]
pub fn big(v: i64) -> BigInt {
    BigInt::from(v)
}
