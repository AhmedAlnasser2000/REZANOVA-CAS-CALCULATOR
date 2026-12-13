// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Cyclotomic polynomials and Euler's totient, for exact roots of unity (port of `algebraic/cyclotomic.ts`).
//!
//! Φₘ for square-free m = p₁⋯pₖ is built by Φ_{mp}(x) = Φₘ(xᵖ)/Φₘ(x) (p ∤ m), and Φₙ(x) = Φ_{rad n}(x^{n/rad n}).
//! Every division is exact.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::ZZ;
use crate::core::algebra::integer::{idivmod, imul};
use crate::core::algebra::polynomial::{self as poly};
use crate::core::algebra::polynomial_division::exact_quotient;
use crate::core::execution::{Code, Ctx, Res, demand};

/// The distinct primes dividing `n ≥ 1`, by trial division under the budget.
pub fn prime_divisors(ctx: &mut Ctx, n: &BigInt) -> Res<Vec<BigInt>> {
    demand(*n >= BigInt::ONE, Code::InvalidInput, "prime divisors need n ≥ 1")?;
    let mut out = Vec::new();
    let mut m = n.clone();
    let mut p = BigInt::from(2);
    while &p * &p <= m {
        ctx.tick(1)?;
        if idivmod(ctx, &m, &p)?.1.is_zero() {
            out.push(p.clone());
            while idivmod(ctx, &m, &p)?.1.is_zero() {
                m = idivmod(ctx, &m, &p)?.0;
            }
        }
        p = if p == BigInt::from(2) {
            &p + &BigInt::ONE
        } else {
            &p + &BigInt::from(2)
        };
    }
    if m > BigInt::ONE {
        out.push(m);
    }
    Ok(out)
}

/// Euler's totient φ(n).
pub fn euler_phi(ctx: &mut Ctx, n: &BigInt) -> Res<BigInt> {
    let mut phi = n.clone();
    for p in prime_divisors(ctx, n)? {
        let q = idivmod(ctx, &phi, &p)?.0;
        phi = imul(ctx, &q, &(&p - &BigInt::ONE))?;
    }
    Ok(phi)
}

fn substitute_power(ctx: &mut Ctx, f: &[BigInt], k: usize) -> Res<Vec<BigInt>> {
    let len = (f.len() - 1) * k + 1;
    ctx.allocate(len as u64)?;
    let mut out = vec![BigInt::ZERO; len];
    for (i, v) in f.iter().enumerate() {
        out[i * k] = v.clone();
    }
    poly::make::<ZZ>(ctx, out)
}

/// A count as a machine integer, charged as TypeScript's `safe` (a value past 2^53 charges the whole budget).
fn safe(ctx: &mut Ctx, n: &BigInt) -> Res<usize> {
    let fits = n.to_u64().filter(|&v| v < (1u64 << 53));
    ctx.allocate(if fits.is_some() { 1 } else { (1u64 << 53) - 1 })?;
    Ok(fits.unwrap_or(0) as usize)
}

/// Φₙ over ℤ (`n ≥ 1`).
pub fn cyclotomic(ctx: &mut Ctx, n: &BigInt) -> Res<Vec<BigInt>> {
    let primes = prime_divisors(ctx, n)?;
    let mut f = poly::make::<ZZ>(ctx, vec![BigInt::from(-1), BigInt::ONE])?;
    let mut radical = BigInt::ONE;
    for p in &primes {
        let k = safe(ctx, p)?;
        let lifted = substitute_power(ctx, &f, k)?;
        f = exact_quotient::<ZZ>(ctx, &lifted, &f)?;
        radical = imul(ctx, &radical, p)?;
    }
    let q = idivmod(ctx, n, &radical)?.0;
    let k = safe(ctx, &q)?;
    substitute_power(ctx, &f, k)
}
