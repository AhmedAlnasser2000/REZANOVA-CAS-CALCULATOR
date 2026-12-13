// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! W2b: arithmetic in a number field K = ℚ[z]/(m), m monic and irreducible over ℚ (`docs/architecture/equation/
//! w2-spec.md` §5). The field operations and Euclid in K[y] are lifted unchanged from `decision/number_field_zeros.rs`.
//!
//! **Representation.** An element is a polynomial in z of degree below deg m with rational coefficients, lowest
//! degree first; zero is the empty vector. A polynomial over K is a vector of elements, lowest degree first, without
//! trailing zeros. θ, the class of z, need not be an algebraic integer (Encarnación 1995: keeping the given generator
//! is cheaper than converting to an integral one).
//!
//! **The norm.** For F ∈ K[y], N(F) = Res_z(m(z), F(y, z)) = ∏_σ F^σ(y) over the d embeddings σ of K (m is monic).
//! It is computed exactly at y = 0, 1, …, d·deg F and interpolated; its degree is d·deg F and its leading
//! coefficient N(lc F) ≠ 0, both checked.

use rezanova_bigint::BigInt;

use crate::core::algebra::domain::QQ;
use crate::core::algebra::polynomial as poly;
use crate::core::algebra::polynomial_division::{divide_with_remainder, integer_to_rational, monic};
use crate::core::algebra::polynomial_gcd::extended_gcd_q;
use crate::core::algebra::rational::{Rational, r_add, r_divide, r_from_integer, r_multiply, r_subtract};
use crate::core::algebra::subresultant::resultant_q;
use crate::core::execution::{Code, Ctx, Res, demand};

/// An element of K.
pub type K = Vec<Rational>;
/// A polynomial over K, lowest degree first.
pub type KPoly = Vec<K>;

/// The field ℚ[z]/(m).
#[derive(Clone, Debug)]
pub struct NumberField {
    /// The monic defining polynomial over ℚ.
    pub m: K,
}

impl NumberField {
    /// K = ℚ[z]/(m) for an integer polynomial m of degree ≥ 1, irreducible over ℚ (the caller's guarantee).
    pub fn from_integer(ctx: &mut Ctx, m: &[BigInt]) -> Res<NumberField> {
        demand(m.len() >= 2, Code::InvalidInput, "a defining polynomial of degree ≥ 1")?;
        let q = integer_to_rational(ctx, m)?;
        Ok(NumberField {
            m: monic::<QQ>(ctx, &q)?,
        })
    }

    /// [K:ℚ].
    pub fn degree(&self) -> usize {
        self.m.len() - 1
    }

    /// a mod m.
    pub fn reduce(&self, ctx: &mut Ctx, a: &K) -> Res<K> {
        Ok(divide_with_remainder::<QQ>(ctx, a, &self.m)?.1)
    }

    /// a + b.
    pub fn add(&self, ctx: &mut Ctx, a: &K, b: &K) -> Res<K> {
        poly::add::<QQ>(ctx, a, b)
    }

    /// a − b.
    pub fn sub(&self, ctx: &mut Ctx, a: &K, b: &K) -> Res<K> {
        poly::sub::<QQ>(ctx, a, b)
    }

    /// a·b.
    pub fn mul(&self, ctx: &mut Ctx, a: &K, b: &K) -> Res<K> {
        let p = poly::mul::<QQ>(ctx, a, b)?;
        self.reduce(ctx, &p)
    }

    /// 1/a for a ≠ 0, by the extended gcd with m.
    pub fn inverse(&self, ctx: &mut Ctx, a: &K) -> Res<K> {
        let e = extended_gcd_q(ctx, a, &self.m)?;
        demand(
            poly::degree(&e.gcd) == 0,
            Code::VerificationFailed,
            "a nonzero element of a number field is invertible",
        )?;
        self.reduce(ctx, &e.s)
    }

    /// The rational q as an element.
    pub fn rational(&self, ctx: &mut Ctx, q: &Rational) -> Res<K> {
        poly::constant::<QQ>(ctx, q.clone())
    }

    /// θ, the class of z.
    pub fn generator(&self, ctx: &mut Ctx) -> Res<K> {
        let zero = r_from_integer(ctx, &BigInt::ZERO)?;
        let one = r_from_integer(ctx, &BigInt::ONE)?;
        let z = poly::make::<QQ>(ctx, vec![zero, one])?;
        self.reduce(ctx, &z)
    }

    /// a(x): the polynomial a in z evaluated at x ∈ K (Horner), for rewriting an element in another generator.
    pub fn compose(&self, ctx: &mut Ctx, a: &K, x: &K) -> Res<K> {
        let mut acc: K = Vec::new();
        for c in a.iter().rev() {
            ctx.tick(1)?;
            acc = self.mul(ctx, &acc, x)?;
            let cc = poly::constant::<QQ>(ctx, c.clone())?;
            acc = self.add(ctx, &acc, &cc)?;
        }
        Ok(acc)
    }

    /// A polynomial over K without trailing zeros.
    pub fn trim(&self, a: &[K]) -> KPoly {
        let mut out = a.to_vec();
        while out.last().is_some_and(|c| c.is_empty()) {
            out.pop();
        }
        out
    }

    /// A polynomial over ℚ as one over K.
    pub fn lift(&self, ctx: &mut Ctx, a: &[Rational]) -> Res<KPoly> {
        let mut out = Vec::with_capacity(a.len());
        for c in a {
            out.push(poly::constant::<QQ>(ctx, c.clone())?);
        }
        Ok(self.trim(&out))
    }

    /// a + b in K[y].
    pub fn add_poly(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        let mut out = Vec::with_capacity(a.len().max(b.len()));
        for i in 0..a.len().max(b.len()) {
            let x = a.get(i).cloned().unwrap_or_default();
            let y = b.get(i).cloned().unwrap_or_default();
            out.push(self.add(ctx, &x, &y)?);
        }
        Ok(self.trim(&out))
    }

    /// a − b in K[y].
    pub fn sub_poly(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        let mut out = Vec::with_capacity(a.len().max(b.len()));
        for i in 0..a.len().max(b.len()) {
            let x = a.get(i).cloned().unwrap_or_default();
            let y = b.get(i).cloned().unwrap_or_default();
            out.push(self.sub(ctx, &x, &y)?);
        }
        Ok(self.trim(&out))
    }

    /// a·b in K[y] (schoolbook; products of elements reduced once per coefficient).
    pub fn mul_poly(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        ctx.allocate((a.len() + b.len()) as u64)?;
        let mut out: Vec<K> = vec![Vec::new(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            if x.is_empty() {
                continue;
            }
            for (j, y) in b.iter().enumerate() {
                let p = poly::mul::<QQ>(ctx, x, y)?;
                out[i + j] = poly::add::<QQ>(ctx, &out[i + j], &p)?;
            }
        }
        let mut reduced = Vec::with_capacity(out.len());
        for c in &out {
            reduced.push(self.reduce(ctx, c)?);
        }
        Ok(self.trim(&reduced))
    }

    /// c·a for c ∈ K.
    pub fn scale_poly(&self, ctx: &mut Ctx, a: &[K], c: &K) -> Res<KPoly> {
        let mut out = Vec::with_capacity(a.len());
        for x in a {
            out.push(self.mul(ctx, x, c)?);
        }
        Ok(self.trim(&out))
    }

    /// a/lc(a), for a ≠ 0.
    pub fn monic_poly(&self, ctx: &mut Ctx, a: &[K]) -> Res<KPoly> {
        let a = self.trim(a);
        demand(!a.is_empty(), Code::InvalidInput, "monic of the zero polynomial")?;
        let inv = self.inverse(ctx, &a[a.len() - 1])?;
        self.scale_poly(ctx, &a, &inv)
    }

    /// d/dy a.
    pub fn derivative(&self, ctx: &mut Ctx, a: &[K]) -> Res<KPoly> {
        let mut out = Vec::with_capacity(a.len().saturating_sub(1));
        for (i, c) in a.iter().enumerate().skip(1) {
            let k = r_from_integer(ctx, &BigInt::from(i as u64))?;
            let kk = poly::constant::<QQ>(ctx, k)?;
            out.push(self.mul(ctx, c, &kk)?);
        }
        Ok(self.trim(&out))
    }

    /// a = q·b + r in K[y] (b ≠ 0).
    pub fn divide(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<(KPoly, KPoly)> {
        let mut r = self.trim(a);
        let db = b.len() - 1;
        let inv = self.inverse(ctx, &b[db])?;
        let mut q: KPoly = Vec::with_capacity(r.len().saturating_sub(db));
        for _ in 0..r.len().saturating_sub(db) {
            q.push(poly::zero::<QQ>(ctx)?);
        }
        let mut k = r.len() as isize - 1;
        while k >= db as isize {
            ctx.tick(1)?;
            let ku = k as usize;
            if !r[ku].is_empty() {
                let c = self.mul(ctx, &r[ku], &inv)?;
                q[ku - db] = c.clone();
                for j in 0..=db {
                    let t = self.mul(ctx, &c, &b[j])?;
                    r[ku - db + j] = self.sub(ctx, &r[ku - db + j], &t)?;
                }
            }
            k -= 1;
        }
        let rest = self.trim(&r[..db.min(r.len())]);
        Ok((self.trim(&q), rest))
    }

    /// a/b when b divides a exactly in K[y]; an error otherwise.
    pub fn exact_quotient(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        let (q, r) = self.divide(ctx, a, b)?;
        demand(r.is_empty(), Code::NonexactDivision, "exact division in K[y]")?;
        Ok(q)
    }

    /// The monic gcd in K[y] by Euclid (not both zero).
    pub fn gcd(&self, ctx: &mut Ctx, a: &[K], b: &[K]) -> Res<KPoly> {
        let mut x = self.trim(a);
        let mut y = self.trim(b);
        while !y.is_empty() {
            ctx.tick(1)?;
            let (_, r) = self.divide(ctx, &x, &y)?;
            x = y;
            y = r;
        }
        let inv = self.inverse(ctx, &x[x.len() - 1])?;
        let mut out = Vec::with_capacity(x.len());
        for c in &x {
            out.push(self.mul(ctx, c, &inv)?);
        }
        Ok(out)
    }

    /// The square-free decomposition of a ≠ 0 by Yun's algorithm: monic, pairwise coprime, square-free parts pᵢ with
    /// a = lc(a)·∏ pᵢ^i, returned as (pᵢ, i) for the non-constant parts; the product is checked exactly.
    pub fn square_free(&self, ctx: &mut Ctx, a: &[K]) -> Res<Vec<(KPoly, usize)>> {
        let f = self.monic_poly(ctx, a)?;
        let mut out = Vec::new();
        if f.len() <= 1 {
            return Ok(out);
        }
        let d = self.derivative(ctx, &f)?;
        let g = self.gcd(ctx, &f, &d)?;
        let mut b = self.exact_quotient(ctx, &f, &g)?;
        let c = self.exact_quotient(ctx, &d, &g)?;
        let db = self.derivative(ctx, &b)?;
        let mut e = self.sub_poly(ctx, &c, &db)?;
        let mut i = 1;
        while b.len() > 1 {
            ctx.tick(1)?;
            let p = if e.is_empty() {
                b.clone()
            } else {
                self.gcd(ctx, &b, &e)?
            };
            if p.len() > 1 {
                out.push((p.clone(), i));
            }
            let next_b = self.exact_quotient(ctx, &b, &p)?;
            let c = if e.is_empty() {
                Vec::new()
            } else {
                self.exact_quotient(ctx, &e, &p)?
            };
            let dnb = self.derivative(ctx, &next_b)?;
            e = self.sub_poly(ctx, &c, &dnb)?;
            b = next_b;
            i += 1;
        }
        let mut back = vec![poly::one::<QQ>(ctx)?];
        for (p, k) in &out {
            for _ in 0..*k {
                back = self.mul_poly(ctx, &back, p)?;
            }
        }
        demand(back == f, Code::VerificationFailed, "square-free decomposition in K[y]")?;
        Ok(out)
    }

    /// f(y + c) for c ∈ K, by Horner's scheme.
    pub fn shift(&self, ctx: &mut Ctx, f: &[K], c: &K) -> Res<KPoly> {
        let one = poly::one::<QQ>(ctx)?;
        let linear = self.trim(&[c.clone(), one]);
        let mut acc: KPoly = Vec::new();
        for coefficient in f.iter().rev() {
            ctx.tick(1)?;
            acc = self.mul_poly(ctx, &acc, &linear)?;
            acc = self.add_poly(ctx, &acc, std::slice::from_ref(coefficient))?;
        }
        Ok(acc)
    }

    /// N(F) = Res_z(m, F(y, z)) ∈ ℚ[y], of degree d·deg F (F ≠ 0).
    pub fn norm(&self, ctx: &mut Ctx, f: &[K]) -> Res<Vec<Rational>> {
        let f = self.trim(f);
        demand(!f.is_empty(), Code::InvalidInput, "the norm of the zero polynomial")?;
        let degree = self.degree() * (f.len() - 1);
        let mut values = Vec::with_capacity(degree + 1);
        for x in 0..=degree {
            ctx.tick(1)?;
            let xr = r_from_integer(ctx, &BigInt::from(x as u64))?;
            // F(x, z) by Horner in y, as a polynomial in z of degree below d.
            let mut at: K = Vec::new();
            for c in f.iter().rev() {
                at = poly::scale::<QQ>(ctx, &at, &xr)?;
                at = poly::add::<QQ>(ctx, &at, c)?;
            }
            values.push(if at.is_empty() {
                r_from_integer(ctx, &BigInt::ZERO)?
            } else {
                resultant_q(ctx, &self.m, &at)?
            });
        }
        let n = interpolate(ctx, &values)?;
        demand(
            poly::degree(&n) == degree as isize,
            Code::VerificationFailed,
            "the norm's degree",
        )?;
        Ok(n)
    }
}

/// The polynomial of degree ≤ D through (x, values[x]) for x = 0..D, by Newton's divided differences, checked at
/// every node.
pub fn interpolate(ctx: &mut Ctx, values: &[Rational]) -> Res<Vec<Rational>> {
    let n = values.len();
    let mut dd = values.to_vec();
    for j in 1..n {
        for i in (j..n).rev() {
            ctx.tick(1)?;
            let diff = r_subtract(ctx, &dd[i], &dd[i - 1])?;
            let step = r_from_integer(ctx, &BigInt::from(j as u64))?;
            dd[i] = r_divide(ctx, &diff, &step)?;
        }
    }
    // Newton form to monomials: p = dd[n−1]; p = p·(x − i) + dd[i] for i = n−2..0.
    let mut p: Vec<Rational> = vec![dd[n - 1].clone()];
    for i in (0..n - 1).rev() {
        ctx.tick(1)?;
        let shift = r_from_integer(ctx, &BigInt::from(i as u64))?;
        let mut next = vec![r_from_integer(ctx, &BigInt::ZERO)?; p.len() + 1];
        for (k, c) in p.iter().enumerate() {
            next[k + 1] = r_add(ctx, &next[k + 1], c)?;
            let t = r_multiply(ctx, c, &shift)?;
            next[k] = r_subtract(ctx, &next[k], &t)?;
        }
        next[0] = r_add(ctx, &next[0], &dd[i])?;
        p = next;
    }
    let p = poly::make::<QQ>(ctx, p)?;
    for (x, v) in values.iter().enumerate() {
        let xr = r_from_integer(ctx, &BigInt::from(x as u64))?;
        let at = poly::evaluate::<QQ>(ctx, &p, &xr)?;
        demand(at == *v, Code::VerificationFailed, "interpolation at a node")?;
    }
    Ok(p)
}
