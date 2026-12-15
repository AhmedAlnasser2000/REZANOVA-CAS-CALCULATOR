// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT4 G15a): shorter certificates that a polynomial over Z is irreducible, tried before the full factorization
//! certificate when a proof is built (owner decision 10 of 2026-12-13). Abbott, "Certifying Irreducibility in Z\[x\]",
//! ICMS 2020 (LNCS 12097, 462–472; arXiv 2005.04633):
//!
//! - **Degree patterns** (§2.1): for primes p ∤ lc(f) with f̄ squarefree, the monic irreducible factors of f̄ (each by
//!   Rabin's test, their product f̄); a factor of f of degree d has an image of degree d, a sum of some of their
//!   degrees. When no d in 1..n−1 is such a sum for every prime, f is irreducible; else the least common d is a lower
//!   bound Δ on a factor's degree.
//! - **The large-prime-factor witness** (Prop. 2.2): ρ with f*(ρ) > 0, f* = |aₙ|xⁿ − Σ_{j<n} |aⱼ|xʲ (so every root has
//!   |α| < ρ), an integer m with |m| > 1 + ρ and |f(m)| = s·P, P prime and s < (|m| − ρ)^Δ: a factorization f = g·h
//!   would give |g(m)|, |h(m)| ≥ (|m| − ρ)^Δ > s, while P divides one of them and the other divides s.
//! - **Pratt's certificate** of P (Pratt, SIAM J. Comput. 4, 1975): a with a^(P−1) ≡ 1 and a^((P−1)/q) ≢ 1 (mod P) for
//!   every prime q | P − 1, the factorization of P − 1 given and each q certified the same way; primes below 2³² by
//!   trial division. The producer's search (points, the factorization of P − 1 by trial division and Pollard–Brent)
//!   is bounded and deterministic; when it finds nothing, the full certificate is used.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::to_finite;
use crate::field::Ring;
use crate::finite::power_mod;
use crate::finite::{PrimeField, is_small_prime};
use crate::integer::{iadd, igcd, imul, irem, isub};
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rational::Rational;

const FAIL: Code = Code::VerificationFailed;
/// Primes below this are certified by trial division.
const SMALL: u64 = 1 << 32;

/// The factors of f modulo one prime.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    /// p.
    pub prime: u64,
    /// The monic irreducible factors of f̄.
    pub factors: Vec<Poly<u64>>,
}

/// Pratt's certificate of a prime above 2³².
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pratt {
    /// a.
    pub base: BigInt,
    /// The primes q of P − 1 with their exponents, each above 2³² with its own certificate.
    pub factors: Vec<(BigInt, u64, Option<Pratt>)>,
}

/// A shorter irreducibility certificate (module docs).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Shortcut {
    /// The patterns exclude every degree.
    Patterns(Vec<Pattern>),
    /// The patterns give Δ (none: Δ = 1), then the large-prime-factor witness.
    Witness {
        /// The patterns.
        patterns: Vec<Pattern>,
        /// ρ.
        bound: Rational,
        /// m.
        point: BigInt,
        /// P.
        prime: BigInt,
        /// P's certificate (none below 2³²).
        pratt: Option<Pratt>,
    },
}

// ---- Checks. ----

/// Rabin's test: a monic `g` of degree n is irreducible over F_p iff x^(p^n) ≡ x (mod g) and
/// gcd(x^(p^(n/q)) − x, g) = 1 for every prime q dividing n.
pub fn irreducible_mod_p(ctx: &mut Ctx, r: &PolyRing<PrimeField>, g: &Poly<u64>) -> Res<bool> {
    let n = g.degree();
    if n <= 0 || r.leading(g)? != 1 {
        return Ok(false);
    }
    let n = n as usize;
    let x = r.x(ctx)?;
    let x = crate::poly::divide(ctx, r, &x, g)?.remainder;
    let mut powers = vec![x.clone()];
    for _ in 0..n {
        let next = power_mod(ctx, r, powers.last().unwrap_or(&x), r.base.prime(), g)?;
        powers.push(next);
    }
    if powers[n] != x {
        return Ok(false);
    }
    let mut m = n;
    let mut q = 2;
    while m > 1 {
        ctx.tick(1)?;
        if m.is_multiple_of(q) {
            let difference = r.sub(ctx, &powers[n / q], &x)?;
            if gcd(ctx, r, &difference, g)?.degree() != 0 {
                return Ok(false);
            }
            while m.is_multiple_of(q) {
                m /= q;
            }
        }
        q += 1;
    }
    Ok(true)
}

/// The degrees in 1..n−1 still possible after the patterns (a bitset by degree).
fn possible(ctx: &mut Ctx, f: &[BigInt], patterns: &[Pattern]) -> Res<Vec<bool>> {
    let n = f.len() - 1;
    let mut out = vec![true; n + 1];
    out[0] = false;
    out[n] = false;
    for pattern in patterns {
        demand(is_small_prime(ctx, pattern.prime)?, FAIL, "pattern prime")?;
        let r = PolyRing::new(PrimeField::new(ctx, pattern.prime)?, "z")?;
        let image = to_finite(ctx, &r, f)?;
        demand(image.degree() == n as isize, FAIL, "pattern keeps the degree")?;
        let image = monic(ctx, &r, &image)?;
        let derivative = r.derivative(ctx, &image)?;
        demand(
            gcd(ctx, &r, &image, &derivative)?.degree() == 0,
            FAIL,
            "pattern squarefree",
        )?;
        let mut product = r.one();
        let mut sums = vec![false; n + 1];
        sums[0] = true;
        for g in &pattern.factors {
            demand(irreducible_mod_p(ctx, &r, g)?, FAIL, "pattern factor irreducible")?;
            product = r.mul(ctx, &product, g)?;
            let d = g.degree() as usize;
            for k in (d..=n).rev() {
                if sums[k - d] {
                    sums[k] = true;
                }
            }
        }
        demand(product == image, FAIL, "pattern factors' product")?;
        for (o, s) in out.iter_mut().zip(&sums) {
            *o = *o && *s;
        }
    }
    Ok(out)
}

fn small_prime(ctx: &mut Ctx, p: &BigInt) -> Res<bool> {
    match p.to_u64() {
        Some(v) if v < SMALL => is_small_prime(ctx, v),
        _ => Ok(false),
    }
}

/// Checks Pratt's certificate of P (or trial division below 2³²).
pub fn verify_prime(ctx: &mut Ctx, p: &BigInt, pratt: Option<&Pratt>) -> Res<()> {
    if p.to_u64().is_some_and(|v| v < SMALL) {
        return demand(pratt.is_none() && small_prime(ctx, p)?, FAIL, "a small prime");
    }
    let Some(w) = pratt else {
        return crate::execution::fail(FAIL, "Pratt certificate");
    };
    let one = BigInt::from(1u64);
    let pm1 = isub(ctx, p, &one)?;
    let mut product = one.clone();
    for (q, e, sub) in &w.factors {
        demand(*e >= 1, FAIL, "Pratt exponent")?;
        verify_prime(ctx, q, sub.as_ref())?;
        for _ in 0..*e {
            product = imul(ctx, &product, q)?;
        }
        let (exponent, rest) = pm1.div_rem_trunc(q);
        demand(rest.is_zero(), FAIL, "Pratt factor")?;
        ctx.tick(p.bit_len())?;
        let power = w.base.mod_pow(&exponent, p).unwrap_or_else(|| one.clone());
        demand(power != one, FAIL, "Pratt order")?;
    }
    demand(product == pm1, FAIL, "Pratt factorization")?;
    ctx.tick(p.bit_len())?;
    demand(w.base.mod_pow(&pm1, p) == Some(one), FAIL, "Pratt Fermat")
}

fn value_at(ctx: &mut Ctx, f: &[BigInt], m: &BigInt) -> Res<BigInt> {
    let mut out = BigInt::ZERO;
    for c in f.iter().rev() {
        out = imul(ctx, &out, m)?;
        out = iadd(ctx, &out, c)?;
    }
    Ok(out)
}

/// f*(ρ)·den^n > 0 for ρ = num/den ≥ 0.
fn root_bound(ctx: &mut Ctx, f: &[BigInt], rho: &Rational) -> Res<bool> {
    if rho.numerator().is_negative() {
        return Ok(false);
    }
    let n = f.len() - 1;
    let (num, den) = (rho.numerator(), rho.denominator());
    let mut total = BigInt::ZERO;
    let mut den_power = BigInt::from(1u64);
    let mut num_powers = vec![BigInt::from(1u64)];
    for _ in 0..n {
        let next = imul(ctx, num_powers.last().unwrap_or(&BigInt::ZERO), num)?;
        num_powers.push(next);
    }
    for j in (0..=n).rev() {
        let t = imul(ctx, &f[j].abs(), &num_powers[j])?;
        let t = imul(ctx, &t, &den_power)?;
        total = if j == n { t } else { isub(ctx, &total, &t)? };
        den_power = imul(ctx, &den_power, den)?;
    }
    Ok(total.is_positive())
}

/// Checks a shortcut for f (integer coefficients, degree ≥ 2): f has no factorization into two factors of positive
/// degree.
pub fn verify_shortcut(ctx: &mut Ctx, f: &[BigInt], shortcut: &Shortcut) -> Res<()> {
    demand(f.len() >= 3, FAIL, "shortcut degree")?;
    match shortcut {
        Shortcut::Patterns(patterns) => {
            let left = possible(ctx, f, patterns)?;
            demand(left.iter().all(|b| !b), FAIL, "degree patterns exclude every degree")
        }
        Shortcut::Witness {
            patterns,
            bound,
            point,
            prime,
            pratt,
        } => {
            let left = possible(ctx, f, patterns)?;
            let delta = left.iter().position(|b| *b).unwrap_or(1) as u64;
            demand(root_bound(ctx, f, bound)?, FAIL, "a root bound")?;
            let (num, den) = (bound.numerator(), bound.denominator());
            // |m|·den − num > den, i.e. |m| > 1 + ρ.
            let scaled = imul(ctx, &point.abs(), den)?;
            let gap = isub(ctx, &scaled, num)?;
            demand(gap > *den, FAIL, "the point beyond 1 + ρ")?;
            verify_prime(ctx, prime, pratt.as_ref())?;
            let v = value_at(ctx, f, point)?.abs();
            let (s, rest) = v.div_rem_trunc(prime);
            demand(rest.is_zero() && !s.is_zero(), FAIL, "the prime divides f(m)")?;
            // s < (|m| − ρ)^Δ  ⇔  s·den^Δ < gap^Δ.
            let (mut left_side, mut right_side) = (s, BigInt::from(1u64));
            for _ in 0..delta {
                left_side = imul(ctx, &left_side, den)?;
                right_side = imul(ctx, &right_side, &gap)?;
            }
            demand(left_side < right_side, FAIL, "the cofactor below (|m| − ρ)^Δ")
        }
    }
}

// ---- The producer (bounded, deterministic). ----

const PATTERN_PRIMES: usize = 40;
const POINTS: u64 = 48;
const TRIAL: u64 = 1 << 16;
const RHO_STEPS: u64 = 1 << 16;

fn degree_patterns(ctx: &mut Ctx, f: &[BigInt]) -> Res<(Vec<Pattern>, Vec<bool>)> {
    let n = f.len() - 1;
    let mut chosen: Vec<Pattern> = Vec::new();
    let mut left = possible(ctx, f, &[])?;
    let (mut q, mut tried) = (1u64, 0usize);
    while tried < PATTERN_PRIMES && left.iter().any(|b| *b) {
        q += 1;
        if !is_small_prime(ctx, q)? {
            continue;
        }
        let r = PolyRing::new(PrimeField::new(ctx, q)?, "z")?;
        let image = to_finite(ctx, &r, f)?;
        if image.degree() != n as isize {
            continue;
        }
        let image = monic(ctx, &r, &image)?;
        let derivative = r.derivative(ctx, &image)?;
        if gcd(ctx, &r, &image, &derivative)?.degree() != 0 {
            continue;
        }
        tried += 1;
        let pattern = Pattern {
            prime: q,
            factors: crate::finite::berlekamp(ctx, &r, &image)?,
        };
        let next = possible(ctx, f, core::slice::from_ref(&pattern))?;
        let narrower: Vec<bool> = left.iter().zip(&next).map(|(a, b)| *a && *b).collect();
        if narrower != left {
            left = narrower;
            chosen.push(pattern);
        }
    }
    Ok((chosen, left))
}

fn trial_split(ctx: &mut Ctx, mut m: BigInt, out: &mut Vec<(BigInt, u64)>) -> Res<BigInt> {
    let mut d = 2u64;
    while d < TRIAL {
        ctx.tick(1)?;
        let dd = BigInt::from(d);
        if imul(ctx, &dd, &dd)? > m {
            break;
        }
        let mut e = 0;
        loop {
            let (q, r) = m.div_rem_trunc(&dd);
            if !r.is_zero() {
                break;
            }
            m = q;
            e += 1;
        }
        if e > 0 {
            out.push((dd, e));
        }
        d += 1;
    }
    Ok(m)
}

/// A nontrivial factor of composite m by Pollard–Brent with fixed constants, if found within the bound.
fn rho(ctx: &mut Ctx, m: &BigInt) -> Res<Option<BigInt>> {
    let one = BigInt::from(1u64);
    for c in 1u64..=4 {
        let c = BigInt::from(c);
        let (mut x, mut y) = (BigInt::from(2u64), BigInt::from(2u64));
        for _ in 0..RHO_STEPS {
            let step = |ctx: &mut Ctx, v: &BigInt| -> Res<BigInt> {
                let t = imul(ctx, v, v)?;
                let t = iadd(ctx, &t, &c)?;
                irem(ctx, &t, m)
            };
            x = step(ctx, &x)?;
            y = step(ctx, &y)?;
            y = step(ctx, &y)?;
            let diff = isub(ctx, &x, &y)?.abs();
            let g = igcd(ctx, &diff, m)?;
            if g == *m {
                break;
            }
            if g != one {
                return Ok(Some(g));
            }
        }
    }
    Ok(None)
}

/// Pratt's certificate of a probable prime P, if P − 1 factors within the bounds (producer).
fn pratt(ctx: &mut Ctx, p: &BigInt, depth: usize) -> Res<Option<Pratt>> {
    let one = BigInt::from(1u64);
    if depth > 8 || BigInt::from(2u64).mod_pow(&isub(ctx, p, &one)?, p) != Some(one.clone()) {
        return Ok(None);
    }
    let pm1 = isub(ctx, p, &one)?;
    let mut found = Vec::new();
    let mut work = vec![trial_split(ctx, pm1.clone(), &mut found)?];
    while let Some(m) = work.pop() {
        if m == one {
            continue;
        }
        let probable = BigInt::from(2u64).mod_pow(&isub(ctx, &m, &one)?, &m) == Some(one.clone());
        if probable {
            found.push((m, 1));
            continue;
        }
        let Some(g) = rho(ctx, &m)? else { return Ok(None) };
        let (q, _) = m.div_rem_trunc(&g);
        work.push(g);
        work.push(q);
    }
    let mut merged: Vec<(BigInt, u64)> = Vec::new();
    for (q, e) in found {
        match merged.iter_mut().find(|(r, _)| *r == q) {
            Some(entry) => entry.1 += e,
            None => merged.push((q, e)),
        }
    }
    merged.sort();
    let mut factors = Vec::with_capacity(merged.len());
    for (q, e) in merged {
        let sub = if q.to_u64().is_some_and(|v| v < SMALL) {
            if !small_prime(ctx, &q)? {
                return Ok(None);
            }
            None
        } else {
            match pratt(ctx, &q, depth + 1)? {
                Some(s) => Some(s),
                None => return Ok(None),
            }
        };
        factors.push((q, e, sub));
    }
    for a in 2u64..64 {
        let w = Pratt {
            base: BigInt::from(a),
            factors: factors.clone(),
        };
        if verify_prime(ctx, p, Some(&w)).is_ok() {
            return Ok(Some(w));
        }
    }
    Ok(None)
}

/// The prime part P of v with s = v/P below `limit`, from trial division and the cofactor (producer).
fn large_prime(ctx: &mut Ctx, v: &BigInt) -> Res<Option<(BigInt, Option<Pratt>)>> {
    let mut small = Vec::new();
    let m = trial_split(ctx, v.clone(), &mut small)?;
    if m <= BigInt::from(1u64) {
        return Ok(None);
    }
    if m.to_u64().is_some_and(|x| x < SMALL) {
        return Ok(small_prime(ctx, &m)?.then_some((m, None)));
    }
    Ok(pratt(ctx, &m, 0)?.map(|w| (m, Some(w))))
}

/// A shortcut for f (degree ≥ 2), or `None`: degree patterns first, then the large-prime-factor witness.
pub fn find_shortcut(ctx: &mut Ctx, f: &[BigInt]) -> Res<Option<Shortcut>> {
    if f.len() < 3 {
        return Ok(None);
    }
    let (patterns, left) = degree_patterns(ctx, f)?;
    if left.iter().all(|b| !b) {
        return Ok(Some(Shortcut::Patterns(patterns)));
    }
    let n = f.len() - 1;
    let lead = f[n].abs();
    let mut largest = BigInt::ZERO;
    for c in &f[..n] {
        let (q, r) = c.abs().div_rem_trunc(&lead);
        let q = if r.is_zero() {
            q
        } else {
            iadd(ctx, &q, &BigInt::from(1u64))?
        };
        largest = largest.max(q);
    }
    let rho = iadd(ctx, &largest, &BigInt::from(1u64))?;
    let bound = Rational::integer(rho.clone());
    if !root_bound(ctx, f, &bound)? {
        return Ok(None);
    }
    for k in 0..POINTS {
        for sign in [1i64, -1] {
            let m = iadd(ctx, &rho, &BigInt::from(2 + k))?;
            let m = if sign < 0 { crate::integer::ineg(ctx, &m)? } else { m };
            let v = value_at(ctx, f, &m)?.abs();
            if v.is_zero() {
                continue;
            }
            let Some((prime, pratt)) = large_prime(ctx, &v)? else {
                continue;
            };
            let candidate = Shortcut::Witness {
                patterns: patterns.clone(),
                bound: bound.clone(),
                point: m,
                prime,
                pratt,
            };
            if verify_shortcut(ctx, f, &candidate).is_ok() {
                return Ok(Some(candidate));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
