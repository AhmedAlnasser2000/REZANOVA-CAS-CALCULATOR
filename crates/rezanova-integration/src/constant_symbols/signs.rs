// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! 9A G1: exact signs of elements of the table's field K in its real embeddings, where no numerics are needed.
//!
//! - **A rational** has one sign in every embedding.
//! - **K real quadratic** (one level of degree two over Q, monic relation t² + p·t + q with D = p² − 4q > 0): the
//!   generator is one of (−p ± √D)/2, and the table fixes neither, so an element a + b·t is read in both real
//!   embeddings, a − b·p/2 ± (b/2)·√D. With D = n/d in lowest terms, √D = √(n·d)/d, so each is A ± B·√R with
//!   R = n·d, an integer that is not a square (the relation is irreducible over Q). [`QuadraticField`]'s exact sign
//!   decides each.
//! - **Otherwise** (an imaginary quadratic field, a degree above two, a tower of height two or more) the sign of an
//!   irrational element is not decided here: it needs certified numerics, which arrive in G7.
//!
//! Decision 17 admits log β only when β > 0 in every real embedding, and the certifier's sign tier uses a symbol's
//! sign only when it is the same in every embedding, so neither depends on an embedding the table does not fix.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::algebraic::{Alg, AlgebraicTower};
use crate::execution::{Ctx, Res};
use crate::field::RationalField;
use crate::integer::imul;
use crate::quadratic::{Quad, QuadraticField, RealField};
use crate::rational::Rational;

/// The sign of a rational.
fn rational_sign(q: &Rational) -> i8 {
    q.numerator().signum() as i8
}

/// The signs of the element with tensor coordinates `v` in the real embeddings of `field`: one sign for a rational,
/// one per embedding for a real quadratic field, `None` when undecided here (and for a non-real element).
pub fn real_signs(ctx: &mut Ctx, field: &AlgebraicTower<RationalField>, v: &[Rational]) -> Res<Option<Vec<i8>>> {
    let Some((first, rest)) = v.split_first() else {
        return Ok(None);
    };
    if rest.iter().all(Rational::is_zero) {
        return Ok(Some(vec![rational_sign(first)]));
    }
    if field.height() != 1 || v.len() != 2 {
        return Ok(None);
    }
    let m = &field.level(1)?.modulus;
    let coefficient = |i: usize| match m.coefficients().get(i) {
        Some(Alg::Base(c)) => Some(c.clone()),
        _ => None,
    };
    let (Some(q), Some(p)) = (coefficient(0), coefficient(1)) else {
        return Ok(None);
    };
    let four = Rational::integer(BigInt::from(4));
    let pp = p.mul(ctx, &p)?;
    let fq = four.mul(ctx, &q)?;
    let discriminant = pp.sub(ctx, &fq)?;
    if !discriminant.numerator().is_positive() {
        return Ok(None);
    }
    let r = imul(ctx, discriminant.numerator(), discriminant.denominator())?;
    let real = QuadraticField::new(&r)?;
    let (a, b) = (&v[0], &v[1]);
    let half = Rational::new(ctx, &BigInt::ONE, &BigInt::from(2))?;
    let bp = b.mul(ctx, &p)?.mul(ctx, &half)?;
    let rational_part = a.sub(ctx, &bp)?;
    let scale = Rational::new(ctx, &BigInt::ONE, discriminant.denominator())?;
    let root_part = b.mul(ctx, &half)?.mul(ctx, &scale)?;
    let mut out = Vec::with_capacity(2);
    for root in [root_part.clone(), root_part.neg(ctx)?] {
        let x = Quad {
            a: rational_part.clone(),
            b: root,
        };
        out.push(real.sign(ctx, &x)?);
    }
    Ok(Some(out))
}

/// Whether every sign is `s` (and there is one).
pub fn all(signs: &Option<Vec<i8>>, s: i8) -> bool {
    signs
        .as_ref()
        .is_some_and(|v| !v.is_empty() && v.iter().all(|&x| x == s))
}
