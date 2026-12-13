// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (G2): Hermite reduction over a constant coefficient field (port of `core/constant-rational-hermite.ts` and
//! `core/hermite-reduction.ts`).
//!
//! Splits ∫ f into a rational part g and a remainder ∫ h with h proper and its denominator square-free:
//! f = g′ + h. With the polynomial part's integration constant zero, g and h are unique, so they equal the
//! TypeScript kernel's. Its certificate (divisions, Bézout identities, steps) is not kept: the Rust verifier (G3)
//! checks the final answer.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Ctx, Res};
use crate::field::{Field, Ring};
use crate::poly::{divide, exact_divide, extended_gcd};
use crate::rational_function::{Fraction, FractionField};
use crate::square_free::square_free;

/// `f = rational_part′ + residual`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hermite<E> {
    /// The rational part of the antiderivative.
    pub rational_part: Fraction<E>,
    /// What remains to integrate: proper, with a square-free denominator.
    pub residual: Fraction<E>,
}

/// Hermite's reduction of `input` in K(x), for `k` = K(x) with constant coefficients.
pub fn hermite_reduce<F: Field>(ctx: &mut Ctx, k: &FractionField<F>, input: &Fraction<F::E>) -> Res<Hermite<F::E>> {
    let (r, d) = (&k.ring, &k.ring.base);
    let division = divide(ctx, r, input.numerator(), input.denominator())?;
    let q = division.quotient.coefficients();
    ctx.allocate(q.len() as u64 + 1)?;
    let mut integrated = Vec::with_capacity(q.len() + 1);
    integrated.push(d.zero());
    for (i, c) in q.iter().enumerate() {
        let n = d.of_integer(ctx, &BigInt::from(i as u64 + 1))?;
        integrated.push(d.exact_divide(ctx, c, &n)?);
    }
    let polynomial = r.make(ctx, integrated)?;
    let decomposition = square_free(ctx, r, input.denominator())?;
    ctx.allocate(decomposition.factors.len() as u64 + 6)?;
    let mut rational_part = k.from_poly(polynomial);
    let mut residual = k.zero();
    for part in &decomposition.factors {
        ctx.tick(1)?;
        let (v, m) = (&part.factor, part.multiplicity);
        let w = r.power(ctx, v, m)?;
        let u = exact_divide(ctx, r, input.denominator(), &w)?;
        let separation = extended_gcd(ctx, r, &u, &w)?;
        let spread = r.mul(ctx, &division.remainder, &separation.s)?;
        let mut h = divide(ctx, r, &spread, &w)?.remainder;
        let dv = r.derivative(ctx, v)?;
        let inverse = extended_gcd(ctx, r, &dv, v)?;
        for j in (2..=m).rev() {
            ctx.tick(1)?;
            let scalar = d.of_integer(ctx, &BigInt::from(j - 1))?;
            let factor = d.inverse(ctx, &scalar)?;
            let factor = d.neg(ctx, &factor)?;
            let hs = r.mul(ctx, &h, &inverse.s)?;
            let scaled = r.scale(ctx, &hs, &factor)?;
            let t = divide(ctx, r, &scaled, v)?.remainder;
            let tdv = r.mul(ctx, &t, &dv)?;
            let tdv = r.scale(ctx, &tdv, &scalar)?;
            let dt = r.derivative(ctx, &t)?;
            let dtv = r.mul(ctx, &dt, v)?;
            let sum = r.add(ctx, &h, &tdv)?;
            let top = r.sub(ctx, &sum, &dtv)?;
            let next = exact_divide(ctx, r, &top, v)?;
            let vk = r.power(ctx, v, j - 1)?;
            let piece = k.make(ctx, &t, &vk)?;
            rational_part = k.add(ctx, &rational_part, &piece)?;
            h = next;
        }
        let piece = k.make(ctx, &h, v)?;
        residual = k.add(ctx, &residual, &piece)?;
    }
    Ok(Hermite {
        rational_part,
        residual,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::RationalField;
    use crate::poly::{Poly, PolyRing, gcd};
    use crate::rational::Rational;

    fn p(c: &mut Ctx, r: &PolyRing<RationalField>, v: &[i64]) -> Poly<Rational> {
        r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
            .unwrap()
    }

    #[test]
    fn hermite_identity_and_shape() {
        let mut c = Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let c = &mut c;
        let k = FractionField::new(PolyRing::new(RationalField, "x").unwrap());
        let r = k.ring.clone();
        for (n, d) in [
            (&[1][..], &[1, 0, 2, 0, 1][..]),
            (&[2, 0, 0, 1][..], &[-1, 3, -3, 1][..]),
            (&[-5, 1, 1, -2, 1][..], &[1, -2, 1][..]),
            (&[1][..], &[0, 0, 0, 1][..]),
            (&[3, 1][..], &[1, 2, 1][..]),
        ] {
            let (n, d) = (p(c, &r, n), p(c, &r, d));
            let f = k.make(c, &n, &d).unwrap();
            let h = hermite_reduce(c, &k, &f).unwrap();
            let dg = k.derivative(c, &h.rational_part).unwrap();
            assert_eq!(k.add(c, &dg, &h.residual).unwrap(), f);
            let den = h.residual.denominator();
            assert!(h.residual.numerator().degree() < den.degree() || h.residual.numerator().is_zero());
            let dd = r.derivative(c, den).unwrap();
            assert_eq!(gcd(c, &r, den, &dd).unwrap().degree(), 0);
        }
        // 1/x^3: rational part −1/(2x^2), no residual.
        let (n, d) = (p(c, &r, &[1]), p(c, &r, &[0, 0, 0, 1]));
        let f = k.make(c, &n, &d).unwrap();
        let h = hermite_reduce(c, &k, &f).unwrap();
        assert!(h.residual.numerator().is_zero());
        let (m, two) = (p(c, &r, &[-1]), p(c, &r, &[0, 0, 2]));
        assert_eq!(h.rational_part, k.make(c, &m, &two).unwrap());
    }
}
