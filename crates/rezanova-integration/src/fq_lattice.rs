// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L5 (PORT4 G3): lattices over F_q[x] inside F_q(x)ⁿ (port of `core/positive-lattice.ts`,
//! `core/positive-local-module.ts`, and the fraction helpers of `core/positive-fraction.ts` and
//! `core/positive-hess.ts`).
//!
//! A lattice is given by rows of fractions: their common denominator (an LCM chain with TypeScript's Bezout at
//! each step), the cleared rows' Hermite form ([`crate::poly_module`], TypeScript's elimination step for step), the
//! first n reduced rows over the common denominator as the basis, and the inverse of the transposed basis
//! ([`crate::alg_matrix`], unique), which gives a vector's coordinates. A preimage is the lattice of a matrix's rows
//! followed by the lattice of its inverse's rows. The local module is TypeScript's row Hermite form over the
//! discrete valuation ring F_q[u]_(u): unit scalings, additions with integral coefficients, pivots made powers of u
//! and the entries above them truncated, with the operations and their inverses as evidence.
//!
//! The fraction field is [`FractionField`] over [`Fq`]: coprime numerator and denominator, the denominator monic,
//! which is TypeScript's `PositiveFractionField` form.

use alloc::vec::Vec;

use crate::alg_lattice::{self, Reasons, Rules};
use crate::alg_matrix::Matrix;
use crate::execution::{Code, Ctx, Res, demand, fail};
use crate::field::{Field, IntegralDomain, Ring};
use crate::fq::{Fq, FqE};
use crate::fq_poly::{positive_bezout, verify_positive_bezout};
use crate::poly::{Bezout, Poly, PolyRing, divide};
use crate::rational_function::{Fraction, FractionField};

/// The fraction field F_q(x) (TypeScript's `PositiveFractionField`).
pub type FqFrac = FractionField<Fq>;
/// An element of F_q(x).
pub type FqFraction = Fraction<FqE>;

/// The order at x = 0 of a fraction, `None` for zero (TypeScript's `positiveFractionOrderAtZero`).
pub fn order_at_zero(f: &FqFrac, value: &FqFraction) -> Option<i64> {
    alg_lattice::order_at_zero(f, value)
}

/// a(1/x) in `target` (TypeScript's `reciprocalPositiveFraction`: both polynomials reversed, the lower one shifted).
pub fn reciprocal(ctx: &mut Ctx, target: &FqFrac, a: &FqFraction) -> Res<FqFraction> {
    alg_lattice::reciprocal(ctx, target, a)
}

/// TypeScript's `positive-lattice` choices for the shared lattice algorithm ([`crate::alg_lattice`]): its Bézout
/// (`positiveBezout`), the leading coefficient as the Hermite row unit, and its reasons.
#[derive(Clone, Copy, Debug)]
pub struct Positive;

static POSITIVE: Reasons = Reasons {
    denominator_coverage: (Code::VerificationFailed, "positive denominator coverage"),
    monic_denominator: (Code::VerificationFailed, "positive monic denominator"),
    lcm: (Code::VerificationFailed, "positive LCM reconstruction"),
    common: (Code::VerificationFailed, "positive complete denominator"),
    dimensions: (Code::InvalidInput, "positive lattice dimensions"),
    row: (Code::InvalidInput, "positive lattice row"),
    rank: (Code::InvalidInput, "positive full lattice rank"),
    independence: (Code::VerificationFailed, "positive lattice independence"),
    owner: (Code::DomainMismatch, "positive lattice expected coordinates"),
    input: (Code::DomainMismatch, "positive lattice expected coordinates"),
    complete: (Code::VerificationFailed, "positive lattice complete basis"),
    basis: (Code::VerificationFailed, "positive lattice complete basis"),
    inverse: (Code::VerificationFailed, "positive lattice inverse"),
    coordinates: (Code::InvalidInput, "positive lattice coordinate dimensions"),
    chart: (Code::DomainMismatch, "positive lattice chart"),
};

impl Rules<Fq> for Positive {
    fn reasons(&self) -> &'static Reasons {
        &POSITIVE
    }

    fn bezout(&self, ctx: &mut Ctx, r: &PolyRing<Fq>, a: &Poly<FqE>, b: &Poly<FqE>) -> Res<Bezout<FqE>> {
        positive_bezout(ctx, r, a, b)
    }

    fn verify_bezout(
        &self,
        ctx: &mut Ctx,
        r: &PolyRing<Fq>,
        a: &Poly<FqE>,
        b: &Poly<FqE>,
        proof: &Bezout<FqE>,
    ) -> Res<()> {
        verify_positive_bezout(ctx, r, a, b, proof)
    }

    fn row_unit(&self, _: &mut Ctx, _: &PolyRing<Fq>, _: &[Poly<FqE>]) -> Res<Option<FqE>> {
        Ok(None)
    }
}

/// One step of the denominators' LCM chain.
pub type DenominatorStep = alg_lattice::DenominatorStep<FqE>;

/// The common denominator of a list of monic denominators (TypeScript's `PositiveDenominators`).
pub type Denominators = alg_lattice::Denominators<FqE>;

/// The LCM chain of monic denominators (TypeScript's `positiveDenominators`), checked.
pub fn denominators(ctx: &mut Ctx, f: &FqFrac, input: &[Poly<FqE>]) -> Res<Denominators> {
    alg_lattice::denominators(ctx, &Positive, &f.ring, input)
}

/// TypeScript's `verifyPositiveDenominators`.
pub fn verify_denominators(ctx: &mut Ctx, f: &FqFrac, input: &[Poly<FqE>], proof: &Denominators) -> Res<()> {
    alg_lattice::verify_denominators(ctx, &Positive, &f.ring, input, proof)
}

/// A full-rank lattice of F_q(x)ⁿ (TypeScript's `PositiveLattice`).
pub type FqLattice = alg_lattice::Lattice<FqE>;

/// The lattice spanned by `input`'s rows (TypeScript's `positiveLattice`), checked.
pub fn lattice(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, n: usize) -> Res<FqLattice> {
    alg_lattice::lattice(ctx, &Positive, f, input, n)
}

/// TypeScript's `verifyPositiveLattice`: the denominators, the Hermite form, the basis and the inverse (A·A⁻¹ = I).
pub fn verify_lattice(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, n: usize, proof: &FqLattice) -> Res<()> {
    alg_lattice::verify_lattice(ctx, &Positive, f, input, n, proof)
}

/// A vector's coordinates in the lattice basis (TypeScript's `positiveLatticeCoordinates`).
pub fn coordinates(ctx: &mut Ctx, f: &FqFrac, lattice: &FqLattice, vector: &[FqFraction]) -> Res<Vec<FqFraction>> {
    alg_lattice::coordinates(ctx, &Positive, f, lattice, vector)
}

/// The lattice of a matrix's rows and the lattice of its inverse's rows (TypeScript's `PositivePreimage`).
pub type FqPreimage = alg_lattice::Preimage<FqE>;

/// TypeScript's `positivePreimage`.
pub fn preimage(ctx: &mut Ctx, f: &FqFrac, matrix: &Matrix<FqFraction>, n: usize) -> Res<FqPreimage> {
    alg_lattice::preimage(ctx, &Positive, f, matrix, n)
}

/// TypeScript's `verifyPositivePreimage`.
pub fn verify_preimage(
    ctx: &mut Ctx,
    f: &FqFrac,
    matrix: &Matrix<FqFraction>,
    n: usize,
    proof: &FqPreimage,
) -> Res<()> {
    alg_lattice::verify_preimage(ctx, &Positive, f, matrix, n, proof)
}

/// An elementary row operation over F_q[u]_(u).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LocalOperation {
    /// Exchange two rows.
    Swap {
        /// One row.
        target: usize,
        /// The other.
        source: usize,
    },
    /// Multiply a row by a unit of the local ring.
    Scale {
        /// The row.
        target: usize,
        /// A fraction of order zero.
        factor: FqFraction,
    },
    /// Add an integral multiple of another row.
    Add {
        /// The row changed.
        target: usize,
        /// The row added.
        source: usize,
        /// A fraction of order at least zero.
        factor: FqFraction,
    },
}

/// The canonical local row Hermite form (TypeScript's `PositiveLocalModule`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalModule {
    /// The rows.
    pub input: Matrix<FqFraction>,
    /// The operations, in order.
    pub operations: Vec<LocalOperation>,
    /// The canonical form.
    pub basis: Matrix<FqFraction>,
    /// The operations applied to the identity.
    pub transformation: Matrix<FqFraction>,
    /// The inverse operations applied to the identity, last first.
    pub inverse: Matrix<FqFraction>,
}

fn identity_matrix(f: &FqFrac, n: usize) -> Matrix<FqFraction> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { f.one() } else { f.zero() }).collect())
        .collect()
}

fn square(ctx: &mut Ctx, input: &Matrix<FqFraction>) -> Res<Matrix<FqFraction>> {
    let n = input.len();
    ctx.allocate((n * n + n) as u64)?;
    demand(
        input.iter().all(|row| row.len() == n),
        Code::InvalidInput,
        "full local module rows",
    )?;
    Ok(input.clone())
}

fn apply_local(ctx: &mut Ctx, f: &FqFrac, a: &mut Matrix<FqFraction>, op: &LocalOperation) -> Res<()> {
    let n = a.len();
    let (target, source) = match op {
        LocalOperation::Swap { target, source } | LocalOperation::Add { target, source, .. } => {
            (*target, Some(*source))
        }
        LocalOperation::Scale { target, .. } => (*target, None),
    };
    demand(target < n, Code::VerificationFailed, "local module target")?;
    if let Some(source) = source {
        demand(
            source < n && source != target,
            Code::VerificationFailed,
            "local module source",
        )?;
    }
    match op {
        LocalOperation::Swap { target, source } => a.swap(*target, *source),
        LocalOperation::Scale { target, factor } => {
            demand(
                order_at_zero(f, factor) == Some(0),
                Code::VerificationFailed,
                "local unimodular coefficient",
            )?;
            for x in a[*target].iter_mut() {
                *x = f.mul(ctx, x, factor)?;
            }
        }
        LocalOperation::Add { target, source, factor } => {
            demand(
                order_at_zero(f, factor).is_none_or(|o| o >= 0),
                Code::VerificationFailed,
                "local unimodular coefficient",
            )?;
            for j in 0..n {
                let t = f.mul(ctx, factor, &a[*source][j])?;
                a[*target][j] = f.add(ctx, &a[*target][j], &t)?;
            }
        }
    }
    Ok(())
}

fn inverted(ctx: &mut Ctx, f: &FqFrac, op: &LocalOperation) -> Res<LocalOperation> {
    Ok(match op {
        LocalOperation::Swap { .. } => op.clone(),
        LocalOperation::Scale { target, factor } => LocalOperation::Scale {
            target: *target,
            factor: f.inverse(ctx, factor)?,
        },
        LocalOperation::Add { target, source, factor } => LocalOperation::Add {
            target: *target,
            source: *source,
            factor: f.neg(ctx, factor)?,
        },
    })
}

fn monomial(ctx: &mut Ctx, f: &FqFrac, power: i64) -> Res<FqFraction> {
    let r = &f.ring;
    let p = r.monomial(ctx, r.base.one(), power.max(0) as usize)?;
    f.make(ctx, &p, &r.one())
}

/// The Taylor polynomial of a fraction with a unit denominator, modulo u^power.
fn truncated(ctx: &mut Ctx, f: &FqFrac, value: &FqFraction, power: i64) -> Res<FqFraction> {
    if power == 0 {
        return Ok(f.zero());
    }
    let r = &f.ring;
    let modulus = r.monomial(ctx, r.base.one(), power as usize)?;
    let bezout = positive_bezout(ctx, r, value.denominator(), &modulus)?;
    demand(
        bezout.gcd.degree() == 0,
        Code::VerificationFailed,
        "local Taylor unit denominator",
    )?;
    let t = r.mul(ctx, value.numerator(), &bezout.s)?;
    let rem = divide(ctx, r, &t, &modulus)?.remainder;
    f.make(ctx, &rem, &r.one())
}

/// TypeScript's `normalizePositiveLocalModule`, checked.
pub fn normalize_local(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>) -> Res<LocalModule> {
    let mut a = square(ctx, input)?;
    let n = a.len();
    ctx.allocate((n * n) as u64)?;
    let mut u = identity_matrix(f, n);
    let mut operations = Vec::new();
    let mut perform =
        |ctx: &mut Ctx, a: &mut Matrix<FqFraction>, u: &mut Matrix<FqFraction>, op: LocalOperation| -> Res<()> {
            ctx.allocate(4)?;
            apply_local(ctx, f, a, &op)?;
            apply_local(ctx, f, u, &op)?;
            operations.push(op);
            Ok(())
        };
    for k in 0..n {
        let mut selected: Option<(usize, i64)> = None;
        for (i, row) in a.iter().enumerate().skip(k) {
            if let Some(order) = order_at_zero(f, &row[k])
                && selected.is_none_or(|(_, m)| order < m)
            {
                selected = Some((i, order));
            }
        }
        let Some((selected, minimum)) = selected.filter(|(_, m)| *m >= 0) else {
            return fail(Code::VerificationFailed, "integral independent local ideal");
        };
        if selected != k {
            perform(
                ctx,
                &mut a,
                &mut u,
                LocalOperation::Swap {
                    target: k,
                    source: selected,
                },
            )?;
        }
        let pivot = monomial(ctx, f, minimum)?;
        let factor = f.exact_divide(ctx, &pivot, &a[k][k])?;
        perform(ctx, &mut a, &mut u, LocalOperation::Scale { target: k, factor })?;
        for i in k + 1..n {
            if !f.is_zero(&a[i][k]) {
                let q = f.exact_divide(ctx, &a[i][k], &pivot)?;
                let factor = f.neg(ctx, &q)?;
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    LocalOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
            }
        }
    }
    for k in (0..n).rev() {
        let Some(power) = order_at_zero(f, &a[k][k]) else {
            return fail(Code::VerificationFailed, "canonical local pivot");
        };
        for i in 0..k {
            let remainder = truncated(ctx, f, &a[i][k], power)?;
            let difference = f.sub(ctx, &a[i][k], &remainder)?;
            let q = f.exact_divide(ctx, &difference, &a[k][k])?;
            let factor = f.neg(ctx, &q)?;
            if !f.is_zero(&factor) {
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    LocalOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
            }
        }
    }
    let mut inverse = identity_matrix(f, n);
    for op in operations.iter().rev() {
        let back = inverted(ctx, f, op)?;
        apply_local(ctx, f, &mut inverse, &back)?;
    }
    let proof = LocalModule {
        input: square(ctx, input)?,
        operations,
        basis: a,
        transformation: u,
        inverse,
    };
    verify_local(ctx, f, input, &proof)?;
    Ok(proof)
}

/// TypeScript's `verifyPositiveLocalModule`: the operations replayed both ways, then the canonical shape (pivots
/// powers of u, zeros below, polynomials of lower degree above).
pub fn verify_local(ctx: &mut Ctx, f: &FqFrac, input: &Matrix<FqFraction>, proof: &LocalModule) -> Res<()> {
    let mut a = square(ctx, input)?;
    let n = a.len();
    let mut u = identity_matrix(f, n);
    let mut inverse = identity_matrix(f, n);
    demand(
        proof.input == *input,
        Code::VerificationFailed,
        "local module exact input",
    )?;
    for op in &proof.operations {
        apply_local(ctx, f, &mut a, op)?;
        apply_local(ctx, f, &mut u, op)?;
    }
    for op in proof.operations.iter().rev() {
        let back = inverted(ctx, f, op)?;
        apply_local(ctx, f, &mut inverse, &back)?;
    }
    demand(
        a == proof.basis && u == proof.transformation && inverse == proof.inverse,
        Code::VerificationFailed,
        "complete local module bidirectional replay",
    )?;
    for k in 0..n {
        let power = order_at_zero(f, &a[k][k]);
        let canonical = match power {
            Some(p) if p >= 0 => a[k][k] == monomial(ctx, f, p)?,
            _ => false,
        };
        demand(canonical, Code::VerificationFailed, "canonical local pivot")?;
        let power = power.unwrap_or(0);
        for (i, row) in a.iter().enumerate() {
            let fine = if i > k {
                f.is_zero(&row[k])
            } else {
                i == k || (row[k].denominator().degree() == 0 && row[k].numerator().degree() < power as isize)
            };
            demand(fine, Code::VerificationFailed, "complete local pivot residue")?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
