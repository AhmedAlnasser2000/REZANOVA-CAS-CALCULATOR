// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Word-sized prime arithmetic (port of `algebra/modular.ts`). Primes stay below 2^26, as in TypeScript, so the
//! same primes are chosen in the same order and the outputs are identical; products of two residues fit a `u64`.

use std::cell::RefCell;

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{iabs, iadd, iextgcd, imul, iquot, irem, isqrt, isub};
use crate::core::algebra::rational::{Rational, rational};
use crate::core::execution::{Code, Ctx, Res, demand};

/// Primes are below this bound (a representation bound, not a solver limit).
const WORD_PRIME_EXCLUSIVE_BOUND: u64 = 1 << 26;

/// Trial-division primality for a word below the bound.
pub fn is_word_prime(n: u64) -> bool {
    if n < 2 {
        return false;
    }
    if n.is_multiple_of(2) {
        return n == 2;
    }
    let mut f = 3;
    while f * f <= n {
        if n.is_multiple_of(f) {
            return false;
        }
        f += 2;
    }
    true
}

thread_local! {
    /// The descending word primes found so far (a pure table shared by every context, as in TypeScript), and the
    /// next candidate to test.
    static PRIMES: RefCell<(Vec<u64>, u64)> = const { RefCell::new((Vec::new(), WORD_PRIME_EXCLUSIVE_BOUND - 1)) };
}

/// The `i`-th descending word prime (0-based); `None` when the sequence is exhausted. Charges one work unit per
/// prime handed out, whether or not it was already in the table, so work stays deterministic.
pub fn word_prime(ctx: &mut Ctx, i: usize) -> Res<Option<u64>> {
    let p = PRIMES.with(|cell| {
        let mut table = cell.borrow_mut();
        while i >= table.0.len() && table.1 >= 3 {
            let n = table.1;
            table.1 -= 2;
            if is_word_prime(n) {
                table.0.push(n);
            }
        }
        table.0.get(i).copied()
    });
    if p.is_some() {
        ctx.tick(1)?;
    }
    Ok(p)
}

/// `a·b mod p`.
#[inline]
pub fn mul_mod(a: u64, b: u64, p: u64) -> u64 {
    (a * b) % p
}

/// `a + b mod p` for residues.
#[inline]
pub fn add_mod(a: u64, b: u64, p: u64) -> u64 {
    let s = a + b;
    if s >= p { s - p } else { s }
}

/// `a − b mod p` for residues.
#[inline]
pub fn sub_mod(a: u64, b: u64, p: u64) -> u64 {
    if a >= b { a - b } else { a + p - b }
}

/// `a⁻¹ mod p`.
pub fn inv_mod(a: u64, p: u64) -> Res<u64> {
    let (mut r0, mut r1) = (p as i64, (a % p) as i64);
    let (mut s0, mut s1) = (0i64, 1i64);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (s0, s1) = (s1, s0 - q * s1);
    }
    demand(r0 == 1, Code::DivisionByZero, "residue is not invertible")?;
    Ok(s0.rem_euclid(p as i64) as u64)
}

/// The residue of an integer modulo a word prime, in `[0, p)`.
pub fn residue(ctx: &mut Ctx, v: &BigInt, p: u64) -> Res<u64> {
    let r = irem(ctx, v, &BigInt::from(p))?;
    let r = if r.is_negative() { &r + &BigInt::from(p) } else { r };
    Ok(r.to_u64().unwrap_or(0))
}

/// Chinese remaindering: `x ≡ a (mod m)`, `x ≡ b (mod p)` → the `x` in `[0, m·p)`, checked.
pub fn crt_combine(ctx: &mut Ctx, a: &BigInt, m: &BigInt, b: u64, p: u64) -> Res<BigInt> {
    let mp = residue(ctx, m, p)?;
    let ra = residue(ctx, a, p)?;
    let k = mul_mod(sub_mod(b, ra, p), inv_mod(mp, p)?, p);
    let mk = imul(ctx, m, &BigInt::from(k))?;
    let x = iadd(ctx, a, &mk)?;
    let rx = residue(ctx, &x, p)?;
    let diff = isub(ctx, &x, a)?;
    let rd = irem(ctx, &diff, m)?;
    demand(rx == b && rd.is_zero(), Code::VerificationFailed, "chinese remainder")?;
    Ok(x)
}

/// The symmetric representative in `(−m/2, m/2]`.
pub fn symmetric(ctx: &mut Ctx, x: &BigInt, m: &BigInt) -> Res<BigInt> {
    ctx.tick(1)?;
    let r = irem(ctx, x, m)?;
    let r = if r.is_negative() { &r + m } else { r };
    Ok(if &r.shl(1) > m { &r - m } else { r })
}

/// Rational reconstruction (Wang): `n/d` with `|n|, d ≤ √(m/2)` and `n ≡ u·d (mod m)`, or `None` when no such
/// fraction exists. Checked before return.
pub fn rational_reconstruct(ctx: &mut Ctx, u: &BigInt, m: &BigInt) -> Res<Option<Rational>> {
    demand(*m > BigInt::ONE, Code::InvalidInput, "reconstruction modulus")?;
    let half = iquot(ctx, m, &BigInt::from(2))?;
    let bound = isqrt(ctx, &half)?;
    let reduced = irem(ctx, u, m)?;
    let (mut r0, mut r1) = (m.clone(), &(&reduced + m) % m);
    let (mut t0, mut t1) = (BigInt::ZERO, BigInt::ONE);
    while r1 > bound {
        let q = iquot(ctx, &r0, &r1)?;
        let qr = imul(ctx, &q, &r1)?;
        let nr = isub(ctx, &r0, &qr)?;
        r0 = std::mem::replace(&mut r1, nr);
        let qt = imul(ctx, &q, &t1)?;
        let nt = isub(ctx, &t0, &qt)?;
        t0 = std::mem::replace(&mut t1, nt);
    }
    if t1.is_zero() || iabs(&t1) > bound || !iextgcd(ctx, &r1, &t1)?.0.is_one() {
        return Ok(None);
    }
    let value = rational(ctx, r1, t1)?;
    let ud = imul(ctx, u, &value.den)?;
    let diff = isub(ctx, &ud, &value.num)?;
    demand(
        irem(ctx, &diff, m)?.is_zero(),
        Code::VerificationFailed,
        "rational reconstruction",
    )?;
    Ok(Some(value))
}
