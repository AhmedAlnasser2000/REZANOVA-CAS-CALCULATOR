// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L2: exact linear systems over a field by Gauss–Jordan elimination (port of `core/arithmetic-linear.ts`).
//!
//! The reduced row echelon form, the particular solution (free coordinates zero) and the nullspace basis (one
//! vector per free coordinate) are unique, and the row operations follow the TypeScript elimination step for step.

use alloc::vec;
use alloc::vec::Vec;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::Field;

/// `matrix · x = rhs`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearSystem<E> {
    /// The number of columns (unknowns); needed when there are no rows.
    pub columns: usize,
    /// The rows, each of length `columns`.
    pub matrix: Vec<Vec<E>>,
    /// The right-hand side, one entry per row.
    pub rhs: Vec<E>,
}

/// One elementary row operation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowOperation<E> {
    /// Exchange two rows.
    Swap {
        /// The first row.
        target: usize,
        /// The second row.
        source: usize,
    },
    /// Multiply a row by a nonzero scalar.
    Scale {
        /// The row.
        target: usize,
        /// The scalar.
        factor: E,
    },
    /// Add a multiple of one row to another.
    Add {
        /// The row changed.
        target: usize,
        /// The row added.
        source: usize,
        /// The multiple.
        factor: E,
    },
}

/// Whether the system is solvable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome<E> {
    /// Solvable: every solution is `particular + Σ λ_k nullspace[k]`.
    Consistent {
        /// The solution with every free coordinate zero.
        particular: Vec<E>,
        /// One basis vector per free coordinate.
        nullspace: Vec<Vec<E>>,
    },
    /// Unsolvable: `witness · matrix = 0` and `witness · rhs ≠ 0`.
    Inconsistent {
        /// The row combination that proves it.
        witness: Vec<E>,
    },
}

/// A solved system with its elimination record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearSolution<E> {
    /// The row operations, in order.
    pub operations: Vec<RowOperation<E>>,
    /// The reduced augmented matrix.
    pub reduced: Vec<Vec<E>>,
    /// The pivot columns; their number is the rank.
    pub pivots: Vec<usize>,
    /// The answer.
    pub outcome: Outcome<E>,
}

fn augmented<F: Field>(ctx: &mut Ctx, system: &LinearSystem<F::E>) -> Res<Vec<Vec<F::E>>> {
    let (rows, columns) = (system.matrix.len(), system.columns);
    demand(system.rhs.len() == rows, Code::InvalidInput, "matrix row count")?;
    ctx.allocate((rows * (columns + 1) + rows + columns) as u64)?;
    let mut out = Vec::with_capacity(rows);
    for (row, b) in system.matrix.iter().zip(&system.rhs) {
        ctx.tick(1)?;
        demand(row.len() == columns, Code::InvalidInput, "matrix column count")?;
        let mut r = row.clone();
        r.push(b.clone());
        out.push(r);
    }
    Ok(out)
}

fn apply<F: Field>(ctx: &mut Ctx, field: &F, rows: &mut [Vec<F::E>], op: &RowOperation<F::E>) -> Res<()> {
    ctx.tick(1)?;
    let n = rows.len();
    match op {
        RowOperation::Swap { target, source } => {
            let ok = *target < n && *source < n && target != source;
            demand(ok, Code::VerificationFailed, "row swap")?;
            rows.swap(*target, *source);
        }
        RowOperation::Scale { target, factor } => {
            demand(*target < n, Code::VerificationFailed, "row target")?;
            demand(
                !field.is_zero(factor),
                Code::VerificationFailed,
                "noninvertible row scaling",
            )?;
            for j in 0..rows[*target].len() {
                ctx.tick(1)?;
                rows[*target][j] = field.mul(ctx, &rows[*target][j], factor)?;
            }
        }
        RowOperation::Add { target, source, factor } => {
            let ok = *target < n && *source < n && target != source;
            demand(ok, Code::VerificationFailed, "row addition")?;
            for j in 0..rows[*target].len() {
                ctx.tick(1)?;
                let t = field.mul(ctx, &rows[*source][j], factor)?;
                rows[*target][j] = field.add(ctx, &rows[*target][j], &t)?;
            }
        }
    }
    Ok(())
}

fn dot<F: Field>(ctx: &mut Ctx, field: &F, a: &[F::E], b: &[F::E]) -> Res<F::E> {
    demand(a.len() == b.len(), Code::VerificationFailed, "dot dimensions")?;
    let mut sum = field.zero();
    for (x, y) in a.iter().zip(b) {
        let t = field.mul(ctx, x, y)?;
        sum = field.add(ctx, &sum, &t)?;
    }
    Ok(sum)
}

/// Solves the system by Gauss–Jordan elimination, then checks the answer with [`verify_linear_solution`].
pub fn solve_linear_system<F: Field>(
    ctx: &mut Ctx,
    field: &F,
    system: &LinearSystem<F::E>,
) -> Res<LinearSolution<F::E>> {
    ctx.producer("solve_linear_system")?;
    let mut a = augmented::<F>(ctx, system)?;
    let (rows, columns) = (a.len(), system.columns);
    let (mut operations, mut pivots) = (Vec::new(), Vec::new());
    let mut perform = |ctx: &mut Ctx, a: &mut [Vec<F::E>], op: RowOperation<F::E>| -> Res<()> {
        ctx.allocate(4)?;
        apply(ctx, field, a, &op)?;
        operations.push(op);
        Ok(())
    };
    for j in 0..columns {
        if pivots.len() >= rows {
            break;
        }
        ctx.tick(1)?;
        let rank = pivots.len();
        let Some(row) = (rank..rows).find(|&i| !field.is_zero(&a[i][j])) else {
            continue;
        };
        if row != rank {
            perform(
                ctx,
                &mut a,
                RowOperation::Swap {
                    target: rank,
                    source: row,
                },
            )?;
        }
        let factor = field.inverse(ctx, &a[rank][j])?;
        perform(ctx, &mut a, RowOperation::Scale { target: rank, factor })?;
        for i in 0..rows {
            if i != rank && !field.is_zero(&a[i][j]) {
                let factor = field.neg(ctx, &a[i][j])?;
                perform(
                    ctx,
                    &mut a,
                    RowOperation::Add {
                        target: i,
                        source: rank,
                        factor,
                    },
                )?;
            }
        }
        ctx.allocate(1)?;
        pivots.push(j);
    }
    let bad = (pivots.len()..rows).find(|&i| !field.is_zero(&a[i][columns]));
    ctx.allocate((rows + 5) as u64)?;
    let outcome = match bad {
        Some(bad) => {
            ctx.allocate(rows as u64)?;
            let mut witness = vec![field.zero(); rows];
            witness[bad] = field.one();
            // e_bad^T E_last … E_first: replay the elementary transforms backwards.
            for op in operations.iter().rev() {
                ctx.tick(1)?;
                match op {
                    RowOperation::Swap { target, source } => witness.swap(*target, *source),
                    RowOperation::Scale { target, factor } => {
                        witness[*target] = field.mul(ctx, &witness[*target], factor)?
                    }
                    RowOperation::Add { target, source, factor } => {
                        let t = field.mul(ctx, &witness[*target], factor)?;
                        witness[*source] = field.add(ctx, &witness[*source], &t)?;
                    }
                }
            }
            Outcome::Inconsistent { witness }
        }
        None => {
            ctx.allocate((columns + (columns - pivots.len()) * (columns + 1)) as u64)?;
            let mut particular = vec![field.zero(); columns];
            for (i, &p) in pivots.iter().enumerate() {
                particular[p] = a[i][columns].clone();
            }
            let mut nullspace = Vec::new();
            for j in (0..columns).filter(|j| !pivots.contains(j)) {
                ctx.tick(1)?;
                let mut vector = vec![field.zero(); columns];
                vector[j] = field.one();
                for (i, &p) in pivots.iter().enumerate() {
                    vector[p] = field.neg(ctx, &a[i][j])?;
                }
                nullspace.push(vector);
            }
            Outcome::Consistent { particular, nullspace }
        }
    };
    let result = LinearSolution {
        operations,
        reduced: a,
        pivots,
        outcome,
    };
    verify_linear_solution(ctx, field, system, &result)?;
    Ok(result)
}

/// Checks a solution independently: replays the operations, checks the echelon form, and checks the answer
/// against the original system (residuals, nullspace independence and size, or the inconsistency witness).
pub fn verify_linear_solution<F: Field>(
    ctx: &mut Ctx,
    field: &F,
    system: &LinearSystem<F::E>,
    result: &LinearSolution<F::E>,
) -> Res<()> {
    let mut replay = augmented::<F>(ctx, system)?;
    let (rows, columns) = (replay.len(), system.columns);
    for op in &result.operations {
        apply(ctx, field, &mut replay, op)?;
    }
    demand(replay == result.reduced, Code::VerificationFailed, "row replay")?;
    let mut pivots = Vec::new();
    for (i, row) in replay.iter().enumerate() {
        let Some(pivot) = (0..columns).find(|&j| !field.is_zero(&row[j])) else {
            continue;
        };
        let echelon = i == pivots.len() && pivots.last().is_none_or(|&p| pivot > p) && row[pivot] == field.one();
        demand(echelon, Code::VerificationFailed, "echelon pivot")?;
        let cleared = replay
            .iter()
            .enumerate()
            .all(|(k, other)| k == i || field.is_zero(&other[pivot]));
        demand(cleared, Code::VerificationFailed, "pivot column")?;
        pivots.push(pivot);
    }
    demand(pivots == result.pivots, Code::VerificationFailed, "pivot list")?;
    let contradiction = replay
        .iter()
        .skip(pivots.len())
        .any(|row| !field.is_zero(&row[columns]));
    match &result.outcome {
        Outcome::Inconsistent { witness } => {
            demand(
                contradiction && witness.len() == rows,
                Code::VerificationFailed,
                "inconsistency shape",
            )?;
            for j in 0..columns {
                let column: Vec<F::E> = system.matrix.iter().map(|row| row[j].clone()).collect();
                demand(
                    field.is_zero(&dot(ctx, field, witness, &column)?),
                    Code::VerificationFailed,
                    "witness annihilates A",
                )?;
            }
            let b = dot(ctx, field, witness, &system.rhs)?;
            demand(!field.is_zero(&b), Code::VerificationFailed, "witness contradicts b")
        }
        Outcome::Consistent { particular, nullspace } => {
            demand(!contradiction, Code::VerificationFailed, "consistency")?;
            let shape = particular.len() == columns && nullspace.len() == columns - pivots.len();
            demand(
                shape,
                Code::VerificationFailed,
                "solution dimensions or incomplete nullspace",
            )?;
            let free: Vec<usize> = (0..columns).filter(|j| !pivots.contains(j)).collect();
            for (k, vector) in nullspace.iter().enumerate() {
                demand(
                    vector.len() == columns,
                    Code::VerificationFailed,
                    "nullspace dimensions",
                )?;
                for (j, &f) in free.iter().enumerate() {
                    let expected = if j == k { field.one() } else { field.zero() };
                    demand(
                        vector[f] == expected,
                        Code::VerificationFailed,
                        "nullspace independence",
                    )?;
                }
                for row in &system.matrix {
                    demand(
                        field.is_zero(&dot(ctx, field, row, vector)?),
                        Code::VerificationFailed,
                        "nullspace residual",
                    )?;
                }
            }
            for (row, b) in system.matrix.iter().zip(&system.rhs) {
                demand(
                    dot(ctx, field, row, particular)? == *b,
                    Code::VerificationFailed,
                    "particular residual",
                )?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::execution::Limits;
    use crate::field::RationalField;
    use crate::rational::Rational;
    use rezanova_bigint::BigInt;

    fn q(n: i64) -> Rational {
        Rational::integer(BigInt::from(n))
    }

    fn system(columns: usize, rows: &[&[i64]], rhs: &[i64]) -> LinearSystem<Rational> {
        let matrix = rows.iter().map(|r| r.iter().map(|&n| q(n)).collect()).collect();
        LinearSystem {
            columns,
            matrix,
            rhs: rhs.iter().map(|&n| q(n)).collect(),
        }
    }

    #[test]
    fn consistent_inconsistent_and_empty() {
        let mut c = Ctx::new(Limits {
            work: 1 << 30,
            allocation: 1 << 30,
        });
        let c = &mut c;
        // x + 2y + z = 3, 2x + 4y + 3z = 7: x = 2 − 2y, z = 1.
        let s = system(3, &[&[1, 2, 1], &[2, 4, 3]], &[3, 7]);
        let solved = solve_linear_system(c, &RationalField, &s).unwrap();
        assert_eq!(solved.pivots, [0, 2]);
        let Outcome::Consistent { particular, nullspace } = &solved.outcome else {
            panic!("expected a solution")
        };
        assert_eq!(particular, &[q(2), q(0), q(1)]);
        assert_eq!(nullspace, &[[q(-2), q(1), q(0)]]);
        // x + y = 1, 2x + 2y = 3.
        let bad = system(2, &[&[1, 1], &[2, 2]], &[1, 3]);
        let solved = solve_linear_system(c, &RationalField, &bad).unwrap();
        assert!(matches!(solved.outcome, Outcome::Inconsistent { .. }));
        // Tampering with the witness is caught.
        let mut forged = solved.clone();
        forged.outcome = Outcome::Inconsistent {
            witness: [q(1), q(0)].into(),
        };
        let err = verify_linear_solution(c, &RationalField, &bad, &forged).unwrap_err();
        assert_eq!(err.code, Code::VerificationFailed);
        // No rows: everything is free.
        let empty = system(2, &[], &[]);
        let solved = solve_linear_system(c, &RationalField, &empty).unwrap();
        let Outcome::Consistent { nullspace, .. } = &solved.outcome else {
            panic!("expected a solution")
        };
        assert_eq!(nullspace.len(), 2);
        let ragged = system(2, &[&[1]], &[1]);
        assert_eq!(
            solve_linear_system(c, &RationalField, &ragged).unwrap_err().code,
            Code::InvalidInput
        );
    }
}
