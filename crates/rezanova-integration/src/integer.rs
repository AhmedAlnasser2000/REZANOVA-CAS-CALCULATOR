// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: metered big-integer operations. Each charges `rezanova-bigint`'s size-based cost model, then runs
//! (the TypeScript kernel's `ExecutionContext` integer methods, without its integer-size cap).

use alloc::string::String;

use rezanova_bigint::{BigInt, cost};

use crate::execution::{Code, Ctx, Res, demand};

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

/// `−a`.
pub fn ineg(ctx: &mut Ctx, a: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::add(a, &BigInt::ZERO))?;
    Ok(-a)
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

/// The quotient of `a / b`, truncated toward zero (JavaScript's BigInt `/`).
pub fn iquot(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    demand(!b.is_zero(), Code::DivisionByZero, "integer quotient")?;
    ctx.charge(cost::div_rem(a, b))?;
    Ok(a.div_rem_trunc(b).0)
}

/// The remainder of `a / b`, with the sign of `a` (JavaScript's BigInt `%`).
pub fn irem(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    demand(!b.is_zero(), Code::DivisionByZero, "integer remainder")?;
    ctx.charge(cost::div_rem(a, b))?;
    Ok(a.div_rem_trunc(b).1)
}

/// `a / b` when `b` divides `a`; otherwise a nonexact-division failure.
pub fn iexact(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    demand(!b.is_zero(), Code::DivisionByZero, "integer exact division")?;
    ctx.charge(cost::div_rem(a, b))?;
    let (q, r) = a.div_rem_trunc(b);
    demand(r.is_zero(), Code::NonexactDivision, "integer exact division")?;
    Ok(q)
}

/// The non-negative greatest common divisor of `a` and `b` (zero only when both are zero).
pub fn igcd(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    ctx.charge(cost::gcd(a, b))?;
    Ok(a.gcd(b))
}

/// `a^e`.
pub fn ipow(ctx: &mut Ctx, a: &BigInt, e: u64) -> Res<BigInt> {
    ctx.charge(cost::pow(a, e))?;
    Ok(a.pow(e))
}

/// Reads canonical decimal integer text: an optional `-`, no leading zeros, no `-0`.
pub fn iparse(ctx: &mut Ctx, text: &str) -> Res<BigInt> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    let canonical = !digits.is_empty()
        && digits.bytes().all(|c| c.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && text != "-0";
    demand(canonical, Code::InvalidInput, "invalid integer text")?;
    ctx.charge(cost::from_decimal(digits.len() as u64))?;
    BigInt::from_str_decimal(text).map_err(|_| crate::execution::Error {
        code: Code::InvalidInput,
        reason: String::from("invalid integer text"),
    })
}

/// Canonical decimal text of `a`.
pub fn itext(ctx: &mut Ctx, a: &BigInt) -> Res<String> {
    ctx.charge(cost::to_decimal(a))?;
    Ok(a.to_string_decimal())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;

    fn ctx() -> Ctx {
        Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        })
    }

    fn n(v: i64) -> BigInt {
        BigInt::from(v)
    }

    #[test]
    fn truncated_division_matches_javascript() {
        let c = &mut ctx();
        assert_eq!(iquot(c, &n(-7), &n(2)).unwrap(), n(-3));
        assert_eq!(irem(c, &n(-7), &n(2)).unwrap(), n(-1));
        assert_eq!(irem(c, &n(7), &n(-2)).unwrap(), n(1));
        assert_eq!(iquot(c, &n(1), &n(0)).unwrap_err().code, Code::DivisionByZero);
    }

    #[test]
    fn gcd_exact_and_text() {
        let c = &mut ctx();
        assert_eq!(igcd(c, &n(-12), &n(18)).unwrap(), n(6));
        assert_eq!(igcd(c, &n(0), &n(0)).unwrap(), n(0));
        assert_eq!(iexact(c, &n(12), &n(-4)).unwrap(), n(-3));
        assert_eq!(iexact(c, &n(12), &n(5)).unwrap_err().code, Code::NonexactDivision);
        assert_eq!(iparse(c, "-120").unwrap(), n(-120));
        for bad in ["", "-", "-0", "007", "1.5", "+3"] {
            assert_eq!(iparse(c, bad).unwrap_err().code, Code::InvalidInput, "{bad}");
        }
        let p = ipow(c, &n(-2), 65).unwrap();
        assert_eq!(itext(c, &p).unwrap(), "-36893488147419103232");
    }
}
