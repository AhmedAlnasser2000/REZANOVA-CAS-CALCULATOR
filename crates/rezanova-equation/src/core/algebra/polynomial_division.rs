// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomial division, contents and primitive parts (port of `algebra/polynomial-division.ts`). Every result is
//! checked by multiplying back, as in TypeScript.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{Domain, QQ, ZZ};
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, Ctx, Res, demand};

#[cfg_attr(feature = "profile", track_caller)]
fn check_division<D: Domain>(ctx: &mut Ctx, lhs: &[D::E], b: &[D::E], q: &[D::E], r: &[D::E]) -> Res<()> {
    let qb = poly::mul::<D>(ctx, q, b)?;
    let back = poly::add::<D>(ctx, &qb, r)?;
    demand(
        poly::equal::<D>(ctx, lhs, &back)?,
        Code::VerificationFailed,
        "division identity",
    )?;
    demand(
        poly::degree(r) < poly::degree(b),
        Code::VerificationFailed,
        "remainder degree",
    )
}

/// A quotient and remainder.
pub type QuotRem<E> = (Vec<E>, Vec<E>);
/// A pseudo-quotient, pseudo-remainder and the multiplier `lc(b)^(deg a − deg b + 1)`.
pub type PseudoQuotRem<E> = (Vec<E>, Vec<E>, E);

/// Division with remainder over a field: `a = q·b + r`, `deg r < deg b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn divide_with_remainder<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<QuotRem<D::E>> {
    demand(
        D::IS_FIELD,
        Code::DomainMismatch,
        "division with remainder needs a field",
    )?;
    demand(!b.is_empty(), Code::DivisionByZero, "polynomial division")?;
    let db = b.len() - 1;
    let lead = poly::leading(b)?;
    let inv_lead = D::inverse(ctx, &lead)?;
    let mut r = a.to_vec();
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let q_len = r.len().saturating_sub(db);
    ctx.allocate((q_len + r.len()) as u64)?;
    let mut q = vec![zero; q_len];
    if r.len() > db {
        for k in (db..r.len()).rev() {
            if D::is_zero(ctx, &r[k])? {
                continue;
            }
            let c = D::mul(ctx, &r[k], &inv_lead)?;
            for j in 0..=db {
                let p = D::mul(ctx, &c, &b[j])?;
                r[k - db + j] = D::sub(ctx, &r[k - db + j], &p)?;
            }
            q[k - db] = c;
        }
    }
    let quotient = poly::make::<D>(ctx, q)?;
    let rest: Vec<D::E> = r.iter().take(db).cloned().collect();
    for c in r.iter().skip(db) {
        demand(D::is_zero(ctx, c)?, Code::VerificationFailed, "division leftover")?;
    }
    let remainder = poly::make::<D>(ctx, rest)?;
    check_division::<D>(ctx, a, b, &quotient, &remainder)?;
    Ok((quotient, remainder))
}

/// Pseudo-division: `lc(b)^(deg a − deg b + 1)·a = q·b + r`, `deg r < deg b`. Returns `(q, r, multiplier)`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn pseudo_divide<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<PseudoQuotRem<D::E>> {
    demand(!b.is_empty(), Code::DivisionByZero, "pseudo-division")?;
    let (da, db) = (poly::degree(a), poly::degree(b));
    let lb = poly::leading(b)?;
    let steps = (da - db + 1).max(0) as u64;
    let mut multiplier = D::from_int(ctx, &BigInt::ONE)?;
    for _ in 0..steps {
        multiplier = D::mul(ctx, &multiplier, &lb)?;
    }
    // Cohen, Algorithm 3.1.2: each step multiplies by lc(b) once; the unused multiplications come at the end.
    let mut r = a.to_vec();
    let mut q: Vec<D::E> = Vec::new();
    let mut e = steps as i64;
    while !r.is_empty() && poly::degree(&r) >= db {
        let lr = poly::leading(&r)?;
        let term = poly::monomial::<D>(ctx, lr, (poly::degree(&r) - db) as usize)?;
        let qs = poly::scale::<D>(ctx, &q, &lb)?;
        q = poly::add::<D>(ctx, &qs, &term)?;
        let rs = poly::scale::<D>(ctx, &r, &lb)?;
        let tb = poly::mul::<D>(ctx, &term, b)?;
        r = poly::sub::<D>(ctx, &rs, &tb)?;
        e -= 1;
    }
    let mut rest = D::from_int(ctx, &BigInt::ONE)?;
    while e > 0 {
        rest = D::mul(ctx, &rest, &lb)?;
        e -= 1;
    }
    let q = poly::scale::<D>(ctx, &q, &rest)?;
    let r = poly::scale::<D>(ctx, &r, &rest)?;
    let lhs = poly::scale::<D>(ctx, a, &multiplier)?;
    check_division::<D>(ctx, &lhs, b, &q, &r)?;
    Ok((q, r, multiplier))
}

/// The exact quotient `a / b`; a nonzero remainder is `NonexactDivision`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn exact_quotient<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    demand(!b.is_empty(), Code::DivisionByZero, "exact polynomial division")?;
    let db = b.len() - 1;
    let lb = poly::leading(b)?;
    let mut r = a.to_vec();
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let q_len = r.len().saturating_sub(db);
    ctx.allocate((q_len + r.len()) as u64)?;
    let mut q = vec![zero; q_len];
    if r.len() > db {
        for k in (db..r.len()).rev() {
            if D::is_zero(ctx, &r[k])? {
                continue;
            }
            let c = D::exact_div(ctx, &r[k], &lb)?;
            for j in 0..=db {
                let p = D::mul(ctx, &c, &b[j])?;
                r[k - db + j] = D::sub(ctx, &r[k - db + j], &p)?;
            }
            q[k - db] = c;
        }
    }
    for c in &r {
        demand(D::is_zero(ctx, c)?, Code::NonexactDivision, "polynomial exact division")?;
    }
    let quotient = poly::make::<D>(ctx, q)?;
    let back = poly::mul::<D>(ctx, &quotient, b)?;
    demand(
        poly::equal::<D>(ctx, &back, a)?,
        Code::VerificationFailed,
        "exact quotient identity",
    )?;
    Ok(quotient)
}

/// Whether `b` (nonzero) divides `a` exactly.
#[cfg_attr(feature = "profile", track_caller)]
pub fn divides<D: Domain>(ctx: &mut Ctx, b: &[D::E], a: &[D::E]) -> Res<bool> {
    match exact_quotient::<D>(ctx, a, b) {
        Ok(_) => Ok(true),
        Err(e) if e.code == Code::NonexactDivision => Ok(false),
        Err(e) => Err(e),
    }
}

/// Non-negative integer content of a ℤ[x] polynomial; `content(0) = 0`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn integer_content(ctx: &mut Ctx, a: &[BigInt]) -> Res<BigInt> {
    ctx.tick(1)?;
    let mut g = BigInt::ZERO;
    for c in a {
        g = igcd(ctx, &g, c)?;
        if g.is_one() {
            break;
        }
    }
    Ok(g)
}

/// The primitive part with a positive leading coefficient; zero stays zero.
#[cfg_attr(feature = "profile", track_caller)]
pub fn primitive_part(ctx: &mut Ctx, a: &[BigInt]) -> Res<Vec<BigInt>> {
    let g = integer_content(ctx, a)?;
    if g.is_zero() {
        return Ok(a.to_vec());
    }
    let divisor = if poly::leading(a)?.is_negative() { -g } else { g };
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        out.push(iexact(ctx, c, &divisor)?);
    }
    poly::make::<ZZ>(ctx, out)
}

/// `a = content · primitive` with a primitive ℤ[x] part of positive leading coefficient; zero gives `(0, 0)`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn rational_to_primitive(ctx: &mut Ctx, a: &[Rational]) -> Res<(Rational, Vec<BigInt>)> {
    ctx.tick(1)?;
    if a.is_empty() {
        return Ok((rational(ctx, BigInt::ZERO, BigInt::ONE)?, Vec::new()));
    }
    let mut lcm = BigInt::ONE;
    for c in a {
        let p = imul(ctx, &lcm, &c.den)?;
        let g = igcd(ctx, &lcm, &c.den)?;
        lcm = iexact(ctx, &p, &g)?;
    }
    let mut ints = Vec::with_capacity(a.len());
    for c in a {
        let m = iexact(ctx, &lcm, &c.den)?;
        ints.push(imul(ctx, &c.num, &m)?);
    }
    let ints = poly::make::<ZZ>(ctx, ints)?;
    let primitive = primitive_part(ctx, &ints)?;
    let content = integer_content(ctx, &ints)?;
    let g = if poly::leading(&ints)?.is_negative() {
        -content
    } else {
        content
    };
    let content = rational(ctx, g, lcm)?;
    Ok((content, primitive))
}

/// A ℤ[x] polynomial as a ℚ[x] polynomial.
#[cfg_attr(feature = "profile", track_caller)]
pub fn integer_to_rational(ctx: &mut Ctx, a: &[BigInt]) -> Res<Vec<Rational>> {
    ctx.tick(1)?;
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        out.push(rational(ctx, c.clone(), BigInt::ONE)?);
    }
    poly::make::<QQ>(ctx, out)
}

/// The monic associate over a field; zero stays zero.
#[cfg_attr(feature = "profile", track_caller)]
pub fn monic<D: Domain>(ctx: &mut Ctx, a: &[D::E]) -> Res<Vec<D::E>> {
    demand(D::IS_FIELD, Code::DomainMismatch, "monic needs a field")?;
    if a.is_empty() {
        return Ok(Vec::new());
    }
    let lead = poly::leading(a)?;
    let inv = D::inverse(ctx, &lead)?;
    poly::scale::<D>(ctx, a, &inv)
}
