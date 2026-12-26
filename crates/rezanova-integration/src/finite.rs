// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L1: small primes and prime fields F_p, with Berlekamp's factorization of square-free polynomials over F_p
//! (the prime and modular parts of `core/factorization-modular.ts` and the splitting of
//! `core/factorization-finite.ts`).
//!
//! The primes used here are small (the smallest that keeps a polynomial's degree and square-freeness), so field
//! elements are machine words. Berlekamp's algorithm is deterministic, and the monic irreducible factors over F_p
//! are unique.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, IntegralDomain, Ring};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Poly, PolyRing, divide, exact_divide, gcd, monic};

/// Whether `p` is prime, by trial division (as `isFactorPrime` does).
pub fn is_small_prime(ctx: &mut Ctx, p: u64) -> Res<bool> {
    if p < 2 {
        return Ok(false);
    }
    let mut d = 2u64;
    while d.checked_mul(d).is_some_and(|dd| dd <= p) {
        ctx.tick(1)?;
        if p.is_multiple_of(d) {
            return Ok(false);
        }
        d += 1;
    }
    Ok(true)
}

/// The prime field F_p; elements are residues in `0..p`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PrimeField {
    p: u64,
}

impl PrimeField {
    /// F_p; fails unless `p` is prime.
    pub fn new(ctx: &mut Ctx, p: u64) -> Res<PrimeField> {
        demand(is_small_prime(ctx, p)?, Code::InvalidInput, "prime field modulus")?;
        Ok(PrimeField { p })
    }

    /// F_p for a `p` the caller has already proved prime (no trial division).
    pub(crate) fn proven(p: u64) -> PrimeField {
        PrimeField { p }
    }

    /// The characteristic.
    pub fn prime(&self) -> u64 {
        self.p
    }

    /// The residue of an integer.
    pub fn reduce(&self, ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
        ctx.charge(rezanova_bigint::cost::div_rem(n, &BigInt::from(self.p)))?;
        let (_, r) = n
            .checked_div_rem_floor(&BigInt::from(self.p))
            .unwrap_or((BigInt::ZERO, BigInt::ZERO));
        Ok(r.to_u64().unwrap_or(0))
    }
}

impl Ring for PrimeField {
    type E = u64;
    fn zero(&self) -> u64 {
        0
    }
    fn one(&self) -> u64 {
        1
    }
    fn of_integer(&self, ctx: &mut Ctx, n: &BigInt) -> Res<u64> {
        self.reduce(ctx, n)
    }
    fn add(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(((*a as u128 + *b as u128) % self.p as u128) as u64)
    }
    fn sub(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(((*a as u128 + self.p as u128 - *b as u128) % self.p as u128) as u64)
    }
    fn neg(&self, ctx: &mut Ctx, a: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(if *a == 0 { 0 } else { self.p - a })
    }
    fn mul(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        ctx.tick(1)?;
        Ok(((*a as u128 * *b as u128) % self.p as u128) as u64)
    }
    fn is_zero(&self, a: &u64) -> bool {
        *a == 0
    }
}

impl IntegralDomain for PrimeField {
    fn exact_divide(&self, ctx: &mut Ctx, a: &u64, b: &u64) -> Res<u64> {
        let inv = self.inverse(ctx, b)?;
        self.mul(ctx, a, &inv)
    }
}

impl Field for PrimeField {
    fn inverse(&self, ctx: &mut Ctx, a: &u64) -> Res<u64> {
        demand(!a.is_multiple_of(self.p), Code::DivisionByZero, "prime field inverse")?;
        let (mut r0, mut r1) = (self.p as i128, *a as i128);
        let (mut t0, mut t1) = (0i128, 1i128);
        while r1 != 0 {
            ctx.tick(1)?;
            let q = r0 / r1;
            (r0, r1) = (r1, r0 - q * r1);
            (t0, t1) = (t1, t0 - q * t1);
        }
        Ok(t0.rem_euclid(self.p as i128) as u64)
    }
}

/// `base^exponent mod modulus` over F_p, by square-and-multiply on remainders.
pub fn power_mod(
    ctx: &mut Ctx,
    r: &PolyRing<PrimeField>,
    base: &Poly<u64>,
    mut exponent: u64,
    modulus: &Poly<u64>,
) -> Res<Poly<u64>> {
    let mut out = divide(ctx, r, &r.one(), modulus)?.remainder;
    let mut b = divide(ctx, r, base, modulus)?.remainder;
    while exponent > 0 {
        ctx.tick(1)?;
        if exponent & 1 == 1 {
            let t = r.mul(ctx, &out, &b)?;
            out = divide(ctx, r, &t, modulus)?.remainder;
        }
        exponent >>= 1;
        if exponent > 0 {
            let t = r.mul(ctx, &b, &b)?;
            b = divide(ctx, r, &t, modulus)?.remainder;
        }
    }
    Ok(out)
}

/// The monic irreducible factors of a monic, square-free `f` over F_p, by Berlekamp's algorithm: the kernel of
/// Frobenius minus the identity has one dimension per factor, and GCDs with its shifted vectors split them apart.
pub fn berlekamp(ctx: &mut Ctx, r: &PolyRing<PrimeField>, f: &Poly<u64>) -> Res<Vec<Poly<u64>>> {
    let n = f.degree();
    demand(
        n > 0 && r.leading(f)? == 1,
        Code::InvalidInput,
        "Berlekamp needs a monic nonconstant polynomial",
    )?;
    let n = n as usize;
    let field = r.base;
    let x = r.x(ctx)?;
    let xp = power_mod(ctx, r, &x, field.prime(), f)?;
    // Row i of Q is x^(i·p) mod f; the system is (Q − I)^T v = 0.
    ctx.allocate((n * n) as u64)?;
    let mut rows = Vec::with_capacity(n);
    let mut row = r.one();
    for i in 0..n {
        if i > 0 {
            let t = r.mul(ctx, &row, &xp)?;
            row = divide(ctx, r, &t, f)?.remainder;
        }
        rows.push(row.clone());
    }
    let mut matrix = vec![vec![0u64; n]; n];
    for (i, q) in rows.iter().enumerate() {
        for (j, entry) in matrix.iter_mut().enumerate() {
            let v = q.coefficient(j).copied().unwrap_or(0);
            entry[i] = if i == j { field.sub(ctx, &v, &1)? } else { v };
        }
    }
    let system = LinearSystem {
        columns: n,
        matrix,
        rhs: vec![0; n],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, &field, &system)?.outcome else {
        return crate::execution::fail(Code::VerificationFailed, "homogeneous Berlekamp system");
    };
    let count = nullspace.len();
    let mut factors = vec![f.clone()];
    for vector in nullspace {
        if factors.len() == count {
            break;
        }
        let v = r.make(ctx, vector)?;
        if v.degree() < 1 {
            continue;
        }
        let mut next = Vec::with_capacity(count);
        for u in factors {
            if u.degree() == 1 || next.len() + 1 > count {
                next.push(u);
                continue;
            }
            let mut rest = u;
            for s in 0..field.prime() {
                if rest.degree() < 1 {
                    break;
                }
                ctx.tick(1)?;
                let shift = r.constant(ctx, s)?;
                let shifted = r.sub(ctx, &v, &shift)?;
                let g = gcd(ctx, r, &rest, &shifted)?;
                if g.degree() > 0 && g.degree() < rest.degree() {
                    rest = exact_divide(ctx, r, &rest, &g)?;
                    next.push(g);
                }
            }
            if rest.degree() > 0 {
                next.push(monic(ctx, r, &rest)?);
            }
        }
        factors = next;
    }
    demand(
        factors.len() == count,
        Code::VerificationFailed,
        "Berlekamp factor count",
    )?;
    Ok(factors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;

    fn setup(p: u64) -> (Ctx, PolyRing<PrimeField>) {
        let mut c = Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let field = PrimeField::new(&mut c, p).unwrap();
        (c, PolyRing::new(field, "x").unwrap())
    }

    #[test]
    fn primes_and_field_laws() {
        let mut c = Ctx::new(Limits {
            work: 1 << 30,
            allocation: 1 << 30,
        });
        let primes: Vec<u64> = (0..30).filter(|&n| is_small_prime(&mut c, n).unwrap()).collect();
        assert_eq!(primes, [2, 3, 5, 7, 11, 13, 17, 19, 23, 29]);
        assert_eq!(PrimeField::new(&mut c, 9).unwrap_err().code, Code::InvalidInput);
        let f = PrimeField::new(&mut c, 101).unwrap();
        for a in 1..101 {
            let inv = f.inverse(&mut c, &a).unwrap();
            assert_eq!(f.mul(&mut c, &a, &inv).unwrap(), 1);
        }
        assert_eq!(f.of_integer(&mut c, &BigInt::from(-1)).unwrap(), 100);
        assert_eq!(f.inverse(&mut c, &0).unwrap_err().code, Code::DivisionByZero);
    }

    #[test]
    fn berlekamp_splits_into_irreducibles() {
        // Over F_5: x^4 − 1 = (x − 1)(x − 2)(x − 3)(x − 4); x^4 + 1 = (x^2 + 2)(x^2 + 3).
        let (mut c, r) = setup(5);
        let c = &mut c;
        let f = r.make(c, vec![4, 0, 0, 0, 1]).unwrap();
        let factors = berlekamp(c, &r, &f).unwrap();
        assert_eq!(factors.len(), 4);
        let g = r.make(c, vec![1, 0, 0, 0, 1]).unwrap();
        let mut factors = berlekamp(c, &r, &g).unwrap();
        factors.sort_by_key(|p| p.coefficients().to_vec());
        assert_eq!(
            factors,
            [r.make(c, vec![2, 0, 1]).unwrap(), r.make(c, vec![3, 0, 1]).unwrap()]
        );
        // An irreducible stays whole: x^3 + x + 1 over F_2.
        let (mut c2, r2) = setup(2);
        let h = r2.make(&mut c2, vec![1, 1, 0, 1]).unwrap();
        assert_eq!(berlekamp(&mut c2, &r2, &h).unwrap(), [h]);
    }

    #[test]
    fn berlekamp_products_on_seeded_inputs() {
        let (mut c, r) = setup(7);
        let c = &mut c;
        let mut seed: u64 = 20_261_203;
        for _ in 0..15 {
            let mut f = r.one();
            for _ in 0..3 {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223) % (1 << 32);
                let cs: Vec<u64> = (0..4).map(|k| if k == 3 { 1 } else { (seed >> (4 * k)) % 7 }).collect();
                let g = r.make(c, cs).unwrap();
                f = r.mul(c, &f, &g).unwrap();
            }
            let df = r.derivative(c, &f).unwrap();
            if gcd(c, &r, &f, &df).unwrap().degree() > 0 {
                continue;
            }
            let factors = berlekamp(c, &r, &f).unwrap();
            let mut product = r.one();
            for g in &factors {
                assert!(g.degree() > 0 && r.leading(g).unwrap() == 1);
                product = r.mul(c, &product, g).unwrap();
            }
            assert_eq!(product, f);
        }
    }
}
