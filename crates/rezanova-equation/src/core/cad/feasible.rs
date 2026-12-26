// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether polynomial conditions on several parameters can hold together over ℝ (port of `core/cad/feasible.ts`,
//! W0C-1 PORT4), by a partial cylindrical decomposition: they can exactly when some cell satisfies them all, and that
//! cell's sample is a point where they do. This is the prover's last method (`parameters/prover.rs`), for conditions
//! coupling several parameters. `None` when a condition is not a rational function of the parameters.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::cad::decompose::{CadAtom, CadCell, CadFormula, CadProblem, Op, decompose};
use crate::core::cad::recursive::from_mpoly;
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{fraction_of, multiply};
use crate::core::representation::evaluate::ExactValue;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Condition, ConditionKind};

fn op_of(kind: ConditionKind) -> Option<Op> {
    match kind {
        ConditionKind::Positive => Some(Op::Gt),
        ConditionKind::Nonnegative => Some(Op::Ge),
        ConditionKind::Nonzero | ConditionKind::NotEqual => Some(Op::Ne),
        ConditionKind::Equal => Some(Op::Eq),
        ConditionKind::InDomain => None,
    }
}

/// The first cell where the conditions hold.
fn true_cell(c: &CadCell) -> Option<&CadCell> {
    if c.truth == Some(true) {
        return Some(c);
    }
    c.children.as_deref().unwrap_or(&[]).iter().find_map(true_cell)
}

/// Exact values of the parameters, by name.
pub type Point = Vec<(String, ExactValue)>;

/// A point where the conditions hold together (`conditionsSatisfiable`, returning the point since EQUATION-CHECK1):
/// `Some(None)` when there is none, `None` when a condition is not a rational function of the parameters.
pub fn feasible_point(store: &mut ExpressionStore, conditions: &[Condition]) -> Res<Option<Option<Point>>> {
    feasible(store, conditions, false)
}

/// As `feasible_point`, preferring a cell whose sample has rational coordinates (a full-dimensional cell, where one
/// exists): W3a's symmetric step reads multiplicities there.
pub fn rational_feasible_point(store: &mut ExpressionStore, conditions: &[Condition]) -> Res<Option<Option<Point>>> {
    feasible(store, conditions, true)
}

/// Every cell where the conditions hold, depth first.
fn true_cells<'a>(c: &'a CadCell, out: &mut Vec<&'a CadCell>) {
    if c.truth == Some(true) {
        out.push(c);
        return;
    }
    for child in c.children.as_deref().unwrap_or(&[]) {
        true_cells(child, out);
    }
}

fn feasible(store: &mut ExpressionStore, conditions: &[Condition], rational_first: bool) -> Res<Option<Option<Point>>> {
    let mut exprs = Vec::with_capacity(conditions.len());
    for c in conditions {
        exprs.push(match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        });
    }
    let mut names = store.free_symbols(&exprs)?;
    names.sort();
    let n = names.len();
    let levels: Vec<usize> = (1..=n).collect();
    if n == 0 {
        return Ok(None);
    }
    let mut atoms = Vec::new();
    for (i, c) in conditions.iter().enumerate() {
        let op = op_of(c.kind);
        let f = fraction_of(store, exprs[i], &names)?;
        let (Some(op), Some(f)) = (op, f) else {
            return Ok(None);
        };
        let p = if matches!(op, Op::Eq | Op::Ne) {
            f.num.clone()
        } else {
            multiply(&mut store.ctx, &f.num, &f.den)?
        };
        atoms.push(CadAtom {
            poly: from_mpoly(&mut store.ctx, &p, &levels, n)?,
            op,
        });
        // A condition holds only where it is defined: its denominator is not zero.
        atoms.push(CadAtom {
            poly: from_mpoly(&mut store.ctx, &f.den, &levels, n)?,
            op: Op::Ne,
        });
    }
    let formula = CadFormula::And((0..atoms.len()).map(CadFormula::Atom).collect());
    let constraints = atoms
        .iter()
        .enumerate()
        .filter(|(_, a)| a.op == Op::Eq)
        .map(|(i, _)| i)
        .collect();
    let problem = CadProblem {
        n,
        atoms,
        formula,
        constraints: Some(constraints),
        quantifiers: None,
    };
    let decomposition = decompose(store, &problem, false)?;
    let found = if rational_first {
        let mut all = Vec::new();
        true_cells(&decomposition.root, &mut all);
        all.iter()
            .find(|c| c.sample.iter().all(|v| matches!(v, ExactValue::Rational(_))))
            .or(all.first())
            .copied()
    } else {
        true_cell(&decomposition.root)
    };
    let Some(cell) = found else {
        return Ok(Some(None));
    };
    // A cell fixed before the last level holds whatever the names after it are.
    let mut sample = cell.sample.clone();
    while sample.len() < n {
        let zero = rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?;
        sample.push(ExactValue::Rational(zero));
    }
    Ok(Some(Some(names.into_iter().zip(sample).collect())))
}
