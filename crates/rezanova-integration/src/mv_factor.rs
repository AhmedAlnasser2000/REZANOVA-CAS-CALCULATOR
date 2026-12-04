//! L3: multivariate factorization over Q (PORT3 G1; port of `core/factorization-multivariate.ts`).
//!
//! G1a: TypeScript's choice of a specialization point, a prime and the modular factors (`choose`). It fixes the
//! order in which TypeScript's factorizer returns factors: at each split TypeScript keeps the true factor whose set of
//! modular factors, read as a bit mask, is smallest. G1b finds the factors by Lecerf's recombination and orders them
//! by that rule.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::RationalField;
use crate::finite::{PrimeField, berlekamp, is_small_prime};
use crate::multivariate::{Mv, MvRing};
use crate::poly::{Poly, PolyRing, gcd, monic};
use crate::rational::Rational;
use crate::sparse::{SpecializationPoints, primitive_integer, shift, specialize};

/// TypeScript's choice for a primitive integral polynomial of outer degree at least two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FactorChoice {
    /// The point `(a_1, …, a_n)` of the inner variables.
    pub point: Vec<BigInt>,
    /// The input shifted by the point.
    pub shifted: Mv<Rational>,
    /// The specialization at the origin of the shifted input, before the primitive part is taken (its leading
    /// coefficient is the input's leading coefficient at the point).
    pub raw: Vec<BigInt>,
    /// The primitive part of `raw`: of the input's outer degree and square-free over Q.
    pub image: Vec<BigInt>,
    /// The smallest prime that keeps the image's degree and square-freeness and does not divide `raw`'s leading
    /// coefficient.
    pub prime: u64,
    /// The monic irreducible factors of the image modulo the prime, in TypeScript's order: by degree, then by
    /// coefficients compared from the top down.
    pub modular: Vec<Poly<u64>>,
}

/// TypeScript's `choose`: the first specialization point (in [`SpecializationPoints`]' order) where the primitive
/// specialization keeps the outer degree and is square-free over Q, then the first prime that keeps its degree and
/// square-freeness and does not divide the leading coefficient of the specialization itself, and the image's
/// factorization modulo that prime (Berlekamp; the monic irreducible factors are unique, so sorting them gives
/// TypeScript's list).
pub fn choose(ctx: &mut Ctx, ring: &MvRing<RationalField>, input: &Mv<Rational>) -> Res<FactorChoice> {
    let degree = ring.outer_degree(input)?;
    demand(degree >= 1, Code::InvalidInput, "factor choice outer degree")?;
    let q = PolyRing::new(RationalField, "z")?;
    let mut points = SpecializationPoints::new(ring.arity - 1);
    while let Some(point) = points.next(ctx)? {
        let shifted = shift(ctx, ring, input, &point)?;
        let raw = specialize(ctx, ring, &shifted)?;
        let image = primitive_integer(ctx, &raw)?;
        if image.len() as i64 != degree + 1 {
            continue;
        }
        let native = q.make(ctx, image.iter().cloned().map(Rational::integer).collect())?;
        let derivative = q.derivative(ctx, &native)?;
        if gcd(ctx, &q, &native, &derivative)?.degree() != 0 {
            continue;
        }
        let (prime, modular) = choose_prime(ctx, &raw, &image)?;
        return Ok(FactorChoice {
            point,
            shifted,
            raw,
            image,
            prime,
            modular,
        });
    }
    fail(Code::VerificationFailed, "unreachable specialization enumeration")
}

/// The first prime for a square-free image (TypeScript's inner loop of `choose`), and the image's factors there.
fn choose_prime(ctx: &mut Ctx, raw: &[BigInt], image: &[BigInt]) -> Res<(u64, Vec<Poly<u64>>)> {
    let lc = raw.last().cloned().unwrap_or(BigInt::ZERO);
    let mut p = 2u64;
    loop {
        ctx.tick(1)?;
        if is_small_prime(ctx, p)? {
            let r = PolyRing::new(PrimeField::new(ctx, p)?, "z")?;
            let residues = image.iter().map(|c| r.base.reduce(ctx, c)).collect::<Res<Vec<u64>>>()?;
            let v = r.make(ctx, residues)?;
            if v.coefficients().len() == image.len() {
                let dv = r.derivative(ctx, &v)?;
                if gcd(ctx, &r, &v, &dv)?.degree() == 0 && r.base.reduce(ctx, &lc)? != 0 {
                    let f = monic(ctx, &r, &v)?;
                    let mut modular = berlekamp(ctx, &r, &f)?;
                    ctx.tick((modular.len() * image.len()) as u64)?;
                    modular.sort_by(|a, b| {
                        let (a, b) = (a.coefficients(), b.coefficients());
                        a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
                    });
                    return Ok((p, modular));
                }
            }
        }
        p = p.checked_add(1).ok_or(crate::execution::Error {
            code: Code::InvalidInput,
            reason: "no prime".into(),
        })?;
    }
}

#[cfg(test)]
mod tests;
