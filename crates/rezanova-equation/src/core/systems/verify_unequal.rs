// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! A system of ≠ rows only: "a − c ≠ 0" (EQUATION-CHECK1, `docs/architecture/equation/check1-spec.md` §6 Part 7). The
//! answer leaves every unknown free under conditions p ≠ 0. It is right, over ℝ and over ℂ, when the polynomials of
//! the rows (denominators included) and those of the conditions have the same irreducible factors: a product is not
//! zero exactly where none of its factors is.

use crate::core::algebra::factor_multivariate::factor_capped;
use crate::core::cad::recursive::{RPoly, from_mpoly};
use crate::core::execution::Res;
use crate::core::parameters::mpoly::{MPoly, exps, fraction_of};
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::specialize::ParamAtom;
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{ConditionKind, Op};
use crate::core::representation::solution_set::SolutionSet;

/// Whether `set` is proven to be the answer of the ≠ rows `atoms` over `targets`.
pub fn unequal_rows_are(
    store: &mut ExpressionStore,
    atoms: &[ParamAtom],
    set: &SolutionSet,
    targets: &[String],
) -> Res<bool> {
    let SolutionSet::Parametric {
        variables,
        values,
        free_parameters,
        constraints,
    } = set
    else {
        return Ok(false);
    };
    if atoms.is_empty() || atoms.iter().any(|a| a.op != Op::Ne) || variables != targets || free_parameters != targets {
        return Ok(false);
    }
    for (t, v) in targets.iter().zip(values) {
        if store.symbol(t)? != *v {
            return Ok(false);
        }
    }
    let mut own = Vec::with_capacity(constraints.len());
    for c in constraints {
        if !matches!(c.kind, ConditionKind::Nonzero | ConditionKind::NotEqual) {
            return Ok(false);
        }
        let e = expression_of(store, c)?;
        match fraction_of(store, e, targets)? {
            Some(f) if f.den.terms.keys().all(|k| exps(k).iter().all(|d| *d == 0)) => own.push(f.num),
            _ => return Ok(false),
        }
    }
    let rows: Vec<&MPoly> = atoms.iter().map(|a| &a.poly).collect();
    let conditions: Vec<&MPoly> = own.iter().collect();
    let (Some(a), Some(b)) = (
        factors_of(store, &rows, targets.len())?,
        factors_of(store, &conditions, targets.len())?,
    ) else {
        return Ok(false);
    };
    Ok(a.iter().all(|f| b.contains(f)) && b.iter().all(|f| a.contains(f)))
}

/// The irreducible factors of the polynomials together; `None` for a zero polynomial or at factoring's limit.
fn factors_of(store: &mut ExpressionStore, polys: &[&MPoly], n: usize) -> Res<Option<Vec<RPoly>>> {
    let levels: Vec<usize> = (1..=n).collect();
    let mut out: Vec<RPoly> = Vec::new();
    for p in polys {
        if p.terms.is_empty() {
            return Ok(None);
        }
        let f = from_mpoly(&mut store.ctx, p, &levels, n)?;
        let Some(found) = factor_capped(&mut store.ctx, &f, n)? else {
            return Ok(None);
        };
        for (g, _) in found.factors {
            if !out.contains(&g) {
                out.push(g);
            }
        }
    }
    Ok(Some(out))
}
