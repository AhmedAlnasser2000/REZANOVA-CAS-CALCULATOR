// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2 (9A G1): coprime bases of positive integers by factor refinement, with no integer factoring, for the
//! logarithms of positive rationals.
//!
//! **The base.** A coprime base of a finite set S of integers above 1 is a set B of pairwise coprime integers above 1
//! with every element of S a product of powers of elements of B (Bernstein, "Factoring into coprimes in essentially
//! linear time", J. Algorithms 54, 2005, §1). The exponents of an integer over B are unique (Bernstein, Thm 6.7), so
//! B is multiplicatively independent and the real logarithms of its elements are linearly independent over Q: a
//! relation Σ mᵢ·log bᵢ = 0 gives Π bᵢ^{mᵢ} = 1, and uniqueness makes every mᵢ zero.
//!
//! **The refinement** (Bach, Driscoll and Shallit, "Factor refinement", SODA 1990, Algorithm Refine and
//! Augment-Refinement): a new element x is compared with the base; when gcd(b, x) = g > 1, b leaves the base and
//! g, b/g and x/g are inserted in turn, 1s dropped. Each split divides the product of all elements in play by g, so
//! it stops; every element is a product of the final base's elements, and every element ever made is a gcd or exact
//! quotient of earlier ones, so the result lies in the closure of S under products, exact quotients and gcds. A
//! coprime base inside that closure is Bernstein's natural coprime base cb S, the only one there (Thm 7.3): the base
//! is canonical, whatever the inputs' order (Bach–Driscoll–Shallit, Thm 3). Each element is then replaced by its
//! root when it is a perfect power (Bernstein's remark on readable bases; 8 → 2): roots of pairwise coprime integers
//! are pairwise coprime and still cover the inputs, so log 4 = 2·log 2 even when log 2 is not asked for, and the base
//! stays a function of S alone. Only gcds, exact divisions and integer roots run, so an
//! unfactored 200-digit semiprime simply stays one element. The cost is quadratic in the total bit length, that of
//! one gcd (Bach–Driscoll–Shallit, Thm 9–10); Bernstein's essentially linear algorithm waits until inputs need it.
//!
//! **The certificate** is the base itself and each input's exponents: [`verify_base`] checks the base's pairwise
//! gcds, [`verify_exponents`] multiplies each input back exactly. Neither calls a producer.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::integer::{iexact, igcd, imul, ipow};

/// The natural coprime base of `inputs` (each a positive integer; 1s are ignored), sorted ascending. A producer:
/// [`verify_base`] and [`verify_exponents`] check its use.
pub fn refine(ctx: &mut Ctx, inputs: &[BigInt]) -> Res<Vec<BigInt>> {
    ctx.producer("coprime_refine")?;
    let mut base: Vec<BigInt> = Vec::new();
    for n in inputs {
        demand(n.is_positive(), Code::InvalidInput, "coprime base input")?;
        let mut pending = Vec::from([n.clone()]);
        while let Some(x) = pending.pop() {
            if x.is_one() {
                continue;
            }
            let mut split = None;
            for (j, b) in base.iter().enumerate() {
                let g = igcd(ctx, b, &x)?;
                if !g.is_one() {
                    split = Some((j, g));
                    break;
                }
            }
            let Some((j, g)) = split else {
                ctx.allocate(1)?;
                base.push(x);
                continue;
            };
            let b = base.swap_remove(j);
            pending.push(iexact(ctx, &b, &g)?);
            pending.push(iexact(ctx, &x, &g)?);
            pending.push(g);
        }
    }
    for b in base.iter_mut() {
        *b = primitive_root(ctx, b)?.0;
    }
    ctx.tick(base.len() as u64)?;
    base.sort();
    Ok(base)
}

/// (r, e) with b = r^e, e as large as possible, for b ≥ 2.
fn primitive_root(ctx: &mut Ctx, b: &BigInt) -> Res<(BigInt, u64)> {
    ctx.charge(rezanova_bigint::cost::perfect_power(b))?;
    match b.perfect_power() {
        Some(r) => Ok(r),
        None => crate::execution::fail(Code::InvalidInput, "perfect power of an integer below 2"),
    }
}

/// The exponents of `n` > 0 over a coprime base, or `None` when the base is not a base for n (Bernstein's Alg. 20.1
/// "proclaims failure"). Repeated exact division, so no search.
pub fn exponents(ctx: &mut Ctx, base: &[BigInt], n: &BigInt) -> Res<Option<Vec<u64>>> {
    demand(n.is_positive(), Code::InvalidInput, "coprime base factoring input")?;
    let mut rest = n.clone();
    let mut out = Vec::with_capacity(base.len());
    for b in base {
        demand(b > &BigInt::ONE, Code::InvalidInput, "coprime base element")?;
        let mut e = 0u64;
        loop {
            ctx.charge(rezanova_bigint::cost::div_rem(&rest, b))?;
            let (q, r) = rest.div_rem_trunc(b);
            if !r.is_zero() {
                break;
            }
            rest = q;
            e += 1;
        }
        out.push(e);
    }
    Ok(rest.is_one().then_some(out))
}

/// Fails unless `base` is a coprime base in [`refine`]'s canonical shape: strictly increasing integers above 1, none a
/// perfect power, pairwise coprime.
pub fn verify_base(ctx: &mut Ctx, base: &[BigInt]) -> Res<()> {
    for (i, b) in base.iter().enumerate() {
        demand(
            b > &BigInt::ONE,
            Code::VerificationFailed,
            "coprime base element above 1",
        )?;
        demand(
            primitive_root(ctx, b)?.1 == 1,
            Code::VerificationFailed,
            "coprime base element not a perfect power",
        )?;
        if i > 0 {
            demand(&base[i - 1] < b, Code::VerificationFailed, "coprime base order")?;
        }
        for c in &base[..i] {
            let g = igcd(ctx, b, c)?;
            demand(g.is_one(), Code::VerificationFailed, "coprime base pairwise gcd")?;
        }
    }
    Ok(())
}

/// Π bⱼ^{eⱼ} over the entries with eⱼ of the sign `positive` (|eⱼ| taken).
fn power_product(ctx: &mut Ctx, base: &[BigInt], e: &[BigInt], positive: bool) -> Res<BigInt> {
    let mut out = BigInt::ONE;
    for (b, x) in base.iter().zip(e) {
        if x.is_zero() || x.is_positive() != positive {
            continue;
        }
        let Some(k) = x.abs().to_u64() else {
            return crate::execution::fail(Code::VerificationFailed, "coprime base exponent size");
        };
        let p = ipow(ctx, b, k)?;
        out = imul(ctx, &out, &p)?;
    }
    Ok(out)
}

/// Fails unless num/den = Π bⱼ^{eⱼ} exactly (num, den > 0; the signed exponents over the base, in its order): the
/// products of the positive and negative powers are multiplied back.
pub fn verify_exponents(ctx: &mut Ctx, base: &[BigInt], num: &BigInt, den: &BigInt, e: &[BigInt]) -> Res<()> {
    demand(
        e.len() == base.len() && num.is_positive() && den.is_positive(),
        Code::VerificationFailed,
        "coprime base exponents shape",
    )?;
    let up = power_product(ctx, base, e, true)?;
    let down = power_product(ctx, base, e, false)?;
    let left = imul(ctx, num, &down)?;
    let right = imul(ctx, den, &up)?;
    demand(
        left == right,
        Code::VerificationFailed,
        "coprime base exponents multiplied back",
    )
}

#[cfg(test)]
mod tests;
