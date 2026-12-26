// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L12 (9A G2b): quadratic multifactor Hensel lifting over Z/p^a, by a balanced factor tree with the two-factor lift of
//! von zur Gathen and Gerhard (Modern Computer Algebra, 3rd ed., Algorithm 15.10) at each node, the precision doubling
//! from p to p^a. The crate's lifting over Z ([`crate::factor::hensel`]) gains one power of p per step; at the
//! precisions a number field needs (a = 341 for Φ₉₁ over Q(ζ₁₁), 67-adic) the doubling is the difference. A producer:
//! the checker verifies the lifts' product ([`crate::rel_lift::check_level`]).

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::factor::residue;
use crate::field::Ring;
use crate::finite::PrimeField;
use crate::integer::{iadd, imul, isub};
use crate::poly::{Poly, PolyRing, extended_gcd};

type Z = Vec<BigInt>;

fn trim(mut a: Z) -> Z {
    while a.len() > 1 && a.last().is_some_and(BigInt::is_zero) {
        a.pop();
    }
    a
}

fn reduce(ctx: &mut Ctx, a: &[BigInt], m: &BigInt) -> Res<Z> {
    Ok(trim(a.iter().map(|c| residue(ctx, c, m)).collect::<Res<Z>>()?))
}

fn add(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Z> {
    let mut out = vec![BigInt::ZERO; a.len().max(b.len())];
    for (i, o) in out.iter_mut().enumerate() {
        let (x, y) = (
            a.get(i).cloned().unwrap_or_default(),
            b.get(i).cloned().unwrap_or_default(),
        );
        *o = iadd(ctx, &x, &y)?;
    }
    reduce(ctx, &out, m)
}

fn sub(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Z> {
    let mut out = vec![BigInt::ZERO; a.len().max(b.len())];
    for (i, o) in out.iter_mut().enumerate() {
        let (x, y) = (
            a.get(i).cloned().unwrap_or_default(),
            b.get(i).cloned().unwrap_or_default(),
        );
        *o = isub(ctx, &x, &y)?;
    }
    reduce(ctx, &out, m)
}

fn mul(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<Z> {
    let mut out = vec![BigInt::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        if x.is_zero() {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            let t = imul(ctx, x, y)?;
            out[i + j] = iadd(ctx, &out[i + j], &t)?;
        }
    }
    reduce(ctx, &out, m)
}

/// (q, r) with a = q·b + r and deg r < deg b, for a monic b, modulo m.
fn divide_monic(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt], m: &BigInt) -> Res<(Z, Z)> {
    let db = b.len() - 1;
    let mut r = a.to_vec();
    if r.len() <= db {
        return Ok((vec![BigInt::ZERO], reduce(ctx, &r, m)?));
    }
    let mut q = vec![BigInt::ZERO; r.len() - db];
    for i in (0..q.len()).rev() {
        let c = residue(ctx, &r[i + db], m)?;
        q[i] = c.clone();
        if c.is_zero() {
            continue;
        }
        for (j, bj) in b.iter().enumerate() {
            let t = imul(ctx, &c, bj)?;
            r[i + j] = isub(ctx, &r[i + j], &t)?;
        }
    }
    r.truncate(db.max(1));
    Ok((reduce(ctx, &q, m)?, reduce(ctx, &r, m)?))
}

fn lift_poly(p: &Poly<u64>) -> Z {
    trim(p.coefficients().iter().map(|&c| BigInt::from(c)).collect())
}

/// One quadratic step modulo m′ (m | m′ | m²): from f ≡ g·h and s·g + t·h ≡ 1 modulo m, h monic, to the same modulo m′.
#[allow(clippy::too_many_arguments)]
fn step(ctx: &mut Ctx, f: &[BigInt], g: &mut Z, h: &mut Z, s: &mut Z, t: &mut Z, m: &BigInt) -> Res<()> {
    let gh = mul(ctx, g, h, m)?;
    let e = sub(ctx, f, &gh, m)?;
    let se = mul(ctx, s, &e, m)?;
    let (q, r) = divide_monic(ctx, &se, h, m)?;
    let te = mul(ctx, t, &e, m)?;
    let qg = mul(ctx, &q, g, m)?;
    let sum = add(ctx, &te, &qg, m)?;
    let g2 = add(ctx, g, &sum, m)?;
    let h2 = add(ctx, h, &r, m)?;
    let sg = mul(ctx, s, &g2, m)?;
    let th = mul(ctx, t, &h2, m)?;
    let both = add(ctx, &sg, &th, m)?;
    let b = sub(ctx, &both, &[BigInt::ONE], m)?;
    let sb = mul(ctx, s, &b, m)?;
    let (c, d) = divide_monic(ctx, &sb, &h2, m)?;
    let s2 = sub(ctx, s, &d, m)?;
    let tb = mul(ctx, t, &b, m)?;
    let cg = mul(ctx, &c, &g2, m)?;
    let less = sub(ctx, t, &tb, m)?;
    let t2 = sub(ctx, &less, &cg, m)?;
    (*g, *h, *s, *t) = (g2, h2, s2, t2);
    Ok(())
}

/// Lifts the monic factorization of the monic `f` modulo p, given by `seeds`, to modulo `target` = p^a (f known modulo
/// p^a): the monic lifts in canonical residues, in the seeds' order.
pub fn lift(
    ctx: &mut Ctx,
    ring: &PolyRing<PrimeField>,
    f: &[BigInt],
    seeds: &[Poly<u64>],
    target: &BigInt,
) -> Res<Vec<Z>> {
    let p = BigInt::from(ring.base.prime());
    let f = reduce(ctx, f, target)?;
    if seeds.len() == 1 {
        return Ok(vec![f]);
    }
    let half = seeds.len() / 2;
    let (left, right) = seeds.split_at(half);
    let mut gbar = ring.one();
    for g in left {
        gbar = ring.mul(ctx, &gbar, g)?;
    }
    let mut hbar = ring.one();
    for h in right {
        hbar = ring.mul(ctx, &hbar, h)?;
    }
    let bezout = extended_gcd(ctx, ring, &gbar, &hbar)?;
    demand(
        bezout.gcd == ring.one(),
        Code::VerificationFailed,
        "Hensel seeds coprime",
    )?;
    let (mut g, mut h) = (lift_poly(&gbar), lift_poly(&hbar));
    let (mut s, mut t) = (lift_poly(&bezout.s), lift_poly(&bezout.t));
    let mut m = p;
    while m < *target {
        ctx.tick(1)?;
        m = imul(ctx, &m, &m)?;
        if m > *target {
            m = target.clone();
        }
        step(ctx, &f, &mut g, &mut h, &mut s, &mut t, &m)?;
    }
    let mut out = lift(ctx, ring, &g, left, target)?;
    out.extend(lift(ctx, ring, &h, right, target)?);
    Ok(out)
}
