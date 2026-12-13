// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT4 G3): finite fields F_q, a prime field or a tower of extensions over it (port of
//! `core/positive-field.ts` and `core/positive-extension.ts`; owner decision, 2026-12-09: word-size primes,
//! extensions nested as TypeScript nests them).
//!
//! A field is F_p with p < 2³¹, or F[ρ]/(m(ρ)) for a parent field F and a monic m irreducible over F, admitted only
//! with Rabin's evidence ([`crate::fq_poly`]). An element is one flat buffer of words: its coordinates over F_p in
//! tensor order, the parent coordinates of the coefficient of ρ⁰, then of ρ¹, and so on (the outside review's
//! guardrail: no nested buffers per level). That order is TypeScript's element index read in base p, low digit
//! first: an element's index is Σ c_j·p^j, and `element(index)` inverts it, so enumerations in index order are
//! TypeScript's.
//!
//! Values are canonical (coefficients below p, degree below the modulus), so equality is structural. Products sum
//! in 64-bit words before one reduction (p < 2³¹ keeps a product below 2⁶²); remainders are native 64-bit ones, which
//! WebAssembly has (a 128-bit remainder there is a library call).

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use core::fmt;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::finite::is_small_prime;
use crate::fq_poly::{
    Irreducibility, exponent_bits, finite_irreducibility, positive_bezout, verify_finite_irreducibility,
};
use crate::integer::{iadd, imul, ipow};
use crate::poly::{Poly, PolyRing, divide};

/// The largest admitted characteristic plus one: products of two residues stay below 2⁶².
pub const PRIME_LIMIT: u64 = 1 << 31;

/// An element of a finite field: its coordinates over F_p in tensor order (one word when the field has degree one
/// over F_p).
#[derive(Clone, PartialEq, Eq, Hash)]
pub enum FqE {
    /// A field of degree one over F_p.
    W(u64),
    /// A field of degree two or more over F_p.
    V(Box<[u64]>),
}

impl FqE {
    /// The coordinates over F_p.
    pub fn coords(&self) -> &[u64] {
        match self {
            FqE::W(v) => core::slice::from_ref(v),
            FqE::V(v) => v,
        }
    }

    fn of(mut v: Vec<u64>) -> FqE {
        if v.len() == 1 {
            FqE::W(v.pop().unwrap_or(0))
        } else {
            FqE::V(v.into_boxed_slice())
        }
    }
}

impl fmt::Debug for FqE {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FqE::W(v) => write!(f, "{v}"),
            FqE::V(v) => write!(f, "{v:?}"),
        }
    }
}

#[derive(Debug)]
struct Node {
    p: u64,
    parent: Option<Fq>,
    variable: String,
    modulus: Option<Poly<FqE>>,
    irreducibility: Option<Irreducibility<FqE>>,
    degree: usize,
    dim: usize,
    size: BigInt,
}

/// A finite field: F_p or an extension of another finite field.
#[derive(Clone, Debug)]
pub struct Fq(Rc<Node>);

impl PartialEq for Fq {
    fn eq(&self, other: &Fq) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
            || (self.0.p == other.0.p
                && self.0.dim == other.0.dim
                && self.0.modulus == other.0.modulus
                && self.0.parent == other.0.parent)
    }
}

impl Eq for Fq {}

/// Reduces a 64-bit accumulation that may have grown past 2⁶³ (sums of products below 2⁶²).
fn settle(acc: u64, p: u64) -> u64 {
    if acc >= 1 << 63 { acc % p } else { acc }
}

impl Fq {
    /// F_p for a prime p < 2³¹ (larger reduction primes are never reached: TypeScript's search from n + 1 ends its
    /// work budget first).
    pub fn prime(ctx: &mut Ctx, p: &BigInt) -> Res<Fq> {
        let Some(w) = p.to_u64().filter(|w| *w < PRIME_LIMIT) else {
            return fail(Code::Unsupported, "finite field characteristic at or above 2^31");
        };
        demand(
            is_small_prime(ctx, w)?,
            Code::InvalidInput,
            "finite field characteristic",
        )?;
        ctx.allocate(5)?;
        Ok(Fq(Rc::new(Node {
            p: w,
            parent: None,
            variable: String::new(),
            modulus: None,
            irreducibility: None,
            degree: 1,
            dim: 1,
            size: BigInt::from(w),
        })))
    }

    /// F[ρ]/(m) for a monic m irreducible over F = `parent`, admitted on Rabin's evidence (TypeScript's
    /// `PositiveFiniteExtension` constructor, which verifies the evidence it is given).
    pub fn extension(
        ctx: &mut Ctx,
        parent: &Fq,
        variable: &str,
        modulus: &Poly<FqE>,
        evidence: Irreducibility<FqE>,
    ) -> Res<Fq> {
        let ring = PolyRing::new(parent.clone(), variable)?;
        verify_finite_irreducibility(ctx, &ring, modulus, parent.size(), &evidence)?;
        let degree = modulus.degree() as usize;
        let dim = parent.0.dim * degree;
        let size = ipow(ctx, parent.size(), degree as u64)?;
        ctx.allocate(8)?;
        Ok(Fq(Rc::new(Node {
            p: parent.0.p,
            parent: Some(parent.clone()),
            variable: String::from(variable),
            modulus: Some(modulus.clone()),
            irreducibility: Some(evidence),
            degree,
            dim,
            size,
        })))
    }

    /// F[ρ]/(m), computing Rabin's evidence first (a reducible m fails).
    pub fn extension_proven(ctx: &mut Ctx, parent: &Fq, variable: &str, modulus: &Poly<FqE>) -> Res<Fq> {
        let ring = PolyRing::new(parent.clone(), variable)?;
        let evidence = finite_irreducibility(ctx, &ring, modulus, parent.size())?;
        Fq::extension(ctx, parent, variable, modulus, evidence)
    }

    /// The characteristic p.
    pub fn characteristic(&self) -> u64 {
        self.0.p
    }

    /// The number of elements q.
    pub fn size(&self) -> &BigInt {
        &self.0.size
    }

    /// The degree over F_p (the length of an element's coordinates).
    pub fn dim(&self) -> usize {
        self.0.dim
    }

    /// The degree over the parent (1 for F_p).
    pub fn degree(&self) -> usize {
        self.0.degree
    }

    /// The parent field, `None` for F_p.
    pub fn parent(&self) -> Option<&Fq> {
        self.0.parent.as_ref()
    }

    /// The defining polynomial over the parent (`None` for F_p).
    pub fn modulus(&self) -> Option<&Poly<FqE>> {
        self.0.modulus.as_ref()
    }

    fn modulus_or_fail(&self) -> Res<&Poly<FqE>> {
        match &self.0.modulus {
            Some(m) => Ok(m),
            None => fail(Code::DomainMismatch, "prime field has no modulus"),
        }
    }

    /// The modulus's irreducibility evidence (`None` for F_p).
    pub fn irreducibility(&self) -> Option<&Irreducibility<FqE>> {
        self.0.irreducibility.as_ref()
    }

    /// The polynomial ring over the parent in which the modulus lives.
    pub fn parent_ring(&self) -> Res<PolyRing<Fq>> {
        match &self.0.parent {
            Some(parent) => PolyRing::new(parent.clone(), &self.0.variable),
            None => fail(Code::DomainMismatch, "prime field has no parent ring"),
        }
    }

    /// Checks that a value is one of this field's (TypeScript's `assert`).
    pub fn check(&self, a: &FqE) -> Res<()> {
        let c = a.coords();
        demand(
            c.len() == self.0.dim && c.iter().all(|v| *v < self.0.p),
            Code::DomainMismatch,
            "owned finite field value",
        )
    }

    /// The element of index `index` (TypeScript's `element`): the base-p digits of the index, low first.
    pub fn element(&self, ctx: &mut Ctx, index: &BigInt) -> Res<FqE> {
        demand(
            !index.is_negative() && index < self.size(),
            Code::InvalidInput,
            "finite element index",
        )?;
        let dim = self.0.dim;
        ctx.allocate(dim as u64)?;
        if let Some(v) = index.to_u64() {
            let mut rest = v;
            let mut out = Vec::with_capacity(dim);
            for _ in 0..dim {
                out.push(rest % self.0.p);
                rest /= self.0.p;
            }
            return Ok(FqE::of(out));
        }
        let mut rest = index.clone();
        let p = BigInt::from(self.0.p);
        let mut out = Vec::with_capacity(dim);
        for _ in 0..dim {
            ctx.charge(rezanova_bigint::cost::div_rem(&rest, &p))?;
            let (q, r) = rest.checked_div_rem_floor(&p).unwrap_or((BigInt::ZERO, BigInt::ZERO));
            out.push(r.to_u64().unwrap_or(0));
            rest = q;
        }
        Ok(FqE::of(out))
    }

    /// The index of an element (TypeScript's `index`): Σ c_j·p^j.
    pub fn index(&self, ctx: &mut Ctx, a: &FqE) -> Res<BigInt> {
        self.check(a)?;
        let c = a.coords();
        ctx.tick(c.len() as u64)?;
        let p = BigInt::from(self.0.p);
        let mut n = BigInt::ZERO;
        for v in c.iter().rev() {
            let t = imul(ctx, &n, &p)?;
            n = iadd(ctx, &t, &BigInt::from(*v))?;
        }
        Ok(n)
    }

    /// Whether a field value lies in F_p (all coordinates but the first zero).
    pub fn is_prime_value(&self, a: &FqE) -> bool {
        a.coords().iter().skip(1).all(|v| *v == 0)
    }

    /// The image of a parent element (TypeScript's `embed`).
    pub fn embed(&self, ctx: &mut Ctx, a: &FqE) -> Res<FqE> {
        let Some(parent) = self.parent() else {
            return fail(Code::DomainMismatch, "prime field embed");
        };
        parent.check(a)?;
        ctx.allocate(self.0.dim as u64)?;
        let mut out = vec![0u64; self.0.dim];
        out[..parent.0.dim].copy_from_slice(a.coords());
        Ok(FqE::of(out))
    }

    /// The element of a polynomial over the parent (TypeScript's `make`: the remainder modulo m).
    pub fn from_parent_poly(&self, ctx: &mut Ctx, a: &Poly<FqE>) -> Res<FqE> {
        let ring = self.parent_ring()?;
        let reduced = if a.degree() < self.0.degree as isize {
            a.clone()
        } else {
            divide(ctx, &ring, a, self.modulus_or_fail()?)?.remainder
        };
        let pd = ring.base.0.dim;
        ctx.allocate(self.0.dim as u64)?;
        let mut out = vec![0u64; self.0.dim];
        for (i, c) in reduced.coefficients().iter().enumerate() {
            ring.base.check(c)?;
            out[i * pd..(i + 1) * pd].copy_from_slice(c.coords());
        }
        Ok(FqE::of(out))
    }

    /// The polynomial over the parent of degree below m representing an element.
    pub fn to_parent_poly(&self, ctx: &mut Ctx, a: &FqE) -> Res<Poly<FqE>> {
        self.check(a)?;
        let ring = self.parent_ring()?;
        let pd = ring.base.0.dim;
        let c = a.coords();
        let coefficients = (0..self.0.degree)
            .map(|i| FqE::of(c[i * pd..(i + 1) * pd].to_vec()))
            .collect();
        ring.make(ctx, coefficients)
    }

    /// The class of ρ (TypeScript's `generator`).
    pub fn generator(&self, ctx: &mut Ctx) -> Res<FqE> {
        let ring = self.parent_ring()?;
        let x = ring.x(ctx)?;
        self.from_parent_poly(ctx, &x)
    }

    /// `a^e` by square-and-multiply.
    pub fn power(&self, ctx: &mut Ctx, a: &FqE, e: &BigInt) -> Res<FqE> {
        let bits = exponent_bits(ctx, e)?;
        let mut out = self.one();
        let mut base = a.clone();
        for (i, bit) in bits.iter().enumerate() {
            if *bit {
                out = self.mul(ctx, &out, &base)?;
            }
            if i + 1 < bits.len() {
                base = self.mul(ctx, &base, &base)?;
            }
        }
        Ok(out)
    }

    /// The p-th root a^{q/p} (TypeScript's `finiteInverseFrobenius`).
    pub fn inverse_frobenius(&self, ctx: &mut Ctx, a: &FqE) -> Res<FqE> {
        let p = BigInt::from(self.0.p);
        let Some((e, _)) = self.size().checked_div_rem_floor(&p) else {
            return fail(Code::VerificationFailed, "finite field size");
        };
        self.power(ctx, a, &e)
    }

    fn mul_coords(&self, a: &[u64], b: &[u64]) -> Vec<u64> {
        let p = self.0.p;
        let Some(parent) = &self.0.parent else {
            return vec![a[0] * b[0] % p];
        };
        let d = self.0.degree;
        if d == 1 {
            return parent.mul_coords(a, b);
        }
        let pd = parent.0.dim;
        let Some(modulus) = &self.0.modulus else {
            return vec![a[0] * b[0] % p];
        };
        let m = modulus.coefficients();
        if pd == 1 {
            // Coefficients in F_p: sums of products in 64-bit words, one reduction each.
            let mut prod = vec![0u64; 2 * d - 1];
            for k in 0..2 * d - 1 {
                let mut acc = 0u64;
                for i in k.saturating_sub(d - 1)..=k.min(d - 1) {
                    acc = settle(acc + a[i] * b[k - i], p);
                }
                prod[k] = acc % p;
            }
            for k in (d..2 * d - 1).rev() {
                let c = prod[k];
                if c == 0 {
                    continue;
                }
                for (j, mj) in m.iter().take(d).enumerate() {
                    let t = c * mj.coords()[0] % p;
                    prod[k - d + j] = (prod[k - d + j] + p - t) % p;
                }
            }
            prod.truncate(d);
            return prod;
        }
        let mut prod = vec![0u64; (2 * d - 1) * pd];
        for i in 0..d {
            for j in 0..d {
                let t = parent.mul_coords(&a[i * pd..(i + 1) * pd], &b[j * pd..(j + 1) * pd]);
                for (o, v) in prod[(i + j) * pd..(i + j + 1) * pd].iter_mut().zip(t) {
                    *o = (*o + v) % p;
                }
            }
        }
        for k in (d..2 * d - 1).rev() {
            let c: Vec<u64> = prod[k * pd..(k + 1) * pd].to_vec();
            if c.iter().all(|v| *v == 0) {
                continue;
            }
            for (j, mj) in m.iter().take(d).enumerate() {
                let t = parent.mul_coords(&c, mj.coords());
                for (o, v) in prod[(k - d + j) * pd..(k - d + j + 1) * pd].iter_mut().zip(t) {
                    *o = (*o + p - v) % p;
                }
            }
        }
        prod.truncate(d * pd);
        prod
    }
}

fn prime_inverse(a: u64, p: u64) -> u64 {
    let (mut r0, mut r1) = (p as i64, a as i64);
    let (mut t0, mut t1) = (0i64, 1i64);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1) = (r1, r0 - q * r1);
        (t0, t1) = (t1, t0 - q * t1);
    }
    t0.rem_euclid(p as i64) as u64
}

impl Ring for Fq {
    type E = FqE;
    fn zero(&self) -> FqE {
        FqE::of(vec![0; self.0.dim])
    }
    fn one(&self) -> FqE {
        let mut v = vec![0; self.0.dim];
        v[0] = 1;
        FqE::of(v)
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<FqE> {
        ctx.charge(rezanova_bigint::cost::div_rem(n, &BigInt::from(self.0.p)))?;
        let r = n.rem_euclid_u64(self.0.p).unwrap_or(0);
        let mut v = vec![0; self.0.dim];
        v[0] = r;
        Ok(FqE::of(v))
    }
    fn add(&self, ctx: &mut Ctx, a: &FqE, b: &FqE) -> Res<FqE> {
        self.check(a)?;
        self.check(b)?;
        ctx.tick(self.0.dim as u64)?;
        let p = self.0.p;
        Ok(FqE::of(
            a.coords()
                .iter()
                .zip(b.coords())
                .map(|(x, y)| {
                    let s = x + y;
                    if s >= p { s - p } else { s }
                })
                .collect(),
        ))
    }
    fn sub(&self, ctx: &mut Ctx, a: &FqE, b: &FqE) -> Res<FqE> {
        self.check(a)?;
        self.check(b)?;
        ctx.tick(self.0.dim as u64)?;
        let p = self.0.p;
        Ok(FqE::of(
            a.coords()
                .iter()
                .zip(b.coords())
                .map(|(x, y)| if x >= y { x - y } else { x + p - y })
                .collect(),
        ))
    }
    fn neg(&self, ctx: &mut Ctx, a: &FqE) -> Res<FqE> {
        self.check(a)?;
        ctx.tick(self.0.dim as u64)?;
        let p = self.0.p;
        Ok(FqE::of(
            a.coords().iter().map(|x| if *x == 0 { 0 } else { p - x }).collect(),
        ))
    }
    fn mul(&self, ctx: &mut Ctx, a: &FqE, b: &FqE) -> Res<FqE> {
        self.check(a)?;
        self.check(b)?;
        let dim = self.0.dim as u64;
        ctx.tick(dim * dim)?;
        Ok(FqE::of(self.mul_coords(a.coords(), b.coords())))
    }
    fn is_zero(&self, a: &FqE) -> bool {
        a.coords().iter().all(|v| *v == 0)
    }
}

impl IntegralDomain for Fq {
    fn exact_divide(&self, ctx: &mut Ctx, a: &FqE, b: &FqE) -> Res<FqE> {
        let inv = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inv)
    }
}

impl Field for Fq {
    fn inverse(&self, ctx: &mut Ctx, a: &FqE) -> Res<FqE> {
        self.check(a)?;
        demand(!self.is_zero(a), Code::DivisionByZero, "finite field inverse")?;
        let Some(parent) = &self.0.parent else {
            ctx.tick(32)?;
            return Ok(FqE::W(prime_inverse(a.coords()[0], self.0.p)));
        };
        if self.0.degree == 1 {
            return parent.inverse(ctx, a);
        }
        let ring = self.parent_ring()?;
        let poly = self.to_parent_poly(ctx, a)?;
        let bezout = positive_bezout(ctx, &ring, &poly, self.modulus_or_fail()?)?;
        demand(
            bezout.gcd == ring.one(),
            Code::VerificationFailed,
            "finite inverse Bezout",
        )?;
        let value = self.from_parent_poly(ctx, &bezout.s)?;
        let check = self.mul(ctx, a, &value)?;
        demand(check == self.one(), Code::VerificationFailed, "finite inverse identity")?;
        Ok(value)
    }
}

#[cfg(test)]
mod tests;
