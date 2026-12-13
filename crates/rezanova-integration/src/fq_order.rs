// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L7 (PORT4 G7): exact class orders on hyperelliptic Jacobians over finite fields (ports of
//! `core/finite-class-order-search.ts`, `core/positive-cantor-order.ts` and `core/positive-balanced-order.ts`).
//!
//! A reduced Mumford pair, and a normalized balanced divisor (u, v, n), is the unique representative of its class
//! (Cantor 1987; Galbraith–Harrison–Mireles Morales 2008), so its coordinates are an exact key. Shanks's baby-step
//! giant-step search runs on a dictionary of those keys under the Hasse–Weil bound #J ≤ (⌈√q⌉ + 1)^{2g}: baby steps
//! j·P for 0 ≤ j < s (s = ⌈√bound⌉), stopping at the first repeated key; then giant steps k·s·P until one meets a
//! baby step. TypeScript keys by the coordinates' element indices joined as text; Rust keys by the same coordinates,
//! which identify the same classes, so the search takes TypeScript's steps and returns its multiple. That multiple
//! is then reduced by each prime while the quotient still annihilates the class, and the proof keeps the
//! annihilating multiple, its principal function (Miller's functions in factored form), the order's factorization
//! and, for each prime, the nonzero multiple at order/prime. The checker repeats none of the search.

#[cfg(test)]
mod tests;

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::balanced::{self, BalancedDivisor};
use crate::cantor::{self, CantorPair, FunctionFactor};
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::fq::FqE;
use crate::fq_hyper::{FiniteBalancedDomain, FiniteCantorDomain};
use crate::integer::{iadd, imul, iquot, isub};
use crate::poly::Poly;
use crate::reduced_class::{
    JacobianBound, factor_positive_integer, jacobian_bound, verify_integer_factors, verify_jacobian_bound,
};

/// The group operations the search uses (TypeScript's `FiniteClassSearch`).
pub trait ClassSearch {
    /// A class representative.
    type P: Clone;
    /// The zero class.
    fn neutral(&self, ctx: &mut Ctx) -> Res<Self::P>;
    /// Whether a representative is the zero class.
    fn zero(&self, ctx: &mut Ctx, value: &Self::P) -> Res<bool>;
    /// Whether two representatives are equal.
    fn equal(&self, ctx: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<bool>;
    /// The exact key of a representative.
    fn key(&self, ctx: &mut Ctx, value: &Self::P) -> Res<Vec<u64>>;
    /// The sum.
    fn add(&self, ctx: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<Self::P>;
}

/// The multiple of a class's order that TypeScript's hashed search finds (`findFiniteClassOrderMultiple`).
pub fn find_order_multiple<S: ClassSearch>(
    ctx: &mut Ctx,
    group: &S,
    input: &S::P,
    bound: &JacobianBound,
) -> Res<BigInt> {
    let one = BigInt::from(1u64);
    if group.zero(ctx, input)? {
        return Ok(one);
    }
    ctx.allocate(3)?;
    let mut babies: BTreeMap<Vec<u64>, (BigInt, S::P)> = BTreeMap::new();
    let mut previous = group.neutral(ctx)?;
    let mut j = BigInt::ZERO;
    while j < bound.step {
        let name = group.key(ctx, &previous)?;
        if let Some((index, value)) = babies.get(&name) {
            demand(
                group.equal(ctx, value, &previous)?,
                Code::VerificationFailed,
                "exact finite class key collision",
            )?;
            return isub(ctx, &j, index);
        }
        ctx.allocate(4)?;
        babies.insert(name, (j.clone(), previous.clone()));
        previous = group.add(ctx, &previous, input)?;
        j = iadd(ctx, &j, &one)?;
    }
    let stride = previous;
    let mut giant = group.neutral(ctx)?;
    let below = isub(ctx, &bound.step, &one)?;
    let sum = iadd(ctx, &bound.upper, &below)?;
    let count = iquot(ctx, &sum, &bound.step)?;
    let mut k = one.clone();
    while k <= count {
        giant = group.add(ctx, &giant, &stride)?;
        let name = group.key(ctx, &giant)?;
        if let Some((index, value)) = babies.get(&name) {
            demand(
                group.equal(ctx, value, &giant)?,
                Code::VerificationFailed,
                "exact finite class giant correspondence",
            )?;
            let ks = imul(ctx, &k, &bound.step)?;
            let candidate = isub(ctx, &ks, index)?;
            if candidate > BigInt::ZERO && candidate <= bound.upper {
                return Ok(candidate);
            }
        }
        k = iadd(ctx, &k, &one)?;
    }
    fail(Code::VerificationFailed, "complete finite class-order existence")
}

/// The keys of field coordinates: each polynomial's length, then its coefficients' coordinates.
fn push_poly(ctx: &mut Ctx, out: &mut Vec<u64>, p: &Poly<FqE>) -> Res<()> {
    ctx.allocate(p.coefficients().len() as u64 + 1)?;
    out.push(p.coefficients().len() as u64);
    for c in p.coefficients() {
        out.extend_from_slice(c.coords());
    }
    Ok(())
}

/// Reduces a multiple of the order by each prime while the quotient still annihilates (TypeScript's loop), then
/// factors the order.
fn least<Z>(ctx: &mut Ctx, candidate: &BigInt, mut annihilates: Z) -> Res<BigInt>
where
    Z: FnMut(&mut Ctx, &BigInt) -> Res<bool>,
{
    let mut order = candidate.clone();
    for (prime, multiplicity) in factor_positive_integer(ctx, candidate)? {
        let mut n = BigInt::ZERO;
        while n < multiplicity {
            let quotient = iquot(ctx, &order, &prime)?;
            if !annihilates(ctx, &quotient)? {
                break;
            }
            order = quotient;
            n = iadd(ctx, &n, &BigInt::from(1u64))?;
        }
    }
    Ok(order)
}

/// Compares two function lists exactly.
fn same_functions(ctx: &mut Ctx, a: &[FunctionFactor<FqE>], b: &[FunctionFactor<FqE>]) -> Res<bool> {
    ctx.tick(a.len() as u64)?;
    Ok(a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.kind == y.kind && x.exponent == y.exponent && x.polynomial == y.polynomial))
}

// ---- Cantor's ramified model. ----

/// A Cantor class's least order with its witnesses (TypeScript's `PositiveCantorOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CantorOrder {
    /// The class.
    pub input: CantorPair<FqE>,
    /// The Hasse–Weil search range.
    pub bound: JacobianBound,
    /// The least order.
    pub order: BigInt,
    /// order · input, the zero class.
    pub multiple: cantor::Multiple<FqE>,
    /// Its principal function.
    pub functions: Vec<FunctionFactor<FqE>>,
    /// The order's factorization.
    pub factors: Vec<(BigInt, BigInt)>,
    /// For each prime ℓ, (ℓ, (order/ℓ) · input), a nonzero class.
    pub exclusions: Vec<(BigInt, cantor::Multiple<FqE>)>,
}

struct CantorGroup<'a> {
    domain: &'a FiniteCantorDomain,
}

fn cantor_zero(pair: &CantorPair<FqE>) -> bool {
    pair.u.degree() == 0
}

fn cantor_equal(a: &CantorPair<FqE>, b: &CantorPair<FqE>) -> bool {
    a.u == b.u && a.v == b.v
}

impl ClassSearch for CantorGroup<'_> {
    type P = CantorPair<FqE>;

    fn neutral(&self, ctx: &mut Ctx) -> Res<Self::P> {
        ctx.allocate(3)?;
        Ok(self.domain.neutral())
    }

    fn zero(&self, _: &mut Ctx, value: &Self::P) -> Res<bool> {
        Ok(cantor_zero(value))
    }

    fn equal(&self, _: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<bool> {
        Ok(cantor_equal(a, b))
    }

    fn key(&self, ctx: &mut Ctx, value: &Self::P) -> Res<Vec<u64>> {
        let mut out = Vec::new();
        push_poly(ctx, &mut out, &value.u)?;
        push_poly(ctx, &mut out, &value.v)?;
        Ok(out)
    }

    fn add(&self, ctx: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<Self::P> {
        Ok(self.domain.add(ctx, a, b)?.result)
    }
}

/// The least order of a reduced Cantor class (TypeScript's `decidePositiveCantorOrderWithin`), checked.
pub fn cantor_order(ctx: &mut Ctx, domain: &FiniteCantorDomain, input: &CantorPair<FqE>) -> Res<CantorOrder> {
    domain.verify(ctx)?;
    domain.verify_pair(ctx, input)?;
    demand(
        input.u.degree() <= domain.genus() as isize,
        Code::InvalidInput,
        "reduced finite class order input",
    )?;
    let bound = jacobian_bound(ctx, domain.ring().base.size(), domain.genus() as u64)?;
    let candidate = find_order_multiple(ctx, &CantorGroup { domain }, input, &bound)?;
    let order = least(ctx, &candidate, |ctx, quotient| {
        Ok(cantor_zero(&domain.multiply(ctx, input, quotient)?.result))
    })?;
    let multiple = domain.multiply(ctx, input, &order)?;
    let functions = cantor::multiple_functions(ctx, &multiple)?;
    let factors = factor_positive_integer(ctx, &order)?;
    ctx.allocate(8 + 3 * factors.len() as u64)?;
    let mut exclusions = Vec::with_capacity(factors.len());
    for (prime, _) in &factors {
        let quotient = iquot(ctx, &order, prime)?;
        exclusions.push((prime.clone(), domain.multiply(ctx, input, &quotient)?));
    }
    let proof = CantorOrder {
        input: input.clone(),
        bound,
        order,
        multiple,
        functions,
        factors,
        exclusions,
    };
    verify_cantor_order(ctx, domain, input, &proof)?;
    Ok(proof)
}

/// Checks a Cantor class order without the search (TypeScript's `verifyPositiveCantorOrderWithin`).
pub fn verify_cantor_order(
    ctx: &mut Ctx,
    domain: &FiniteCantorDomain,
    input: &CantorPair<FqE>,
    proof: &CantorOrder,
) -> Res<()> {
    domain.verify(ctx)?;
    domain.verify_pair(ctx, input)?;
    domain.verify_pair(ctx, &proof.input)?;
    demand(
        input.u.degree() <= domain.genus() as isize && cantor_equal(input, &proof.input),
        Code::VerificationFailed,
        "complete finite Cantor order request",
    )?;
    let genus = BigInt::from(domain.genus() as u64);
    verify_jacobian_bound(ctx, domain.ring().base.size(), &genus, &proof.bound)?;
    demand(
        proof.order > BigInt::ZERO && proof.order <= proof.bound.upper,
        Code::VerificationFailed,
        "finite Cantor order inside complete bound",
    )?;
    domain.verify_multiple(ctx, input, &proof.order, &proof.multiple)?;
    demand(
        cantor_zero(&proof.multiple.result),
        Code::VerificationFailed,
        "checked finite Cantor annihilator",
    )?;
    let functions = cantor::multiple_functions(ctx, &proof.multiple)?;
    demand(
        same_functions(ctx, &functions, &proof.functions)?,
        Code::VerificationFailed,
        "complete finite principal function witness",
    )?;
    verify_integer_factors(ctx, &proof.order, &proof.factors)?;
    demand(
        proof.exclusions.len() == proof.factors.len(),
        Code::VerificationFailed,
        "finite Cantor least-order prime coverage",
    )?;
    for ((prime, _), (excluded, multiple)) in proof.factors.iter().zip(&proof.exclusions) {
        demand(
            prime == excluded,
            Code::VerificationFailed,
            "finite order exact prime exclusion",
        )?;
        let quotient = iquot(ctx, &proof.order, prime)?;
        domain.verify_multiple(ctx, input, &quotient, multiple)?;
        demand(
            !cantor_zero(&multiple.result),
            Code::VerificationFailed,
            "finite order prime quotient is nonzero",
        )?;
    }
    Ok(())
}

// ---- The balanced split model. ----

/// A balanced class's least order with its witnesses (TypeScript's `PositiveBalancedOrder`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BalancedOrder {
    /// The class.
    pub input: BalancedDivisor<FqE>,
    /// The Hasse–Weil search range.
    pub bound: JacobianBound,
    /// The least order.
    pub order: BigInt,
    /// order · input, the zero class.
    pub multiple: balanced::Multiple<FqE>,
    /// Its principal function.
    pub functions: Vec<FunctionFactor<FqE>>,
    /// The order's factorization.
    pub factors: Vec<(BigInt, BigInt)>,
    /// For each prime ℓ, (ℓ, (order/ℓ) · input), a nonzero class.
    pub exclusions: Vec<(BigInt, balanced::Multiple<FqE>)>,
}

struct BalancedGroup<'a> {
    domain: &'a FiniteBalancedDomain,
}

fn balanced_equal(a: &BalancedDivisor<FqE>, b: &BalancedDivisor<FqE>) -> bool {
    a.n == b.n && a.pair == b.pair
}

fn balanced_zero(ctx: &mut Ctx, domain: &FiniteBalancedDomain, p: &BalancedDivisor<FqE>) -> Res<bool> {
    ctx.allocate(14)?;
    let neutral = domain.neutral(ctx)?;
    ctx.allocate(14)?;
    Ok(balanced_equal(p, &neutral))
}

impl ClassSearch for BalancedGroup<'_> {
    type P = BalancedDivisor<FqE>;

    fn neutral(&self, ctx: &mut Ctx) -> Res<Self::P> {
        ctx.allocate(14)?;
        self.domain.neutral(ctx)
    }

    fn zero(&self, ctx: &mut Ctx, value: &Self::P) -> Res<bool> {
        balanced_zero(ctx, self.domain, value)
    }

    fn equal(&self, ctx: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<bool> {
        ctx.allocate(14)?;
        Ok(balanced_equal(a, b))
    }

    fn key(&self, ctx: &mut Ctx, value: &Self::P) -> Res<Vec<u64>> {
        let mut out = Vec::new();
        push_poly(ctx, &mut out, &value.pair.u)?;
        push_poly(ctx, &mut out, &value.pair.v)?;
        // The weight, sign first: n is TypeScript's decimal text after the coordinates.
        let magnitude = value.n.abs();
        let Some(w) = magnitude.to_u64() else {
            return fail(Code::Unsupported, "balanced weight beyond a word");
        };
        out.push(u64::from(value.n.is_negative()));
        out.push(w);
        Ok(out)
    }

    fn add(&self, ctx: &mut Ctx, a: &Self::P, b: &Self::P) -> Res<Self::P> {
        Ok(self.domain.add(ctx, a, b)?.result)
    }
}

/// The least order of a balanced class (TypeScript's `decidePositiveBalancedOrderWithin`), checked.
pub fn balanced_order(
    ctx: &mut Ctx,
    domain: &FiniteBalancedDomain,
    input: &BalancedDivisor<FqE>,
) -> Res<BalancedOrder> {
    domain.verify(ctx)?;
    domain.verify_divisor(ctx, input)?;
    let bound = jacobian_bound(ctx, domain.ring().base.size(), domain.genus() as u64)?;
    ctx.allocate(5)?;
    let candidate = find_order_multiple(ctx, &BalancedGroup { domain }, input, &bound)?;
    let order = least(ctx, &candidate, |ctx, quotient| {
        let multiple = domain.multiply(ctx, input, quotient)?;
        balanced_zero(ctx, domain, &multiple.result)
    })?;
    let multiple = domain.multiply(ctx, input, &order)?;
    let functions = balanced::multiple_functions(ctx, &multiple)?;
    let factors = factor_positive_integer(ctx, &order)?;
    ctx.allocate(8 + 3 * factors.len() as u64)?;
    let mut exclusions = Vec::with_capacity(factors.len());
    for (prime, _) in &factors {
        let quotient = iquot(ctx, &order, prime)?;
        exclusions.push((prime.clone(), domain.multiply(ctx, input, &quotient)?));
    }
    let proof = BalancedOrder {
        input: input.clone(),
        bound,
        order,
        multiple,
        functions,
        factors,
        exclusions,
    };
    verify_balanced_order(ctx, domain, input, &proof)?;
    Ok(proof)
}

/// Checks a balanced class order without the search (TypeScript's `verifyPositiveBalancedOrderWithin`).
pub fn verify_balanced_order(
    ctx: &mut Ctx,
    domain: &FiniteBalancedDomain,
    input: &BalancedDivisor<FqE>,
    proof: &BalancedOrder,
) -> Res<()> {
    domain.verify(ctx)?;
    domain.verify_divisor(ctx, input)?;
    domain.verify_divisor(ctx, &proof.input)?;
    ctx.allocate(14)?;
    demand(
        balanced_equal(input, &proof.input),
        Code::VerificationFailed,
        "complete finite balanced order request",
    )?;
    let genus = BigInt::from(domain.genus() as u64);
    verify_jacobian_bound(ctx, domain.ring().base.size(), &genus, &proof.bound)?;
    demand(
        proof.order > BigInt::ZERO && proof.order <= proof.bound.upper,
        Code::VerificationFailed,
        "finite balanced order inside complete bound",
    )?;
    domain.verify_multiple(ctx, input, &proof.order, &proof.multiple)?;
    demand(
        balanced_zero(ctx, domain, &proof.multiple.result)?,
        Code::VerificationFailed,
        "finite balanced exact annihilator",
    )?;
    let functions = balanced::multiple_functions(ctx, &proof.multiple)?;
    demand(
        same_functions(ctx, &functions, &proof.functions)?,
        Code::VerificationFailed,
        "complete balanced principal function witness",
    )?;
    verify_integer_factors(ctx, &proof.order, &proof.factors)?;
    demand(
        proof.exclusions.len() == proof.factors.len(),
        Code::VerificationFailed,
        "finite balanced minimal-order prime coverage",
    )?;
    for ((prime, _), (excluded, multiple)) in proof.factors.iter().zip(&proof.exclusions) {
        demand(
            prime == excluded,
            Code::VerificationFailed,
            "finite balanced exact prime exclusion",
        )?;
        let quotient = iquot(ctx, &proof.order, prime)?;
        domain.verify_multiple(ctx, input, &quotient, multiple)?;
        demand(
            !balanced_zero(ctx, domain, &multiple.result)?,
            Code::VerificationFailed,
            "finite balanced prime quotient is nonzero",
        )?;
    }
    Ok(())
}
