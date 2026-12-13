// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Metered integer operations (port of `algebra/integer.ts`): each charges the size-based cost model, then runs.

use rezanova_bigint::{BigInt, cost};

use crate::core::execution::{Code, Ctx, Res, demand};

/// Exact bit length of `|v|` (0 for zero).
pub fn bit_length(v: &BigInt) -> u64 {
    v.bit_len()
}

/// `a + b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn iadd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::add(a, b))?;
    Ok(a + b)
}

/// `a − b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn isub(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::add(a, b))?;
    Ok(a - b)
}

/// `a · b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn imul(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    if a.is_zero() || b.is_zero() {
        ctx.tick(1)?;
        return Ok(BigInt::ZERO);
    }
    ctx.charge(cost::mul(a, b))?;
    Ok(a * b)
}

/// Truncated quotient and remainder (the remainder takes the dividend's sign).
#[cfg_attr(feature = "profile", track_caller)]
pub fn idivmod(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<(BigInt, BigInt)> {
    demand(!b.is_zero(), Code::DivisionByZero, "integer division")?;
    ctx.charge(cost::div_rem(a, b))?;
    Ok(a.div_rem_trunc(b))
}

/// Truncated quotient.
#[cfg_attr(feature = "profile", track_caller)]
pub fn iquot(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    Ok(idivmod(ctx, a, b)?.0)
}

/// Truncated remainder.
#[cfg_attr(feature = "profile", track_caller)]
pub fn irem(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    Ok(idivmod(ctx, a, b)?.1)
}

/// The exact quotient; a nonzero remainder is a `NonexactDivision` failure.
#[cfg_attr(feature = "profile", track_caller)]
pub fn iexact(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let (q, r) = idivmod(ctx, a, b)?;
    demand(r.is_zero(), Code::NonexactDivision, "integer exact division")?;
    Ok(q)
}

/// Non-negative gcd; `gcd(0, 0) = 0`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn igcd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::gcd(a, b))?;
    Ok(a.gcd(b))
}

/// `base^e`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn ipow(ctx: &mut Ctx, base: &BigInt, e: u64) -> Res<BigInt> {
    // 0, 1 and −1 stay one word whatever the exponent (TypeScript's loop squares them in constant size); the size bound
    // e·bits(base) would stop on a huge exponent that TypeScript answers. Charged as e = 1, the same for e ≤ 64.
    if base.bit_len() <= 1 {
        ctx.charge(cost::pow(base, e.min(1)))?;
        // b⁰ = 1 and (−1)^even = 1; otherwise b itself.
        return Ok(if e == 0 || (base.is_negative() && e.is_multiple_of(2)) {
            BigInt::ONE
        } else {
            base.clone()
        });
    }
    ctx.charge(cost::pow(base, e))?;
    Ok(base.pow(e))
}

/// `⌊√n⌋` of a non-negative integer.
#[cfg_attr(feature = "profile", track_caller)]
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
#[cfg_attr(feature = "profile", track_caller)]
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
#[cfg_attr(feature = "profile", track_caller)]
pub fn iroot(ctx: &mut Ctx, n: &BigInt, k: u64) -> Res<BigInt> {
    demand(!n.is_negative(), Code::InvalidInput, "root of a negative integer")?;
    demand(k >= 1, Code::InvalidInput, "root index")?;
    ctx.charge(cost::nth_root(n, k))?;
    // As TypeScript, without verifying: n itself for k = 1 or n < 2, and 1 when 2 ≤ n < 2^bits ≤ 2^k (verifying would
    // build 2^k, which for a huge k does not fit in memory).
    if k == 1 || *n < BigInt::from(2) {
        return Ok(n.clone());
    }
    if k >= bit_length(n) {
        return Ok(BigInt::ONE);
    }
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
#[cfg_attr(feature = "profile", track_caller)]
pub fn perfect_power(ctx: &mut Ctx, n: &BigInt) -> Res<(BigInt, u64)> {
    demand(*n >= BigInt::from(2), Code::InvalidInput, "perfect power of n < 2")?;
    ctx.charge(cost::perfect_power(n))?;
    n.perfect_power().ok_or(crate::core::execution::EqError {
        code: Code::InvalidInput,
        reason: "perfect power of n < 2",
    })
}
