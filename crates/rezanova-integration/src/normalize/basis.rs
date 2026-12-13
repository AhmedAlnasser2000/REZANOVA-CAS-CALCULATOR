// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The exponential basis (port of `core/exponential-normalization-basis.ts`).
//!
//! The arguments a₁…a_k of the integrand's exponentials and the constant 1 are written over one common denominator;
//! the coefficients of their numerators form a matrix over Q, whose reduced row echelon form (unique) splits them into
//! independent directions. The constant column comes first, so the first basis element is a positive rational
//! constant and the others are independent modulo constants. Each argument is an integer combination of the basis
//! (its coordinates); each basis element is its pivot value divided by the least common denominator of its row.

use alloc::vec;
use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::admission::{Qx, QxElement};
use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{RationalField, Ring};
use crate::integer::{iexact, igcd, imul};
use crate::linear::{LinearSystem, Outcome, solve_linear_system};
use crate::poly::{Poly, exact_divide, gcd};
use crate::rational::Rational;

/// The basis of the exponents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Basis {
    /// One scale per basis element: the least common denominator of its reduced row.
    pub scales: Vec<BigInt>,
    /// The basis: a positive constant first, then directions independent modulo constants.
    pub basis: Vec<QxElement>,
    /// Each argument's integer coordinates in the basis.
    pub coordinates: Vec<Vec<BigInt>>,
}

fn lcm(ctx: &mut Ctx, a: &BigInt, b: &BigInt) -> Res<BigInt> {
    let g = igcd(ctx, a, b)?;
    let q = iexact(ctx, a, &g)?;
    imul(ctx, &q, b)
}

/// The basis of `arguments` (each an element of Q(x)), with the constant 1 as its first column.
pub fn construct_basis(ctx: &mut Ctx, k: &Qx, arguments: &[QxElement]) -> Res<Basis> {
    let r = &k.ring;
    let one = k.one();
    let values: Vec<&QxElement> = core::iter::once(&one).chain(arguments).collect();
    ctx.allocate(values.len() as u64 + 1)?;
    let mut denominator = r.one();
    for v in &values {
        let g = gcd(ctx, r, &denominator, v.denominator())?;
        let reduced = exact_divide(ctx, r, &denominator, &g)?;
        denominator = r.mul(ctx, &reduced, v.denominator())?;
    }
    ctx.allocate(values.len() as u64 + 4)?;
    let mut columns: Vec<Poly<Rational>> = Vec::with_capacity(values.len());
    let mut rows = 0;
    for v in &values {
        ctx.tick(1)?;
        let quotient = exact_divide(ctx, r, &denominator, v.denominator())?;
        let p = r.mul(ctx, &quotient, v.numerator())?;
        rows = rows.max(p.coefficients().len());
        columns.push(p);
    }
    ctx.allocate((rows * (values.len() + 2) + 4) as u64)?;
    let mut matrix = Vec::with_capacity(rows);
    for i in 0..rows {
        let mut row = Vec::with_capacity(values.len());
        for p in &columns {
            ctx.tick(1)?;
            row.push(p.coefficient(i).cloned().unwrap_or_else(Rational::zero));
        }
        matrix.push(row);
    }
    let system = LinearSystem {
        columns: values.len(),
        matrix,
        rhs: vec![Rational::zero(); rows],
    };
    let solution = solve_linear_system(ctx, &RationalField, &system)?;
    let consistent = matches!(solution.outcome, Outcome::Consistent { .. });
    let ok = consistent && !solution.pivots.is_empty() && solution.pivots[0] == 0;
    demand(ok, Code::VerificationFailed, "basis homogeneous elimination")?;
    let rank = solution.pivots.len();
    ctx.allocate((rank * (values.len() + 4) + values.len()) as u64)?;
    let (mut scales, mut basis) = (Vec::with_capacity(rank), Vec::with_capacity(rank));
    let mut coordinates: Vec<Vec<BigInt>> = vec![Vec::with_capacity(rank); arguments.len()];
    for (i, &pivot) in solution.pivots.iter().enumerate() {
        ctx.tick(1)?;
        let row = &solution.reduced[i];
        let mut scale = BigInt::from(1u64);
        for c in &row[..values.len()] {
            scale = lcm(ctx, &scale, c.denominator())?;
        }
        let inverse = Rational::new(ctx, &BigInt::from(1u64), &scale)?;
        let factor = k.from_coefficient(ctx, inverse)?;
        basis.push(k.mul(ctx, values[pivot], &factor)?);
        for (j, c) in row[1..values.len()].iter().enumerate() {
            let m = iexact(ctx, &scale, c.denominator())?;
            coordinates[j].push(imul(ctx, c.numerator(), &m)?);
        }
        scales.push(scale);
    }
    Ok(Basis {
        scales,
        basis,
        coordinates,
    })
}
