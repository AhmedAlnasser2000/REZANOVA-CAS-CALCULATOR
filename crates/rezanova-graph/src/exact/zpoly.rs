// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomials in one variable over Z (X1 specification, X1b): big-integer coefficients, lowest first, with no zero at
//! the top; the zero polynomial is the empty vector.
//!
//! Contents and primitive parts follow the usual rule: `a = cont(a)·pp(a)` with `cont(a) ≥ 0` and `pp(a)` of positive
//! leading coefficient (for `a ≠ 0`); the sign goes into the unit, so [`primitive`] returns it apart. Products, needed
//! only by exact checks, go through Kronecker substitution on `rezanova-bigint`'s fast multiplication: the coefficients
//! are packed at a power of two wide enough for every coefficient of the product, in both directions by halves (so the
//! packing costs `O(n log n)` word operations, not `O(n²)`).

use alloc::vec::Vec;

/// The coefficients' integers (`rezanova-bigint`'s), named here so that callers of the exact tier can build them.
pub use rezanova_bigint::BigInt;

use super::field::PrimeField;

/// A polynomial over Z: its coefficients, lowest first, trimmed.
pub type ZPoly = Vec<BigInt>;

/// Drops zero coefficients from the top.
pub fn trim(a: &mut ZPoly) {
    while a.last().is_some_and(BigInt::is_zero) {
        a.pop();
    }
}

/// The degree, or `None` for the zero polynomial (a trimmed vector).
pub fn degree(a: &[BigInt]) -> Option<usize> {
    a.len().checked_sub(1)
}

/// The content: the nonnegative gcd of the coefficients (zero for the zero polynomial).
pub fn content(a: &[BigInt]) -> BigInt {
    let mut g = BigInt::ZERO;
    for c in a {
        if g.is_one() {
            break;
        }
        g = g.gcd(c);
    }
    g
}

/// `(u, pp)` with `a = u·pp`, `pp` primitive with a positive leading coefficient and `u = ±cont(a)`; `(0, [])` for zero.
pub fn primitive(a: &[BigInt]) -> (BigInt, ZPoly) {
    let Some(d) = degree(a) else {
        return (BigInt::ZERO, Vec::new());
    };
    let c = content(a);
    let u = if a[d].is_negative() { -&c } else { c };
    let pp = if u.is_one() {
        a.to_vec()
    } else {
        a.iter()
            .map(|x| x.div_exact(&u).expect("the content divides"))
            .collect()
    };
    (u, pp)
}

/// The derivative.
pub fn derivative(a: &[BigInt]) -> ZPoly {
    let mut d: ZPoly = (1..a.len()).map(|i| &a[i] * &BigInt::from(i as u64)).collect();
    trim(&mut d);
    d
}

/// `c·a`.
pub fn scale(a: &[BigInt], c: &BigInt) -> ZPoly {
    if c.is_zero() {
        return Vec::new();
    }
    a.iter().map(|x| x * c).collect()
}

/// `a + b`.
pub fn add(a: &[BigInt], b: &[BigInt]) -> ZPoly {
    let n = a.len().max(b.len());
    let mut c: ZPoly = (0..n)
        .map(|i| match (a.get(i), b.get(i)) {
            (Some(x), Some(y)) => x + y,
            (Some(x), None) => x.clone(),
            (None, Some(y)) => y.clone(),
            (None, None) => BigInt::ZERO,
        })
        .collect();
    trim(&mut c);
    c
}

/// `a − b`.
pub fn sub(a: &[BigInt], b: &[BigInt]) -> ZPoly {
    let neg: ZPoly = b.iter().map(|y| -y).collect();
    add(a, &neg)
}

/// `a / b` when `b` (nonzero) divides `a` exactly over Z[x], by schoolbook long division with exact integer quotients;
/// `None` when it does not (a coefficient quotient is not an integer, or a remainder is left).
pub fn div_exact(a: &[BigInt], b: &[BigInt]) -> Option<ZPoly> {
    let n = degree(b).expect("the divisor is not zero");
    let Some(m) = degree(a) else {
        return Some(Vec::new());
    };
    if m < n {
        return None;
    }
    let mut r = a.to_vec();
    let mut q = alloc::vec![BigInt::ZERO; m - n + 1];
    for k in (0..=m - n).rev() {
        let c = r[k + n].div_exact(&b[n])?;
        if !c.is_zero() {
            for (i, y) in b.iter().enumerate() {
                r[k + i] = &r[k + i] - &(&c * y);
            }
        }
        q[k] = c;
    }
    r.iter().all(BigInt::is_zero).then_some(q)
}

/// `‖a‖₂²`, exactly.
pub fn norm2_squared(a: &[BigInt]) -> BigInt {
    a.iter().fold(BigInt::ZERO, |s, c| s + c * c)
}

/// `‖a‖₁`.
pub fn norm1(a: &[BigInt]) -> BigInt {
    a.iter().fold(BigInt::ZERO, |s, c| s + c.abs())
}

/// `‖a‖∞`.
pub fn norm_inf(a: &[BigInt]) -> BigInt {
    a.iter().map(BigInt::abs).max().unwrap_or(BigInt::ZERO)
}

/// The image of `a` modulo the field's prime, in the field's elements (not trimmed: a leading coefficient divisible by
/// the prime stays as a zero on top, for the caller to see).
pub fn reduce<F: PrimeField>(f: &F, a: &[BigInt]) -> Vec<F::Elem> {
    let p = f.modulus();
    a.iter().map(|c| f.elem(c.rem_euclid_u64(p).expect("p > 0"))).collect()
}

/// `Σ a_i 2^{b·i}` for `a[lo..hi]`, by halves.
fn pack(a: &[BigInt], b: u64) -> BigInt {
    match a.len() {
        0 => BigInt::ZERO,
        1 => a[0].clone(),
        n => {
            let h = n / 2;
            pack(&a[..h], b) + pack(&a[h..], b).shl(b * h as u64)
        }
    }
}

/// The `n` signed digits `c_i` of `v = Σ c_i 2^{b·i}`, each `|c_i| < 2^{b−1}`, by halves: the low half is the balanced
/// remainder of `v` modulo `2^{b·h}` (exact, since `|Σ_{i<h} c_i 2^{b·i}| < 2^{b·h−1}`).
fn unpack(v: &BigInt, n: usize, b: u64, out: &mut ZPoly) {
    if n == 1 {
        out.push(v.clone());
        return;
    }
    let h = n / 2;
    let k = b * h as u64;
    let hi = v.shr_floor(k);
    let mut lo = v - &hi.shl(k);
    let mut hi = hi;
    if lo.bit_len() >= k {
        // lo ∈ [2^{k−1}, 2^k): take the balanced representative lo − 2^k and carry one into the high part.
        lo = lo - BigInt::ONE.shl(k);
        hi = hi + BigInt::ONE;
    }
    unpack(&lo, h, b, out);
    unpack(&hi, n - h, b, out);
}

/// `a·b` by Kronecker substitution.
pub fn mul(a: &[BigInt], b: &[BigInt]) -> ZPoly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let n = a.len() + b.len() - 1;
    // |c_k| ≤ min(len)·‖a‖∞·‖b‖∞ < 2^{bits}; one more bit for the sign of the balanced digits.
    let bits = norm_inf(a).bit_len() + norm_inf(b).bit_len() + (a.len().min(b.len()) as u64).ilog2() as u64 + 2;
    let v = pack(a, bits) * pack(b, bits);
    let mut out = Vec::with_capacity(n);
    unpack(&v, n, bits, &mut out);
    trim(&mut out);
    out
}
