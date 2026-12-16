// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Dense polynomials over GF(p) (X1 specification, X1a): a polynomial is a vector of field elements, lowest
//! coefficient first, with no zero at the top (`trim`); the zero polynomial is the empty vector. The gcd is the
//! classical Euclidean algorithm (half-gcd is measured at X1b, for degree 870); Yun's square-free split needs
//! `p > deg`, which X1's 31-bit primes give for every degree it meets.

use alloc::vec;
use alloc::vec::Vec;

use super::field::PrimeField;

/// A polynomial over the field `F`: its coefficients, lowest first, trimmed.
pub type Poly<F> = Vec<<F as PrimeField>::Elem>;

/// Drops zero coefficients from the top.
pub fn trim<F: PrimeField>(f: &F, a: &mut Vec<F::Elem>) {
    while let Some(&c) = a.last() {
        if !f.is_zero(c) {
            break;
        }
        a.pop();
    }
}

/// The degree, or `None` for the zero polynomial (a trimmed vector).
pub fn degree<T>(a: &[T]) -> Option<usize> {
    a.len().checked_sub(1)
}

/// `a + b`.
pub fn add<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    let mut c: Vec<F::Elem> = (0..a.len().max(b.len()))
        .map(|i| {
            f.add(
                a.get(i).copied().unwrap_or_default(),
                b.get(i).copied().unwrap_or_default(),
            )
        })
        .collect();
    trim(f, &mut c);
    c
}

/// `a − b`.
pub fn sub<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    let mut c: Vec<F::Elem> = (0..a.len().max(b.len()))
        .map(|i| {
            f.sub(
                a.get(i).copied().unwrap_or_default(),
                b.get(i).copied().unwrap_or_default(),
            )
        })
        .collect();
    trim(f, &mut c);
    c
}

/// `c·a`.
pub fn scale<F: PrimeField>(f: &F, a: &[F::Elem], c: F::Elem) -> Vec<F::Elem> {
    if f.is_zero(c) {
        return Vec::new();
    }
    let k = f.constant(c);
    a.iter().map(|&x| f.mul_const(x, k)).collect()
}

/// `a·b` (schoolbook).
pub fn mul<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut c = vec![f.zero(); a.len() + b.len() - 1];
    for (i, &x) in a.iter().enumerate() {
        if f.is_zero(x) {
            continue;
        }
        let k = f.constant(x);
        for (j, &y) in b.iter().enumerate() {
            c[i + j] = f.add(c[i + j], f.mul_const(y, k));
        }
    }
    trim(f, &mut c);
    c
}

/// `(q, r)` with `a = q·b + r` and `deg r < deg b`; `None` when `b` is zero.
pub fn div_rem<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Option<(Poly<F>, Poly<F>)> {
    let nb = degree(b)?;
    let inv = f.constant(f.inv(b[nb])?);
    let mut r = a.to_vec();
    trim(f, &mut r);
    if r.len() <= nb {
        return Some((Vec::new(), r));
    }
    let mut q = vec![f.zero(); r.len() - nb];
    for d in (nb..r.len()).rev() {
        let c = f.mul_const(r[d], inv);
        q[d - nb] = c;
        if f.is_zero(c) {
            continue;
        }
        let k = f.constant(c);
        for i in 0..nb {
            r[d - nb + i] = f.sub(r[d - nb + i], f.mul_const(b[i], k));
        }
        r[d] = f.zero();
    }
    r.truncate(nb);
    trim(f, &mut r);
    trim(f, &mut q);
    Some((q, r))
}

/// `a / b` when `b` divides `a`, else `None`.
pub fn div_exact<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Option<Vec<F::Elem>> {
    let (q, r) = div_rem(f, a, b)?;
    if r.is_empty() { Some(q) } else { None }
}

/// The derivative.
pub fn derivative<F: PrimeField>(f: &F, a: &[F::Elem]) -> Vec<F::Elem> {
    let mut d: Vec<F::Elem> = (1..a.len()).map(|i| f.mul(a[i], f.elem(i as u64))).collect();
    trim(f, &mut d);
    d
}

/// `a` divided by its leading coefficient (zero stays zero).
pub fn monic<F: PrimeField>(f: &F, a: &[F::Elem]) -> Vec<F::Elem> {
    match degree(a) {
        None => Vec::new(),
        Some(d) => scale(
            f,
            a,
            f.inv(a[d])
                .expect("a trimmed polynomial has a nonzero leading coefficient"),
        ),
    }
}

/// The monic greatest common divisor (zero when both are zero), by the classical Euclidean algorithm.
pub fn gcd<F: PrimeField>(f: &F, a: &[F::Elem], b: &[F::Elem]) -> Vec<F::Elem> {
    let mut x = a.to_vec();
    let mut y = b.to_vec();
    trim(f, &mut x);
    trim(f, &mut y);
    while !y.is_empty() {
        let (_, r) = div_rem(f, &x, &y).expect("y is not zero");
        x = y;
        y = r;
    }
    monic(f, &x)
}

/// `(g, a/g, b/g)` with `g = gcd(a, b)` monic.
pub type GcdCofactors<E> = (Vec<E>, Vec<E>, Vec<E>);

/// Yun's square-free split of `a` (nonzero, `p > deg a`): monic, pairwise coprime, square-free `g_1, g_2, …, g_k` with
/// `a = lc(a)·g_1·g_2²⋯g_k^k` and `g_k ≠ 1` (Yun 1976, Algorithm (c)). A constant `a` gives the empty list. The gcds
/// and their cofactors are the classical ones.
pub fn square_free<F: PrimeField>(f: &F, a: &[F::Elem]) -> Vec<Vec<F::Elem>> {
    square_free_by(f, a, |x, y| {
        let g = gcd(f, x, y);
        let cx = div_exact(f, x, &g).expect("the gcd divides");
        let cy = div_exact(f, y, &g).expect("the gcd divides");
        (g, cx, cy)
    })
}

/// Yun's split as [`square_free`], each gcd with its cofactors from `step(x, y)` (called with `x ≠ 0` monic, `deg y <
/// deg x`; it returns `(g, x/g, y/g)`, `g` monic).
pub fn square_free_by<F, S>(f: &F, a: &[F::Elem], mut step: S) -> Vec<Vec<F::Elem>>
where
    F: PrimeField,
    S: FnMut(&[F::Elem], &[F::Elem]) -> GcdCofactors<F::Elem>,
{
    let mut a = a.to_vec();
    trim(f, &mut a);
    let n = degree(&a).expect("Yun's split of a nonzero polynomial");
    assert!(f.modulus() > n as u64, "Yun's split needs p > deg");
    let a = monic(f, &a);
    let da = derivative(f, &a);
    let (_, mut c, e) = step(&a, &da);
    let mut d = sub(f, &e, &derivative(f, &c));
    let mut out = Vec::new();
    // The loop runs once per multiplicity, so at most deg a times; a field that broke that would stop here.
    for _ in 0..n {
        if degree(&c).is_none_or(|k| k == 0) {
            break;
        }
        let (gi, c_next, d_next) = step(&c, &d);
        d = sub(f, &d_next, &derivative(f, &c_next));
        c = c_next;
        out.push(gi);
    }
    assert_eq!(degree(&c), Some(0), "Yun's loop ends within deg a steps");
    // The last g_i pushed is the last C of positive degree, so it is not 1.
    out
}
