// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Multifactor Hensel lifting through a balanced factor tree (port of `algebra/hensel.ts`).

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::{Domain, ZZ};
use crate::core::algebra::finite_field::{Fp, fp_ext_gcd, fp_mul, fp_scale};
use crate::core::algebra::integer::{iexact, imul, irem};
use crate::core::execution::{Code, Ctx, Res, demand};

/// Polynomials over ℤ/m as ascending residues in `[0, m)`.
pub(crate) type Zm = Vec<BigInt>;

fn trim(mut a: Zm) -> Zm {
    while a.last().is_some_and(BigInt::is_zero) {
        a.pop();
    }
    a
}

pub(crate) fn reduce(ctx: &mut Ctx, a: &[BigInt], m: &BigInt) -> Res<Zm> {
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        let r = irem(ctx, c, m)?;
        out.push(if r.is_negative() { &r + m } else { r });
    }
    Ok(trim(out))
}

fn add(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Zm> {
    let n = a.len().max(b.len());
    let sum: Vec<BigInt> = (0..n)
        .map(|i| match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => x + y,
            (Some(x), None) => x.clone(),
            (None, Some(y)) => y.clone(),
            (None, None) => BigInt::ZERO,
        })
        .collect();
    reduce(ctx, &sum, m)
}

fn sub(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Zm> {
    let n = a.len().max(b.len());
    let diff: Vec<BigInt> = (0..n)
        .map(|i| match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => x - y,
            (Some(x), None) => x.clone(),
            (None, Some(y)) => -y,
            (None, None) => BigInt::ZERO,
        })
        .collect();
    reduce(ctx, &diff, m)
}

pub(crate) fn mul(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Zm> {
    let p = ZZ::multiply_arrays(ctx, a, b)?;
    reduce(ctx, &p, m)
}

/// Division by a monic divisor over ℤ/m.
pub(crate) fn div_rem_monic(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<(Zm, Zm)> {
    demand(
        b.last().is_some_and(BigInt::is_one),
        Code::InvalidInput,
        "monic divisor modulo m",
    )?;
    let mut r = a.to_vec();
    let db = b.len() - 1;
    let mut q = vec![BigInt::ZERO; r.len().saturating_sub(db)];
    ctx.allocate((q.len() + r.len()) as u64)?;
    if r.len() > db {
        for k in (db..r.len()).rev() {
            let c = r[k].clone();
            if c.is_zero() {
                continue;
            }
            for j in 0..=db {
                let p = imul(ctx, &c, &b[j])?;
                r[k - db + j] = &r[k - db + j] - &p;
            }
            q[k - db] = c;
            r[k] = BigInt::ZERO;
            for j in 0..db {
                let v = irem(ctx, &r[k - db + j], m)?;
                r[k - db + j] = if v.is_negative() { &v + m } else { v };
            }
        }
    }
    let q = reduce(ctx, &q, m)?;
    let rest: Vec<BigInt> = r.into_iter().take(db).collect();
    Ok((q, reduce(ctx, &rest, m)?))
}

struct State {
    g: Zm,
    h: Zm,
    s: Zm,
    t: Zm,
    m: BigInt,
}

/// One quadratic Hensel step (von zur Gathen–Gerhard, Algorithm 15.10): from `f ≡ g·h`, `s·g + t·h ≡ 1` (mod m),
/// `h` monic, to the same identities modulo `m²`, or modulo `next` when it is given (a divisor of `m²`: every
/// identity modulo `m²` holds modulo it, and the step's ring operations commute with reducing).
fn hensel_step(ctx: &mut Ctx, f: &[BigInt], st: &State, next: Option<&BigInt>) -> Res<State> {
    let mm = imul(ctx, &st.m, &st.m)?;
    let m = next.unwrap_or(&mm);
    let fr = reduce(ctx, f, m)?;
    let gh = mul(ctx, &st.g, &st.h, m)?;
    let e = sub(ctx, &fr, &gh, m)?;
    let se = mul(ctx, &st.s, &e, m)?;
    let (q, r) = div_rem_monic(ctx, &se, &st.h, m)?;
    let te = mul(ctx, &st.t, &e, m)?;
    let g1 = add(ctx, &st.g, &te, m)?;
    let qg = mul(ctx, &q, &st.g, m)?;
    let g2 = add(ctx, &g1, &qg, m)?;
    let h2 = add(ctx, &st.h, &r, m)?;
    let sg = mul(ctx, &st.s, &g2, m)?;
    let th = mul(ctx, &st.t, &h2, m)?;
    let sum = add(ctx, &sg, &th, m)?;
    let b = sub(ctx, &sum, &[BigInt::ONE], m)?;
    let sb = mul(ctx, &st.s, &b, m)?;
    let (c, d) = div_rem_monic(ctx, &sb, &h2, m)?;
    let s2 = sub(ctx, &st.s, &d, m)?;
    let tb = mul(ctx, &st.t, &b, m)?;
    let t1 = sub(ctx, &st.t, &tb, m)?;
    let cg = mul(ctx, &c, &g2, m)?;
    let t2 = sub(ctx, &t1, &cg, m)?;
    Ok(State {
        g: g2,
        h: h2,
        s: s2,
        t: t2,
        m: m.clone(),
    })
}

fn to_big(a: &[u64]) -> Zm {
    a.iter().map(|&c| BigInt::from(c)).collect()
}

/// Lifts monic modular factors of `f` (`lc(f)·∏ fᵢ ≡ f mod p`, pairwise coprime) to monic factors modulo
/// `M = p^(2^j)`, checked: `lc(f)·∏ Fᵢ ≡ f (mod M)`.
pub fn hensel_lift(ctx: &mut Ctx, f: &[BigInt], factors: &[Fp], p: u64, big_m: &BigInt) -> Res<Vec<Zm>> {
    lift_checked(ctx, f, factors, p, big_m, None)
}

/// As [`hensel_lift`], to `M = p^a` for any `a ≥ 1` (W2a): through the moduli `p^⌈a/2^i⌉`, each dividing the square
/// of the one before, so the last step lands on `p^a` instead of the next `p^(2^j)`. Returns the factors and `M`.
pub fn hensel_lift_exponent(ctx: &mut Ctx, f: &[BigInt], factors: &[Fp], p: u64, a: u64) -> Res<(Vec<Zm>, BigInt)> {
    demand(a >= 1, Code::InvalidInput, "a lift exponent of at least 1")?;
    let mut exponents = vec![a];
    while let Some(&e) = exponents.last()
        && e > 1
    {
        exponents.push(e.div_ceil(2));
    }
    exponents.reverse();
    let base = BigInt::from(p);
    let mut chain = Vec::with_capacity(exponents.len());
    let mut previous = (1u64, base.clone());
    for &e in &exponents {
        // p^e = (p^e')² or (p^e')²/p from the previous exponent e' = ⌊e/2⌋ or ⌈e/2⌉.
        let m = if e == 1 {
            base.clone()
        } else {
            let square = imul(ctx, &previous.1, &previous.1)?;
            if 2 * previous.0 == e {
                square
            } else {
                iexact(ctx, &square, &base)?
            }
        };
        previous = (e, m.clone());
        chain.push(m);
    }
    let big_m = chain.last().cloned().unwrap_or(base);
    let lifted = lift_checked(ctx, f, factors, p, &big_m, Some(&chain[1..]))?;
    Ok((lifted, big_m))
}

/// The smallest exponent `a` with `p^a > bound`.
pub fn lift_exponent(ctx: &mut Ctx, p: u64, bound: &BigInt) -> Res<u64> {
    let base = BigInt::from(p);
    let mut m = base.clone();
    let mut a = 1;
    while &m <= bound {
        m = imul(ctx, &m, &base)?;
        a += 1;
    }
    Ok(a)
}

fn lift_checked(
    ctx: &mut Ctx,
    f: &[BigInt],
    factors: &[Fp],
    p: u64,
    big_m: &BigInt,
    chain: Option<&[BigInt]>,
) -> Res<Vec<Zm>> {
    demand(!factors.is_empty(), Code::InvalidInput, "no modular factors")?;
    let fr = reduce(ctx, f, big_m)?;
    let lifted = lift_tree(ctx, &fr, factors, p, big_m, chain)?;
    let lc = &f[f.len() - 1];
    let mut product = reduce(ctx, std::slice::from_ref(lc), big_m)?;
    for x in &lifted {
        product = mul(ctx, &product, x, big_m)?;
    }
    let target = reduce(ctx, f, big_m)?;
    demand(product == target, Code::VerificationFailed, "Hensel product identity")?;
    Ok(lifted)
}

fn lift_tree(
    ctx: &mut Ctx,
    f: &[BigInt],
    factors: &[Fp],
    p: u64,
    big_m: &BigInt,
    chain: Option<&[BigInt]>,
) -> Res<Vec<Zm>> {
    ctx.tick(1)?;
    let lc = f[f.len() - 1].clone();
    if factors.len() == 1 {
        // f ≡ lc·F (mod M) with lc a unit: F = f·lc⁻¹.
        let inv = inverse_modulo(ctx, &lc, big_m)?;
        let mut scaled = Vec::with_capacity(f.len());
        for c in f {
            scaled.push(imul(ctx, c, &inv)?);
        }
        return Ok(vec![reduce(ctx, &scaled, big_m)?]);
    }
    let half = factors.len() / 2;
    let (left, right) = factors.split_at(half);
    let lc_p = irem(ctx, &lc, &BigInt::from(p))?.to_u64().unwrap_or(0);
    let mut gp: Fp = vec![1];
    for x in left {
        gp = fp_mul(ctx, &gp, x, p)?;
    }
    let gp = fp_scale(ctx, &gp, lc_p, p)?;
    let mut hp: Fp = vec![1];
    for x in right {
        hp = fp_mul(ctx, &hp, x, p)?;
    }
    let (_, sp, tp) = fp_ext_gcd(ctx, &gp, &hp, p)?;
    let mut st = State {
        g: to_big(&gp),
        h: to_big(&hp),
        s: to_big(&sp),
        t: to_big(&tp),
        m: BigInt::from(p),
    };
    match chain {
        // Today's moduli p^(2^j), squared at each step.
        None => {
            while &st.m < big_m {
                st = hensel_step(ctx, f, &st, None)?;
            }
        }
        Some(moduli) => {
            for next in moduli {
                st = hensel_step(ctx, f, &st, Some(next))?;
            }
        }
    }
    demand(&st.m == big_m, Code::InvalidInput, "lift modulus must be p^(2^j)")?;
    let mut out = lift_tree(ctx, &st.g, left, p, big_m, chain)?;
    out.extend(lift_tree(ctx, &st.h, right, p, big_m, chain)?);
    Ok(out)
}

fn inverse_modulo(ctx: &mut Ctx, a: &BigInt, m: &BigInt) -> Res<BigInt> {
    let (mut r0, mut r1) = (m.clone(), a.div_rem_euclid(m).1);
    let (mut s0, mut s1) = (BigInt::ZERO, BigInt::ONE);
    while !r1.is_zero() {
        let q = &r0 / &r1;
        let qr = imul(ctx, &q, &r1)?;
        (r0, r1) = (r1, &r0 - &qr);
        let qs = imul(ctx, &q, &s1)?;
        (s0, s1) = (s1, &s0 - &qs);
    }
    demand(r0.is_one(), Code::DivisionByZero, "not a unit modulo m")?;
    Ok(s0.div_rem_euclid(m).1)
}

/// The smallest modulus `p^(2^j)` exceeding `bound`.
pub fn lift_modulus(ctx: &mut Ctx, p: u64, bound: &BigInt) -> Res<BigInt> {
    let mut m = BigInt::from(p);
    while &m <= bound {
        m = imul(ctx, &m, &m)?;
    }
    Ok(m)
}

#[cfg(test)]
#[path = "hensel_tests.rs"]
mod tests;
