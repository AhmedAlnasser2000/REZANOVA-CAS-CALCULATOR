// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Exclusion splitting (port of `core/parameters/exclusions.ts`, W0C-1 PORT4): one equation E(x) = 0 of degree ≤ 2 in
//! the target with several parameters, together with exclusions αx + β ≠ 0 (α a nonzero rational, β a polynomial in
//! the parameters; denominators of the input), is decided completely (user decision, 2026-10-15: the full case list).
//! For an exclusion x ≠ r (r = −β/α):
//! - E(r) ≠ 0: r is not a root, the exclusion is dropped;
//! - E(r) = 0: E = (x − r)·E′ exactly (synthetic division), and the roots other than r are those of E′, which keeps
//!   the exclusion (E′ may vanish at r too).
//!
//! Each step lowers the number of exclusions or the degree, so the recursion ends; the leaves are decided by the
//! sign-condition tree, or (E′ constant) are "every x but the excluded values" when it vanishes, else ∅. `None` when
//! the atoms are not of this shape.

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::{r_divide, r_negate, rational};
use crate::core::execution::{Ctx, Res};
use crate::core::parameters::cells::{CellsResult, ParamCase};
use crate::core::parameters::mpoly::{
    MPoly, add, coefficients_in, constant, constant_value, degree_in, exps, is_zero, multiply, scale, to_expression,
    variable,
};
use crate::core::parameters::specialize::ParamAtom;
use crate::core::parameters::tree::{holds, negation};
use crate::core::representation::expression::ExpressionStore;
use crate::core::representation::relation::{Op, RelationProblem};
use crate::core::representation::solution_set::{PointValue, SolutionSet, finite_set, normalize_set};

/// The sign-condition tree the leaves are decided by.
pub type TreeFn<'a> = dyn FnMut(&mut ExpressionStore, &RelationProblem, &[ParamAtom]) -> Res<CellsResult> + 'a;

/// Whether the atoms have the shape this module decides (`exclusionsApply`).
pub fn exclusions_apply(atoms: &[ParamAtom]) -> bool {
    let in_x: Vec<&ParamAtom> = atoms.iter().filter(|a| degree_in(&a.poly, 0) > 0).collect();
    let eqs: Vec<&&ParamAtom> = in_x.iter().filter(|a| a.op == Op::Eq).collect();
    let rest: Vec<&&ParamAtom> = in_x.iter().filter(|a| a.op != Op::Eq).collect();
    eqs.len() == 1
        && !rest.is_empty()
        && degree_in(&eqs[0].poly, 0) <= 2
        && rest.iter().all(|a| a.op == Op::Ne && linear(&a.poly).is_some())
}

/// α and β of αx + β with α a nonzero rational and β free of x.
fn linear(p: &MPoly) -> Option<(MPoly, MPoly)> {
    let c = coefficients_in(p, 0);
    if c.len() != 2
        || is_zero(&c[1])
        || degree_in(&c[1], 0) > 0
        || !c[1].terms.keys().all(|k| exps(k).iter().all(|e| *e == 0))
    {
        return None;
    }
    Some((c[1].clone(), c[0].clone()))
}

fn zero_poly(ctx: &mut Ctx, vars: &[String]) -> Res<MPoly> {
    Ok(constant(vars, rational(ctx, BigInt::ZERO, BigInt::ONE)?))
}

/// Σ cᵢ·rⁱ by Horner from the top (`reduceRight`).
fn horner(ctx: &mut Ctx, vars: &[String], c: &[MPoly], r: &MPoly) -> Res<MPoly> {
    let mut acc = zero_poly(ctx, vars)?;
    for ci in c.iter().rev() {
        let m = multiply(ctx, &acc, r)?;
        acc = add(ctx, &m, ci)?;
    }
    Ok(acc)
}

struct Split<'a, 'b> {
    problem: &'a RelationProblem,
    x: String,
    vars: Vec<String>,
    xp: MPoly,
    free: Vec<ParamAtom>,
    out: Vec<ParamCase>,
    refused: Option<String>,
    tree: &'a mut TreeFn<'b>,
}

impl Split<'_, '_> {
    fn split(&mut self, store: &mut ExpressionStore, e: &MPoly, rs: &[MPoly], conditions: &[ParamAtom]) -> Res<()> {
        store.ctx.tick(1)?;
        let mut c = coefficients_in(e, 0);
        while c.last().is_some_and(is_zero) {
            c.pop();
        }
        let xs = vec![self.x.clone()];
        if c.len() <= 1 {
            // E is free of x: it vanishes (every x except the excluded values) or not (∅).
            let q = match c.first() {
                Some(q) => q.clone(),
                None => zero_poly(&mut store.ctx, &self.vars)?,
            };
            // The input's own parameter conditions as the tree takes them: each holds, or the answer is ∅ there.
            let mut branch = Vec::with_capacity(conditions.len());
            for a in conditions {
                branch.push(holds(store, &a.poly, a.op)?);
            }
            for i in 0..self.free.len() {
                let mut cs = branch.clone();
                for b in &self.free[..i] {
                    cs.push(holds(store, &b.poly, b.op)?);
                }
                let a = &self.free[i];
                cs.push(holds(store, &a.poly, negation(a.op))?);
                self.out.push(ParamCase {
                    conditions: cs,
                    set: finite_set(&xs, Vec::new())?,
                });
            }
            let mut base = branch;
            for a in &self.free {
                base.push(holds(store, &a.poly, a.op)?);
            }
            let mut cs = base.clone();
            cs.push(holds(store, &q, Op::Eq)?);
            let mut except = Vec::with_capacity(rs.len());
            for r in rs {
                except.push(vec![PointValue::Expression(to_expression(store, r)?)]);
            }
            let cofinite = SolutionSet::Cofinite {
                variables: xs.clone(),
                except,
            };
            let set = normalize_set(store, &cofinite, self.problem.domain)?;
            self.out.push(ParamCase { conditions: cs, set });
            if !is_zero(&q) {
                let mut cs = base;
                cs.push(holds(store, &q, Op::Ne)?);
                self.out.push(ParamCase {
                    conditions: cs,
                    set: finite_set(&xs, Vec::new())?,
                });
            }
            return Ok(());
        }
        if rs.is_empty() {
            // The branch conditions prefix the tree's own cases (as atoms the tree would also emit their negation as ∅).
            let mut atoms = vec![ParamAtom {
                poly: e.clone(),
                op: Op::Eq,
            }];
            atoms.extend(self.free.iter().cloned());
            let leaf = (self.tree)(store, self.problem, &atoms)?;
            let mut base = Vec::with_capacity(conditions.len());
            for a in conditions {
                base.push(holds(store, &a.poly, a.op)?);
            }
            match leaf {
                CellsResult::Refused(r) => {
                    if self.refused.is_none() {
                        self.refused = Some(r);
                    }
                }
                CellsResult::Cases(cases) => {
                    for k in cases {
                        let mut cs = base.clone();
                        cs.extend(k.conditions);
                        self.out.push(ParamCase {
                            conditions: cs,
                            set: k.set,
                        });
                    }
                }
            }
            return Ok(());
        }
        let r = &rs[0];
        let value = horner(&mut store.ctx, &self.vars, &c, r)?;
        // E(r) ≠ 0: the exclusion holds for every root.
        if !is_zero(&value) {
            let mut cs = conditions.to_vec();
            cs.push(ParamAtom {
                poly: value.clone(),
                op: Op::Ne,
            });
            self.split(store, e, &rs[1..], &cs)?;
        }
        // E(r) = 0: E = (x − r)·E′ with E′ by synthetic division.
        let ctx = &mut store.ctx;
        let mut q = Vec::with_capacity(c.len() - 1);
        for _ in 0..c.len() - 1 {
            q.push(zero_poly(ctx, &self.vars)?);
        }
        q[c.len() - 2] = c[c.len() - 1].clone();
        for k in (1..=c.len() - 2).rev() {
            let m = multiply(ctx, r, &q[k])?;
            q[k - 1] = add(ctx, &c[k], &m)?;
        }
        let quotient = horner(ctx, &self.vars, &q, &self.xp)?;
        let cs = if is_zero(&value) {
            conditions.to_vec()
        } else {
            let mut cs = conditions.to_vec();
            cs.push(ParamAtom {
                poly: value,
                op: Op::Eq,
            });
            cs
        };
        self.split(store, &quotient, rs, &cs)
    }
}

/// The complete case list of an equation with exclusions, or `None` (`decideExclusions`).
pub fn decide_exclusions(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    atoms: &[ParamAtom],
    tree: &mut TreeFn,
) -> Res<Option<CellsResult>> {
    if !exclusions_apply(atoms) {
        return Ok(None);
    }
    let x = problem.targets[0].clone();
    let in_x: Vec<&ParamAtom> = atoms.iter().filter(|a| degree_in(&a.poly, 0) > 0).collect();
    let free: Vec<ParamAtom> = atoms.iter().filter(|a| degree_in(&a.poly, 0) <= 0).cloned().collect();
    let e0 = in_x.iter().find(|a| a.op == Op::Eq).expect("one equation").poly.clone();
    let vars = e0.vars.clone();
    let ctx = &mut store.ctx;
    let xp = variable(ctx, &vars, &x)?;
    // r = −β/α for each exclusion, as a polynomial in the parameters.
    let mut roots = Vec::new();
    for a in in_x.iter().filter(|a| a.op == Op::Ne) {
        let (alpha, beta) = linear(&a.poly).expect("linear");
        let one = rational(ctx, BigInt::ONE, BigInt::ONE)?;
        let av = constant_value(ctx, &alpha)?;
        let d = r_divide(ctx, &one, &av)?;
        let n = r_negate(ctx, &d)?;
        roots.push(scale(ctx, &beta, &n)?);
    }
    let mut s = Split {
        problem,
        x,
        vars,
        xp,
        free,
        out: Vec::new(),
        refused: None,
        tree,
    };
    s.split(store, &e0, &roots, &[])?;
    Ok(Some(match s.refused {
        Some(r) => CellsResult::Refused(r),
        None => CellsResult::Cases(s.out),
    }))
}
