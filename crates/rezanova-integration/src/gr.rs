// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L46 (PORT4 G15d): the Galois ring GR(p^r, f) = (Z/p^r)\[t\]/(φ̃) (owner decisions 26–27 of 2026-12-14: any level, every
//! Katz prime).
//!
//! φ̃ is monic of degree f with φ̃ ≡ φ (mod p), φ the Katz prime's simple factor (G15c), so GR is local with maximal
//! ideal (p) and residue field F_q = F_p\[β\]/(φ). An element is its f coordinates on 1, t, …, t^(f−1), each in
//! \[0, p^r); coordinates are big integers, so no level is too large for the representation. A unit is an element
//! nonzero modulo p; its inverse is the residue field's inverse lifted by Newton's iteration b ↦ b·(2 − a·b), which
//! doubles the precision each time.
//!
//! The ring maps Z₍ₚ₎\[γ′\] → GR (γ′ ↦ t/s) only when φ̃ divides the scaled relation μ̃ modulo p^r (the first outside
//! review's counterexample: μ̃ = T² − 2, p = 7, t − 3 is not, t − 10 is); [`check_lift`] checks it.

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::integer::{iadd, imul, ipow, isub};
use crate::poly::PolyRing;

const FAIL: Code = Code::VerificationFailed;

/// An element: f coordinates in \[0, p^r).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrE(pub Vec<BigInt>);

/// GR(p^r, f) with its residue field.
#[derive(Clone, Debug)]
pub struct Gr {
    p: u64,
    level: u32,
    modulus: BigInt,
    phi: Vec<BigInt>,
    prime: Fq,
    field: Fq,
}

fn residue(ctx: &mut Ctx, a: &BigInt, m: &BigInt) -> Res<BigInt> {
    ctx.charge(rezanova_bigint::cost::div_rem(a, m))?;
    Ok(a.div_rem_euclid(m).1)
}

impl Gr {
    /// GR(p^level, f) for φ̃ (low degree first, monic, coordinates in \[0, p^level)) lifting `field`'s modulus over
    /// `prime`.
    pub fn new(ctx: &mut Ctx, prime: &Fq, field: &Fq, level: u32, phi: &[BigInt]) -> Res<Gr> {
        demand(level >= 1, FAIL, "a level r ≥ 1")?;
        let p = prime.characteristic();
        let modulus = ipow(ctx, &BigInt::from(p), level as u64)?;
        let f = field.dim();
        demand(
            phi.len() == f + 1 && phi[f] == BigInt::from(1u64),
            FAIL,
            "φ̃ monic of the residue degree",
        )?;
        demand(
            phi.iter().all(|c| !c.is_negative() && *c < modulus),
            FAIL,
            "φ̃'s coordinates reduced",
        )?;
        let Some(m) = field.modulus() else {
            return fail(FAIL, "F_q given by a modulus over F_p");
        };
        demand(m.coefficients().len() == f + 1, FAIL, "φ of degree f")?;
        for (c, v) in phi.iter().zip(m.coefficients()) {
            let low = c.rem_euclid_u64(p).unwrap_or(0);
            demand(FqE::W(low) == *v, FAIL, "φ̃ ≡ φ (mod p)")?;
        }
        Ok(Gr {
            p,
            level,
            modulus,
            phi: phi.to_vec(),
            prime: prime.clone(),
            field: field.clone(),
        })
    }

    /// p.
    pub fn p(&self) -> u64 {
        self.p
    }

    /// r.
    pub fn level(&self) -> u32 {
        self.level
    }

    /// p^r.
    pub fn modulus(&self) -> &BigInt {
        &self.modulus
    }

    /// f.
    pub fn degree(&self) -> usize {
        self.phi.len() - 1
    }

    /// F_q.
    pub fn field(&self) -> &Fq {
        &self.field
    }

    /// φ̃.
    pub fn phi(&self) -> &[BigInt] {
        &self.phi
    }

    /// A polynomial in t (low degree first) reduced modulo φ̃ and p^r.
    pub fn from_poly(&self, ctx: &mut Ctx, coefficients: &[BigInt]) -> Res<GrE> {
        let f = self.degree();
        let mut c: Vec<BigInt> = coefficients.to_vec();
        if c.len() < f {
            c.resize(f, BigInt::ZERO);
        }
        for k in (f..c.len()).rev() {
            let top = residue(ctx, &c[k], &self.modulus)?;
            if top.is_zero() {
                continue;
            }
            for i in 0..f {
                let t = imul(ctx, &top, &self.phi[i])?;
                c[k - f + i] = isub(ctx, &c[k - f + i], &t)?;
            }
            c[k] = BigInt::ZERO;
        }
        c.truncate(f);
        let mut out = Vec::with_capacity(f);
        for v in &c {
            out.push(residue(ctx, v, &self.modulus)?);
        }
        Ok(GrE(out))
    }

    /// t's image.
    pub fn generator(&self, ctx: &mut Ctx) -> Res<GrE> {
        self.from_poly(ctx, &[BigInt::ZERO, BigInt::from(1u64)])
    }

    /// The residue modulo p, in F_q.
    pub fn reduce(&self, ctx: &mut Ctx, a: &GrE) -> Res<FqE> {
        let r = PolyRing::new(self.prime.clone(), "beta")?;
        let mut cs = Vec::with_capacity(a.0.len());
        for c in &a.0 {
            cs.push(FqE::W(c.rem_euclid_u64(self.p).unwrap_or(0)));
        }
        let poly = r.make(ctx, cs)?;
        self.field.from_parent_poly(ctx, &poly)
    }

    /// The Teichmüller-free lift of an F_q element: its coordinates read as integers.
    pub fn lift(&self, ctx: &mut Ctx, a: &FqE) -> Res<GrE> {
        let poly = self.field.to_parent_poly(ctx, a)?;
        let mut cs = vec![BigInt::ZERO; self.degree()];
        for (i, c) in poly.coefficients().iter().enumerate() {
            let FqE::W(v) = c else {
                return fail(FAIL, "F_q over F_p");
            };
            cs[i] = BigInt::from(*v);
        }
        Ok(GrE(cs))
    }

    /// Checks that `a` is reduced: f coordinates in \[0, p^r).
    pub fn check(&self, a: &GrE) -> Res<()> {
        demand(
            a.0.len() == self.degree() && a.0.iter().all(|c| !c.is_negative() && *c < self.modulus),
            FAIL,
            "a reduced element of GR",
        )
    }

    /// Whether `a` is a unit (nonzero modulo p).
    pub fn is_unit(&self, a: &GrE) -> bool {
        a.0.iter().any(|c| c.rem_euclid_u64(self.p).unwrap_or(0) != 0)
    }

    /// The inverse of a unit.
    pub fn inverse(&self, ctx: &mut Ctx, a: &GrE) -> Res<GrE> {
        demand(self.is_unit(a), Code::DivisionByZero, "a unit of GR")?;
        let low = self.reduce(ctx, a)?;
        let inv = self.field.inverse(ctx, &low)?;
        let mut b = self.lift(ctx, &inv)?;
        let two = self.of_integer(ctx, &BigInt::from(2u64))?;
        let mut precision = 1u32;
        while precision < self.level {
            let ab = self.mul(ctx, a, &b)?;
            let d = self.sub(ctx, &two, &ab)?;
            b = self.mul(ctx, &b, &d)?;
            precision = precision.saturating_mul(2);
        }
        let check = self.mul(ctx, a, &b)?;
        demand(check == self.one(), FAIL, "the inverse in GR")?;
        Ok(b)
    }

    /// (a / p^k) mod p when p^k divides every coordinate (k < r); `None` otherwise.
    pub fn digit(&self, ctx: &mut Ctx, a: &GrE, k: u32) -> Res<Option<FqE>> {
        let pk = ipow(ctx, &BigInt::from(self.p), k as u64)?;
        let mut cs = Vec::with_capacity(a.0.len());
        for c in &a.0 {
            let (q, r) = c.div_rem_euclid(&pk);
            if !r.is_zero() {
                return Ok(None);
            }
            cs.push(q);
        }
        Ok(Some(self.reduce(ctx, &GrE(cs))?))
    }

    /// a·p^k.
    pub fn times_power(&self, ctx: &mut Ctx, a: &GrE, k: u32) -> Res<GrE> {
        let pk = ipow(ctx, &BigInt::from(self.p), k as u64)?;
        let pk = self.of_integer(ctx, &pk)?;
        self.mul(ctx, a, &pk)
    }

    /// p/q with q prime to p.
    pub fn rational(&self, ctx: &mut Ctx, n: &BigInt, d: &BigInt) -> Res<GrE> {
        let dp = d.rem_euclid_u64(self.p).unwrap_or(0);
        demand(dp != 0, FAIL, "a denominator prime to p")?;
        let n = self.of_integer(ctx, n)?;
        let d = self.of_integer(ctx, d)?;
        let inv = self.inverse(ctx, &d)?;
        self.mul(ctx, &n, &inv)
    }

    /// a(τ) for a polynomial a in t (an element's coordinates), by Horner.
    fn at(&self, ctx: &mut Ctx, a: &GrE, tau: &GrE) -> Res<GrE> {
        let mut out = self.zero();
        for c in a.0.iter().rev() {
            out = self.mul(ctx, &out, tau)?;
            let c = self.of_integer(ctx, c)?;
            out = self.add(ctx, &out, &c)?;
        }
        Ok(out)
    }

    /// The Frobenius automorphism σ of GR (G15e): the ring map with σ(a) ≡ a^p (mod p). It sends t to the unique root
    /// τ of φ̃ with τ ≡ t^p (mod p), found by Newton's iteration from t^p (φ is separable over F_p, so φ̃′(τ) is a unit
    /// and each step doubles the precision); the root is checked.
    pub fn frobenius(&self, ctx: &mut Ctx) -> Res<Frobenius> {
        let f = self.degree();
        let t = self.generator(ctx)?;
        let mut images = Vec::with_capacity(f + 1);
        images.push(t.clone());
        if f == 1 {
            images.push(t);
            return Ok(Frobenius { images });
        }
        let mut dphi = Vec::with_capacity(f);
        for (i, c) in self.phi.iter().enumerate().skip(1) {
            dphi.push(imul(ctx, c, &BigInt::from(i as u64))?);
        }
        let eval = |ctx: &mut Ctx, cs: &[BigInt], v: &GrE| -> Res<GrE> {
            let mut out = self.zero();
            for c in cs.iter().rev() {
                out = self.mul(ctx, &out, v)?;
                let c = self.of_integer(ctx, c)?;
                out = self.add(ctx, &out, &c)?;
            }
            Ok(out)
        };
        let mut tau = self.power(ctx, &t, self.p)?;
        let mut precision = 1u32;
        loop {
            let value = eval(ctx, &self.phi, &tau)?;
            if self.is_zero(&value) {
                break;
            }
            demand(precision < self.level, FAIL, "Newton's iteration for σ(t)")?;
            let slope = eval(ctx, &dphi, &tau)?;
            let inv = self.inverse(ctx, &slope)?;
            let step = self.mul(ctx, &value, &inv)?;
            tau = self.sub(ctx, &tau, &step)?;
            precision = precision.saturating_mul(2);
        }
        images.push(tau);
        for k in 2..=f {
            let next = self.at(ctx, &images[k - 1], &images[1])?;
            images.push(next);
        }
        demand(images[f] == images[0], FAIL, "σ^f = 1")?;
        Ok(Frobenius { images })
    }

    /// a^e by squaring.
    pub fn power(&self, ctx: &mut Ctx, a: &GrE, e: u64) -> Res<GrE> {
        let mut out = self.one();
        let mut base = a.clone();
        let mut e = e;
        while e > 0 {
            if e & 1 == 1 {
                out = self.mul(ctx, &out, &base)?;
            }
            e >>= 1;
            if e > 0 {
                base = self.mul(ctx, &base, &base)?;
            }
        }
        Ok(out)
    }
}

/// σ's powers on t: `images[k]` = σ^k(t), k = 0..=f.
#[derive(Clone, Debug)]
pub struct Frobenius {
    images: Vec<GrE>,
}

impl Frobenius {
    /// σ^k(a), for any k (taken modulo f).
    pub fn apply(&self, ctx: &mut Ctx, gr: &Gr, a: &GrE, k: usize) -> Res<GrE> {
        let f = self.images.len() - 1;
        let k = k % f;
        if k == 0 {
            return Ok(a.clone());
        }
        gr.at(ctx, a, &self.images[k])
    }
}

impl Ring for Gr {
    type E = GrE;

    fn zero(&self) -> GrE {
        GrE(vec![BigInt::ZERO; self.degree()])
    }

    fn one(&self) -> GrE {
        let mut v = vec![BigInt::ZERO; self.degree()];
        v[0] = BigInt::from(1u64);
        GrE(v)
    }

    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<GrE> {
        let mut v = vec![BigInt::ZERO; self.degree()];
        v[0] = residue(ctx, n, &self.modulus)?;
        Ok(GrE(v))
    }

    fn add(&self, ctx: &mut Ctx, a: &GrE, b: &GrE) -> Res<GrE> {
        let mut out = Vec::with_capacity(a.0.len());
        for (x, y) in a.0.iter().zip(&b.0) {
            let s = iadd(ctx, x, y)?;
            out.push(if s >= self.modulus {
                isub(ctx, &s, &self.modulus)?
            } else {
                s
            });
        }
        Ok(GrE(out))
    }

    fn sub(&self, ctx: &mut Ctx, a: &GrE, b: &GrE) -> Res<GrE> {
        let mut out = Vec::with_capacity(a.0.len());
        for (x, y) in a.0.iter().zip(&b.0) {
            let s = isub(ctx, x, y)?;
            out.push(if s.is_negative() {
                iadd(ctx, &s, &self.modulus)?
            } else {
                s
            });
        }
        Ok(GrE(out))
    }

    fn neg(&self, ctx: &mut Ctx, a: &GrE) -> Res<GrE> {
        let z = self.zero();
        self.sub(ctx, &z, a)
    }

    fn mul(&self, ctx: &mut Ctx, a: &GrE, b: &GrE) -> Res<GrE> {
        let f = self.degree();
        if f == 1 {
            let t = imul(ctx, &a.0[0], &b.0[0])?;
            return Ok(GrE(vec![residue(ctx, &t, &self.modulus)?]));
        }
        let mut c = vec![BigInt::ZERO; 2 * f - 1];
        for (i, x) in a.0.iter().enumerate() {
            if x.is_zero() {
                continue;
            }
            for (j, y) in b.0.iter().enumerate() {
                if y.is_zero() {
                    continue;
                }
                let t = imul(ctx, x, y)?;
                c[i + j] = iadd(ctx, &c[i + j], &t)?;
            }
        }
        self.from_poly(ctx, &c)
    }

    fn is_zero(&self, a: &GrE) -> bool {
        a.0.iter().all(BigInt::is_zero)
    }
}

/// The certificate's level: r and the Hensel factors φ̃ᵣ, ψ̃ᵣ of the scaled relation μ̃ (low degree first).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lift {
    /// r ≥ 2.
    pub level: u32,
    /// φ̃ᵣ.
    pub phi: Vec<BigInt>,
    /// ψ̃ᵣ.
    pub psi: Vec<BigInt>,
}

/// GR(p^r, f) from the certificate: φ̃ᵣ ≡ φ (mod p) (in [`Gr::new`]) and μ̃ ≡ φ̃ᵣ·ψ̃ᵣ (mod p^r).
pub fn check_lift(ctx: &mut Ctx, prime: &Fq, field: &Fq, relation: &[BigInt], lift: &Lift) -> Res<Gr> {
    demand(lift.level >= 2, FAIL, "a level r ≥ 2")?;
    let gr = Gr::new(ctx, prime, field, lift.level, &lift.phi)?;
    demand(
        lift.phi.len() + lift.psi.len() == relation.len() + 1,
        FAIL,
        "deg φ̃ + deg ψ̃ = deg μ̃",
    )?;
    let mut product = vec![BigInt::ZERO; relation.len()];
    for (i, a) in lift.phi.iter().enumerate() {
        for (j, b) in lift.psi.iter().enumerate() {
            let t = imul(ctx, a, b)?;
            product[i + j] = iadd(ctx, &product[i + j], &t)?;
        }
    }
    for (a, b) in product.iter().zip(relation) {
        let d = isub(ctx, a, b)?;
        demand(residue(ctx, &d, gr.modulus())?.is_zero(), FAIL, "μ̃ ≡ φ̃ᵣ·ψ̃ᵣ (mod p^r)")?;
    }
    Ok(gr)
}

#[cfg(test)]
mod tests;
