//! L2: square-free decomposition over a field (port of `core/polynomial-square-free.ts`, Musser's algorithm): the
//! leading scalar and monic, pairwise coprime factors in strictly increasing multiplicity.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Poly, PolyRing, exact_divide, gcd, monic};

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
}
