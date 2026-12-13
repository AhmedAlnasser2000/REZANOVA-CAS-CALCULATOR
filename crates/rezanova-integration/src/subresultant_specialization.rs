// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT4 G2b): subresultants specialized at a point (port of `core/subresultant-specialization.ts`).
//!
//! The subresultant chain of a, b ∈ K[y][x] is evaluated coefficientwise at y = point, keeping each entry's index and
//! its original degree even where the degree drops; these are specialized subresultants, never a claim about the
//! specialized GCD. TypeScript checks the chain before evaluating; Rust recomputes it (it is unique) and compares.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Field;
use crate::poly::{Poly, PolyRing};
use crate::subresultant::{IndexKind, Subresultants, subresultants};

/// One specialized polynomial.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Specialized<E> {
    /// Its value at the point.
    pub polynomial: Poly<E>,
    /// Its degree before.
    pub original_degree: isize,
    /// Its degree after.
    pub degree: isize,
    /// Whether the degree dropped.
    pub degree_lost: bool,
}

/// One specialized indexed subresultant.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecializedIndexed<E> {
    /// j.
    pub index: usize,
    /// Ordinary or highest boundary.
    pub kind: IndexKind,
    /// The specialized subresultant.
    pub value: Specialized<E>,
    /// The principal coefficient at the point.
    pub principal: E,
}

/// The specialized chain (TypeScript's result of `specializeSubresultants`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpecializedSubresultants<E> {
    /// (deg a, deg b).
    pub input_degrees: (isize, isize),
    /// a and b at the point.
    pub inputs: [Specialized<E>; 2],
    /// The resultant at the point.
    pub resultant: E,
    /// The indexed subresultants at the point.
    pub indexed: Vec<SpecializedIndexed<E>>,
}

/// Evaluates the chain of a and b at y = `at` (TypeScript's `specializeSubresultants`).
pub fn specialize_subresultants<F: Field + Clone>(
    ctx: &mut Ctx,
    source: &PolyRing<PolyRing<F>>,
    a: &Poly<Poly<F::E>>,
    b: &Poly<Poly<F::E>>,
    proof: &Subresultants<Poly<F::E>>,
    at: &F::E,
) -> Res<SpecializedSubresultants<F::E>> {
    let recomputed = subresultants(ctx, source, a, b)?;
    demand(
        recomputed == *proof,
        Code::VerificationFailed,
        "subresultant certificate",
    )?;
    let inner = &source.base;
    let target = PolyRing::new(inner.base.clone(), &source.variable)?;
    let specialize = |ctx: &mut Ctx, p: &Poly<Poly<F::E>>| -> Res<Specialized<F::E>> {
        ctx.allocate(p.coefficients().len() as u64 + 4)?;
        let mut cs = Vec::with_capacity(p.coefficients().len());
        for c in p.coefficients() {
            cs.push(inner.evaluate(ctx, c, at)?);
        }
        let polynomial = target.make(ctx, cs)?;
        let (original_degree, degree) = (p.degree(), polynomial.degree());
        Ok(Specialized {
            polynomial,
            original_degree,
            degree,
            degree_lost: degree < original_degree,
        })
    };
    let inputs = [specialize(ctx, a)?, specialize(ctx, b)?];
    let mut indexed = Vec::with_capacity(proof.indexed.len());
    for entry in &proof.indexed {
        indexed.push(SpecializedIndexed {
            index: entry.index,
            kind: entry.kind,
            value: specialize(ctx, &entry.polynomial)?,
            principal: inner.evaluate(ctx, &entry.principal, at)?,
        });
    }
    Ok(SpecializedSubresultants {
        input_degrees: proof.input_degrees,
        inputs,
        resultant: inner.evaluate(ctx, &proof.resultant, at)?,
        indexed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::{RationalField, Ring};
    use crate::rational::Rational;
    use alloc::vec;
    use rezanova_bigint::BigInt;

    #[test]
    fn a_chain_specialized_where_a_degree_drops() {
        let c = &mut Ctx::new(Limits {
            work: 1 << 40,
            allocation: 1 << 40,
        });
        let inner = PolyRing::new(RationalField, "y").unwrap();
        let outer = PolyRing::new(inner.clone(), "x").unwrap();
        let q = |n: i64| Rational::integer(BigInt::from(n));
        let y = inner.make(c, vec![q(0), q(1)]).unwrap();
        // a = y·x² + 1, b = x − y.
        let a = outer.make(c, vec![inner.one(), inner.zero(), y.clone()]).unwrap();
        let minus_y = inner.neg(c, &y).unwrap();
        let b = outer.make(c, vec![minus_y, inner.one()]).unwrap();
        let proof = subresultants(c, &outer, &a, &b).unwrap();
        let s = specialize_subresultants(c, &outer, &a, &b, &proof, &q(0)).unwrap();
        assert!(s.inputs[0].degree_lost);
        // res(a, b) = a(y) = y³ + 1, which is 1 at y = 0.
        assert_eq!(s.resultant, q(1));
        let mut wrong = proof.clone();
        wrong.resultant = inner.one();
        assert!(specialize_subresultants(c, &outer, &a, &b, &wrong, &q(0)).is_err());
    }
}
