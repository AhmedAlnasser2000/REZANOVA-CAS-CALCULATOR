// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L3 (PORT4 G2b): the row Hermite form of polynomial matrices over a field (port of
//! `core/arithmetic-polynomial-module.ts`; owner decision, 2026-12-09: TypeScript's elimination, step for step).
//!
//! The reduced form is unique, but the transformation is not when rows are dependent, and its rows below the rank
//! are the kernel basis later gates read; so the elimination follows TypeScript exactly: in each column, the row with
//! the lowest-degree nonzero entry is brought up, normalized (by the caller's row unit when it gives one, else by the
//! entry's leading coefficient), and the rows below are reduced against it by Euclid's steps with swaps; the pivot is
//! made monic and the rows above reduced modulo it. The evidence is the list of elementary operations (swaps,
//! additions of a polynomial multiple of another row, scalings by a nonzero constant), replayed by the checker on the
//! matrix and on the identity: the transformation is unimodular by construction, so its zero rows span the kernel.

use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::{Field, Ring};
use crate::poly::{Poly, PolyRing, divide};

/// A polynomial matrix as its rows.
pub type PolyMatrix<E> = Vec<Vec<Poly<E>>>;

/// One elementary row operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModuleOperation<E> {
    /// Exchange rows.
    Swap {
        /// One row.
        target: usize,
        /// The other.
        source: usize,
    },
    /// target += factor · source.
    Add {
        /// The row changed.
        target: usize,
        /// The row added.
        source: usize,
        /// The polynomial multiple.
        factor: Poly<E>,
    },
    /// target ·= factor, a nonzero constant.
    Scale {
        /// The row.
        target: usize,
        /// The constant.
        factor: E,
    },
}

/// The Hermite form with its evidence (TypeScript's `ArithmeticModuleEvidence`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleHermite<E> {
    /// The input.
    pub input: PolyMatrix<E>,
    /// The number of columns.
    pub columns: usize,
    /// The operations, in order.
    pub operations: Vec<ModuleOperation<E>>,
    /// The reduced (Hermite) form.
    pub reduced: PolyMatrix<E>,
    /// The transformation U with U·input = reduced.
    pub transformation: PolyMatrix<E>,
    /// The pivot columns.
    pub pivots: Vec<usize>,
}

/// A row unit chosen by the caller (TypeScript's optional `rowUnit`); `None` falls back to the leading coefficient.
pub type RowUnit<'a, E> = &'a mut dyn FnMut(&mut Ctx, &[Poly<E>]) -> Res<Option<E>>;

fn copy<F: Field>(ctx: &mut Ctx, input: &PolyMatrix<F::E>, columns: usize) -> Res<PolyMatrix<F::E>> {
    let rows = input.len();
    ctx.allocate((rows * (rows + columns) + rows * 2 + columns) as u64)?;
    demand(
        input.iter().all(|row| row.len() == columns),
        Code::InvalidInput,
        "polynomial module row",
    )?;
    Ok(input.clone())
}

fn identity<F: Field>(r: &PolyRing<F>, n: usize) -> PolyMatrix<F::E> {
    (0..n)
        .map(|i| (0..n).map(|j| if i == j { r.one() } else { r.zero() }).collect())
        .collect()
}

fn apply<F: Field>(ctx: &mut Ctx, r: &PolyRing<F>, a: &mut PolyMatrix<F::E>, op: &ModuleOperation<F::E>) -> Res<()> {
    let n = a.len();
    match op {
        ModuleOperation::Swap { target, source } => {
            demand(
                *target < n && *source < n && target != source,
                Code::VerificationFailed,
                "module row source",
            )?;
            a.swap(*target, *source);
        }
        ModuleOperation::Scale { target, factor } => {
            demand(*target < n, Code::VerificationFailed, "module row target")?;
            demand(
                !r.base.is_zero(factor),
                Code::VerificationFailed,
                "module nonunit scaling",
            )?;
            for j in 0..a[*target].len() {
                ctx.tick(1)?;
                a[*target][j] = r.scale(ctx, &a[*target][j], factor)?;
            }
        }
        ModuleOperation::Add { target, source, factor } => {
            demand(
                *target < n && *source < n && target != source,
                Code::VerificationFailed,
                "module row source",
            )?;
            for j in 0..a[*target].len() {
                ctx.tick(1)?;
                let t = r.mul(ctx, factor, &a[*source][j])?;
                a[*target][j] = r.add(ctx, &a[*target][j], &t)?;
            }
        }
    }
    Ok(())
}

/// The row Hermite form over F[x], TypeScript's elimination (`arithmeticModuleHermite`), checked.
pub fn module_hermite<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    input: &PolyMatrix<F::E>,
    columns: usize,
    mut row_unit: Option<RowUnit<'_, F::E>>,
) -> Res<ModuleHermite<F::E>> {
    let mut a = copy::<F>(ctx, input, columns)?;
    let mut u = identity(r, a.len());
    let (mut operations, mut pivots) = (Vec::new(), Vec::new());
    let mut perform =
        |ctx: &mut Ctx, a: &mut PolyMatrix<F::E>, u: &mut PolyMatrix<F::E>, op: ModuleOperation<F::E>| -> Res<()> {
            ctx.allocate(4)?;
            apply(ctx, r, a, &op)?;
            apply(ctx, r, u, &op)?;
            operations.push(op);
            Ok(())
        };
    let one = r.base.one();
    for j in 0..columns {
        if pivots.len() >= a.len() {
            break;
        }
        let k = pivots.len();
        let mut selected: Option<usize> = None;
        for row in k..a.len() {
            if !a[row][j].is_zero() && selected.is_none_or(|s| a[row][j].degree() < a[s][j].degree()) {
                selected = Some(row);
            }
        }
        let Some(selected) = selected else {
            continue;
        };
        if selected != k {
            perform(
                ctx,
                &mut a,
                &mut u,
                ModuleOperation::Swap {
                    target: k,
                    source: selected,
                },
            )?;
        }
        let mut normalize = |ctx: &mut Ctx, a: &PolyMatrix<F::E>, row: usize| -> Res<ModuleOperationOrNone<F::E>> {
            let chosen = match row_unit.as_mut() {
                Some(f) => f(ctx, &a[row])?,
                None => None,
            };
            let factor = match chosen {
                Some(f) => f,
                None => r.base.inverse(ctx, &r.leading(&a[row][j])?)?,
            };
            Ok((factor != one).then_some(ModuleOperation::Scale { target: row, factor }))
        };
        if let Some(op) = normalize(ctx, &a, k)? {
            perform(ctx, &mut a, &mut u, op)?;
        }
        for i in k + 1..a.len() {
            while !a[i][j].is_zero() {
                ctx.tick(1)?;
                if let Some(op) = normalize(ctx, &a, i)? {
                    perform(ctx, &mut a, &mut u, op)?;
                }
                let old = a[k][j].degree();
                let division = divide(ctx, r, &a[i][j], &a[k][j])?;
                let factor = r.neg(ctx, &division.quotient)?;
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    ModuleOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
                if !a[i][j].is_zero() {
                    demand(
                        a[i][j].degree() < old,
                        Code::VerificationFailed,
                        "module Euclidean progress",
                    )?;
                    perform(ctx, &mut a, &mut u, ModuleOperation::Swap { target: k, source: i })?;
                    if let Some(op) = normalize(ctx, &a, k)? {
                        perform(ctx, &mut a, &mut u, op)?;
                    }
                }
            }
        }
        let factor = r.base.inverse(ctx, &r.leading(&a[k][j])?)?;
        perform(ctx, &mut a, &mut u, ModuleOperation::Scale { target: k, factor })?;
        for i in 0..k {
            let q = divide(ctx, r, &a[i][j], &a[k][j])?.quotient;
            if !q.is_zero() {
                let factor = r.neg(ctx, &q)?;
                perform(
                    ctx,
                    &mut a,
                    &mut u,
                    ModuleOperation::Add {
                        target: i,
                        source: k,
                        factor,
                    },
                )?;
            }
        }
        ctx.allocate(1)?;
        pivots.push(j);
    }
    let out = ModuleHermite {
        input: copy::<F>(ctx, input, columns)?,
        columns,
        operations,
        reduced: a,
        transformation: u,
        pivots,
    };
    verify_module_hermite(ctx, r, input, columns, &out)?;
    Ok(out)
}

type ModuleOperationOrNone<E> = Option<ModuleOperation<E>>;

/// Checks a Hermite form by replaying its operations on the input and on the identity (TypeScript's
/// `verifyArithmeticModuleHermite`).
pub fn verify_module_hermite<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    input: &PolyMatrix<F::E>,
    columns: usize,
    proof: &ModuleHermite<F::E>,
) -> Res<()> {
    let mut a = copy::<F>(ctx, input, columns)?;
    let mut u = identity(r, a.len());
    demand(
        proof.columns == columns
            && proof.input.len() == input.len()
            && proof.reduced.len() == a.len()
            && proof.transformation.len() == a.len()
            && proof.pivots.len() <= a.len().min(columns),
        Code::VerificationFailed,
        "module evidence dimensions",
    )?;
    for op in &proof.operations {
        ctx.tick(1)?;
        apply(ctx, r, &mut a, op)?;
        apply(ctx, r, &mut u, op)?;
    }
    for i in 0..a.len() {
        demand(
            proof.input[i] == input[i] && proof.reduced[i] == a[i],
            Code::VerificationFailed,
            "module row replay",
        )?;
        demand(
            proof.transformation[i] == u[i],
            Code::VerificationFailed,
            "module unimodular replay",
        )?;
        let pivot = (0..columns).find(|&j| !a[i][j].is_zero()).unwrap_or(columns);
        if i >= proof.pivots.len() {
            demand(
                pivot == columns,
                Code::VerificationFailed,
                "module missing pivot coverage",
            )?;
        } else {
            demand(
                pivot == proof.pivots[i]
                    && (i == 0 || pivot > proof.pivots[i - 1])
                    && r.leading(&a[i][pivot])? == r.base.one(),
                Code::VerificationFailed,
                "module Hermite pivot",
            )?;
            for row in a.iter().take(i) {
                demand(
                    row[pivot].degree() < a[i][pivot].degree(),
                    Code::VerificationFailed,
                    "module pivot residue",
                )?;
            }
        }
    }
    Ok(())
}

/// The coefficients of `value` in the Hermite basis, or `None` when it is not in the module (TypeScript's
/// `arithmeticModuleCoordinates`).
pub fn module_coordinates<F: Field>(
    ctx: &mut Ctx,
    r: &PolyRing<F>,
    proof: &ModuleHermite<F::E>,
    value: &[Poly<F::E>],
) -> Res<Option<Vec<Poly<F::E>>>> {
    verify_module_hermite(ctx, r, &proof.input, proof.columns, proof)?;
    demand(
        value.len() == proof.columns,
        Code::InvalidInput,
        "module membership dimensions",
    )?;
    let mut remainder = value.to_vec();
    let mut coefficients = Vec::with_capacity(proof.pivots.len());
    for (i, &pivot) in proof.pivots.iter().enumerate() {
        let d = divide(ctx, r, &remainder[pivot], &proof.reduced[i][pivot])?;
        if !d.remainder.is_zero() {
            return Ok(None);
        }
        for j in 0..value.len() {
            let t = r.mul(ctx, &d.quotient, &proof.reduced[i][j])?;
            remainder[j] = r.sub(ctx, &remainder[j], &t)?;
        }
        coefficients.push(d.quotient);
    }
    Ok(remainder.iter().all(Poly::is_zero).then_some(coefficients))
}

#[cfg(test)]
mod tests;
