// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomial gcds (port of `algebra/polynomial-gcd.ts`): Brown's modular algorithm in ℤ[x] with the subresultant
//! PRS (`subresultant.rs`) as its complete fallback, monic gcds in ℚ[x], and the extended gcd in ℚ[x].

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{QQ, ZZ};
use crate::core::algebra::integer::igcd;
use crate::core::algebra::modular::{crt_combine, inv_mod, mul_mod, residue, sub_mod, symmetric, word_prime};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::{
    divide_with_remainder, divides, integer_content, integer_to_rational, monic, primitive_part, rational_to_primitive,
};
use crate::core::algebra::rational::{Rational, r_inverse};
use crate::core::algebra::subresultant::{check_common_divisor, subresultant_gcd_z};
use crate::core::execution::{Code, Ctx, Res, demand};

/// Monic gcd of residue vectors modulo a word prime.
fn gcd_mod_p(ctx: &mut Ctx, a: &[u64], b: &[u64], p: u64) -> Res<Vec<u64>> {
    fn trim(v: &mut Vec<u64>) {
        while v.last() == Some(&0) {
            v.pop();
        }
    }
    let (mut r0, mut r1) = (a.to_vec(), b.to_vec());
    trim(&mut r0);
    trim(&mut r1);
    while !r1.is_empty() {
        let inv = inv_mod(r1[r1.len() - 1], p)?;
        while r0.len() >= r1.len() {
            ctx.tick(r1.len() as u64)?;
            let c = mul_mod(r0[r0.len() - 1], inv, p);
            let shift = r0.len() - r1.len();
            for j in 0..r1.len() {
                r0[shift + j] = sub_mod(r0[shift + j], mul_mod(c, r1[j], p), p);
            }
            trim(&mut r0);
        }
        std::mem::swap(&mut r0, &mut r1);
    }
    if r0.is_empty() {
        return Ok(r0);
    }
    let inv = inv_mod(r0[r0.len() - 1], p)?;
    Ok(r0.iter().map(|&c| mul_mod(c, inv, p)).collect())
}

/// The gcd in ℤ[x] by Brown's modular algorithm, positive leading coefficient; verified by trial division.
pub fn gcd_z(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    if a.is_empty() || b.is_empty() {
        return subresultant_gcd_z(ctx, a, b);
    }
    let ca = integer_content(ctx, a)?;
    let cb = integer_content(ctx, b)?;
    let d = igcd(ctx, &ca, &cb)?;
    let pa = primitive_part(ctx, a)?;
    let pb = primitive_part(ctx, b)?;
    if poly::degree(&pa) == 0 || poly::degree(&pb) == 0 {
        return poly::make::<ZZ>(ctx, vec![d]);
    }
    let (lca, lcb) = (poly::leading(&pa)?, poly::leading(&pb)?);
    let gamma = igcd(ctx, &lca, &lcb)?;
    let mut modulus = BigInt::ONE;
    let mut accumulated: Vec<BigInt> = Vec::new();
    let mut best_degree = usize::MAX;
    let mut previous: Option<Vec<BigInt>> = None;
    let mut index = 0;
    while let Some(p) = word_prime(ctx, index)? {
        index += 1;
        if residue(ctx, &lca, p)? == 0 || residue(ctx, &lcb, p)? == 0 {
            continue;
        }
        let mut ra = Vec::with_capacity(pa.len());
        for c in &pa {
            ra.push(residue(ctx, c, p)?);
        }
        let mut rb = Vec::with_capacity(pb.len());
        for c in &pb {
            rb.push(residue(ctx, c, p)?);
        }
        let gp = gcd_mod_p(ctx, &ra, &rb, p)?;
        let e = gp.len() - 1;
        if e == 0 {
            return poly::make::<ZZ>(ctx, vec![d]);
        }
        if e > best_degree {
            continue;
        }
        let gr = residue(ctx, &gamma, p)?;
        let scaled: Vec<u64> = gp.iter().map(|&c| mul_mod(c, gr, p)).collect();
        if e < best_degree {
            best_degree = e;
            modulus = BigInt::from(p);
            accumulated = scaled.iter().map(|&c| BigInt::from(c)).collect();
            previous = None;
        } else {
            let mut next = Vec::with_capacity(accumulated.len());
            for (i, c) in accumulated.iter().enumerate() {
                next.push(crt_combine(ctx, c, &modulus, scaled[i], p)?);
            }
            accumulated = next;
            modulus = &modulus * &BigInt::from(p);
        }
        let mut lifted = Vec::with_capacity(accumulated.len());
        for c in &accumulated {
            lifted.push(symmetric(ctx, c, &modulus)?);
        }
        let stable = previous.as_ref() == Some(&lifted);
        previous = Some(lifted.clone());
        if !stable {
            continue;
        }
        let made = poly::make::<ZZ>(ctx, lifted)?;
        let candidate = primitive_part(ctx, &made)?;
        if divides::<ZZ>(ctx, &candidate, &pa)? && divides::<ZZ>(ctx, &candidate, &pb)? {
            let result = poly::scale::<ZZ>(ctx, &candidate, &d)?;
            check_common_divisor::<ZZ>(ctx, &result, a, b)?;
            return Ok(result);
        }
    }
    subresultant_gcd_z(ctx, a, b)
}

/// The monic gcd in ℚ[x]; `gcd(0, 0) = 0`. Verified as a common divisor.
pub fn gcd_q(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Vec<Rational>> {
    if a.is_empty() && b.is_empty() {
        return Ok(Vec::new());
    }
    if a.is_empty() {
        return monic::<QQ>(ctx, b);
    }
    if b.is_empty() {
        return monic::<QQ>(ctx, a);
    }
    let (_, za) = rational_to_primitive(ctx, a)?;
    let (_, zb) = rational_to_primitive(ctx, b)?;
    let g = gcd_z(ctx, &za, &zb)?;
    let gq = integer_to_rational(ctx, &g)?;
    let result = monic::<QQ>(ctx, &gq)?;
    check_common_divisor::<QQ>(ctx, &result, a, b)?;
    Ok(result)
}

/// An extended gcd `s·a + t·b = gcd` (monic, or zero).
#[derive(Clone, Debug)]
pub struct ExtendedGcd {
    /// The gcd.
    pub gcd: Vec<Rational>,
    /// The cofactor of `a`.
    pub s: Vec<Rational>,
    /// The cofactor of `b`.
    pub t: Vec<Rational>,
}

/// `s·a + t·b = gcd` (monic) over ℚ[x] by the Euclidean algorithm, checked before return.
pub fn extended_gcd_q(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<ExtendedGcd> {
    let (mut r0, mut r1) = (a.to_vec(), b.to_vec());
    let (mut s0, mut s1) = (poly::one::<QQ>(ctx)?, poly::zero::<QQ>(ctx)?);
    let (mut t0, mut t1) = (poly::zero::<QQ>(ctx)?, poly::one::<QQ>(ctx)?);
    while !r1.is_empty() {
        let (quotient, remainder) = divide_with_remainder::<QQ>(ctx, &r0, &r1)?;
        r0 = std::mem::replace(&mut r1, remainder);
        let qs = poly::mul::<QQ>(ctx, &quotient, &s1)?;
        let ns = poly::sub::<QQ>(ctx, &s0, &qs)?;
        s0 = std::mem::replace(&mut s1, ns);
        let qt = poly::mul::<QQ>(ctx, &quotient, &t1)?;
        let nt = poly::sub::<QQ>(ctx, &t0, &qt)?;
        t0 = std::mem::replace(&mut t1, nt);
    }
    if !r0.is_empty() {
        let lead = poly::leading(&r0)?;
        let inv = r_inverse(ctx, &lead)?;
        r0 = poly::scale::<QQ>(ctx, &r0, &inv)?;
        s0 = poly::scale::<QQ>(ctx, &s0, &inv)?;
        t0 = poly::scale::<QQ>(ctx, &t0, &inv)?;
    }
    let sa = poly::mul::<QQ>(ctx, &s0, a)?;
    let tb = poly::mul::<QQ>(ctx, &t0, b)?;
    let sum = poly::add::<QQ>(ctx, &sa, &tb)?;
    demand(
        poly::equal::<QQ>(ctx, &sum, &r0)?,
        Code::VerificationFailed,
        "polynomial Bezout identity",
    )?;
    check_common_divisor::<QQ>(ctx, &r0, a, b)?;
    Ok(ExtendedGcd { gcd: r0, s: s0, t: t0 })
}
