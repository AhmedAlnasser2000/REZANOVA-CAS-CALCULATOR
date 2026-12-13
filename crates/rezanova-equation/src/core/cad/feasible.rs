// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether polynomial conditions on several parameters can hold together over ℝ (port of `core/cad/feasible.ts`,
//! W0C-1 PORT4), by a partial cylindrical decomposition: true exactly when some cell satisfies them all. This decides
//! the assumption pruning that sign reasoning alone cannot (conditions coupling several parameters). `None` when a
//! condition is not a rational function of the parameters.

use crate::core::cad::decompose::{CadAtom, CadCell, CadFormula, CadProblem, Op, decompose};
use crate::core::cad::recursive::from_mpoly;
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{fraction_of, multiply};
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

fn any_true(c: &CadCell) -> bool {
    c.truth == Some(true) || c.children.as_deref().unwrap_or(&[]).iter().any(any_true)
}

/// Whether the conditions hold together somewhere (`conditionsSatisfiable`).
pub fn conditions_satisfiable(store: &mut ExpressionStore, conditions: &[Condition]) -> Res<Option<bool>> {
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
    Ok(Some(any_true(&decompose(store, &problem, false)?.root)))
}
