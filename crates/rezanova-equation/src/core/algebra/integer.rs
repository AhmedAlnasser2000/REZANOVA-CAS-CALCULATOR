//! Metered integer operations (port of `algebra/integer.ts`): each charges the size-based cost model, then runs.

use rezanova_bigint::{BigInt, cost};

use crate::core::execution::{Code, Ctx, Res, demand};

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
    n.isqrt().ok_or(crate::core::execution::EqError {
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

/// The extended gcd `s·a + t·b = g` with `g ≥ 0` by the Euclidean algorithm on truncated quotients, exactly as
/// TypeScript's `iextgcd` (so the same Bézout pair), checked before return.
pub fn iextgcd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<(BigInt, BigInt, BigInt)> {
    let (mut r0, mut r1) = (a.clone(), b.clone());
    let (mut s0, mut s1) = (BigInt::ONE, BigInt::ZERO);
    let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
    while !r1.is_zero() {
        let (q, r) = idivmod(ctx, &r0, &r1)?;
        r0 = std::mem::replace(&mut r1, r);
        let qs = imul(ctx, &q, &s1)?;
        let ns = isub(ctx, &s0, &qs)?;
        s0 = std::mem::replace(&mut s1, ns);
        let qt = imul(ctx, &q, &t1)?;
        let nt = isub(ctx, &t0, &qt)?;
        t0 = std::mem::replace(&mut t1, nt);
    }
    if r0.is_negative() {
        r0 = -&r0;
        s0 = -&s0;
        t0 = -&t0;
    }
    let sa = imul(ctx, &s0, a)?;
    let tb = imul(ctx, &t0, b)?;
    let sum = iadd(ctx, &sa, &tb)?;
    demand(sum == r0, Code::VerificationFailed, "integer Bezout identity")?;
    Ok((r0, s0, t0))
}

/// `⌊n^(1/k)⌋` of a non-negative integer, `k ≥ 1`, checked.
pub fn iroot(ctx: &mut Ctx, n: &BigInt, k: u64) -> Res<BigInt> {
    demand(!n.is_negative(), Code::InvalidInput, "root of a negative integer")?;
    demand(k >= 1, Code::InvalidInput, "root index")?;
    ctx.charge(cost::nth_root(n, k))?;
    let x = n.nth_root(k).ok_or(crate::core::execution::EqError {
        code: Code::InvalidInput,
        reason: "integer k-th root",
    })?;
    demand(
        x.pow(k) <= *n && (&x + &BigInt::ONE).pow(k) > *n,
        Code::VerificationFailed,
        "integer k-th root",
    )?;
    Ok(x)
}

/// The largest `m` with `n = r^m` for an integer `r` (`n ≥ 2`), and that `r`; `(n, 1)` when there is none.
pub fn perfect_power(ctx: &mut Ctx, n: &BigInt) -> Res<(BigInt, u64)> {
    demand(*n >= BigInt::from(2), Code::InvalidInput, "perfect power of n < 2")?;
    ctx.charge(cost::perfect_power(n))?;
    n.perfect_power().ok_or(crate::core::execution::EqError {
        code: Code::InvalidInput,
        reason: "perfect power of n < 2",
    })
}
