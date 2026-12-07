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

/// The system over Q whose solutions are the constant solutions of `system` (`descendCoefficientSystem`).
pub fn descend(ctx: &mut Ctx, tower: &Tower, h: usize, system: &TowerSystem) -> Res<LinearSystem<Rational>> {
    let r = tower.ring(h);
    demand(
        system.matrix.len() == system.rhs.len() && system.matrix.iter().all(|row| row.len() == system.columns),
        Code::InvalidInput,
        "tower system shape",
    )?;
    let (mut matrix, mut rhs) = (Vec::new(), Vec::new());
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
        let mut cleared = Vec::with_capacity(values.len());
        for v in &values {
            let q = r.exact_divide(ctx, &l, &v.den)?;
            cleared.push(r.mul(ctx, &v.num, &q)?);
        }
        // The support: every monomial of a cleared entry, in descending lexicographic order.
        let mut support: Vec<Vec<u64>> = cleared
            .iter()
            .flat_map(|p| p.terms().iter().map(|t| t.powers.clone()))
            .collect();
        support.sort_by(|a, b| b.cmp(a));
        support.dedup();
        ctx.allocate((support.len() * (system.columns + 2)) as u64)?;
        for powers in &support {
            let entries = cleared[..system.columns]
                .iter()
                .map(|p| Rational::integer(coefficient(p, powers)))
                .collect();
            matrix.push(entries);
            rhs.push(Rational::integer(coefficient(&cleared[system.columns], powers)));
        }
    }
    Ok(LinearSystem {
        columns: system.columns,
        matrix,
        rhs,
    })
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
