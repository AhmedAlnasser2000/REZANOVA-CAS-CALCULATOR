// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Linear systems in the targets, with coefficients in ℚ or ℚ[p…] (port of `core/systems/linear.ts`, W0C-1 PORT4).
//!
//! Gauss–Jordan elimination without division: a pivot row r on column c turns every other row j into
//! p·row_j − a_jc·row_r. A pivot candidate that is a non-constant polynomial in the parameters splits the case (design
//! rule 8): pivot ≠ 0 continues with it, pivot = 0 sets it to zero and tries the next row. After the last column, rows
//! without a pivot carry consistency conditions (their right-hand side must vanish). Each leaf is a point (every column
//! a pivot) or a parametric set in the free targets (x_c from its pivot row), and ≠ atoms are checked on it:
//! identically zero gives ∅, a condition on the parameters splits, one involving free targets becomes a constraint.
//! Without parameters every pivot is a nonzero rational and nothing splits.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::cells::ParamCase;
use crate::core::parameters::mpoly::{
    MPoly, constant, exps, fraction_of, is_zero, key, multiply, subtract, to_expression,
};
use crate::core::parameters::specialize::ParamAtom;
use crate::core::parameters::tree::{constant_sign, holds};
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Op, RelationProblem};
use crate::core::representation::solution_set::{PointValue, SolutionSet, finite_set};

/// Whether an atom is of degree ≤ 1 in the targets together (`isLinear`).
pub fn is_linear(atom: &ParamAtom, targets: usize) -> bool {
    atom.poly
        .terms
        .keys()
        .all(|k| exps(k)[..targets].iter().sum::<i64>() <= 1)
}

/// Coefficient of the target at each position (degree 1) and the constant part of a linear atom (`rowOf`).
fn row_of(atom: &MPoly, n: usize) -> Vec<MPoly> {
    let coefficient = |i: Option<usize>| {
        let mut terms = InsertionMap::new();
        for (k, v) in atom.terms.iter() {
            let mut e = exps(k);
            let hit = match i {
                None => e[..n].iter().all(|x| *x == 0),
                Some(i) => e[i] == 1,
            };
            if !hit {
                continue;
            }
            if let Some(i) = i {
                e[i] = 0;
            }
            terms.insert(key(&e), v.clone());
        }
        MPoly {
            vars: atom.vars.clone(),
            terms,
        }
    };
    let mut out: Vec<MPoly> = (0..n).map(|i| coefficient(Some(i))).collect();
    out.push(coefficient(None));
    out
}

type Rows = Vec<Vec<MPoly>>;

struct Linear<'a> {
    problem: &'a RelationProblem,
    targets: &'a [String],
    n: usize,
    nonzero: Vec<MPoly>,
    none: SolutionSet,
    cases: Vec<ParamCase>,
}

impl Linear<'_> {
    fn emit(&mut self, conditions: Vec<Condition>, set: SolutionSet) {
        self.cases.push(ParamCase { conditions, set });
    }

    fn leaf(&mut self, store: &mut ExpressionStore, rows: &Rows, pivots: &[usize], conds: &[Condition]) -> Res<()> {
        let n = self.n;
        let free: Vec<usize> = (0..n).filter(|i| !pivots.contains(i)).collect();
        let mut values: Vec<ExprId> = Vec::with_capacity(n);
        for t in self.targets {
            values.push(store.symbol(t)?);
        }
        for (r, &c) in pivots.iter().enumerate() {
            let row = &rows[r];
            let mut terms = Vec::with_capacity(free.len());
            for &f in &free {
                let k = to_expression(store, &row[f])?;
                let s = store.symbol(&self.targets[f])?;
                terms.push(store.mul(&[k, s])?);
            }
            let rhs = to_expression(store, &row[n])?;
            let mut rest = vec![store.integer(BigInt::ZERO)?];
            rest.extend(terms);
            let sum = store.add(&rest)?;
            let diff = store.sub(rhs, sum)?;
            let p = to_expression(store, &row[c])?;
            values[c] = store.div(diff, p)?;
        }
        let sub: BTreeMap<String, ExprId> = self.targets.iter().cloned().zip(values.iter().copied()).collect();
        let free_names: Vec<String> = free.iter().map(|&f| self.targets[f].clone()).collect();
        self.check(store, 0, conds.to_vec(), Vec::new(), &values, &sub, &free_names)
    }

    /// ≠ atoms on the solution: identically zero → ∅; in the parameters → a split; in free targets → a constraint.
    #[allow(clippy::too_many_arguments)]
    fn check(
        &mut self,
        store: &mut ExpressionStore,
        i: usize,
        conds: Vec<Condition>,
        constraints: Vec<Condition>,
        values: &[ExprId],
        sub: &BTreeMap<String, ExprId>,
        free_names: &[String],
    ) -> Res<()> {
        if i == self.nonzero.len() {
            if free_names.is_empty() {
                let point = values.iter().map(|id| PointValue::Expression(*id)).collect();
                let set = finite_set(self.targets, vec![point])?;
                self.emit(conds, set);
            } else {
                self.emit(
                    conds,
                    SolutionSet::Parametric {
                        variables: self.targets.to_vec(),
                        values: values.to_vec(),
                        free_parameters: free_names.to_vec(),
                        constraints,
                    },
                );
            }
            return Ok(());
        }
        let g = to_expression(store, &self.nonzero[i].clone())?;
        let e = store.substitute(g, sub)?;
        let mut vars = free_names.to_vec();
        vars.extend(self.problem.parameters.iter().cloned());
        let Some(f) = fraction_of(store, e, &vars)? else {
            let mut cs = constraints;
            cs.push(Condition::unary(ConditionKind::Nonzero, e));
            return self.check(store, i + 1, conds, cs, values, sub, free_names);
        };
        if is_zero(&f.num) {
            let none = self.none.clone();
            self.emit(conds, none);
            return Ok(());
        }
        if constant_sign(&f.num).is_some() {
            return self.check(store, i + 1, conds, constraints, values, sub, free_names);
        }
        let free_in = (0..free_names.len()).any(|j| f.num.terms.keys().any(|k| k.split(',').nth(j) != Some("0")));
        if free_in {
            let mut cs = constraints;
            cs.push(Condition::unary(ConditionKind::Nonzero, to_expression(store, &f.num)?));
            return self.check(store, i + 1, conds, cs, values, sub, free_names);
        }
        let mut c1 = conds.clone();
        c1.push(holds(store, &f.num, Op::Ne)?);
        self.check(store, i + 1, c1, constraints, values, sub, free_names)?;
        let mut c2 = conds;
        c2.push(holds(store, &f.num, Op::Eq)?);
        let none = self.none.clone();
        self.emit(c2, none);
        Ok(())
    }

    fn finish(
        &mut self,
        store: &mut ExpressionStore,
        rows: &Rows,
        pivots: &[usize],
        conds: &[Condition],
        j: usize,
    ) -> Res<()> {
        // Rows from `pivots.len()` on have only zero coefficients: their right-hand sides must vanish.
        if j == rows.len() {
            return self.leaf(store, rows, pivots, conds);
        }
        let g = rows[j][self.n].clone();
        if let Some(k) = constant_sign(&g) {
            if k == 0 {
                return self.finish(store, rows, pivots, conds, j + 1);
            }
            let none = self.none.clone();
            self.emit(conds.to_vec(), none);
            return Ok(());
        }
        let mut c = conds.to_vec();
        c.push(holds(store, &g, Op::Eq)?);
        self.finish(store, rows, pivots, &c, j + 1)?;
        let mut c = conds.to_vec();
        c.push(holds(store, &g, Op::Ne)?);
        let none = self.none.clone();
        self.emit(c, none);
        Ok(())
    }

    fn eliminate(
        &mut self,
        store: &mut ExpressionStore,
        rows: Rows,
        pivots: &[usize],
        conds: &[Condition],
        col: usize,
    ) -> Res<()> {
        store.ctx.tick(1)?;
        if col == self.n {
            return self.finish(store, &rows, pivots, conds, pivots.len());
        }
        let r = pivots.len();
        self.try_rows(store, rows, pivots, conds, col, r, r)
    }

    #[allow(clippy::too_many_arguments)]
    fn try_rows(
        &mut self,
        store: &mut ExpressionStore,
        rows: Rows,
        pivots: &[usize],
        conds: &[Condition],
        col: usize,
        r: usize,
        from: usize,
    ) -> Res<()> {
        // A nonzero rational pivot needs no case; otherwise the first nonzero candidate splits.
        let mut i = rows
            .iter()
            .enumerate()
            .position(|(j, row)| j >= from && constant_sign(&row[col]).is_some() && !is_zero(&row[col]));
        if i.is_none() {
            let mut k = from;
            while k < rows.len() && is_zero(&rows[k][col]) {
                k += 1;
            }
            i = Some(k);
        }
        let i = i.expect("set");
        if i == rows.len() {
            return self.eliminate(store, rows, pivots, conds, col + 1);
        }
        let e = rows[i][col].clone();
        let k = constant_sign(&e);
        let pivot_on = |this: &mut Self, store: &mut ExpressionStore, conds: &[Condition]| -> Res<()> {
            let mut next = rows.clone();
            next.swap(r, i);
            let p = next[r][col].clone();
            for j in 0..next.len() {
                if j == r || is_zero(&next[j][col]) {
                    continue;
                }
                let a = next[j][col].clone();
                let mut row = Vec::with_capacity(next[j].len());
                for (c, v) in next[j].iter().enumerate() {
                    let x = multiply(&mut store.ctx, v, &p)?;
                    let y = multiply(&mut store.ctx, &a, &next[r][c])?;
                    row.push(subtract(&mut store.ctx, &x, &y)?);
                }
                next[j] = row;
            }
            let mut ps = pivots.to_vec();
            ps.push(col);
            this.eliminate(store, next, &ps, conds, col + 1)
        };
        if k.is_some() {
            return pivot_on(self, store, conds);
        }
        let mut c = conds.to_vec();
        c.push(holds(store, &e, Op::Ne)?);
        pivot_on(self, store, &c)?;
        let mut zeroed = rows.clone();
        let vars = zeroed[i][col].vars.clone();
        zeroed[i][col] = constant(&vars, rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?);
        let mut c = conds.to_vec();
        c.push(holds(store, &e, Op::Eq)?);
        self.try_rows(store, zeroed, pivots, &c, col, r, i + 1)
    }
}

/// The cases of a linear system (`decideLinear`).
pub fn decide_linear(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    vars: &[String],
    atoms: &[ParamAtom],
) -> Res<Vec<ParamCase>> {
    let targets = &problem.targets;
    let n = targets.len();
    let equations: Vec<Vec<MPoly>> = atoms
        .iter()
        .filter(|a| a.op == Op::Eq)
        .map(|a| row_of(&a.poly, n))
        .collect();
    let nonzero: Vec<MPoly> = atoms
        .iter()
        .filter(|a| a.op == Op::Ne)
        .map(|a| a.poly.clone())
        .collect();
    let none = finite_set(targets, Vec::new())?;
    let mut l = Linear {
        problem,
        targets,
        n,
        nonzero,
        none,
        cases: Vec::new(),
    };
    let mut rows = Vec::with_capacity(equations.len());
    for row in equations {
        let mut r: Vec<MPoly> = row[..n].to_vec();
        let zero = constant(vars, rational(&mut store.ctx, BigInt::ZERO, BigInt::ONE)?);
        r.push(subtract(&mut store.ctx, &zero, &row[n])?);
        rows.push(r);
    }
    l.eliminate(store, rows, &[], &[], 0)?;
    Ok(l.cases)
}
