// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: rational function fields K(x) over a field K (port of `core/rational-function.ts`).
//!
//! Canonical form: numerator and denominator coprime, denominator monic, zero is 0/1. The form is unique, so the
//! TypeScript kernel's normalization fast paths (constant and monomial denominators, linear powers, number-field
//! GCDs) all give the value computed here by the monic GCD. Generic over K, so towers such as Q(x)(t) need nothing
//! extra.

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, Ring};
use crate::poly::{Poly, PolyRing, exact_divide, gcd};

/// A canonical fraction of polynomials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fraction<E> {
    num: Poly<E>,
    den: Poly<E>,
}

impl<E> Fraction<E> {
    /// The numerator.
    pub fn numerator(&self) -> &Poly<E> {
        &self.num
    }
    /// The monic denominator.
    pub fn denominator(&self) -> &Poly<E> {
        &self.den
    }
    /// A fraction from parts already in canonical form (coprime, monic denominator), for fields that reduce
    /// fractions themselves (`differential::Exponential`).
    pub(crate) fn from_canonical(num: Poly<E>, den: Poly<E>) -> Fraction<E> {
        Fraction { num, den }
    }
}

/// A route that a field may use in place of Euclid's GCD to reduce a fraction: `(a/g, b/g)` for the monic GCD g of `a`
/// and `b`. The monic GCD is unique, so a route changes the time, never a value: PORT4 G9's curve fields over number
/// fields use G2a's modular GCD, whose certificate carries both quotients.
pub type GcdRoute<F> = fn(
    &mut Ctx,
    &PolyRing<F>,
    &Poly<<F as Ring>::E>,
    &Poly<<F as Ring>::E>,
) -> Res<(Poly<<F as Ring>::E>, Poly<<F as Ring>::E>)>;

/// K(x) for the polynomial ring K[x]. Two fields are equal when their rings are: the GCD route is not part of the field.
#[derive(Clone)]
pub struct FractionField<F: Ring> {
    /// K[x].
    pub ring: PolyRing<F>,
    gcd: Option<GcdRoute<F>>,
}

impl<F: Ring + PartialEq> PartialEq for FractionField<F> {
    fn eq(&self, other: &Self) -> bool {
        self.ring == other.ring
    }
}

impl<F: Ring + Eq> Eq for FractionField<F> {}

impl<F: Ring + core::fmt::Debug> core::fmt::Debug for FractionField<F> {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        out.debug_struct("FractionField").field("ring", &self.ring).finish()
    }
}

impl<F: Field> FractionField<F> {
    /// K(x) over `ring`, its fractions reduced by Euclid's GCD.
    pub fn new(ring: PolyRing<F>) -> FractionField<F> {
        FractionField { ring, gcd: None }
    }

    /// K(x) over `ring`, its fractions reduced by the route `gcd` (the same values as [`FractionField::new`]'s).
    pub fn with_gcd(ring: PolyRing<F>, gcd: GcdRoute<F>) -> FractionField<F> {
        FractionField { ring, gcd: Some(gcd) }
    }

    /// The canonical form of `numerator / denominator`; fails for a zero denominator.
    pub fn make(&self, ctx: &mut Ctx, numerator: &Poly<F::E>, denominator: &Poly<F::E>) -> Res<Fraction<F::E>> {
        let r = &self.ring;
        demand(
            !denominator.is_zero(),
            Code::DivisionByZero,
            "rational function denominator",
        )?;
        ctx.allocate(3)?;
        if numerator.is_zero() {
            return Ok(Fraction {
                num: r.zero(),
                den: r.one(),
            });
        }
        let (n, d) = if denominator.degree() == 0 {
            (numerator.clone(), denominator.clone())
        } else {
            match self.gcd {
                Some(route) => route(ctx, r, numerator, denominator)?,
                None => {
                    let g = gcd(ctx, r, numerator, denominator)?;
                    (
                        exact_divide(ctx, r, numerator, &g)?,
                        exact_divide(ctx, r, denominator, &g)?,
                    )
                }
            }
        };
        let inv = r.base.inverse(ctx, &r.leading(&d)?)?;
        Ok(Fraction {
            num: r.scale(ctx, &n, &inv)?,
            den: r.scale(ctx, &d, &inv)?,
        })
    }

    /// The polynomial `p` as `p / 1`.
    pub fn from_poly(&self, p: Poly<F::E>) -> Fraction<F::E> {
        Fraction {
            num: p,
            den: self.ring.one(),
        }
    }

    /// The constant `a` as `a / 1`.
    pub fn from_coefficient(&self, ctx: &mut Ctx, a: F::E) -> Res<Fraction<F::E>> {
        let num = self.ring.constant(ctx, a)?;
        Ok(Fraction {
            num,
            den: self.ring.one(),
        })
    }

    /// The derivative with respect to the ring's variable: `(n′d − nd′) / d²`.
    pub fn derivative(&self, ctx: &mut Ctx, a: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        let r = &self.ring;
        let (dn, dd) = (r.derivative(ctx, &a.num)?, r.derivative(ctx, &a.den)?);
        let left = r.mul(ctx, &dn, &a.den)?;
        let right = r.mul(ctx, &a.num, &dd)?;
        let top = r.sub(ctx, &left, &right)?;
        let bottom = r.mul(ctx, &a.den, &a.den)?;
        self.make(ctx, &top, &bottom)
    }
}

impl<F: Field> Ring for FractionField<F> {
    type E = Fraction<F::E>;
    fn zero(&self) -> Fraction<F::E> {
        Fraction {
            num: self.ring.zero(),
            den: self.ring.one(),
        }
    }
    fn one(&self) -> Fraction<F::E> {
        Fraction {
            num: self.ring.one(),
            den: self.ring.one(),
        }
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<Fraction<F::E>> {
        let v = self.ring.base.of_integer(ctx, n)?;
        self.from_coefficient(ctx, v)
    }
    fn add(&self, ctx: &mut Ctx, a: &Fraction<F::E>, b: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        let r = &self.ring;
        if a.den == b.den {
            let n = r.add(ctx, &a.num, &b.num)?;
            return self.make(ctx, &n, &a.den);
        }
        let ad = r.mul(ctx, &a.num, &b.den)?;
        let bc = r.mul(ctx, &b.num, &a.den)?;
        let n = r.add(ctx, &ad, &bc)?;
        let d = r.mul(ctx, &a.den, &b.den)?;
        self.make(ctx, &n, &d)
    }
    fn sub(&self, ctx: &mut Ctx, a: &Fraction<F::E>, b: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        let nb = self.neg(ctx, b)?;
        self.add(ctx, a, &nb)
    }
    fn neg(&self, ctx: &mut Ctx, a: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        Ok(Fraction {
            num: self.ring.neg(ctx, &a.num)?,
            den: a.den.clone(),
        })
    }
    fn mul(&self, ctx: &mut Ctx, a: &Fraction<F::E>, b: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        let r = &self.ring;
        let n = r.mul(ctx, &a.num, &b.num)?;
        let d = r.mul(ctx, &a.den, &b.den)?;
        self.make(ctx, &n, &d)
    }
    fn is_zero(&self, a: &Fraction<F::E>) -> bool {
        a.num.is_zero()
    }
}

impl<F: Field> IntegralDomain for FractionField<F> {
    fn exact_divide(&self, ctx: &mut Ctx, a: &Fraction<F::E>, b: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        let inv = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inv)
    }
}

impl<F: Field> Field for FractionField<F> {
    fn inverse(&self, ctx: &mut Ctx, a: &Fraction<F::E>) -> Res<Fraction<F::E>> {
        demand(!a.num.is_zero(), Code::DivisionByZero, "rational function inverse")?;
        self.make(ctx, &a.den, &a.num)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::RationalField;
    use crate::rational::Rational;
    use alloc::vec::Vec;

    fn setup() -> (Ctx, FractionField<RationalField>) {
        (
            Ctx::new(Limits {
                work: 1 << 40,
                allocation: 1 << 40,
            }),
            FractionField::new(PolyRing::new(RationalField, "x").unwrap()),
        )
    }

    fn p(c: &mut Ctx, k: &FractionField<RationalField>, v: &[i64]) -> Poly<Rational> {
        k.ring
            .make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    }

    #[test]
    fn canonical_form() {
        let (mut c, k) = setup();
        let c = &mut c;
        // (2x^2 − 2) / (4x − 4) = (x + 1)/2 → numerator (x+1)/2, denominator 1.
        let (n, d) = (p(c, &k, &[-2, 0, 2]), p(c, &k, &[-4, 4]));
        let f = k.make(c, &n, &d).unwrap();
        let half = Rational::new(c, &BigInt::ONE, &BigInt::from(2)).unwrap();
        let one_half = k.ring.make(c, Vec::from([half.clone(), half])).unwrap();
        assert_eq!(f.numerator(), &one_half);
        assert_eq!(f.denominator(), &k.ring.one());
        // x / (3x^2) = 1/(3x) → (1/3)/x.
        let (n2, d2) = (p(c, &k, &[0, 1]), p(c, &k, &[0, 0, 3]));
        let g = k.make(c, &n2, &d2).unwrap();
        assert_eq!(g.denominator(), &p(c, &k, &[0, 1]));
        assert_eq!(
            g.numerator().coefficients(),
            &[Rational::new(c, &BigInt::ONE, &BigInt::from(3)).unwrap()]
        );
        let zero = p(c, &k, &[]);
        assert_eq!(k.make(c, &zero, &d).unwrap(), k.zero());
        assert_eq!(k.make(c, &n, &zero).unwrap_err().code, Code::DivisionByZero);
    }

    #[test]
    fn field_identities_and_derivative() {
        let (mut c, k) = setup();
        let c = &mut c;
        let (n1, d1, n2, d2) = (
            p(c, &k, &[1]),
            p(c, &k, &[1, 0, 1]),
            p(c, &k, &[0, 1]),
            p(c, &k, &[-1, 1]),
        );
        let a = k.make(c, &n1, &d1).unwrap();
        let b = k.make(c, &n2, &d2).unwrap();
        let s = k.add(c, &a, &b).unwrap();
        let back = k.sub(c, &s, &b).unwrap();
        assert_eq!(back, a);
        let ab = k.mul(c, &a, &b).unwrap();
        assert_eq!(k.exact_divide(c, &ab, &b).unwrap(), a);
        // d/dx 1/(x^2+1) = −2x/(x^2+1)^2.
        let da = k.derivative(c, &a).unwrap();
        let (top, d1sq) = (p(c, &k, &[0, -2]), k.ring.mul(c, &d1, &d1).unwrap());
        assert_eq!(da, k.make(c, &top, &d1sq).unwrap());
        assert_eq!(k.inverse(c, &k.zero()).unwrap_err().code, Code::DivisionByZero);
    }

    /// Primitive Euclid's job (Bézout over Q(t)[x]) done by the generic extended GCD: the monic GCD and minimal
    /// cofactors are unique, so they equal the TypeScript fraction-free PRS's normalized output.
    #[test]
    fn bezout_over_rational_function_coefficients() {
        use crate::poly::extended_gcd;
        let (mut c, k) = setup();
        let c = &mut c;
        let xt = PolyRing::new(k.clone(), "y").unwrap();
        // Coefficients in Q(x): a = (y − x)(y + 1), b = (y − x)(x·y + 2).
        let f = |c: &mut Ctx, v: &[i64]| {
            let n = p(c, &k, v);
            k.from_poly(n)
        };
        let (mx, one, x, two) = (f(c, &[0, -1]), f(c, &[1]), f(c, &[0, 1]), f(c, &[2]));
        let shared = xt.make(c, Vec::from([mx, one.clone()])).unwrap();
        let u = xt.make(c, Vec::from([one.clone(), one])).unwrap();
        let v = xt.make(c, Vec::from([two, x])).unwrap();
        let (a, b) = (xt.mul(c, &shared, &u).unwrap(), xt.mul(c, &shared, &v).unwrap());
        let g = extended_gcd(c, &xt, &a, &b).unwrap();
        assert_eq!(g.gcd, shared);
        let (sa, tb) = (xt.mul(c, &g.s, &a).unwrap(), xt.mul(c, &g.t, &b).unwrap());
        assert_eq!(xt.add(c, &sa, &tb).unwrap(), g.gcd);
        assert!(g.s.degree() < b.degree() - g.gcd.degree() && g.t.degree() < a.degree() - g.gcd.degree());
    }
}
