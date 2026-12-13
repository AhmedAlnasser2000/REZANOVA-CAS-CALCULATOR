// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Several parameters: a case tree of exhaustive sign splits (port of `core/parameters/tree.ts`, W0C-1 PORT4; design
//! rule 8). Atoms free of the target become conditions (their failure is the empty set). One atom in the target of
//! degree ≤ 2 is decided by splitting on its leading coefficient (= 0 recurses on the lower degree; over ℝ an order
//! relation also splits its sign) and, for degree 2, on the discriminant. Over ℂ an equation of degree ≥ 3 is the set
//! of roots of its polynomial. Each condition is a polynomial sign condition in the parameters; a branch may be empty
//! as a region of parameters (deciding that is semialgebraic).

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::cells::{CellsResult, ParamCase};
use crate::core::parameters::mpoly::{
    MPoly, coefficients_in, degree_in, exps, is_zero, key, multiply, negate, positive_lead, scale, subtract,
    to_expression,
};
use crate::core::parameters::specialize::ParamAtom;
use crate::core::representation::expression::{ExprId, ExpressionStore};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{
    Endpoint, Interval, PointValue, SolutionSet, finite_set, normalize_set, set_key,
};

/// The semialgebraic gate's owner.
pub const SEMIALGEBRAIC: &str = "EQUATION-SEMIALGEBRAIC1";

/// The condition `g op 0` (`holds`).
pub fn holds(store: &mut ExpressionStore, g: &MPoly, op: Op) -> Res<Condition> {
    let base = if op.is_equality() {
        positive_lead(&mut store.ctx, g)?
    } else {
        g.clone()
    };
    let e = to_expression(store, &base)?;
    let m = |store: &mut ExpressionStore| -> Res<ExprId> {
        let n = negate(&mut store.ctx, g)?;
        to_expression(store, &n)
    };
    Ok(match op {
        Op::Eq => {
            let zero = store.integer(BigInt::ZERO)?;
            Condition::binary(ConditionKind::Equal, e, zero)
        }
        Op::Ne => Condition::unary(ConditionKind::Nonzero, e),
        Op::Lt => Condition::unary(ConditionKind::Positive, m(store)?),
        Op::Le => Condition::unary(ConditionKind::Nonnegative, m(store)?),
        Op::Gt => Condition::unary(ConditionKind::Positive, e),
        Op::Ge => Condition::unary(ConditionKind::Nonnegative, e),
    })
}

/// The negated operator (`NEGATION`).
pub fn negation(op: Op) -> Op {
    match op {
        Op::Eq => Op::Ne,
        Op::Ne => Op::Eq,
        Op::Lt => Op::Ge,
        Op::Le => Op::Gt,
        Op::Gt => Op::Le,
        Op::Ge => Op::Lt,
    }
}

/// The sign of a polynomial without parameters, or `None` (`constantSign`).
pub fn constant_sign(g: &MPoly) -> Option<i32> {
    if is_zero(g) {
        return Some(0);
    }
    if g.terms.len() != 1 {
        return None;
    }
    let (k, c) = g.terms.iter().next().expect("one term");
    if k.is_empty() || k.split(',').all(|e| e == "0") {
        Some(if c.num.is_negative() { -1 } else { 1 })
    } else {
        None
    }
}

/// Whether `s op 0` (`truth`).
pub fn truth(op: Op, s: i32) -> bool {
    match op {
        Op::Eq => s == 0,
        Op::Ne => s != 0,
        Op::Lt => s < 0,
        Op::Le => s <= 0,
        Op::Gt => s > 0,
        Op::Ge => s >= 0,
    }
}

struct Tree<'a> {
    problem: &'a RelationProblem,
    x: String,
    real: bool,
    vars: Vec<String>,
    none: SolutionSet,
    all: SolutionSet,
    cases: Vec<ParamCase>,
    refusal: Option<String>,
}

fn val(e: ExprId) -> PointValue {
    PointValue::Expression(e)
}

fn iv(lo: Option<PointValue>, hi: Option<PointValue>, closed: bool) -> Interval {
    let (lc, hc) = (closed && lo.is_some(), closed && hi.is_some());
    Interval {
        lo: lo.map_or(Endpoint::Infinity(-1), Endpoint::Value),
        hi: hi.map_or(Endpoint::Infinity(1), Endpoint::Value),
        lo_closed: lc,
        hi_closed: hc,
    }
}

impl Tree<'_> {
    fn emit(&mut self, store: &mut ExpressionStore, conditions: Vec<Condition>, set: SolutionSet) -> Res<()> {
        let set = match set {
            SolutionSet::Finite { .. } | SolutionSet::Cofinite { .. } => {
                normalize_set(store, &set, self.problem.domain)?
            }
            other => other,
        };
        self.cases.push(ParamCase { conditions, set });
        Ok(())
    }

    fn finite(&self, points: Vec<Vec<PointValue>>) -> Res<SolutionSet> {
        finite_set(std::slice::from_ref(&self.x), points)
    }

    fn intervals(&self, list: Vec<Interval>) -> SolutionSet {
        SolutionSet::Intervals {
            variables: vec![self.x.clone()],
            intervals: list,
        }
    }

    fn except(&self, points: Vec<PointValue>) -> SolutionSet {
        SolutionSet::Cofinite {
            variables: vec![self.x.clone()],
            except: points.into_iter().map(|p| vec![p]).collect(),
        }
    }

    /// The sign-of-leading-coefficient branches for degree d ≥ 1 (`generic`).
    fn generic(&mut self, store: &mut ExpressionStore, conds: &[Condition], cs: &[MPoly], op: Op, s: i32) -> Res<()> {
        let d = cs.len() - 1;
        let mut c = Vec::with_capacity(cs.len());
        for k in cs {
            c.push(to_expression(store, k)?);
        }
        if d == 1 {
            let n = store.neg(c[0])?;
            let r = val(store.div(n, c[1])?);
            let set = match op {
                Op::Eq => self.finite(vec![vec![r]])?,
                Op::Ne => self.except(vec![r]),
                _ => self.intervals(vec![if s > 0 {
                    iv(None, Some(r), op == Op::Le)
                } else {
                    iv(Some(r), None, op == Op::Le)
                }]),
            };
            return self.emit(store, conds.to_vec(), set);
        }
        if d >= 3 {
            if !self.real && op == Op::Eq {
                let sum = coefficients_sum(cs);
                let poly = to_expression(store, &sum)?;
                let set = SolutionSet::RootSet {
                    variables: vec![self.x.clone()],
                    poly,
                };
                return self.emit(store, conds.to_vec(), set);
            }
            self.refusal = Some(format!(
                "{SEMIALGEBRAIC}: {} with several parameters",
                if self.real {
                    "real roots of degree ≥ 3"
                } else {
                    "excluding roots of degree ≥ 3"
                }
            ));
            return Ok(());
        }
        let ctx = &mut store.ctx;
        let b2 = multiply(ctx, &cs[1], &cs[1])?;
        let ac = multiply(ctx, &cs[2], &cs[0])?;
        let four = rational(ctx, BigInt::from(4u64), BigInt::ONE)?;
        let ac4 = scale(ctx, &ac, &four)?;
        let dd = subtract(ctx, &b2, &ac4)?;
        let de = to_expression(store, &dd)?;
        let two = store.integer(2u64)?;
        let two_a = store.mul(&[two, c[2]])?;
        let n = store.neg(c[1])?;
        let r0 = val(store.div(n, two_a)?);
        let set_for = |t: &Self, store: &mut ExpressionStore, sd: i32| -> Res<SolutionSet> {
            let r = |store: &mut ExpressionStore, sign: i64| -> Res<PointValue> {
                let n = store.neg(c[1])?;
                let k = store.integer(BigInt::from(sign))?;
                let sq = store.sqrt(de)?;
                let m = store.mul(&[k, sq])?;
                let a = store.add(&[n, m])?;
                Ok(val(store.div(a, two_a)?))
            };
            Ok(match op {
                Op::Eq => {
                    if sd < 0 {
                        t.none.clone()
                    } else if sd == 0 {
                        t.finite(vec![vec![r0.clone()]])?
                    } else {
                        let a = r(store, -1)?;
                        let b = r(store, 1)?;
                        t.finite(vec![vec![a], vec![b]])?
                    }
                }
                Op::Ne => {
                    if sd < 0 {
                        t.all.clone()
                    } else if sd == 0 {
                        t.except(vec![r0.clone()])
                    } else {
                        let a = r(store, -1)?;
                        let b = r(store, 1)?;
                        t.except(vec![a, b])
                    }
                }
                _ => {
                    let lo = r(store, -i64::from(s))?;
                    let hi = r(store, i64::from(s))?;
                    let closed = op == Op::Le;
                    if s > 0 {
                        if sd < 0 {
                            t.none.clone()
                        } else if sd == 0 {
                            if closed {
                                t.finite(vec![vec![r0.clone()]])?
                            } else {
                                t.none.clone()
                            }
                        } else {
                            t.intervals(vec![iv(Some(lo), Some(hi), closed)])
                        }
                    } else if sd < 0 {
                        t.all.clone()
                    } else if sd == 0 {
                        if closed {
                            t.all.clone()
                        } else {
                            t.except(vec![r0.clone()])
                        }
                    } else {
                        t.intervals(vec![iv(None, Some(lo), closed), iv(Some(hi), None, closed)])
                    }
                }
            })
        };
        if let Some(known) = constant_sign(&dd) {
            let sd = if self.real {
                known
            } else if known == 0 {
                0
            } else {
                1
            };
            let set = set_for(self, store, sd)?;
            return self.emit(store, conds.to_vec(), set);
        }
        let mut branches: Vec<(Vec<Condition>, SolutionSet)> = Vec::new();
        let signs: &[(i32, Op)] = if self.real {
            &[(-1, Op::Lt), (0, Op::Eq), (1, Op::Gt)]
        } else {
            &[(0, Op::Eq), (1, Op::Ne)]
        };
        for (sd, o) in signs {
            let h = holds(store, &dd, *o)?;
            let set = set_for(self, store, *sd)?;
            branches.push((vec![h], set));
        }
        let mut all_same = true;
        for b in &branches {
            let k = set_key(store, &b.1)?;
            let k0 = set_key(store, &branches[0].1)?;
            if k != k0 {
                all_same = false;
                break;
            }
        }
        if all_same {
            let set = branches[0].1.clone();
            return self.emit(store, conds.to_vec(), set);
        }
        if self.real {
            let k0 = set_key(store, &branches[0].1)?;
            let k1 = set_key(store, &branches[1].1)?;
            if k0 == k1 {
                let mut c1 = conds.to_vec();
                c1.push(holds(store, &dd, Op::Le)?);
                let s1 = set_for(self, store, -1)?;
                self.emit(store, c1, s1)?;
                let mut c2 = conds.to_vec();
                c2.extend(branches[2].0.iter().copied());
                let s2 = set_for(self, store, 1)?;
                return self.emit(store, c2, s2);
            }
            let k1 = set_key(store, &branches[1].1)?;
            let k2 = set_key(store, &branches[2].1)?;
            if k1 == k2 {
                let mut c1 = conds.to_vec();
                c1.extend(branches[0].0.iter().copied());
                let s1 = set_for(self, store, -1)?;
                self.emit(store, c1, s1)?;
                let mut c2 = conds.to_vec();
                c2.push(holds(store, &dd, Op::Ge)?);
                let s2 = set_for(self, store, 1)?;
                return self.emit(store, c2, s2);
            }
        }
        for (extra, set) in branches {
            let mut c = conds.to_vec();
            c.extend(extra);
            self.emit(store, c, set)?;
        }
        Ok(())
    }

    fn solve(&mut self, store: &mut ExpressionStore, conds: &[Condition], coefficients: &[MPoly], op: Op) -> Res<()> {
        let mut cs = coefficients.to_vec();
        while cs.last().is_some_and(is_zero) {
            cs.pop();
        }
        store.ctx.tick(1)?;
        if cs.len() <= 1 {
            let c0 = cs.first().cloned().unwrap_or_else(|| MPoly {
                vars: self.vars.clone(),
                terms: InsertionMap::new(),
            });
            if let Some(k) = constant_sign(&c0) {
                let set = if truth(op, k) {
                    self.all.clone()
                } else {
                    self.none.clone()
                };
                return self.emit(store, conds.to_vec(), set);
            }
            let mut a = conds.to_vec();
            a.push(holds(store, &c0, op)?);
            let all = self.all.clone();
            self.emit(store, a, all)?;
            let mut b = conds.to_vec();
            b.push(holds(store, &c0, negation(op))?);
            let none = self.none.clone();
            return self.emit(store, b, none);
        }
        let lc = cs[cs.len() - 1].clone();
        let k = constant_sign(&lc);
        if k.is_none() {
            let mut c = conds.to_vec();
            c.push(holds(store, &lc, Op::Eq)?);
            self.solve(store, &c, &cs[..cs.len() - 1], op)?;
        }
        let ordered = self.real && !op.is_equality();
        if let Some(k) = k {
            return self.generic(store, conds, &cs, op, k);
        }
        if !ordered {
            let mut c = conds.to_vec();
            c.push(holds(store, &lc, Op::Ne)?);
            return self.generic(store, &c, &cs, op, 0);
        }
        let mut c = conds.to_vec();
        c.push(holds(store, &lc, Op::Gt)?);
        self.generic(store, &c, &cs, op, 1)?;
        let mut c = conds.to_vec();
        c.push(holds(store, &lc, Op::Lt)?);
        self.generic(store, &c, &cs, op, -1)
    }

    fn params(
        &mut self,
        store: &mut ExpressionStore,
        free: &[ParamAtom],
        in_x: &[ParamAtom],
        i: usize,
        conds: &[Condition],
    ) -> Res<()> {
        if i == free.len() {
            if in_x.is_empty() {
                let all = self.all.clone();
                return self.emit(store, conds.to_vec(), all);
            }
            let (mut poly, mut op) = (in_x[0].poly.clone(), in_x[0].op);
            if matches!(op, Op::Gt | Op::Ge) {
                poly = negate(&mut store.ctx, &poly)?;
                op = if op == Op::Gt { Op::Lt } else { Op::Le };
            }
            return self.solve(store, conds, &coefficients_in(&poly, 0), op);
        }
        let ParamAtom { poly, op } = &free[i];
        if let Some(k) = constant_sign(poly) {
            if truth(*op, k) {
                return self.params(store, free, in_x, i + 1, conds);
            }
            let none = self.none.clone();
            return self.emit(store, conds.to_vec(), none);
        }
        let mut c = conds.to_vec();
        c.push(holds(store, poly, *op)?);
        self.params(store, free, in_x, i + 1, &c)?;
        let mut c = conds.to_vec();
        c.push(holds(store, poly, negation(*op))?);
        let none = self.none.clone();
        self.emit(store, c, none)
    }
}

/// Σ cᵢ·xⁱ as one polynomial (`coefficientsSum`).
fn coefficients_sum(cs: &[MPoly]) -> MPoly {
    let mut acc = cs[0].clone();
    for (i, k) in cs.iter().enumerate().skip(1) {
        let mut terms = acc.terms.clone();
        for (kk, v) in k.terms.iter() {
            let mut e = exps(kk);
            e[0] += i as i64;
            terms.insert(key(&e), v.clone());
        }
        acc = MPoly {
            vars: acc.vars.clone(),
            terms,
        };
    }
    acc
}

/// The case tree of a problem with several parameters (`decideTree`).
pub fn decide_tree(store: &mut ExpressionStore, problem: &RelationProblem, atoms: &[ParamAtom]) -> Res<CellsResult> {
    let x = problem.targets[0].clone();
    let real = problem.domain == Domain::Real;
    let in_x: Vec<ParamAtom> = atoms.iter().filter(|a| degree_in(&a.poly, 0) > 0).cloned().collect();
    let free: Vec<ParamAtom> = atoms.iter().filter(|a| degree_in(&a.poly, 0) <= 0).cloned().collect();
    if in_x.len() > 1 {
        return Ok(CellsResult::Refused(format!(
            "{SEMIALGEBRAIC}: a conjunction of several relations in the target with several parameters"
        )));
    }
    let none = finite_set(std::slice::from_ref(&x), Vec::new())?;
    let all = if real {
        SolutionSet::Intervals {
            variables: vec![x.clone()],
            intervals: vec![iv(None, None, false)],
        }
    } else {
        SolutionSet::Cofinite {
            variables: vec![x.clone()],
            except: Vec::new(),
        }
    };
    let mut t = Tree {
        problem,
        x,
        real,
        vars: atoms[0].poly.vars.clone(),
        none,
        all,
        cases: Vec::new(),
        refusal: None,
    };
    t.params(store, &free, &in_x, 0, &[])?;
    Ok(match t.refusal {
        Some(r) => CellsResult::Refused(r),
        None => CellsResult::Cases(t.cases),
    })
}
