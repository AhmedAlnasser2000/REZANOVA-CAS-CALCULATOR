//! L3 (PORT2 G1): differential fields (port of `core/differential-field.ts`, `differential-derivative.ts` and
//! `differential-coefficient-order.ts` on the exponential path).
//!
//! [`Differential`] is the lasting contract, "a field with a derivative" (the owner's decision, 2026-12-04). The
//! decision code is written against it. Two fields implement it:
//! - **Q(x)**, PORT1's [`FractionField`] over Q, with d/dx;
//! - **[`Exponential`]**, one exponential monomial t over any differential base F, with t′ = a′·t: the field F(t) of
//!   canonical fractions of polynomials in t over F. PORT2 uses it as Q(x)(t).
//!
//! PORT3 adds a logarithmic extension and a run-time stacker for towers whose height depends on the input, on this
//! same trait. The TypeScript owner registries, owner chains and immutability checks are replaced by Rust types.
//!
//! The derivative of a fraction n/d is (P(n)·d − n·P(d)) / d², made canonical, where P(Σ cᵢtⁱ) = Σ (D cᵢ + i·a′·cᵢ) tⁱ
//! is the total derivative of a polynomial in t. The canonical form is unique, so the result is the TypeScript kernel's.
//!
//! **Reducing fractions in F(t)** needs the GCD of polynomials in t over F, through [`Differential::poly_gcd`]. Its
//! default is Euclid's algorithm. Q(x) overrides it with Brown's subresultant PRS over Q[x] after clearing
//! denominators: Euclid over Q(x) lets the rational-function coefficients grow (seconds per fraction on the corpus),
//! and the PRS needs exact divisions only. The monic GCD is unique, so both give the same canonical fractions.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, RationalField, Ring};
use crate::poly::{Poly, PolyRing, exact_divide, gcd, monic};
use crate::rational::Rational;
use crate::rational_function::{Fraction, FractionField};
use crate::subresultant::subresultants;

/// A field with a derivation D (additive, with D(ab) = D(a)·b + a·D(b)).
pub trait Differential: Field {
    /// D(a).
    fn derive(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E>;

    /// The monic GCD of two polynomials over this field (zero when both are zero). The default is Euclid's algorithm.
    fn poly_gcd(&self, ctx: &mut Ctx, ring: &PolyRing<Self>, a: &Poly<Self::E>, b: &Poly<Self::E>) -> Res<Poly<Self::E>>
    where
        Self: Sized,
    {
        gcd(ctx, ring, a, b)
    }
}

/// Q(x) with d/dx.
impl Differential for FractionField<RationalField> {
    fn derive(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E> {
        self.derivative(ctx, a)
    }

    fn poly_gcd(
        &self,
        ctx: &mut Ctx,
        ring: &PolyRing<Self>,
        a: &Poly<Self::E>,
        b: &Poly<Self::E>,
    ) -> Res<Poly<Self::E>> {
        qx_poly_gcd(ctx, self, ring, a, b)
    }
}

/// A polynomial in t over Q(x) times the common denominator of its coefficients: a polynomial in t over Q[x].
fn cleared(
    ctx: &mut Ctx,
    k: &FractionField<RationalField>,
    ring: &PolyRing<PolyRing<RationalField>>,
    p: &Poly<Fraction<Rational>>,
) -> Res<Poly<Poly<Rational>>> {
    let x = &k.ring;
    let mut common = x.one();
    for c in p.coefficients() {
        let g = gcd(ctx, x, &common, c.denominator())?;
        let q = exact_divide(ctx, x, &common, &g)?;
        common = x.mul(ctx, &q, c.denominator())?;
    }
    let mut cs = Vec::with_capacity(p.coefficients().len());
    for c in p.coefficients() {
        let q = exact_divide(ctx, x, &common, c.denominator())?;
        cs.push(x.mul(ctx, c.numerator(), &q)?);
    }
    ring.make(ctx, cs)
}

/// The monic GCD over Q(x) of two polynomials in t. Both are cleared of denominators into Q[x][t], Brown's subresultant
/// PRS runs there with exact divisions only, and its last nonzero remainder, a multiple of the GCD by a polynomial in x
/// alone (a unit over Q(x)), is made monic in t.
pub fn qx_poly_gcd(
    ctx: &mut Ctx,
    k: &FractionField<RationalField>,
    ring: &PolyRing<FractionField<RationalField>>,
    a: &Poly<Fraction<Rational>>,
    b: &Poly<Fraction<Rational>>,
) -> Res<Poly<Fraction<Rational>>> {
    if a.is_zero() || b.is_zero() {
        return monic(ctx, ring, if a.is_zero() { b } else { a });
    }
    let over = PolyRing::new(k.ring.clone(), &ring.variable)?;
    let (pa, pb) = (cleared(ctx, k, &over, a)?, cleared(ctx, k, &over, b)?);
    let prs = subresultants(ctx, &over, &pa, &pb)?;
    let last = prs.steps.iter().rev().map(|s| &s.next).find(|p| !p.is_zero());
    let last = match last {
        Some(p) => p.clone(),
        None if pa.degree() >= pb.degree() => pb,
        None => pa,
    };
    let mut cs = Vec::with_capacity(last.coefficients().len());
    for c in last.coefficients() {
        cs.push(k.from_poly(c.clone()));
    }
    let g = ring.make(ctx, cs)?;
    monic(ctx, ring, &g)
}

/// F(t) for a differential base F, with t′ = rate·t (rate = a′ for t = e^a).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exponential<F: Differential> {
    /// F(t): canonical fractions of polynomials in t over F.
    pub fractions: FractionField<F>,
    /// t′ / t, an element of F.
    pub rate: F::E,
}

impl<F: Differential + Clone> Exponential<F> {
    /// The canonical form of `numerator / denominator`: coprime, with a monic denominator (as `FractionField::make`,
    /// with the base's GCD).
    pub fn make(&self, ctx: &mut Ctx, numerator: &Poly<F::E>, denominator: &Poly<F::E>) -> Res<Fraction<F::E>> {
        let (r, base) = (self.ring(), self.base());
        demand(
            !denominator.is_zero(),
            Code::DivisionByZero,
            "rational function denominator",
        )?;
        ctx.allocate(3)?;
        if numerator.is_zero() {
            return Ok(Fraction::from_canonical(r.zero(), r.one()));
        }
        let (n, d) = if denominator.degree() == 0 {
            (numerator.clone(), denominator.clone())
        } else {
            let g = base.poly_gcd(ctx, r, numerator, denominator)?;
            (
                exact_divide(ctx, r, numerator, &g)?,
                exact_divide(ctx, r, denominator, &g)?,
            )
        };
        let inverse = base.inverse(ctx, &r.leading(&d)?)?;
        Ok(Fraction::from_canonical(
            r.scale(ctx, &n, &inverse)?,
            r.scale(ctx, &d, &inverse)?,
        ))
    }

    /// F(t) with t′ = rate·t, the generator named `variable`.
    pub fn new(base: F, variable: &str, rate: F::E) -> Res<Exponential<F>> {
        Ok(Exponential {
            fractions: FractionField::new(PolyRing::new(base, variable)?),
            rate,
        })
    }

    /// F[t].
    pub fn ring(&self) -> &PolyRing<F> {
        &self.fractions.ring
    }

    /// The base field F.
    pub fn base(&self) -> &F {
        &self.fractions.ring.base
    }

    /// The generator t.
    pub fn generator(&self, ctx: &mut Ctx) -> Res<Fraction<F::E>> {
        let t = self.ring().x(ctx)?;
        Ok(self.fractions.from_poly(t))
    }

    /// An element of F as an element of F(t).
    pub fn embed(&self, ctx: &mut Ctx, c: F::E) -> Res<Fraction<F::E>> {
        self.fractions.from_coefficient(ctx, c)
    }

    /// `a^n` for any integer `n` (a negative power goes through the inverse).
    pub fn power(&self, ctx: &mut Ctx, a: &Fraction<F::E>, n: &BigInt) -> Res<Fraction<F::E>> {
        let mut base = if n.is_negative() {
            self.inverse(ctx, a)?
        } else {
            a.clone()
        };
        let (mut k, mut out) = (n.abs(), self.one());
        while !k.is_zero() {
            ctx.tick(1)?;
            if k.is_odd() {
                out = self.mul(ctx, &out, &base)?;
            }
            k = k.shr_floor(1);
            if !k.is_zero() {
                base = self.mul(ctx, &base, &base)?;
            }
        }
        Ok(out)
    }

    /// The total derivative of a polynomial in t: P(Σ cᵢtⁱ) = Σ (D cᵢ + i·rate·cᵢ) tⁱ.
    pub fn total_derivative(&self, ctx: &mut Ctx, p: &Poly<F::E>) -> Res<Poly<F::E>> {
        let base = self.base();
        ctx.allocate(p.coefficients().len() as u64)?;
        let mut out = Vec::with_capacity(p.coefficients().len());
        for (i, c) in p.coefficients().iter().enumerate() {
            let mut d = base.derive(ctx, c)?;
            if i > 0 {
                let k = base.of_integer(ctx, &BigInt::from(i as u64))?;
                let ic = base.mul(ctx, c, &k)?;
                let term = base.mul(ctx, &ic, &self.rate)?;
                d = base.add(ctx, &d, &term)?;
            }
            out.push(d);
        }
        self.ring().make(ctx, out)
    }
}

impl<F: Differential + Clone> Ring for Exponential<F> {
    type E = Fraction<F::E>;
    fn zero(&self) -> Self::E {
        self.fractions.zero()
    }
    fn one(&self) -> Self::E {
        self.fractions.one()
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Self::E> {
        self.fractions.of_integer(ctx, n)
    }
    fn add(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E> {
        let r = self.ring();
        if a.denominator() == b.denominator() {
            let n = r.add(ctx, a.numerator(), b.numerator())?;
            return self.make(ctx, &n, a.denominator());
        }
        let ad = r.mul(ctx, a.numerator(), b.denominator())?;
        let bc = r.mul(ctx, b.numerator(), a.denominator())?;
        let n = r.add(ctx, &ad, &bc)?;
        let d = r.mul(ctx, a.denominator(), b.denominator())?;
        self.make(ctx, &n, &d)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E> {
        self.fractions.neg(ctx, a)
    }
    fn mul(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E> {
        let r = self.ring();
        let n = r.mul(ctx, a.numerator(), b.numerator())?;
        let d = r.mul(ctx, a.denominator(), b.denominator())?;
        self.make(ctx, &n, &d)
    }
    fn is_zero(&self, a: &Self::E) -> bool {
        self.fractions.is_zero(a)
    }
}

impl<F: Differential + Clone> IntegralDomain for Exponential<F> {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Self::E, b: &Self::E) -> Res<Self::E> {
        let inverse = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inverse)
    }
}

impl<F: Differential + Clone> Field for Exponential<F> {
    fn inverse(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E> {
        demand(
            !a.numerator().is_zero(),
            Code::DivisionByZero,
            "rational function inverse",
        )?;
        self.make(ctx, a.denominator(), a.numerator())
    }
}

impl<F: Differential + Clone> Differential for Exponential<F> {
    fn derive(&self, ctx: &mut Ctx, a: &Self::E) -> Res<Self::E> {
        let r = self.ring();
        let (n, d) = (a.numerator(), a.denominator());
        let (pn, pd) = (self.total_derivative(ctx, n)?, self.total_derivative(ctx, d)?);
        let left = r.mul(ctx, &pn, d)?;
        let right = r.mul(ctx, n, &pd)?;
        let top = r.sub(ctx, &left, &right)?;
        let bottom = r.mul(ctx, d, d)?;
        self.make(ctx, &top, &bottom)
    }
}

#[cfg(test)]
mod tests;
