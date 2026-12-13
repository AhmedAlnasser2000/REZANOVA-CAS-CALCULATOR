// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Polynomials in y with power-series coefficients in x, over F_p or ℚ (W2c, `docs/architecture/equation/w2-spec.md`
//! §6.2.1): multiplication truncated at a precision in x, derivatives, series inverses, division by a polynomial
//! whose leading coefficient is a unit of K[[x]], and multifactor Hensel lifting of a monic factorization of F(0, y)
//! to F in K[[x]][y], one power of x at a time. Lecerf's recombination lifts modulo a word prime and rebuilds the
//! recombined groups over ℚ with the same code.

use rezanova_bigint::BigInt;

use crate::core::algebra::modular::{add_mod, inv_mod, mul_mod, sub_mod};
use crate::core::algebra::rational::{Rational, r_add, r_inverse, r_multiply, r_subtract, rational};
use crate::core::execution::{Code, Ctx, Res, demand};

/// A field the series arithmetic runs over.
pub trait Fld {
    /// Its elements.
    type E: Clone + PartialEq + std::fmt::Debug;
    /// Zero.
    fn zero(&self) -> Self::E;
    /// One.
    fn one(&self) -> Self::E;
    /// Whether `a` is zero.
    fn is_zero(&self, a: &Self::E) -> bool;
    /// An integer's image.
    fn of_int(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Self::E>;
    /// `a + b`.
    fn add(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a − b`.
    fn sub(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a·b`.
    fn mul(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E>;
    /// `a⁻¹`.
    fn inv(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;
}

/// F_p for a word prime p.
#[derive(Clone, Copy, Debug)]
pub struct ModP(pub u64);

impl Fld for ModP {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
    fn of_int(&self, ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
        ctx.tick(1)?;
        Ok(n.rem_euclid_u64(self.0).unwrap_or(0))
    }
    fn add(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(add_mod(*a, *b, self.0))
    }
    fn sub(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(sub_mod(*a, *b, self.0))
    }
    fn mul(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(mul_mod(*a, *b, self.0))
    }
    fn inv(&self, ctx: &mut Ctx, a: &u64) -> Res<u64> {
        ctx.tick(1)?;
        inv_mod(*a, self.0)
    }
}

/// ℚ.
#[derive(Clone, Copy, Debug)]
pub struct Rat;

impl Fld for Rat {
    type E = Rational;
    fn zero(&self) -> Rational {
        Rational {
            num: BigInt::ZERO,
            den: BigInt::ONE,
        }
    }
    fn one(&self) -> Rational {
        Rational {
            num: BigInt::ONE,
            den: BigInt::ONE,
        }
    }
    fn is_zero(&self, a: &Rational) -> bool {
        a.num.is_zero()
    }
    fn of_int(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Rational> {
        rational(ctx, n.clone(), BigInt::ONE)
    }
    fn add(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_add(ctx, a, b)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_subtract(ctx, a, b)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Rational, b: &Rational) -> Res<Rational> {
        r_multiply(ctx, a, b)
    }
    fn inv(&self, ctx: &mut Ctx, a: &Rational) -> Res<Rational> {
        r_inverse(ctx, a)
    }
}

/// A polynomial over the field, ascending and trimmed.
pub type Uni<E> = Vec<E>;

/// A quotient and a remainder.
pub type QuoRem<T> = (T, T);

/// Removes trailing zeros.
pub fn u_trim<K: Fld>(k: &K, mut a: Uni<K::E>) -> Uni<K::E> {
    while a.last().is_some_and(|c| k.is_zero(c)) {
        a.pop();
    }
    a
}

/// `a·b`.
pub fn u_mul<K: Fld>(k: &K, ctx: &mut Ctx, a: &[K::E], b: &[K::E]) -> Res<Uni<K::E>> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    ctx.allocate((a.len() + b.len()) as u64)?;
    let mut out = vec![k.zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        if k.is_zero(x) {
            continue;
        }
        for (j, y) in b.iter().enumerate() {
            let p = k.mul(ctx, x, y)?;
            out[i + j] = k.add(ctx, &out[i + j], &p)?;
        }
    }
    Ok(u_trim(k, out))
}

/// `a − b`.
pub fn u_sub<K: Fld>(k: &K, ctx: &mut Ctx, a: &[K::E], b: &[K::E]) -> Res<Uni<K::E>> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for i in 0..len {
        let x = a.get(i).cloned().unwrap_or_else(|| k.zero());
        let y = b.get(i).cloned().unwrap_or_else(|| k.zero());
        out.push(k.sub(ctx, &x, &y)?);
    }
    Ok(u_trim(k, out))
}

/// `(q, r)` with `a = q·b + r`, `deg r < deg b`.
pub fn u_div_rem<K: Fld>(k: &K, ctx: &mut Ctx, a: &[K::E], b: &[K::E]) -> Res<QuoRem<Uni<K::E>>> {
    demand(!b.is_empty(), Code::DivisionByZero, "series polynomial division")?;
    let db = b.len() - 1;
    let inv = k.inv(ctx, &b[db])?;
    let mut r = u_trim(k, a.to_vec());
    let mut q = vec![k.zero(); r.len().saturating_sub(db)];
    while r.len() > db {
        let top = r.len() - 1;
        let c = k.mul(ctx, &r[top], &inv)?;
        for j in 0..=db {
            let m = k.mul(ctx, &c, &b[j])?;
            r[top - db + j] = k.sub(ctx, &r[top - db + j], &m)?;
        }
        q[top - db] = c;
        r = u_trim(k, r);
    }
    Ok((u_trim(k, q), r))
}

/// The inverse of `a` modulo `m` (coprime), of degree below `deg m`.
pub fn u_inverse_mod<K: Fld>(k: &K, ctx: &mut Ctx, a: &[K::E], m: &[K::E]) -> Res<Uni<K::E>> {
    let (mut r0, mut r1) = (u_trim(k, m.to_vec()), u_div_rem(k, ctx, a, m)?.1);
    let (mut t0, mut t1): (Uni<K::E>, Uni<K::E>) = (Vec::new(), vec![k.one()]);
    while !r1.is_empty() {
        let (q, r) = u_div_rem(k, ctx, &r0, &r1)?;
        r0 = std::mem::replace(&mut r1, r);
        let qt = u_mul(k, ctx, &q, &t1)?;
        let t2 = u_sub(k, ctx, &t0, &qt)?;
        t0 = std::mem::replace(&mut t1, t2);
    }
    demand(
        r0.len() == 1,
        Code::VerificationFailed,
        "series lifting: factors not coprime",
    )?;
    let inv = k.inv(ctx, &r0[0])?;
    let scaled: Vec<K::E> = {
        let mut out = Vec::with_capacity(t0.len());
        for c in &t0 {
            out.push(k.mul(ctx, c, &inv)?);
        }
        out
    };
    Ok(u_div_rem(k, ctx, &scaled, m)?.1)
}

/// A polynomial in y whose coefficients are series (or polynomials) in x: `a[l][i]` is the coefficient of yˡxⁱ.
pub type Yx<E> = Vec<Vec<E>>;

/// The product of two series in x, truncated below xᵖʳᵉᶜ.
pub fn row_mul<K: Fld>(k: &K, ctx: &mut Ctx, a: &[K::E], b: &[K::E], prec: usize) -> Res<Vec<K::E>> {
    let mut out = vec![k.zero(); prec];
    for (i, x) in a.iter().enumerate().take(prec) {
        if k.is_zero(x) {
            continue;
        }
        for (j, y) in b.iter().enumerate().take(prec - i) {
            let p = k.mul(ctx, x, y)?;
            out[i + j] = k.add(ctx, &out[i + j], &p)?;
        }
    }
    Ok(out)
}

/// The inverse of a series with a nonzero constant term, below xᵖʳᵉᶜ.
pub fn row_inv<K: Fld>(k: &K, ctx: &mut Ctx, c: &[K::E], prec: usize) -> Res<Vec<K::E>> {
    demand(
        c.first().is_some_and(|v| !k.is_zero(v)),
        Code::DivisionByZero,
        "series inverse of a non-unit",
    )?;
    let c0 = k.inv(ctx, &c[0])?;
    let mut out = vec![k.zero(); prec];
    out[0] = c0.clone();
    for n in 1..prec {
        let mut s = k.zero();
        for i in 1..=n.min(c.len().saturating_sub(1)) {
            let p = k.mul(ctx, &c[i], &out[n - i])?;
            s = k.add(ctx, &s, &p)?;
        }
        let neg = k.sub(ctx, &k.zero(), &s)?;
        out[n] = k.mul(ctx, &neg, &c0)?;
    }
    Ok(out)
}

fn pad<K: Fld>(k: &K, row: &[K::E], prec: usize) -> Vec<K::E> {
    let mut out: Vec<K::E> = row.iter().take(prec).cloned().collect();
    out.resize(prec, k.zero());
    out
}

/// `a·b` truncated below xᵖʳᵉᶜ, with `prec` coefficients in every row.
pub fn yx_mul<K: Fld>(k: &K, ctx: &mut Ctx, a: &Yx<K::E>, b: &Yx<K::E>, prec: usize) -> Res<Yx<K::E>> {
    if a.is_empty() || b.is_empty() {
        return Ok(Vec::new());
    }
    ctx.allocate(((a.len() + b.len()) * prec) as u64)?;
    let mut out = vec![vec![k.zero(); prec]; a.len() + b.len() - 1];
    for (l1, ra) in a.iter().enumerate() {
        for (l2, rb) in b.iter().enumerate() {
            let p = row_mul(k, ctx, ra, rb, prec)?;
            for i in 0..prec {
                out[l1 + l2][i] = k.add(ctx, &out[l1 + l2][i], &p[i])?;
            }
        }
    }
    Ok(out)
}

/// `a − b`, rows padded to `prec`.
pub fn yx_sub<K: Fld>(k: &K, ctx: &mut Ctx, a: &Yx<K::E>, b: &Yx<K::E>, prec: usize) -> Res<Yx<K::E>> {
    let len = a.len().max(b.len());
    let mut out = Vec::with_capacity(len);
    for l in 0..len {
        let ra = a
            .get(l)
            .map(|r| pad(k, r, prec))
            .unwrap_or_else(|| vec![k.zero(); prec]);
        let rb = b
            .get(l)
            .map(|r| pad(k, r, prec))
            .unwrap_or_else(|| vec![k.zero(); prec]);
        let mut row = Vec::with_capacity(prec);
        for i in 0..prec {
            row.push(k.sub(ctx, &ra[i], &rb[i])?);
        }
        out.push(row);
    }
    Ok(out)
}

/// `∂a/∂y`.
pub fn yx_dy<K: Fld>(k: &K, ctx: &mut Ctx, a: &Yx<K::E>) -> Res<Yx<K::E>> {
    let mut out = Vec::new();
    for (l, row) in a.iter().enumerate().skip(1) {
        let c = k.of_int(ctx, &BigInt::from(l as u64))?;
        let mut r = Vec::with_capacity(row.len());
        for v in row {
            r.push(k.mul(ctx, v, &c)?);
        }
        out.push(r);
    }
    Ok(out)
}

/// `∂a/∂x`.
pub fn yx_dx<K: Fld>(k: &K, ctx: &mut Ctx, a: &Yx<K::E>) -> Res<Yx<K::E>> {
    let mut out = Vec::with_capacity(a.len());
    for row in a {
        let mut r = Vec::with_capacity(row.len());
        for (i, v) in row.iter().enumerate().skip(1) {
            let c = k.of_int(ctx, &BigInt::from(i as u64))?;
            r.push(k.mul(ctx, v, &c)?);
        }
        r.push(k.zero());
        out.push(r);
    }
    Ok(out)
}

/// `(q, r)` with `a = q·f + r` in K[[x]][y] below xᵖʳᵉᶜ, `deg_y r < deg_y f`, for `f` whose leading coefficient in y
/// is a unit of K[[x]].
pub fn yx_div_rem<K: Fld>(k: &K, ctx: &mut Ctx, a: &Yx<K::E>, f: &Yx<K::E>, prec: usize) -> Res<QuoRem<Yx<K::E>>> {
    let df = f.len() - 1;
    let cinv = row_inv(k, ctx, &f[df], prec)?;
    let mut r: Yx<K::E> = a.iter().map(|row| pad(k, row, prec)).collect();
    let qlen = r.len().saturating_sub(df);
    let mut q = vec![vec![k.zero(); prec]; qlen];
    for l in (df..r.len()).rev() {
        let c = row_mul(k, ctx, &r[l], &cinv, prec)?;
        for (t, ft) in f.iter().enumerate() {
            let m = row_mul(k, ctx, &c, ft, prec)?;
            for i in 0..prec {
                r[l - df + t][i] = k.sub(ctx, &r[l - df + t][i], &m[i])?;
            }
        }
        q[l - df] = c;
    }
    r.truncate(df);
    Ok((q, r))
}

/// The coefficient of xⁱ as a polynomial in y.
fn x_coefficient<K: Fld>(k: &K, a: &Yx<K::E>, i: usize) -> Uni<K::E> {
    u_trim(
        k,
        a.iter()
            .map(|row| row.get(i).cloned().unwrap_or_else(|| k.zero()))
            .collect(),
    )
}

/// Lifts the monic, pairwise coprime `fibre` with ∏ fibre = F̄(0, y) to the monic analytic factors of F̄ (monic in
/// y) below xᵖʳᵉᶜ, one power of x at a time: with Σ sᵢ·∏_{j≠i} fⱼ = 1, the correction of xᵏ is eₖ·sᵢ mod fᵢ.
pub fn hensel_lift<K: Fld>(
    k: &K,
    ctx: &mut Ctx,
    fbar: &Yx<K::E>,
    fibre: &[Uni<K::E>],
    prec: usize,
) -> Res<Vec<Yx<K::E>>> {
    let s = fibre.len();
    let mut cofactors = Vec::with_capacity(s);
    for i in 0..s {
        let mut others = vec![k.one()];
        for (j, f) in fibre.iter().enumerate() {
            if j != i {
                others = u_mul(k, ctx, &others, f)?;
            }
        }
        cofactors.push(u_inverse_mod(k, ctx, &others, &fibre[i])?);
    }
    let mut lifted: Vec<Yx<K::E>> = fibre
        .iter()
        .map(|f| f.iter().map(|c| pad(k, std::slice::from_ref(c), prec)).collect())
        .collect();
    for step in 1..prec {
        ctx.tick(1)?;
        let mut product = vec![pad(k, &[k.one()], prec)];
        for f in &lifted {
            product = yx_mul(k, ctx, &product, f, step + 1)?;
        }
        let target = x_coefficient(k, fbar, step);
        let got = x_coefficient(k, &product, step);
        let e = u_sub(k, ctx, &target, &got)?;
        if e.is_empty() {
            continue;
        }
        for i in 0..s {
            let t = u_mul(k, ctx, &e, &cofactors[i])?;
            let delta = u_div_rem(k, ctx, &t, &fibre[i])?.1;
            for (l, c) in delta.iter().enumerate() {
                lifted[i][l][step] = c.clone();
            }
        }
    }
    Ok(lifted)
}

/// F̄ = F / lc_y(F) below xᵖʳᵉᶜ, for F with a unit leading coefficient in K[[x]].
pub fn monic_in_y<K: Fld>(k: &K, ctx: &mut Ctx, f: &Yx<K::E>, prec: usize) -> Res<Yx<K::E>> {
    let d = f.len() - 1;
    let cinv = row_inv(k, ctx, &f[d], prec)?;
    let mut out = Vec::with_capacity(f.len());
    for row in f {
        out.push(row_mul(k, ctx, row, &cinv, prec)?);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "bivariate_series_tests.rs"]
mod tests;
