// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2 (PORT4 G3): polynomial arithmetic over a finite field (port of `core/positive-polynomial.ts`'s Bezout and
//! powers, and the irreducibility evidence of `core/positive-extension.ts`).
//!
//! Generic over any [`Field`]; the finite fields themselves are in [`crate::fq`], which builds its extensions on
//! this module's evidence. The values are unique (monic GCDs, Bezout cofactors of TypeScript's extended Euclid,
//! powers modulo f), so they are TypeScript's.
//!
//! Irreducibility is Rabin's test with its whole Frobenius chain stored, as TypeScript stores it: for monic f of
//! degree n over F_q, h₀ = x mod f, h_{i+1} = h_i^q mod f, h_n = x mod f, and gcd(f, h_{n/ℓ} − x) = 1 for every prime
//! ℓ | n, each GCD with its Bezout cofactors (van der Hoeven and Lecerf, "Univariate polynomial factorization over
//! large finite fields", 2020, Theorem 4.2). The prime divisors of n are recomputed by the checker, so none can be
//! left out.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Bezout, Poly, PolyRing, divide};

/// TypeScript's `positiveBezout`: the extended Euclidean algorithm on the remainders as they come, the GCD made
/// monic at the end (cofactors scaled with it). For a = b = 0 the GCD is 0 with s = 1, t = 0, as in TypeScript.
pub fn positive_bezout<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &Poly<F::E>, b: &Poly<F::E>) -> Res<Bezout<F::E>> {
    let (mut old, mut next) = (a.clone(), b.clone());
    let (mut s, mut ns, mut t, mut nt) = (r.one(), r.zero(), r.zero(), r.one());
    while !next.is_zero() {
        ctx.tick(1)?;
        let d = divide(ctx, r, &old, &next)?;
        let qs = r.mul(ctx, &d.quotient, &ns)?;
        let qt = r.mul(ctx, &d.quotient, &nt)?;
        let ss = r.sub(ctx, &s, &qs)?;
        let tt = r.sub(ctx, &t, &qt)?;
        old = core::mem::replace(&mut next, d.remainder);
        s = core::mem::replace(&mut ns, ss);
        t = core::mem::replace(&mut nt, tt);
    }
    if !old.is_zero() {
        let inverse = r.base.inverse(ctx, &r.leading(&old)?)?;
        old = r.scale(ctx, &old, &inverse)?;
        s = r.scale(ctx, &s, &inverse)?;
        t = r.scale(ctx, &t, &inverse)?;
    }
    let proof = Bezout { gcd: old, s, t };
    verify_positive_bezout(ctx, r, a, b, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyPositiveBezout`: a·s + b·t = gcd exactly; a zero GCD only for two zero inputs; otherwise the
/// GCD is monic and divides both inputs.
pub fn verify_positive_bezout<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    b: &Poly<F::E>,
    proof: &Bezout<F::E>,
) -> Res<()> {
    let as_ = r.mul(ctx, a, &proof.s)?;
    let bt = r.mul(ctx, b, &proof.t)?;
    let sum = r.add(ctx, &as_, &bt)?;
    demand(sum == proof.gcd, Code::VerificationFailed, "positive Bezout identity")?;
    if proof.gcd.is_zero() {
        return demand(
            a.is_zero() && b.is_zero(),
            Code::VerificationFailed,
            "positive zero GCD",
        );
    }
    let monic = r.leading(&proof.gcd)? == r.base.one();
    let divides_a = divide(ctx, r, a, &proof.gcd)?.remainder.is_zero();
    let divides_b = divide(ctx, r, b, &proof.gcd)?.remainder.is_zero();
    demand(
        monic && divides_a && divides_b,
        Code::VerificationFailed,
        "positive GCD normalization/divisibility",
    )
}

/// The binary digits of a nonnegative exponent, lowest first.
pub fn exponent_bits(ctx: &mut Ctx, e: &BigInt) -> Res<Vec<bool>> {
    demand(!e.is_negative(), Code::InvalidInput, "Frobenius exponent")?;
    let n = e.bit_len();
    ctx.allocate(n)?;
    let mut bits = Vec::with_capacity(n as usize);
    let mut rest = e.clone();
    for _ in 0..n {
        bits.push(rest.is_odd());
        rest = rest.shr_floor(1);
    }
    Ok(bits)
}

/// `a^e mod m` by square-and-multiply on remainders (TypeScript's `powMod`; the value is unique).
pub fn pow_mod<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    a: &Poly<F::E>,
    e: &BigInt,
    m: &Poly<F::E>,
) -> Res<Poly<F::E>> {
    let bits = exponent_bits(ctx, e)?;
    let mut base = divide(ctx, r, a, m)?.remainder;
    let mut value = divide(ctx, r, &r.one(), m)?.remainder;
    for (i, bit) in bits.iter().enumerate() {
        ctx.tick(1)?;
        if *bit {
            let t = r.mul(ctx, &value, &base)?;
            value = divide(ctx, r, &t, m)?.remainder;
        }
        if i + 1 < bits.len() {
            let t = r.mul(ctx, &base, &base)?;
            base = divide(ctx, r, &t, m)?.remainder;
        }
    }
    Ok(value)
}

/// n/ℓ for the distinct primes ℓ | n, in increasing ℓ (TypeScript's `indices`, by trial division).
pub fn prime_quotients(ctx: &mut Ctx, degree: usize) -> Res<Vec<usize>> {
    let mut out = Vec::new();
    let mut n = degree;
    let mut d = 2;
    while d * d <= n {
        ctx.tick(1)?;
        if n.is_multiple_of(d) {
            out.push(degree / d);
            while n.is_multiple_of(d) {
                n /= d;
            }
        }
        d += 1;
    }
    if n > 1 {
        out.push(degree / n);
    }
    Ok(out)
}

/// One of Rabin's exclusions: gcd(f, h_index − x) = 1 with its cofactors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exclusion<E> {
    /// n/ℓ for a prime ℓ | n.
    pub index: usize,
    /// TypeScript's Bezout of f and h_index − x.
    pub bezout: Bezout<E>,
}

/// Rabin's irreducibility evidence for a monic polynomial over a field of `size` elements (TypeScript's
/// `FiniteIrreducibility`): the Frobenius chain h₀ = x, …, h_n = x mod f and one exclusion per prime divisor of n.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Irreducibility<E> {
    /// h_i = x^{q^i} mod f for 0 ≤ i ≤ n.
    pub frobenius: Vec<Poly<E>>,
    /// gcd(f, h_{n/ℓ} − x) = 1 for each prime ℓ | n, in increasing ℓ.
    pub exclusions: Vec<Exclusion<E>>,
}

/// The irreducibility evidence of a monic polynomial over a field with `size` elements (TypeScript's
/// `finiteIrreducibility`), checked before it is returned; a reducible input fails the check.
pub fn finite_irreducibility<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    f: &Poly<F::E>,
    size: &BigInt,
) -> Res<Irreducibility<F::E>> {
    let n = f.degree().max(0) as usize;
    let xv = r.x(ctx)?;
    let x = divide(ctx, r, &xv, f)?.remainder;
    ctx.allocate(n as u64 + 1)?;
    let mut frobenius = vec![x.clone()];
    let mut h = x.clone();
    for _ in 0..n {
        h = pow_mod(ctx, r, &h, size, f)?;
        frobenius.push(h.clone());
    }
    let mut exclusions = Vec::new();
    for index in prime_quotients(ctx, n)? {
        let shifted = r.sub(ctx, &frobenius[index], &x)?;
        let bezout = positive_bezout(ctx, r, f, &shifted)?;
        exclusions.push(Exclusion { index, bezout });
    }
    let proof = Irreducibility { frobenius, exclusions };
    verify_finite_irreducibility(ctx, r, f, size, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyFiniteExtensionIrreducibility`: f monic of positive degree n, the whole chain recomputed
/// power by power, h_n = x, and one exclusion with GCD 1 for each n/ℓ, ℓ the primes of n recomputed here.
pub fn verify_finite_irreducibility<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    f: &Poly<F::E>,
    size: &BigInt,
    proof: &Irreducibility<F::E>,
) -> Res<()> {
    let n = f.degree();
    demand(
        n > 0 && r.leading(f)? == r.base.one() && proof.frobenius.len() == n as usize + 1,
        Code::VerificationFailed,
        "finite irreducibility degree/coverage",
    )?;
    let n = n as usize;
    let xv = r.x(ctx)?;
    let x = divide(ctx, r, &xv, f)?.remainder;
    demand(
        proof.frobenius[0] == x,
        Code::VerificationFailed,
        "finite Frobenius initial",
    )?;
    for i in 1..=n {
        let next = pow_mod(ctx, r, &proof.frobenius[i - 1], size, f)?;
        demand(
            next == proof.frobenius[i],
            Code::VerificationFailed,
            "finite Frobenius recurrence",
        )?;
    }
    demand(
        proof.frobenius[n] == x,
        Code::VerificationFailed,
        "finite Frobenius final",
    )?;
    let expected = prime_quotients(ctx, n)?;
    demand(
        expected.len() == proof.exclusions.len(),
        Code::VerificationFailed,
        "finite irreducibility complete exclusions",
    )?;
    for (e, index) in proof.exclusions.iter().zip(expected) {
        demand(e.index == index, Code::VerificationFailed, "finite exclusion index")?;
        let shifted = r.sub(ctx, &proof.frobenius[index], &x)?;
        verify_positive_bezout(ctx, r, f, &shifted, &e.bezout)?;
        demand(
            e.bezout.gcd == r.one(),
            Code::VerificationFailed,
            "finite irreducibility exclusion",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
