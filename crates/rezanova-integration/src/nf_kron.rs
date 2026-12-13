// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L6 (PORT4 G2b): exact products of polynomials over Q and its simple extensions by Kronecker substitution (owner
//! decision, 2026-12-09).
//!
//! A polynomial over K = Q(α) = Q[t]/(m(t)) is cleared of denominators into one integer polynomial in (x, t) and a
//! common denominator. Its integer coefficients are packed into one big integer, t inner with 2d − 1 digit slots per
//! power of x (so the product's powers of t never reach the next power of x), each digit B bits wide with
//! 2^(B−1) larger than any coefficient of the product. One big-integer product (the crate's fast multiplication)
//! gives the product's evaluation at 2^B, which balanced-digit unpacking turns back into the integer polynomial. Each
//! power of x is then reduced modulo the integral form M = c·m of the defining polynomial by integer pseudo-division
//! with the fixed multiplier c^(d−1), and the denominators are combined once. No rational is normalized until the end,
//! and [`is_product`] compares by cross-multiplication without normalizing at all.
//!
//! The values are exact and unique, so they are what PORT1's coefficient-by-coefficient arithmetic gives
//! ([`crate::poly::PolyRing::mul`]), which towers of height two or more still use.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicField};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{RationalField, Ring};
use crate::integer::{iadd, igcd, imul, iquot, isub};
use crate::poly::Poly;
use crate::rational::Rational;

/// A polynomial over Q(α) as `num(x, t) / den`: `num[i][j]` is the integer coefficient of x^i t^j.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Cleared {
    num: Vec<Vec<BigInt>>,
    den: BigInt,
}

/// The field's defining polynomial in integral form: M = c·m, with lc(M) = c.
struct Integral {
    /// d = deg m (1 for Q, with m = t).
    degree: usize,
    /// M's coefficients from t⁰ to t^d.
    m: Vec<BigInt>,
}

/// The rational values of an element of height h ≤ 1, from t⁰ upward.
fn values(k: &AlgebraicField<'_, RationalField>, a: &Alg<Rational>) -> Res<Vec<Rational>> {
    match a {
        Alg::Base(q) if k.h == 0 => Ok(vec![q.clone()]),
        Alg::Ext(p) if k.h == 1 => p
            .coefficients()
            .iter()
            .map(|c| match c {
                Alg::Base(q) => Ok(q.clone()),
                Alg::Ext(_) => fail(Code::DomainMismatch, "algebraic element owner"),
            })
            .collect(),
        _ => fail(Code::DomainMismatch, "algebraic element owner"),
    }
}

/// lcm(a, b) for positive a, b.
fn lcm(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let g = igcd(ctx, a, b)?;
    let q = iquot(ctx, a, &g)?;
    imul(ctx, &q, b)
}

fn clear(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>, p: &Poly<Alg<Rational>>) -> Res<Cleared> {
    let rows: Vec<Vec<Rational>> = p.coefficients().iter().map(|c| values(k, c)).collect::<Res<_>>()?;
    let mut den = BigInt::ONE;
    for q in rows.iter().flatten() {
        if !q.denominator().is_one() {
            den = lcm(ctx, &den, q.denominator())?;
        }
    }
    let mut num = Vec::with_capacity(rows.len());
    for row in &rows {
        let mut out = Vec::with_capacity(row.len());
        for q in row {
            let scale = iquot(ctx, &den, q.denominator())?;
            out.push(imul(ctx, q.numerator(), &scale)?);
        }
        num.push(out);
    }
    Ok(Cleared { num, den })
}

fn integral(ctx: &mut Ctx, k: &AlgebraicField<'_, RationalField>) -> Res<Integral> {
    if k.h == 0 {
        return Ok(Integral {
            degree: 1,
            m: vec![BigInt::ZERO, BigInt::ONE],
        });
    }
    let modulus = k.modulus()?;
    let ms: Vec<Rational> = modulus
        .coefficients()
        .iter()
        .map(|c| values(&k.tower.field(0)?, c).map(|v| v[0].clone()))
        .collect::<Res<_>>()?;
    let mut c = BigInt::ONE;
    for q in &ms {
        if !q.denominator().is_one() {
            c = lcm(ctx, &c, q.denominator())?;
        }
    }
    let mut m = Vec::with_capacity(ms.len());
    for q in &ms {
        let scale = iquot(ctx, &c, q.denominator())?;
        m.push(imul(ctx, q.numerator(), &scale)?);
    }
    Ok(Integral {
        degree: ms.len() - 1,
        m,
    })
}

/// The largest bit length of the coefficients.
fn bits(p: &Cleared) -> u64 {
    p.num.iter().flatten().map(BigInt::bit_len).max().unwrap_or(0)
}

/// Σ c_ij 2^(B·(i·slots + j)), as one integer.
fn pack(ctx: &mut Ctx, p: &Cleared, slots: usize, width: usize) -> Res<BigInt> {
    let total = p.num.len() * slots * width;
    ctx.allocate((2 * total / 8) as u64 + 2)?;
    let (mut positive, mut negative) = (vec![0u8; total], vec![0u8; total]);
    for (i, row) in p.num.iter().enumerate() {
        for (j, c) in row.iter().enumerate() {
            ctx.tick(1)?;
            let (neg, bytes) = c.to_le_bytes();
            let at = (i * slots + j) * width;
            let target = if neg { &mut negative } else { &mut positive };
            target[at..at + bytes.len()].copy_from_slice(&bytes);
        }
    }
    let (positive, negative) = (
        BigInt::from_le_bytes(false, &positive),
        BigInt::from_le_bytes(false, &negative),
    );
    isub(ctx, &positive, &negative)
}

/// The balanced digits of `v` in base 2^(8·width): `count` of them, each in (−2^(B−1), 2^(B−1)].
fn unpack(ctx: &mut Ctx, v: &BigInt, count: usize, width: usize) -> Res<Vec<BigInt>> {
    let (negative, bytes) = v.to_le_bytes();
    ctx.allocate(count as u64)?;
    let base = BigInt::ONE.shl(8 * width as u64);
    let half = BigInt::ONE.shl(8 * width as u64 - 1);
    let mut out = Vec::with_capacity(count);
    let mut carry = false;
    for k in 0..count {
        ctx.tick(1)?;
        let start = (k * width).min(bytes.len());
        let end = ((k + 1) * width).min(bytes.len());
        let mut digit = BigInt::from_le_bytes(false, &bytes[start..end]);
        if carry {
            digit = iadd(ctx, &digit, &BigInt::ONE)?;
        }
        carry = digit >= half;
        if carry {
            digit = isub(ctx, &digit, &base)?;
        }
        out.push(if negative { -&digit } else { digit });
    }
    demand(
        !carry && count * width >= bytes.len(),
        Code::VerificationFailed,
        "Kronecker digit coverage",
    )?;
    Ok(out)
}

/// num_a · num_b in Z[x, t], unreduced: rows of 2d − 1 coefficients.
fn product(ctx: &mut Ctx, a: &Cleared, b: &Cleared, d: usize) -> Res<Vec<Vec<BigInt>>> {
    if a.num.is_empty() || b.num.is_empty() {
        return Ok(Vec::new());
    }
    let slots = 2 * d - 1;
    let terms = a.num.len().min(b.num.len()) * d;
    // 2^(B−1) > |coefficient| ≤ terms · 2^(bits(a) + bits(b)).
    let bound = bits(a) + bits(b) + u64::BITS as u64 - (terms as u64).leading_zeros() as u64 + 1;
    let width = bound.div_ceil(8) as usize;
    let (pa, pb) = (pack(ctx, a, slots, width)?, pack(ctx, b, slots, width)?);
    let v = imul(ctx, &pa, &pb)?;
    let rows = a.num.len() + b.num.len() - 1;
    let flat = unpack(ctx, &v, rows * slots, width)?;
    Ok(flat.chunks(slots).map(<[BigInt]>::to_vec).collect())
}

/// `c^(d−1) · p mod M` for p of degree ≤ 2d − 2 (integer pseudo-division with a fixed multiplier).
fn reduce(ctx: &mut Ctx, p: &[BigInt], m: &Integral) -> Res<Vec<BigInt>> {
    let d = m.degree;
    let c = &m.m[d];
    let mut r: Vec<BigInt> = Vec::with_capacity(p.len());
    // Multiply by c^(d−1) as the steps go: each step multiplies the remainder by c once.
    let steps = p.len().saturating_sub(d);
    let mut acc = p.to_vec();
    for step in 0..steps {
        let top_index = acc.len() - 1 - step;
        let top = acc[top_index].clone();
        for (i, slot) in acc.iter_mut().enumerate().take(top_index) {
            ctx.tick(1)?;
            *slot = imul(ctx, slot, c)?;
            let offset = top_index - d;
            if i >= offset {
                let t = imul(ctx, &top, &m.m[i - offset])?;
                *slot = isub(ctx, slot, &t)?;
            }
        }
        acc[top_index] = BigInt::ZERO;
    }
    // Pad the multiplier to c^(d−1) for every power of x.
    let missing = (d - 1).saturating_sub(steps);
    let mut scale = BigInt::ONE;
    for _ in 0..missing {
        scale = imul(ctx, &scale, c)?;
    }
    for v in acc.into_iter().take(d) {
        r.push(if missing == 0 { v } else { imul(ctx, &v, &scale)? });
    }
    r.resize(d, BigInt::ZERO);
    Ok(r)
}

/// The product's integer rows reduced modulo M, over the denominator den_a · den_b · c^(d−1).
fn reduced(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<(Vec<Vec<BigInt>>, BigInt)> {
    let m = integral(ctx, k)?;
    let (ca, cb) = (clear(ctx, k, a)?, clear(ctx, k, b)?);
    let rows = product(ctx, &ca, &cb, m.degree)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        out.push(reduce(ctx, row, &m)?);
    }
    let mut den = imul(ctx, &ca.den, &cb.den)?;
    for _ in 1..m.degree {
        den = imul(ctx, &den, &m.m[m.degree])?;
    }
    Ok((out, den))
}

/// Whether Kronecker substitution applies: Q or a simple extension of Q.
pub fn applies(k: &AlgebraicField<'_, RationalField>) -> bool {
    k.h <= 1
}

/// `a · b` over Q or a simple extension of Q (the same value as [`crate::poly::PolyRing::mul`]).
pub fn multiply(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    a: &Poly<Alg<Rational>>,
    b: &Poly<Alg<Rational>>,
) -> Res<Poly<Alg<Rational>>> {
    demand(applies(k), Code::DomainMismatch, "Kronecker product field")?;
    let reps = k.tower.ring(k.h, "x")?;
    if a.is_zero() || b.is_zero() {
        return Ok(reps.zero());
    }
    let (rows, den) = reduced(ctx, k, a, b)?;
    let mut coefficients = Vec::with_capacity(rows.len());
    for row in rows {
        let mut qs = Vec::with_capacity(row.len());
        for v in &row {
            qs.push(Alg::Base(Rational::new(ctx, v, &den)?));
        }
        coefficients.push(if k.h == 0 {
            qs.swap_remove(0)
        } else {
            let p = k.tower.ring(0, "t")?.make(ctx, qs)?;
            Alg::Ext(p)
        });
    }
    reps.make(ctx, coefficients)
}

/// Whether `g · q = a`, compared by cross-multiplication of integer forms (no fraction is normalized).
pub fn is_product(
    ctx: &mut Ctx,
    k: &AlgebraicField<'_, RationalField>,
    g: &Poly<Alg<Rational>>,
    q: &Poly<Alg<Rational>>,
    a: &Poly<Alg<Rational>>,
) -> Res<bool> {
    demand(applies(k), Code::DomainMismatch, "Kronecker product field")?;
    if g.is_zero() || q.is_zero() {
        return Ok(a.is_zero());
    }
    if a.degree() != g.degree() + q.degree() {
        return Ok(false);
    }
    let (rows, den) = reduced(ctx, k, g, q)?;
    let ca = clear(ctx, k, a)?;
    let d = rows.first().map_or(0, Vec::len);
    for (i, row) in rows.iter().enumerate() {
        for (j, v) in row.iter().enumerate().take(d) {
            let expected = ca.num.get(i).and_then(|r| r.get(j)).cloned().unwrap_or(BigInt::ZERO);
            let left = imul(ctx, v, &ca.den)?;
            let right = imul(ctx, &expected, &den)?;
            if left != right {
                return Ok(false);
            }
        }
        if ca.num.get(i).is_some_and(|r| r.len() > d) {
            return Ok(false);
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
