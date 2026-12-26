// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! L4 (PORT3 G3a): linear systems over a tower field descended to linear systems over Q (port of
//! `core/recursive-coefficient-system.ts`): the constant solutions c ∈ Q^n of Σ_j a_ij·c_j = b_i with the a_ij and b_i
//! in the field of height h.
//!
//! Each row is cleared of denominators (the lcm of its entries' reduced denominators), and then every monomial of the
//! cleared row's support gives one equation over Q: the coefficients of that monomial in each cleared entry, and in
//! the right-hand side. A constant vector solves the row exactly when it solves all of these, because the tower's
//! generators are algebraically independent over Q(x). TypeScript clears with unreduced fractions and the product of
//! the denominators, so its rows can differ from these by polynomial factors; the solution set is the same, and its
//! particular solution (free coordinates zero) and reduced-echelon nullspace depend only on that set and the order of
//! the unknowns, which is all the callers use.

use alloc::vec::Vec;

use rezanova_bigint::BigInt;

use crate::execution::{Code, Ctx, Res, demand};
use crate::field::RationalField;
use crate::linear::{LinearSolution, LinearSystem, solve_linear_system};
use crate::rational::Rational;
use crate::tower::{Element, Tower};
use crate::zmv::{ZPoly, zgcd};

/// A linear system over the field of height h: `columns` unknowns, one row per equation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TowerSystem {
    /// The number of unknowns.
    pub columns: usize,
    /// The coefficients, row by row.
    pub matrix: Vec<Vec<Element>>,
    /// The right-hand sides.
    pub rhs: Vec<Element>,
}

/// The coefficient of the monomial `powers` in p (zero when absent).
fn coefficient(p: &ZPoly, powers: &[u64]) -> BigInt {
    p.terms()
        .iter()
        .find(|t| t.powers == powers)
        .map_or(BigInt::ZERO, |t| t.coefficient.clone())
}

/// The clearing of one row (`CoefficientRowEvidence`, with Rust's clearing, owner decision 2026-12-08): a common
/// denominator of the row's entries (the right-hand side last), each entry's quotient into it, the cleared numerators,
/// and the joint support of the cleared entries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowEvidence {
    /// The least common denominator of the row's reduced entries.
    pub denominator: ZPoly,
    /// denominator / each entry's denominator.
    pub quotients: Vec<ZPoly>,
    /// Each entry's numerator times its quotient.
    pub cleared: Vec<ZPoly>,
    /// Every monomial of a cleared entry, in descending lexicographic order.
    pub support: Vec<Vec<u64>>,
}

/// A system over a tower field descended to Q, with its evidence (`RationalCoefficientSystem`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Descended {
    /// Each row's clearing.
    pub rows: Vec<RowEvidence>,
    /// The system over Q: one equation per monomial of each row's support.
    pub system: LinearSystem<Rational>,
}

fn shape(system: &TowerSystem) -> Res<()> {
    demand(
        system.matrix.len() == system.rhs.len() && system.matrix.iter().all(|row| row.len() == system.columns),
        Code::InvalidInput,
        "tower system shape",
    )
}

/// The support of cleared entries: every monomial, descending, without repeats.
fn support(ctx: &mut Ctx, cleared: &[ZPoly]) -> Res<Vec<Vec<u64>>> {
    let mut support: Vec<Vec<u64>> = Vec::new();
    for p in cleared {
        ctx.tick(p.terms().len() as u64)?;
        support.extend(p.terms().iter().map(|t| t.powers.clone()));
    }
    support.sort_by(|a, b| b.cmp(a));
    support.dedup();
    Ok(support)
}

/// The rows over Q of cleared rows.
fn rational_rows(ctx: &mut Ctx, columns: usize, rows: &[RowEvidence]) -> Res<LinearSystem<Rational>> {
    let (mut matrix, mut rhs) = (Vec::new(), Vec::new());
    for row in rows {
        ctx.allocate((row.support.len() * (columns + 2)) as u64)?;
        demand(
            row.cleared.len() == columns + 1,
            Code::VerificationFailed,
            "coefficient clearing coverage",
        )?;
        for powers in &row.support {
            let entries = row.cleared[..columns]
                .iter()
                .map(|p| Rational::integer(coefficient(p, powers)))
                .collect();
            matrix.push(entries);
            rhs.push(Rational::integer(coefficient(&row.cleared[columns], powers)));
        }
    }
    Ok(LinearSystem { columns, matrix, rhs })
}

/// The system over Q whose solutions are the constant solutions of `system`, with its evidence
/// (`descendCoefficientSystem`).
pub fn descend_evidence(ctx: &mut Ctx, tower: &Tower, h: usize, system: &TowerSystem) -> Res<Descended> {
    let r = tower.ring(h);
    shape(system)?;
    let mut rows = Vec::with_capacity(system.matrix.len());
    for (row, b) in system.matrix.iter().zip(&system.rhs) {
        ctx.tick(1)?;
        let values: Vec<&Element> = row.iter().chain(core::iter::once(b)).collect();
        let mut l = r.one();
        for v in &values {
            if v.num.is_zero() {
                continue;
            }
            let g = zgcd(ctx, &r, &l, &v.den)?;
            let reduced = r.exact_divide(ctx, &l, &g)?;
            l = r.mul(ctx, &reduced, &v.den)?;
        }
        let (mut quotients, mut cleared) = (Vec::with_capacity(values.len()), Vec::with_capacity(values.len()));
        for v in &values {
            let q = r.exact_divide(ctx, &l, &v.den)?;
            cleared.push(r.mul(ctx, &v.num, &q)?);
            quotients.push(q);
        }
        let support = support(ctx, &cleared)?;
        rows.push(RowEvidence {
            denominator: l,
            quotients,
            cleared,
            support,
        });
    }
    let system = rational_rows(ctx, system.columns, &rows)?;
    Ok(Descended { rows, system })
}

/// The system over Q whose solutions are the constant solutions of `system` (`descendCoefficientSystem`).
pub fn descend(ctx: &mut Ctx, tower: &Tower, h: usize, system: &TowerSystem) -> Res<LinearSystem<Rational>> {
    Ok(descend_evidence(ctx, tower, h, system)?.system)
}

/// Checks a descent without clearing again (`verifyCoefficientSystem`): each entry's quotient times its denominator
/// is the row's nonzero denominator and its numerator times the quotient is the cleared entry, the support is the
/// cleared entries' support, and the system over Q is read off them.
pub fn verify_descent(ctx: &mut Ctx, tower: &Tower, h: usize, system: &TowerSystem, e: &Descended) -> Res<()> {
    let r = tower.ring(h);
    shape(system)?;
    demand(
        e.rows.len() == system.matrix.len(),
        Code::VerificationFailed,
        "coefficient descent coverage",
    )?;
    for ((row, b), evidence) in system.matrix.iter().zip(&system.rhs).zip(&e.rows) {
        ctx.tick(1)?;
        let count = system.columns + 1;
        demand(
            evidence.quotients.len() == count && evidence.cleared.len() == count && !evidence.denominator.is_zero(),
            Code::VerificationFailed,
            "coefficient clearing coverage/denominator",
        )?;
        let values = row.iter().chain(core::iter::once(b));
        for ((v, q), c) in values.zip(&evidence.quotients).zip(&evidence.cleared) {
            let d = r.mul(ctx, &v.den, q)?;
            let n = r.mul(ctx, &v.num, q)?;
            demand(
                d == evidence.denominator && n == *c,
                Code::VerificationFailed,
                "coefficient clearing identity",
            )?;
        }
        demand(
            support(ctx, &evidence.cleared)? == evidence.support,
            Code::VerificationFailed,
            "coefficient support coverage",
        )?;
    }
    demand(
        rational_rows(ctx, system.columns, &e.rows)? == e.system,
        Code::VerificationFailed,
        "rational descent coefficients",
    )
}

/// Fails unless every entry of `system` is canonical with `arity` variables.
fn flat_entries(ctx: &mut Ctx, flat: &Tower, arity: usize, system: &TowerSystem) -> Res<()> {
    for v in system.matrix.iter().flatten().chain(&system.rhs) {
        flat.check_flat(ctx, arity, v)?;
    }
    Ok(())
}

/// [`descend_evidence`] over the flat field Q(y₁, …, y_arity) of [`Tower::flat`] (9A G1: the Q-coordinates of
/// symbolic constants: a common denominator in Z[y], then the numerators' monomial coefficients), every entry first
/// checked canonical at that arity. The clearing reads no levels, and the descent is exact for any variables: a
/// rational vector solves a cleared row exactly when it solves the equation of every monomial.
pub fn descend_flat_evidence(ctx: &mut Ctx, arity: usize, system: &TowerSystem) -> Res<Descended> {
    let flat = Tower::flat();
    shape(system)?;
    flat_entries(ctx, &flat, arity, system)?;
    descend_evidence(ctx, &flat, arity, system)
}

/// [`verify_descent`] over the flat field Q(y₁, …, y_arity), every entry first checked canonical at that arity.
pub fn verify_flat_descent(ctx: &mut Ctx, arity: usize, system: &TowerSystem, e: &Descended) -> Res<()> {
    let flat = Tower::flat();
    shape(system)?;
    flat_entries(ctx, &flat, arity, system)?;
    verify_descent(ctx, &flat, arity, system, e)
}

/// The constant solutions of a system over the field of height h: its particular solution and nullspace over Q.
pub fn solve_tower_system(
    ctx: &mut Ctx,
    tower: &Tower,
    h: usize,
    system: &TowerSystem,
) -> Res<LinearSolution<Rational>> {
    let descended = descend(ctx, tower, h, system)?;
    solve_linear_system(ctx, &RationalField, &descended)
}

#[cfg(test)]
mod tests;
