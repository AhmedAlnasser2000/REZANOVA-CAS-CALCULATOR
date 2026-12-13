// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT4 G3): factorization over a finite field (port of `core/positive-factorization.ts`; owner decisions,
//! 2026-12-09: TypeScript's Berlekamp kernel kept, each kernel vector's values found by deterministic root finding).
//!
//! TypeScript makes the input monic and recurses: a zero derivative takes p-th roots of the coefficients (the
//! multiplicity times p), a nontrivial gcd(f, f′) splits f into the GCD and the quotient (both recursed with the
//! same multiplicity), and a square-free f goes to Berlekamp. Equal factors are merged, the first keeping its place.
//! Berlekamp's kernel of Q − I comes from the exact solver ([`crate::linear`], TypeScript's nullspace basis in its
//! order). For each kernel vector b, TypeScript tries gcd(component, b − s) for every s of F_q in index order; only
//! the values b takes modulo the component's irreducible factors split it, so the parts come out in index order of
//! those values.
//!
//! Rust finds those values directly: b's minimal polynomial μ modulo the component (Krylov, by exact elimination)
//! has them as its roots, all in F_q and distinct. The roots are found without random numbers: for odd q, Rabin's
//! three-way split gcd(μ, T + a), gcd(μ, (T + a)^{(q−1)/2} − 1) and the cofactor, with shifts a = 0, 1, 2, … in
//! index order (two roots fall together for at most (q − 3)/2 shifts, by the quadratic-character sum, so every pair
//! separates within (q − 1)/2 rounds); for q = 2^D, gcd(μ, Tr(c·T)) with c running through the coordinate basis of
//! F_q over F_2 (the trace form is nondegenerate, so D rounds separate every pair; Tr(T + a) would never separate
//! roots whose traces agree). The GCDs are then taken only at those roots, sorted by index: TypeScript's factors in
//! TypeScript's order, with about r GCDs instead of q.
//!
//! Each factor carries Rabin's evidence ([`crate::fq_poly`]); the checker re-verifies it, the distinctness of the
//! factors and the product, as TypeScript's does.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_poly::{Irreducibility, finite_irreducibility, positive_bezout, pow_mod, verify_finite_irreducibility};
use crate::integer::{iexact, isub};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Poly, PolyRing, divide, exact_divide, gcd};

/// One irreducible factor with its multiplicity and Rabin's evidence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FqFactor {
    /// The monic irreducible factor.
    pub polynomial: Poly<FqE>,
    /// Its multiplicity.
    pub multiplicity: u64,
    /// Rabin's evidence of irreducibility over the coefficient field.
    pub irreducibility: Irreducibility<FqE>,
}

/// A factorization over F_q (TypeScript's `PositiveFactorization`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FqFactorization {
    /// The zero polynomial.
    Zero,
    /// unit · ∏ factor^multiplicity, in TypeScript's order.
    Factors {
        /// The leading coefficient.
        unit: FqE,
        /// The distinct monic irreducible factors.
        factors: Vec<FqFactor>,
    },
}

/// The factorization of `input` over `r`'s finite field (TypeScript's `factorPositivePolynomial`), checked before it
/// is returned.
pub fn factor_fq(ctx: &mut Ctx, r: &PolyRing<Fq>, input: &Poly<FqE>) -> Res<FqFactorization> {
    ctx.producer("factor_fq")?;
    if input.is_zero() {
        return Ok(FqFactorization::Zero);
    }
    let unit = r.leading(input)?;
    let inverse = r.base.inverse(ctx, &unit)?;
    let monic = r.scale(ctx, input, &inverse)?;
    let mut factors: Vec<FqFactor> = Vec::new();
    recurse(ctx, r, &monic, 1, &mut factors)?;
    let proof = FqFactorization::Factors { unit, factors };
    verify_factor_fq(ctx, r, input, &proof)?;
    Ok(proof)
}

fn retain(ctx: &mut Ctx, r: &PolyRing<Fq>, p: &Poly<FqE>, multiplicity: u64, factors: &mut Vec<FqFactor>) -> Res<()> {
    if let Some(old) = factors.iter_mut().find(|f| f.polynomial == *p) {
        old.multiplicity += multiplicity;
        return Ok(());
    }
    ctx.allocate(3)?;
    let irreducibility = finite_irreducibility(ctx, r, p, r.base.size())?;
    factors.push(FqFactor {
        polynomial: p.clone(),
        multiplicity,
        irreducibility,
    });
    Ok(())
}

fn recurse(ctx: &mut Ctx, r: &PolyRing<Fq>, p: &Poly<FqE>, multiplicity: u64, factors: &mut Vec<FqFactor>) -> Res<()> {
    ctx.tick(1)?;
    let n = p.degree();
    if n <= 0 {
        return Ok(());
    }
    if n == 1 {
        return retain(ctx, r, p, multiplicity, factors);
    }
    let derivative = r.derivative(ctx, p)?;
    if derivative.is_zero() {
        let prime = r.base.characteristic();
        demand(
            prime <= n as u64,
            Code::VerificationFailed,
            "inseparable polynomial degree",
        )?;
        let step = prime as usize;
        ctx.allocate(n as u64 / prime + 1)?;
        let mut root = Vec::new();
        for (i, c) in p.coefficients().iter().enumerate() {
            if i % step != 0 {
                demand(
                    r.base.is_zero(c),
                    Code::VerificationFailed,
                    "inseparable coefficient coverage",
                )?;
            } else {
                root.push(r.base.inverse_frobenius(ctx, c)?);
            }
        }
        let root = r.make(ctx, root)?;
        return recurse(ctx, r, &root, multiplicity * prime, factors);
    }
    let g = positive_bezout(ctx, r, p, &derivative)?.gcd;
    if g.degree() > 0 {
        recurse(ctx, r, &g, multiplicity, factors)?;
        let rest = exact_divide(ctx, r, p, &g)?;
        return recurse(ctx, r, &rest, multiplicity, factors);
    }
    for factor in square_free_factors(ctx, r, p)? {
        retain(ctx, r, &factor, multiplicity, factors)?;
    }
    Ok(())
}

/// Berlekamp on a monic square-free polynomial of degree two or more, in TypeScript's order.
fn square_free_factors(ctx: &mut Ctx, r: &PolyRing<Fq>, input: &Poly<FqE>) -> Res<Vec<Poly<FqE>>> {
    let n = input.degree() as usize;
    let f = &r.base;
    let x = r.x(ctx)?;
    let xq = pow_mod(ctx, r, &x, f.size(), input)?;
    ctx.allocate((n * n + n) as u64)?;
    let mut columns: Vec<Vec<FqE>> = Vec::with_capacity(n);
    let mut power = r.one();
    for j in 0..n {
        let mut column = Vec::with_capacity(n);
        for i in 0..n {
            let c = power.coefficient(i).cloned().unwrap_or_else(|| f.zero());
            column.push(if i == j { f.sub(ctx, &c, &f.one())? } else { c });
        }
        columns.push(column);
        let t = r.mul(ctx, &power, &xq)?;
        power = divide(ctx, r, &t, input)?.remainder;
    }
    let matrix = (0..n).map(|i| columns.iter().map(|c| c[i].clone()).collect()).collect();
    let system = LinearSystem {
        columns: n,
        matrix,
        rhs: vec![f.zero(); n],
    };
    let Outcome::Consistent { nullspace, .. } = solve_linear_system(ctx, f, &system)?.outcome else {
        return fail(Code::VerificationFailed, "Berlekamp homogeneous system");
    };
    let mut factors = vec![input.clone()];
    for vector in &nullspace {
        let b = r.make(ctx, vector.clone())?;
        let mut next = Vec::with_capacity(nullspace.len());
        for factor in &factors {
            next.extend(split_by_values(ctx, r, factor, &b)?);
        }
        factors = next;
    }
    demand(
        factors.len() == nullspace.len(),
        Code::VerificationFailed,
        "complete Berlekamp splitting",
    )?;
    Ok(factors)
}

/// The parts of a square-free component c by the values of a Berlekamp vector b: gcd(c, b − s) for the values s
/// in index order, the last part what remains (TypeScript's loop over every s, without the unsuccessful GCDs).
fn split_by_values(ctx: &mut Ctx, r: &PolyRing<Fq>, c: &Poly<FqE>, b: &Poly<FqE>) -> Res<Vec<Poly<FqE>>> {
    if c.degree() <= 1 {
        return Ok(vec![c.clone()]);
    }
    let f = &r.base;
    let bm = divide(ctx, r, b, c)?.remainder;
    let mu = minimal_polynomial(ctx, r, &bm, c)?;
    if mu.degree() <= 1 {
        return Ok(vec![c.clone()]);
    }
    let mut keyed = Vec::new();
    for s in linear_roots(ctx, f, &mu)? {
        keyed.push((f.index(ctx, &s)?, s));
    }
    keyed.sort_by(|a, b| a.0.cmp(&b.0));
    let mut parts = Vec::with_capacity(keyed.len());
    let mut rest = c.clone();
    for (_, s) in keyed {
        let shift = r.constant(ctx, s)?;
        let shifted = r.sub(ctx, b, &shift)?;
        let g = gcd(ctx, r, &rest, &shifted)?;
        demand(
            g.degree() > 0,
            Code::VerificationFailed,
            "Berlekamp value without a factor",
        )?;
        if g.degree() < rest.degree() {
            rest = exact_divide(ctx, r, &rest, &g)?;
            parts.push(g);
        }
    }
    parts.push(rest);
    Ok(parts)
}

/// The minimal polynomial of `b` in F_q[x]/(c) (Krylov: powers 1, b, b², … reduced until the first dependence).
fn minimal_polynomial(ctx: &mut Ctx, r: &PolyRing<Fq>, b: &Poly<FqE>, c: &Poly<FqE>) -> Res<Poly<FqE>> {
    let f = &r.base;
    let n = c.degree() as usize;
    let coordinates = |p: &Poly<FqE>| -> Vec<FqE> {
        (0..n)
            .map(|i| p.coefficient(i).cloned().unwrap_or_else(|| f.zero()))
            .collect()
    };
    // Reduced rows: (pivot, vector, combination of powers), each vector with a 1 at its pivot.
    let mut rows: Vec<(usize, Vec<FqE>, Vec<FqE>)> = Vec::new();
    let mut power = r.one();
    for k in 0..=n {
        ctx.allocate((2 * n + 2) as u64)?;
        let mut v = coordinates(&power);
        let mut comb = vec![f.zero(); k + 1];
        comb[k] = f.one();
        for (pivot, row, rc) in &rows {
            let factor = v[*pivot].clone();
            if f.is_zero(&factor) {
                continue;
            }
            for (x, y) in v.iter_mut().zip(row) {
                let t = f.mul(ctx, &factor, y)?;
                *x = f.sub(ctx, x, &t)?;
            }
            for (x, y) in comb.iter_mut().zip(rc) {
                let t = f.mul(ctx, &factor, y)?;
                *x = f.sub(ctx, x, &t)?;
            }
        }
        match v.iter().position(|e| !f.is_zero(e)) {
            None => return r.make(ctx, comb),
            Some(pivot) => {
                let inverse = f.inverse(ctx, &v[pivot])?;
                for x in v.iter_mut().chain(comb.iter_mut()) {
                    *x = f.mul(ctx, x, &inverse)?;
                }
                rows.push((pivot, v, comb));
            }
        }
        let t = r.mul(ctx, &power, b)?;
        power = divide(ctx, r, &t, c)?.remainder;
    }
    fail(Code::VerificationFailed, "Krylov dependence within the dimension")
}

/// The roots of a monic polynomial that splits into distinct linear factors over F_q, deterministically.
fn linear_roots(ctx: &mut Ctx, f: &Fq, mu: &Poly<FqE>) -> Res<Vec<FqE>> {
    let r = PolyRing::new(f.clone(), "T")?;
    let mut parts = vec![mu.clone()];
    let mut round: u64 = 0;
    let two = f.characteristic() == 2;
    let exponent = if two {
        BigInt::ZERO
    } else {
        let less = isub(ctx, f.size(), &BigInt::from(1u64))?;
        iexact(ctx, &less, &BigInt::from(2u64))?
    };
    let rounds = if two {
        f.dim() as u64
    } else {
        f.size().to_u64().unwrap_or(u64::MAX)
    };
    while parts.iter().any(|p| p.degree() > 1) {
        demand(round < rounds, Code::VerificationFailed, "complete root splitting")?;
        let mut next = Vec::with_capacity(parts.len() + 2);
        for part in parts {
            if part.degree() <= 1 {
                next.push(part);
                continue;
            }
            let pieces = if two {
                trace_split(ctx, &r, &part, round as usize)?
            } else {
                rabin_split(ctx, &r, &part, round, &exponent)?
            };
            next.extend(pieces.into_iter().filter(|p| p.degree() > 0));
        }
        parts = next;
        round += 1;
    }
    let mut roots = Vec::with_capacity(parts.len());
    for part in parts {
        let c = part.coefficient(0).cloned().unwrap_or_else(|| f.zero());
        roots.push(f.neg(ctx, &c)?);
    }
    Ok(roots)
}

/// Rabin's three-way split of `part` by the shift of index `round`.
fn rabin_split(
    ctx: &mut Ctx,
    r: &PolyRing<Fq>,
    part: &Poly<FqE>,
    round: u64,
    exponent: &BigInt,
) -> Res<Vec<Poly<FqE>>> {
    let f = &r.base;
    let a = f.element(ctx, &BigInt::from(round))?;
    let t = r.x(ctx)?;
    let ca = r.constant(ctx, a)?;
    let shifted = r.add(ctx, &t, &ca)?;
    let zero = gcd(ctx, r, part, &shifted)?;
    let w = pow_mod(ctx, r, &shifted, exponent, part)?;
    let one = r.one();
    let w1 = r.sub(ctx, &w, &one)?;
    let plus = gcd(ctx, r, part, &w1)?;
    let both = r.mul(ctx, &zero, &plus)?;
    let minus = exact_divide(ctx, r, part, &both)?;
    Ok(vec![zero, plus, minus])
}

/// The split of `part` by gcd(part, Tr(c·T)), c the `round`-th coordinate basis element of F_{2^D} over F_2.
fn trace_split(ctx: &mut Ctx, r: &PolyRing<Fq>, part: &Poly<FqE>, round: usize) -> Res<Vec<Poly<FqE>>> {
    let f = &r.base;
    let c = f.element(ctx, &BigInt::from(1u64).shl(round as u64))?;
    let ct = r.monomial(ctx, c, 1)?;
    let mut current = divide(ctx, r, &ct, part)?.remainder;
    let mut trace = current.clone();
    for _ in 1..f.dim() {
        let square = r.mul(ctx, &current, &current)?;
        current = divide(ctx, r, &square, part)?.remainder;
        trace = r.add(ctx, &trace, &current)?;
    }
    let g = gcd(ctx, r, part, &trace)?;
    if g.degree() <= 0 || g.degree() >= part.degree() {
        return Ok(vec![part.clone()]);
    }
    let rest = exact_divide(ctx, r, part, &g)?;
    Ok(vec![g, rest])
}

/// TypeScript's `verifyPositiveFactorization`: a nonzero unit, positive multiplicities, Rabin's evidence for each
/// factor, distinct factors, and unit · ∏ factor^multiplicity equal to the input.
pub fn verify_factor_fq(ctx: &mut Ctx, r: &PolyRing<Fq>, input: &Poly<FqE>, proof: &FqFactorization) -> Res<()> {
    let FqFactorization::Factors { unit, factors } = proof else {
        return demand(input.is_zero(), Code::VerificationFailed, "finite zero factorization");
    };
    demand(
        !input.is_zero() && !r.base.is_zero(unit),
        Code::VerificationFailed,
        "finite factorization unit",
    )?;
    let mut product = r.constant(ctx, unit.clone())?;
    for (i, f) in factors.iter().enumerate() {
        demand(
            f.multiplicity > 0,
            Code::VerificationFailed,
            "finite positive multiplicity",
        )?;
        verify_finite_irreducibility(ctx, r, &f.polynomial, r.base.size(), &f.irreducibility)?;
        demand(
            factors[..i].iter().all(|g| g.polynomial != f.polynomial),
            Code::VerificationFailed,
            "finite distinct factors",
        )?;
        for _ in 0..f.multiplicity {
            product = r.mul(ctx, &product, &f.polynomial)?;
        }
    }
    demand(
        product == *input,
        Code::VerificationFailed,
        "finite complete factor reconstruction",
    )
}

#[cfg(test)]
mod tests;
