// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: square-free decomposition over a field (port of `core/polynomial-square-free.ts`, Musser's algorithm): the
//! leading scalar and monic, pairwise coprime factors in strictly increasing multiplicity. Over Q one prime image
//! settles a square-free input first (PORT4 G4b1): its decomposition is the leading coefficient and the monic input,
//! with no GCD over Q, whose coefficient growth made Musser's first GCD take minutes at degree 96.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, RationalField, Ring};
use crate::finite::PrimeField;
use crate::poly::{Poly, PolyRing, exact_divide, gcd, monic};
use crate::rational::Rational;

/// One factor and its multiplicity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquareFreeFactor<E> {
    /// The monic, square-free factor.
    pub factor: Poly<E>,
    /// Its multiplicity (strictly increasing along the decomposition).
    pub multiplicity: u64,
}

/// `input = scalar · Π factor^multiplicity`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SquareFree<E> {
    /// The leading coefficient of the input.
    pub scalar: E,
    /// The factors.
    pub factors: Vec<SquareFreeFactor<E>>,
}

/// The square-free decomposition of a nonzero polynomial.
pub fn square_free<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, input: &Poly<F::E>) -> Res<SquareFree<F::E>> {
    demand(
        !input.is_zero(),
        Code::InvalidInput,
        "square-free decomposition of zero",
    )?;
    let scalar = r.leading(input)?;
    let m = monic(ctx, r, input)?;
    let one = r.one();
    let dm = r.derivative(ctx, &m)?;
    let mut c = gcd(ctx, r, &m, &dm)?;
    let mut w = exact_divide(ctx, r, &m, &c)?;
    let mut multiplicity = 1;
    let mut factors = Vec::new();
    while w != one {
        ctx.tick(1)?;
        let y = gcd(ctx, r, &w, &c)?;
        let factor = exact_divide(ctx, r, &w, &y)?;
        if factor != one {
            ctx.allocate(2)?;
            factors.push(SquareFreeFactor { factor, multiplicity });
        }
        c = exact_divide(ctx, r, &c, &y)?;
        w = y;
        multiplicity += 1;
    }
    Ok(SquareFree { scalar, factors })
}

/// The image primes: the three largest primes below 2^31.
const IMAGE_PRIMES: [u64; 3] = [2_147_483_647, 2_147_483_629, 2_147_483_587];

/// Whether a prime image proves a monic rational polynomial square-free: modulo p (every denominator a unit, so the
/// image keeps the degree) it has GCD one with its derivative. `false` when none of the three primes does.
pub fn image_square_free(ctx: &mut Ctx, m: &Poly<Rational>) -> Res<bool> {
    'primes: for p in IMAGE_PRIMES {
        let field = PrimeField::new(ctx, p)?;
        let ring = PolyRing::new(field, "x")?;
        let mut image = Vec::with_capacity(m.coefficients().len());
        for c in m.coefficients() {
            let d = field.reduce(ctx, c.denominator())?;
            if d == 0 {
                continue 'primes;
            }
            let n = field.reduce(ctx, c.numerator())?;
            let inverse = field.inverse(ctx, &d)?;
            image.push(field.mul(ctx, &n, &inverse)?);
        }
        let f = ring.make(ctx, image)?;
        let df = ring.derivative(ctx, &f)?;
        if gcd(ctx, &ring, &f, &df)?.degree() == 0 {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The square-free decomposition over Q: a square-free input proved by a prime image decomposes as its leading
/// coefficient and itself made monic (what Musser's algorithm returns for it); otherwise Musser's algorithm.
pub fn square_free_rational(
    ctx: &mut Ctx,
    r: &PolyRing<RationalField>,
    input: &Poly<Rational>,
) -> Res<SquareFree<Rational>> {
    if input.degree() >= 1 {
        let m = monic(ctx, r, input)?;
        if image_square_free(ctx, &m)? {
            return Ok(SquareFree {
                scalar: r.leading(input)?,
                factors: alloc::vec![SquareFreeFactor {
                    factor: m,
                    multiplicity: 1,
                }],
            });
        }
    }
    square_free(ctx, r, input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::RationalField;
    use crate::rational::Rational;
    use rezanova_bigint::BigInt;

    #[test]
    fn decomposes_and_reconstructs() {
        let c = &mut Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let r = PolyRing::new(RationalField, "x").unwrap();
        let mk = |c: &mut Ctx, v: &[i64]| {
            r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
                .unwrap()
        };
        // 3 (x − 1)(x^2 + 1)^2 (x + 2)^3
        let (a, b, d) = (mk(c, &[-1, 1]), mk(c, &[1, 0, 1]), mk(c, &[2, 1]));
        let b2 = r.power(c, &b, 2).unwrap();
        let d3 = r.power(c, &d, 3).unwrap();
        let ab = r.mul(c, &a, &b2).unwrap();
        let abd = r.mul(c, &ab, &d3).unwrap();
        let three = Rational::integer(BigInt::from(3));
        let input = r.scale(c, &abd, &three).unwrap();
        let s = square_free(c, &r, &input).unwrap();
        assert_eq!(s.scalar, three);
        let got: Vec<(Poly<Rational>, u64)> = s.factors.iter().map(|f| (f.factor.clone(), f.multiplicity)).collect();
        assert_eq!(got, alloc::vec![(a, 1), (b, 2), (d, 3)]);
        assert_eq!(square_free(c, &r, &r.zero()).unwrap_err().code, Code::InvalidInput);
    }
    #[test]
    fn a_prime_image_settles_square_free_inputs_over_q() {
        let c = &mut Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let r = PolyRing::new(RationalField, "x").unwrap();
        let mk = |c: &mut Ctx, v: &[i64]| {
            r.make(c, v.iter().map(|&n| Rational::integer(BigInt::from(n))).collect())
                .unwrap()
        };
        // 3(x³ − x − 1) is square-free: one image proves it, and the decomposition is Musser's.
        let f = mk(c, &[-3, -3, 0, 3]);
        let m = monic(c, &r, &f).unwrap();
        assert!(image_square_free(c, &m).unwrap());
        assert_eq!(
            square_free_rational(c, &r, &f).unwrap(),
            square_free(c, &r, &f).unwrap()
        );
        // (x − 1)²(x + 2) is not: no image proves it, and Musser's algorithm decides.
        let g = mk(c, &[2, -3, 0, 1]);
        assert!(!image_square_free(c, &g).unwrap());
        assert_eq!(
            square_free_rational(c, &r, &g).unwrap(),
            square_free(c, &r, &g).unwrap()
        );
    }
}
