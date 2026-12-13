// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Resultants and the subresultant gcd (port of `algebra/subresultant.ts`): Cohen's Algorithms 3.3.7 and 3.3.1,
//! polynomial cost in the degrees, no determinant expansion.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{Domain, ZZ};
use crate::core::algebra::integer::{iexact, imul, ipow};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{
    exact_quotient, integer_content, primitive_part, pseudo_divide, rational_to_primitive,
};
use crate::core::algebra::rational::{Rational, r_from_integer, r_multiply};
use crate::core::execution::{Code, Ctx, Res, demand};

/// The resultant over ℤ by the subresultant algorithm (Cohen, Algorithm 3.3.7).
pub fn resultant_z(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<BigInt> {
    ctx.tick(2)?;
    if a.is_empty() || b.is_empty() {
        return Ok(BigInt::ZERO);
    }
    let (mut aa, mut bb) = (a.to_vec(), b.to_vec());
    let mut s = BigInt::ONE;
    if poly::degree(&aa) < poly::degree(&bb) {
        std::mem::swap(&mut aa, &mut bb);
        if (poly::degree(&aa) * poly::degree(&bb)) % 2 == 1 {
            s = -&s;
        }
    }
    let (da0, db0) = (poly::degree(&aa) as u64, poly::degree(&bb) as u64);
    if db0 == 0 {
        let lb = poly::leading(&bb)?;
        let p = ipow(ctx, &lb, da0)?;
        return imul(ctx, &s, &p);
    }
    let ca = integer_content(ctx, &aa)?;
    let cb = integer_content(ctx, &bb)?;
    aa = poly::divide_scalar::<ZZ>(ctx, &aa, &ca)?;
    bb = poly::divide_scalar::<ZZ>(ctx, &bb, &cb)?;
    let pa = ipow(ctx, &ca, db0)?;
    let pb = ipow(ctx, &cb, da0)?;
    let t = imul(ctx, &pa, &pb)?;
    let (mut g, mut h) = (BigInt::ONE, BigInt::ONE);
    loop {
        ctx.tick(1)?;
        let (d_a, d_b) = (poly::degree(&aa), poly::degree(&bb));
        let delta = (d_a - d_b) as u64;
        if d_a % 2 == 1 && d_b % 2 == 1 {
            s = -&s;
        }
        let r = pseudo_divide::<ZZ>(ctx, &aa, &bb)?.1;
        aa = bb;
        if r.is_empty() {
            return Ok(BigInt::ZERO);
        }
        let hd = ipow(ctx, &h, delta)?;
        let divisor = imul(ctx, &g, &hd)?;
        bb = poly::divide_scalar::<ZZ>(ctx, &r, &divisor)?;
        g = poly::leading(&aa)?;
        h = next_h(ctx, &h, &g, delta)?;
        if poly::degree(&bb) == 0 {
            let da2 = poly::degree(&aa) as u64;
            let lb = poly::leading(&bb)?;
            let num = ipow(ctx, &lb, da2)?;
            let den = ipow(ctx, &h, da2 - 1)?;
            let h_final = iexact(ctx, &num, &den)?;
            let st = imul(ctx, &s, &t)?;
            return imul(ctx, &st, &h_final);
        }
    }
}

/// The resultant over ℚ through primitive integer parts: `res(cA, dB) = c^deg B · d^deg A · res(A, B)`.
pub fn resultant_q(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Rational> {
    ctx.tick(2)?;
    if a.is_empty() || b.is_empty() {
        return r_from_integer(ctx, &BigInt::ZERO);
    }
    let (ca, pa) = rational_to_primitive(ctx, a)?;
    let (cb, pb) = rational_to_primitive(ctx, b)?;
    let (da, db) = (poly::degree(a), poly::degree(b));
    let r = resultant_z(ctx, &pa, &pb)?;
    let mut out = r_from_integer(ctx, &r)?;
    for _ in 0..db {
        out = r_multiply(ctx, &out, &ca)?;
    }
    for _ in 0..da {
        out = r_multiply(ctx, &out, &cb)?;
    }
    Ok(out)
}

/// Checks that `g` divides both inputs.
pub fn check_common_divisor<D: Domain>(ctx: &mut Ctx, g: &[D::E], a: &[D::E], b: &[D::E]) -> Res<()> {
    if g.is_empty() {
        return demand(a.is_empty() && b.is_empty(), Code::VerificationFailed, "zero gcd");
    }
    exact_quotient::<D>(ctx, a, g)?;
    exact_quotient::<D>(ctx, b, g)?;
    Ok(())
}

/// `h^(1−δ)·g^δ` for `δ ≥ 0`, exactly in ℤ.
fn next_h(ctx: &mut Ctx, h: &BigInt, g: &BigInt, delta: u64) -> Res<BigInt> {
    match delta {
        0 => Ok(h.clone()),
        1 => Ok(g.clone()),
        _ => {
            let gd = ipow(ctx, g, delta)?;
            let hd = ipow(ctx, h, delta - 1)?;
            iexact(ctx, &gd, &hd)
        }
    }
}

fn gcd_big(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let (mut a, mut b) = (a.clone(), b.clone());
    while !b.is_zero() {
        ctx.tick(1)?;
        let r = &a % &b;
        a = b;
        b = r;
    }
    Ok(a.abs())
}

fn primitive_times_content(ctx: &mut Ctx, a: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() {
        return Ok(Vec::new());
    }
    let pp = primitive_part(ctx, a)?;
    let c = integer_content(ctx, a)?;
    poly::scale::<ZZ>(ctx, &pp, &c)
}

/// The gcd in ℤ[x] by the primitive subresultant PRS (Cohen, Algorithm 3.3.1); positive leading coefficient.
pub fn subresultant_gcd_z(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() {
        return primitive_times_content(ctx, b);
    }
    if b.is_empty() {
        return primitive_times_content(ctx, a);
    }
    let (mut aa, mut bb) = (a.to_vec(), b.to_vec());
    if poly::degree(&aa) < poly::degree(&bb) {
        std::mem::swap(&mut aa, &mut bb);
    }
    let ca = integer_content(ctx, &aa)?;
    let cb = integer_content(ctx, &bb)?;
    let d = gcd_big(ctx, &ca, &cb)?;
    aa = primitive_part(ctx, &aa)?;
    bb = primitive_part(ctx, &bb)?;
    let (mut g, mut h) = (BigInt::ONE, BigInt::ONE);
    loop {
        ctx.tick(1)?;
        let delta = (poly::degree(&aa) - poly::degree(&bb)) as u64;
        let r = pseudo_divide::<ZZ>(ctx, &aa, &bb)?.1;
        if r.is_empty() {
            let pp = primitive_part(ctx, &bb)?;
            return poly::scale::<ZZ>(ctx, &pp, &d);
        }
        if poly::degree(&r) == 0 {
            return poly::make::<ZZ>(ctx, vec![d]);
        }
        aa = bb;
        let hd = ipow(ctx, &h, delta)?;
        let divisor = imul(ctx, &g, &hd)?;
        bb = poly::divide_scalar::<ZZ>(ctx, &r, &divisor)?;
        g = poly::leading(&aa)?;
        h = next_h(ctx, &h, &g, delta)?;
    }
}
