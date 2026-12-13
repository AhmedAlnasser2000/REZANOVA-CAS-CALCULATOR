// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3: truncated power series in the inner variables over K[x_0] (PORT3 G1b): the arithmetic of Lecerf's lifting and
//! recombination, over Q and over word-size prime fields. A series is a polynomial of the ring K[x_0, z_1, …, z_n]
//! (x_0 outermost) of which only the terms of inner total degree below a precision σ are kept: K[[z]][x_0] modulo
//! (z)^σ.

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::multivariate::{Mv, MvRing, Term};
use crate::poly::{Poly, PolyRing, divide, extended_gcd};

/// The inner total degree of a term.
pub fn inner_degree<E>(t: &Term<E>) -> u64 {
    t.powers[1..].iter().sum()
}

/// The terms of `p` of inner degree below `sigma`.
pub fn truncate<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, p: &Mv<F::E>, sigma: u64) -> Res<Mv<F::E>> {
    let terms = p.terms().iter().filter(|t| inner_degree(t) < sigma).cloned().collect();
    ring.make(ctx, terms)
}

/// The terms of `p` of inner degree exactly `k`.
pub fn homogeneous<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, p: &Mv<F::E>, k: u64) -> Res<Mv<F::E>> {
    let terms = p.terms().iter().filter(|t| inner_degree(t) == k).cloned().collect();
    ring.make(ctx, terms)
}

/// `a · b` modulo (z)^σ, never forming the discarded products.
pub fn mul_trunc<F: Field + Clone>(
    ctx: &mut Ctx,
    ring: &MvRing<F>,
    a: &Mv<F::E>,
    b: &Mv<F::E>,
    sigma: u64,
) -> Res<Mv<F::E>> {
    // Like terms are summed in place, with one reused exponent buffer: a product of two dense series has far fewer
    // distinct monomials than term pairs.
    let degrees: Vec<u64> = b.terms().iter().map(inner_degree).collect();
    let mut sums: BTreeMap<Vec<u64>, F::E> = BTreeMap::new();
    let mut key = alloc::vec![0u64; ring.arity];
    for s in a.terms() {
        let ds = inner_degree(s);
        if ds >= sigma {
            continue;
        }
        for (t, &dt) in b.terms().iter().zip(&degrees) {
            if ds + dt >= sigma {
                continue;
            }
            ctx.tick(ring.arity as u64 + 1)?;
            for (k, (m, n)) in key.iter_mut().zip(s.powers.iter().zip(&t.powers)) {
                *k = m + n;
            }
            let product = ring.field.mul(ctx, &s.coefficient, &t.coefficient)?;
            match sums.get_mut(key.as_slice()) {
                Some(v) => *v = ring.field.add(ctx, v, &product)?,
                None => {
                    ctx.allocate(ring.arity as u64 + 2)?;
                    sums.insert(key.clone(), product);
                }
            }
        }
    }
    let terms = sums
        .into_iter()
        .filter(|(_, v)| !ring.field.is_zero(v))
        .map(|(powers, coefficient)| Term { powers, coefficient })
        .collect();
    ring.make(ctx, terms)
}

/// `∂p/∂x_v`.
pub fn derivative<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, p: &Mv<F::E>, v: usize) -> Res<Mv<F::E>> {
    let mut terms = Vec::with_capacity(p.terms().len());
    for t in p.terms().iter().filter(|t| t.powers[v] > 0) {
        let mut powers = t.powers.clone();
        powers[v] -= 1;
        let k = ring.field.of_integer(ctx, &BigInt::from(t.powers[v]))?;
        let coefficient = ring.field.mul(ctx, &t.coefficient, &k)?;
        terms.push(Term { powers, coefficient });
    }
    ring.make(ctx, terms)
}

/// The inverse modulo (z)^σ of a series `c` free of x_0 with a nonzero constant term, one homogeneous degree at a time.
pub fn inverse<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, c: &Mv<F::E>, sigma: u64) -> Res<Mv<F::E>> {
    let constant = c.terms().iter().find(|t| t.powers.iter().all(|&n| n == 0));
    let Some(constant) = constant else {
        return crate::execution::fail(Code::InvalidInput, "series without a constant term");
    };
    let inverse0 = ring.field.inverse(ctx, &constant.coefficient)?;
    let minus = ring.field.neg(ctx, &inverse0)?;
    let mut out = ring.constant(ctx, inverse0)?;
    for k in 1..sigma {
        let product = mul_trunc(ctx, ring, c, &out, k + 1)?;
        let error = homogeneous(ctx, ring, &product, k)?;
        let fix = ring.scale(ctx, &error, &minus)?;
        out = ring.add(ctx, &out, &fix)?;
    }
    Ok(out)
}

/// A univariate polynomial in x_0 as an element of the ring.
pub fn embed<F: Field + Clone>(ctx: &mut Ctx, ring: &MvRing<F>, p: &Poly<F::E>) -> Res<Mv<F::E>> {
    let terms = p
        .coefficients()
        .iter()
        .enumerate()
        .map(|(k, c)| {
            let mut powers = alloc::vec![0; ring.arity];
            powers[0] = k as u64;
            Term {
                powers,
                coefficient: c.clone(),
            }
        })
        .collect();
    ring.make(ctx, terms)
}

/// Multi-factor Hensel lifting modulo (z)^σ (linear: one homogeneous degree of z at a time). `target` is monic in
/// x_0 (its leading coefficient in x_0 is exactly one) and `target(x_0, 0) = Π seeds`, the seeds monic and pairwise
/// coprime over K. Returns the monic factors F_i with F_i(x_0, 0) = seed_i and `target ≡ Π F_i`.
pub fn hensel<F: Field + Clone>(
    ctx: &mut Ctx,
    ring: &MvRing<F>,
    target: &Mv<F::E>,
    seeds: &[Poly<F::E>],
    sigma: u64,
) -> Res<Vec<Mv<F::E>>> {
    let q = PolyRing::new(ring.field.clone(), "y")?;
    let mut inverses = Vec::with_capacity(seeds.len());
    for i in 0..seeds.len() {
        let mut others = q.one();
        for (j, g) in seeds.iter().enumerate() {
            if j != i {
                others = q.mul(ctx, &others, g)?;
            }
        }
        let bezout = extended_gcd(ctx, &q, &others, &seeds[i])?;
        demand(bezout.gcd == q.one(), Code::VerificationFailed, "Hensel seeds coprime")?;
        inverses.push(bezout.s);
    }
    let mut factors = seeds.iter().map(|s| embed(ctx, ring, s)).collect::<Res<Vec<_>>>()?;
    for k in 1..sigma {
        ctx.tick(1)?;
        let mut product = ring.one();
        for f in &factors {
            product = mul_trunc(ctx, ring, &product, f, k + 1)?;
        }
        let part = homogeneous(ctx, ring, target, k)?;
        let made = homogeneous(ctx, ring, &product, k)?;
        let error = ring.sub(ctx, &part, &made)?;
        // Group the error by its inner monomial: e = Σ_α z^α e_α(x_0).
        let mut groups: BTreeMap<Vec<u64>, Vec<F::E>> = BTreeMap::new();
        for t in error.terms() {
            let cs = groups.entry(t.powers[1..].to_vec()).or_default();
            let d = t.powers[0] as usize;
            if cs.len() <= d {
                cs.resize(d + 1, ring.field.zero());
            }
            cs[d] = t.coefficient.clone();
        }
        for (alpha, cs) in groups {
            let e = q.make(ctx, cs)?;
            for (i, factor) in factors.iter_mut().enumerate() {
                let t = q.mul(ctx, &e, &inverses[i])?;
                let correction = divide(ctx, &q, &t, &seeds[i])?.remainder;
                let mut terms = Vec::with_capacity(correction.coefficients().len());
                for (d, c) in correction.coefficients().iter().enumerate() {
                    let mut powers = alloc::vec![d as u64];
                    powers.extend_from_slice(&alpha);
                    terms.push(Term {
                        powers,
                        coefficient: c.clone(),
                    });
                }
                let step = ring.make(ctx, terms)?;
                *factor = ring.add(ctx, factor, &step)?;
            }
        }
    }
    Ok(factors)
}

#[cfg(test)]
mod tests;
