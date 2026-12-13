// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Dense univariate polynomials over an exact domain (port of `algebra/polynomial.ts`; the domains are in
//! `domain.rs`). A polynomial is its ascending coefficient vector with no trailing zeros (zero is
//! empty). Products of ℤ[x] and ℚ[x] polynomials with at least four coefficients each go through Kronecker
//! substitution, exactly as in TypeScript; shorter ones use the schoolbook method. (TypeScript's Karatsuba branch
//! needs at least 24 coefficients on both sides and so is never reached for ℤ or ℚ.)

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::Domain;
use crate::core::algebra::integer::{iexact, igcd, imul};
use crate::core::algebra::rational::{Rational, r_from_integer, rational};
use crate::core::execution::{Code, Ctx, Res, demand};

/// Below this many coefficients on either side, products in other domains are schoolbook rather than Karatsuba
/// (TypeScript's `KARATSUBA_THRESHOLD`, a crossover, not a limit).
const KARATSUBA_THRESHOLD: usize = 24;
/// Below this many coefficients on either side, products are schoolbook (TypeScript's crossover).
pub(crate) const KRONECKER_THRESHOLD: usize = 4;

#[cfg_attr(feature = "profile", track_caller)]
pub(crate) fn schoolbook<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    let n = a.len() + b.len() - 1;
    ctx.allocate(n as u64)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; n];
    for i in 0..a.len() {
        if D::is_zero(ctx, &a[i])? {
            continue;
        }
        for j in 0..b.len() {
            let p = D::mul(ctx, &a[i], &b[j])?;
            out[i + j] = D::add(ctx, &out[i + j], &p)?;
        }
    }
    Ok(out)
}

/// Integer products by Kronecker substitution: pack each polynomial into one integer at `2^K` per slot, multiply
/// once, and unpack signed digits (every product coefficient is below `2^(K−2)` in absolute value, so each
/// slot's digit in `(−2^(K−1), 2^(K−1))` is unique; the final remainder must be zero).
#[cfg_attr(feature = "profile", track_caller)]
pub(crate) fn kronecker(ctx: &mut Ctx, a: &[BigInt], b: &[BigInt]) -> Res<Vec<BigInt>> {
    let n = a.len() + b.len() - 1;
    let top = |v: &[BigInt]| v.iter().map(|c| c.abs()).max().unwrap_or(BigInt::ZERO);
    let (ma, mb) = (top(a), top(b));
    if ma.is_zero() || mb.is_zero() {
        return Ok(vec![BigInt::ZERO; n]);
    }
    let prod = imul(ctx, &ma, &mb)?;
    let bound = imul(ctx, &prod, &BigInt::from(a.len().min(b.len()) as u64))?;
    let k = bound.bit_len() + 2;
    let pack = |ctx: &mut Ctx, v: &[BigInt]| -> Res<BigInt> {
        let mut acc = BigInt::ZERO;
        for c in v.iter().rev() {
            ctx.tick(1)?;
            acc = &acc.shl(k) + c;
        }
        Ok(acc)
    };
    let pa = pack(ctx, a)?;
    let pb = pack(ctx, b)?;
    let mut p = imul(ctx, &pa, &pb)?;
    ctx.allocate(n as u64)?;
    let half = BigInt::ONE.shl(k - 1);
    let full = BigInt::ONE.shl(k);
    let mut out = Vec::with_capacity(n);
    for _ in 0..n {
        ctx.tick(1)?;
        // The low K bits of P (two's complement), as a signed digit.
        let high = p.shr_floor(k);
        let mut r = &p - &high.shl(k);
        if r >= half {
            r = &r - &full;
        }
        p = (&p - &r).shr_floor(k);
        out.push(r);
    }
    demand(p.is_zero(), Code::VerificationFailed, "Kronecker unpacking")?;
    Ok(out)
}

/// ℚ[x] products: `a = A/la`, `b = B/lb` with integer `A`, `B`, so `a·b = (A·B)/(la·lb)`.
#[cfg_attr(feature = "profile", track_caller)]
pub(crate) fn rational_kronecker(ctx: &mut Ctx, a: &[Rational], b: &[Rational]) -> Res<Vec<Rational>> {
    #[cfg_attr(feature = "profile", track_caller)]
    fn scale(ctx: &mut Ctx, v: &[Rational]) -> Res<(BigInt, Vec<BigInt>)> {
        let mut l = BigInt::ONE;
        for c in v {
            if !c.den.is_one() {
                let g = igcd(ctx, &l, &c.den)?;
                let q = iexact(ctx, &l, &g)?;
                l = imul(ctx, &q, &c.den)?;
            }
        }
        let mut ints = Vec::with_capacity(v.len());
        for c in v {
            ints.push(if c.den == l {
                c.num.clone()
            } else {
                let m = iexact(ctx, &l, &c.den)?;
                imul(ctx, &c.num, &m)?
            });
        }
        Ok((l, ints))
    }
    let (la, ia) = scale(ctx, a)?;
    let (lb, ib) = scale(ctx, b)?;
    let den = imul(ctx, &la, &lb)?;
    let mut out = Vec::new();
    for c in kronecker(ctx, &ia, &ib)? {
        out.push(if den.is_one() {
            r_from_integer(ctx, &c)?
        } else {
            rational(ctx, c, den.clone())?
        });
    }
    Ok(out)
}

/// A polynomial from coefficients: charged, checked, trailing zeros removed.
#[cfg_attr(feature = "profile", track_caller)]
pub fn make<D: Domain>(ctx: &mut Ctx, mut coefficients: Vec<D::E>) -> Res<Vec<D::E>> {
    ctx.allocate(coefficients.len() as u64 + 1)?;
    for c in &coefficients {
        D::assert(ctx, c)?;
    }
    while let Some(last) = coefficients.last() {
        if D::is_zero(ctx, last)? {
            coefficients.pop();
        } else {
            break;
        }
    }
    Ok(coefficients)
}

/// Degree (−1 for zero).
pub fn degree<E>(a: &[E]) -> isize {
    a.len() as isize - 1
}

/// The leading coefficient of a nonzero polynomial.
pub fn leading<E: Clone>(a: &[E]) -> Res<E> {
    demand(
        !a.is_empty(),
        Code::InvalidInput,
        "zero polynomial has no leading coefficient",
    )?;
    Ok(a[a.len() - 1].clone())
}

/// Equality.
#[cfg_attr(feature = "profile", track_caller)]
pub fn equal<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<bool> {
    ctx.tick(2)?;
    if a.len() != b.len() {
        return Ok(false);
    }
    for (x, y) in a.iter().zip(b) {
        if !D::equal(ctx, x, y)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `a + b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn add<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            b[i].clone()
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::add(ctx, &a[i], &b[i])?
        });
    }
    make::<D>(ctx, out)
}

/// `a − b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn sub<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            D::neg(ctx, &b[i])?
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::sub(ctx, &a[i], &b[i])?
        });
    }
    make::<D>(ctx, out)
}

/// `−a`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn neg<D: Domain>(ctx: &mut Ctx, a: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    let mut out = Vec::with_capacity(a.len());
    for c in a {
        out.push(D::neg(ctx, c)?);
    }
    make::<D>(ctx, out)
}

/// `a · c` for a scalar `c`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn scale<D: Domain>(ctx: &mut Ctx, a: &[D::E], c: &D::E) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    D::assert(ctx, c)?;
    let mut out = Vec::with_capacity(a.len());
    for v in a {
        out.push(D::mul(ctx, v, c)?);
    }
    make::<D>(ctx, out)
}

/// Exact division of every coefficient by a scalar.
#[cfg_attr(feature = "profile", track_caller)]
pub fn divide_scalar<D: Domain>(ctx: &mut Ctx, a: &[D::E], c: &D::E) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    D::assert(ctx, c)?;
    let mut out = Vec::with_capacity(a.len());
    for v in a {
        out.push(D::exact_div(ctx, v, c)?);
    }
    make::<D>(ctx, out)
}

/// `a · b`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn mul<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(2)?;
    let raw = D::multiply_arrays(ctx, a, b)?;
    make::<D>(ctx, raw)
}

/// `a^e`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn power<D: Domain>(ctx: &mut Ctx, a: &[D::E], e: u64) -> Res<Vec<D::E>> {
    let one = D::from_int(ctx, &BigInt::ONE)?;
    let mut result = make::<D>(ctx, vec![one])?;
    let mut base = a.to_vec();
    let mut e = e;
    while e > 0 {
        ctx.tick(1)?;
        if e % 2 == 1 {
            result = mul::<D>(ctx, &result, &base)?;
        }
        e /= 2;
        if e > 0 {
            base = mul::<D>(ctx, &base, &base)?;
        }
    }
    Ok(result)
}

/// `c·x^k`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn monomial<D: Domain>(ctx: &mut Ctx, c: D::E, k: usize) -> Res<Vec<D::E>> {
    ctx.allocate(k as u64 + 1)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; k + 1];
    out[k] = c;
    make::<D>(ctx, out)
}

/// The derivative.
#[cfg_attr(feature = "profile", track_caller)]
pub fn derivative<D: Domain>(ctx: &mut Ctx, a: &[D::E]) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    let mut out = Vec::with_capacity(a.len().saturating_sub(1));
    for (i, c) in a.iter().enumerate().skip(1) {
        let k = D::from_int(ctx, &BigInt::from(i as u64))?;
        out.push(D::mul(ctx, c, &k)?);
    }
    make::<D>(ctx, out)
}

/// Raw coefficient products in a domain without a substitution method: schoolbook below
/// `KARATSUBA_THRESHOLD` coefficients on either side, else Karatsuba (TypeScript's `multiplyArrays` for any domain
/// other than ℤ and ℚ). Results may carry trailing zeros.
#[cfg_attr(feature = "profile", track_caller)]
pub fn multiply_arrays_generic<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    if a.len().min(b.len()) < KARATSUBA_THRESHOLD {
        return schoolbook::<D>(ctx, a, b);
    }
    let m = a.len().max(b.len()) / 2;
    let split = |v: &[D::E]| -> (Vec<D::E>, Vec<D::E>) {
        let k = m.min(v.len());
        (v[..k].to_vec(), v[k..].to_vec())
    };
    let (a0, a1) = split(a);
    let (b0, b1) = split(b);
    ctx.allocate((a.len() + b.len()) as u64)?;
    let z0 = multiply_arrays_generic::<D>(ctx, &a0, &b0)?;
    let z2 = multiply_arrays_generic::<D>(ctx, &a1, &b1)?;
    let sa = add_arrays::<D>(ctx, &a0, &a1)?;
    let sb = add_arrays::<D>(ctx, &b0, &b1)?;
    let mid = multiply_arrays_generic::<D>(ctx, &sa, &sb)?;
    let partial = sub_arrays::<D>(ctx, &mid, &z0)?;
    let z1 = sub_arrays::<D>(ctx, &partial, &z2)?;
    let n = a.len() + b.len() - 1;
    ctx.allocate(n as u64)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; n];
    for (src, offset) in [(&z0, 0), (&z1, m), (&z2, 2 * m)] {
        for (i, v) in src.iter().enumerate() {
            if i + offset < n {
                out[i + offset] = D::add(ctx, &out[i + offset], v)?;
            }
        }
    }
    Ok(out)
}

#[cfg_attr(feature = "profile", track_caller)]
fn add_arrays<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            b[i].clone()
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::add(ctx, &a[i], &b[i])?
        });
    }
    Ok(out)
}

#[cfg_attr(feature = "profile", track_caller)]
fn sub_arrays<D: Domain>(ctx: &mut Ctx, a: &[D::E], b: &[D::E]) -> Res<Vec<D::E>> {
    let n = a.len().max(b.len());
    ctx.allocate(n as u64)?;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        out.push(if i >= a.len() {
            D::neg(ctx, &b[i])?
        } else if i >= b.len() {
            a[i].clone()
        } else {
            D::sub(ctx, &a[i], &b[i])?
        });
    }
    Ok(out)
}

/// The constant polynomial `c`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn constant<D: Domain>(ctx: &mut Ctx, c: D::E) -> Res<Vec<D::E>> {
    make::<D>(ctx, vec![c])
}

/// The polynomial 1.
#[cfg_attr(feature = "profile", track_caller)]
pub fn one<D: Domain>(ctx: &mut Ctx) -> Res<Vec<D::E>> {
    let c = D::from_int(ctx, &BigInt::ONE)?;
    make::<D>(ctx, vec![c])
}

/// The zero polynomial.
#[cfg_attr(feature = "profile", track_caller)]
pub fn zero<D: Domain>(ctx: &mut Ctx) -> Res<Vec<D::E>> {
    make::<D>(ctx, Vec::new())
}

/// A polynomial from integer coefficients (TypeScript's `fromIntegers`).
#[cfg_attr(feature = "profile", track_caller)]
pub fn from_integers<D: Domain>(ctx: &mut Ctx, coefficients: &[BigInt]) -> Res<Vec<D::E>> {
    let mut out = Vec::with_capacity(coefficients.len());
    for c in coefficients {
        out.push(D::from_int(ctx, c)?);
    }
    make::<D>(ctx, out)
}

/// `a · x^k`.
#[cfg_attr(feature = "profile", track_caller)]
pub fn shift<D: Domain>(ctx: &mut Ctx, a: &[D::E], k: usize) -> Res<Vec<D::E>> {
    ctx.tick(1)?;
    if a.is_empty() {
        return Ok(Vec::new());
    }
    ctx.allocate(k as u64)?;
    let zero = D::from_int(ctx, &BigInt::ZERO)?;
    let mut out = vec![zero; k];
    out.extend_from_slice(a);
    make::<D>(ctx, out)
}

/// Horner evaluation at a domain element.
#[cfg_attr(feature = "profile", track_caller)]
pub fn evaluate<D: Domain>(ctx: &mut Ctx, a: &[D::E], x: &D::E) -> Res<D::E> {
    ctx.tick(1)?;
    D::assert(ctx, x)?;
    let mut acc = D::from_int(ctx, &BigInt::ZERO)?;
    for c in a.iter().rev() {
        let p = D::mul(ctx, &acc, x)?;
        acc = D::add(ctx, &p, c)?;
    }
    Ok(acc)
}
