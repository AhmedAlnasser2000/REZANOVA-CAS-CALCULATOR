// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: Trager's method for factoring over a number field K = ℚ(θ) (Trager 1976; Cohen 1993 §3.6.2;
//! `docs/architecture/equation/w2-spec.md` §5.2). For a square-free monic f ∈ K[y] of degree n over a field of
//! degree d:
//!
//! 1. **The shift.** s = 0, 1, −1, 2, −2, … until the norm N = N(f(y − sθ)) is square-free over ℚ. A square-free
//!    reduction modulo a word prime that keeps N's degree proves it, since a square factor over ℚ would reduce to a
//!    square factor; when three primes fail, gcd(N, N′) over ℚ decides. A bad s makes two roots α + sσ(θ) of
//!    different conjugates f^σ collide, and each pair of conjugates and of roots fixes s, so at most C(d,2)·n² shifts
//!    are bad.
//! 2. **The factors.** N is factored over ℚ (`factor_q`, which takes W2a's large path when N has many modular
//!    factors). For each irreducible Nᵢ, gᵢ = gcd(f(y − sθ), Nᵢ) in K[y], shifted back by y ↦ y + sθ.
//! 3. **The proof.** N(gᵢ) = Nᵢ is irreducible over ℚ, so gᵢ is irreducible over K (Trager 1976). Its degree is
//!    deg Nᵢ / d, and ∏ gᵢ = f exactly; both are checked.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::factor::factor_q;
use crate::core::algebra::finite_field::{fp_from_big, fp_is_square_free};
use crate::core::algebra::integer::irem;
use crate::core::algebra::modular::word_prime;
use crate::core::algebra::number_field::{K, KPoly, NumberField};
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{integer_to_rational, rational_to_primitive};
use crate::core::algebra::polynomial_gcd::gcd_q;
use crate::core::algebra::rational::{Rational, r_from_integer, r_negate};
use crate::core::execution::{Code, Ctx, Res, demand};

/// The shifts tried, in order: 0, 1, −1, 2, −2, …
fn shift_value(i: u64) -> i64 {
    if i == 0 {
        0
    } else if i % 2 == 1 {
        i.div_ceil(2) as i64
    } else {
        -((i / 2) as i64)
    }
}

/// Whether a rational polynomial of degree ≥ 1 is square-free over ℚ: proved by a square-free reduction modulo a
/// word prime at full degree, else decided by the exact gcd with its derivative.
pub fn is_square_free_q(ctx: &mut Ctx, n: &[Rational]) -> Res<bool> {
    let (_, primitive) = rational_to_primitive(ctx, n)?;
    let degree = primitive.len() - 1;
    let lc = primitive[degree].clone();
    let mut tried = 0;
    let mut index = 0;
    while tried < 3 {
        let Some(p) = word_prime(ctx, index)? else { break };
        index += 1;
        if irem(ctx, &lc, &BigInt::from(p))?.is_zero() {
            continue;
        }
        tried += 1;
        let reduced = fp_from_big(ctx, &primitive, p)?;
        if reduced.len() == degree + 1 && fp_is_square_free(ctx, &reduced, p)? {
            return Ok(true);
        }
    }
    let derivative = poly::derivative::<QQ>(ctx, n)?;
    let g = gcd_q(ctx, n, &derivative)?;
    Ok(poly::degree(&g) == 0)
}

/// The monic irreducible factors of a square-free f ∈ K[y] of degree ≥ 1, by Trager's method.
pub fn trager(ctx: &mut Ctx, k: &NumberField, f: &[K]) -> Res<Vec<KPoly>> {
    let f = k.monic_poly(ctx, f)?;
    let n = f.len() - 1;
    if n == 1 {
        return Ok(vec![f]);
    }
    let d = k.degree() as u64;
    let theta = k.generator(ctx)?;
    let bad = d * d.saturating_sub(1) / 2 * (n as u64) * (n as u64);
    for i in 0..=bad {
        ctx.tick(1)?;
        let s = shift_value(i);
        let sr = r_from_integer(ctx, &BigInt::from(s))?;
        let s_elt = k.rational(ctx, &sr)?;
        let s_theta = k.mul(ctx, &s_elt, &theta)?;
        // g(y) = f(y − sθ).
        let minus = r_negate(ctx, &sr)?;
        let minus_elt = k.rational(ctx, &minus)?;
        let minus_s_theta = k.mul(ctx, &minus_elt, &theta)?;
        let g = if s == 0 {
            f.clone()
        } else {
            k.shift(ctx, &f, &minus_s_theta)?
        };
        let norm = k.norm(ctx, &g)?;
        if !is_square_free_q(ctx, &norm)? {
            continue;
        }
        let factors = factor_q(ctx, &norm)?.factors;
        if factors.len() == 1 {
            return Ok(vec![f]);
        }
        let mut out = Vec::with_capacity(factors.len());
        for (ni, multiplicity) in &factors {
            demand(*multiplicity == 1, Code::VerificationFailed, "a square-free norm")?;
            let nq = integer_to_rational(ctx, ni)?;
            let nk = k.lift(ctx, &nq)?;
            let gi = k.gcd(ctx, &g, &nk)?;
            demand(
                (gi.len() as u64 - 1) * d == (ni.len() as u64 - 1),
                Code::VerificationFailed,
                "Trager: deg gᵢ · [K:ℚ] = deg Nᵢ",
            )?;
            let back = if s == 0 { gi } else { k.shift(ctx, &gi, &s_theta)? };
            out.push(back);
        }
        let mut product = vec![poly::one::<QQ>(ctx)?];
        for gi in &out {
            product = k.mul_poly(ctx, &product, gi)?;
        }
        demand(
            product == f,
            Code::VerificationFailed,
            "Trager: the factors multiply back to f",
        )?;
        return Ok(out);
    }
    Err(crate::core::execution::EqError {
        code: Code::VerificationFailed,
        reason: "Trager: no square-free norm within the bound (f is not square-free)",
    })
}
