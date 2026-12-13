// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One kernel of the target with parameters, over ℝ (port of `core/parameters/kernels.ts`, W0C-1 PORT4):
//! c₁·f(L) + c₀ op 0 with f ∈ {exp, log, sin, cos, |·|, u^{1/q}}, L = (α·x + β)/δ affine in x, and every coefficient a
//! polynomial (or quotient) in the parameters.
//!
//! The case tree splits, in order: the denominators (≠ 0); α (= 0 makes the relation free of x: its truth, possibly
//! transcendental, is the condition); the level coefficient a₁ (= 0: the domain of f(L) or ∅; for an order its sign
//! orients t = f(L) against τ = −a₀/a₁); the range of f at τ, through polynomial conditions on a₀, a₁ (τ > 0 ⇔
//! −a₀·a₁ > 0, |τ| < 1 ⇔ a₀² < a₁², τ = ±1 ⇔ a₀ ± a₁ = 0); and sign(α·δ), which orients intervals and fixes the period
//! 2π·|δ/α| of trig families. Equations and ≠ invert every kernel; inequalities invert the monotone ones (exp, log,
//! roots) and |·|.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::decision::rational_form::owners;
use crate::core::execution::Res;
use crate::core::insertion::InsertionMap;
use crate::core::parameters::cells::{CellsResult, ParamCase};
use crate::core::parameters::mpoly::{
    MPoly, add, coefficients_in, degree_in, exps, fraction_of, multiply, negate, scale, subtract, to_expression,
};
use crate::core::parameters::tree::{constant_sign, holds, truth};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node, is_symbol_name};
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{Endpoint, Interval, PeriodicSet, PointValue, SolutionSet, finite_set};

/// A set in L-space: values are expressions in the parameters.
#[derive(Clone)]
enum LSet {
    None,
    All,
    Points(Vec<ExprId>),
    Except(Vec<ExprId>),
    Intervals(Vec<(Option<ExprId>, Option<ExprId>, bool, bool)>),
    /// {ℓ₁ < … < ℓₖ} + 2πℤ.
    Family(Vec<ExprId>),
    /// The complement of a family.
    Arcs(Vec<ExprId>),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kernel {
    Exp,
    Log,
    Sin,
    Cos,
    Abs,
    Root,
}

fn refusal(detail: &str) -> CellsResult {
    CellsResult::Refused(format!("{}: {detail}", owners::PARAMETERS))
}

fn replace_node(store: &mut ExpressionStore, root: ExprId, target: ExprId, by: ExprId) -> Res<ExprId> {
    let mut mapped: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[root])? {
        let m = |c: &ExprId| mapped[c];
        let out = if n == target {
            by
        } else {
            match store.node(n).clone() {
                Node::Add(args) => {
                    let a: Vec<ExprId> = args.iter().map(m).collect();
                    store.add(&a)?
                }
                Node::Mul(args) => {
                    let a: Vec<ExprId> = args.iter().map(m).collect();
                    store.mul(&a)?
                }
                Node::Pow { base, exponent } => {
                    let (b, e) = (m(&base), m(&exponent));
                    store.pow(b, e)?
                }
                Node::Apply { func, arg } => {
                    let a = m(&arg);
                    store.apply(func, a)?
                }
                _ => n,
            }
        };
        mapped.insert(n, out);
    }
    Ok(mapped[&root])
}

fn group_op(group: &[i32]) -> Option<Op> {
    match group {
        [-1] => Some(Op::Lt),
        [0] => Some(Op::Eq),
        [1] => Some(Op::Gt),
        [-1, 0] => Some(Op::Le),
        [0, 1] => Some(Op::Ge),
        [-1, 1] => Some(Op::Ne),
        _ => None,
    }
}

/// One group of `bySign`: the conditions for it, or `None` when the known sign is outside it.
fn branch(
    store: &mut ExpressionStore,
    conds: &[Condition],
    g: &MPoly,
    group: &[i32],
    k: Option<i32>,
) -> Res<Option<Vec<Condition>>> {
    if let Some(k) = k {
        return Ok(group.contains(&k).then(|| conds.to_vec()));
    }
    let mut c = conds.to_vec();
    if let Some(op) = group_op(group) {
        c.push(holds(store, g, op)?);
    }
    Ok(Some(c))
}

struct K {
    x: String,
    op: Op,
    f: Kernel,
    q: BigInt,
    e: ExprId,
    a0: MPoly,
    a1: MPoly,
    alpha: MPoly,
    beta: MPoly,
    delta: MPoly,
    d: MPoly,
    alpha_e: ExprId,
    beta_e: ExprId,
    delta_e: ExprId,
    tau: ExprId,
    ordered: bool,
    none: SolutionSet,
    line: Interval,
    domain: LSet,
    cases: Vec<ParamCase>,
}

fn val(e: ExprId) -> PointValue {
    PointValue::Expression(e)
}

fn interval(lo: Option<ExprId>, hi: Option<ExprId>, lc: bool, hc: bool) -> LSet {
    LSet::Intervals(vec![(lo, hi, lc, hc)])
}

impl K {
    fn all(&self) -> SolutionSet {
        SolutionSet::Intervals {
            variables: vec![self.x.clone()],
            intervals: vec![self.line.clone()],
        }
    }

    fn emit(&mut self, conditions: Vec<Condition>, set: SolutionSet) {
        self.cases.push(ParamCase { conditions, set });
    }

    /// sign(τ − c) = sign((−a₀ − c·a₁)·a₁) (`tauVs`).
    fn tau_vs(&self, store: &mut ExpressionStore, c: i64) -> Res<MPoly> {
        let ctx = &mut store.ctx;
        let n = negate(ctx, &self.a0)?;
        let r = rational(ctx, BigInt::from(c), BigInt::ONE)?;
        let s = scale(ctx, &self.a1, &r)?;
        let d = subtract(ctx, &n, &s)?;
        multiply(ctx, &d, &self.a1)
    }

    fn x_of(&self, store: &mut ExpressionStore, l: ExprId) -> Res<ExprId> {
        let m = store.mul(&[self.delta_e, l])?;
        let s = store.sub(m, self.beta_e)?;
        store.div(s, self.alpha_e)
    }

    fn map_to_x(&mut self, store: &mut ExpressionStore, conds: Vec<Condition>, set: &LSet) -> Res<()> {
        let xs = vec![self.x.clone()];
        match set {
            LSet::None => {
                let none = self.none.clone();
                self.emit(conds, none);
                return Ok(());
            }
            LSet::All => {
                let all = self.all();
                self.emit(conds, all);
                return Ok(());
            }
            LSet::Points(values) => {
                let mut points = Vec::with_capacity(values.len());
                for v in values {
                    points.push(vec![val(self.x_of(store, *v)?)]);
                }
                let set = finite_set(&xs, points)?;
                self.emit(conds, set);
                return Ok(());
            }
            LSet::Except(values) => {
                let mut except = Vec::with_capacity(values.len());
                for v in values {
                    except.push(vec![val(self.x_of(store, *v)?)]);
                }
                self.emit(conds, SolutionSet::Cofinite { variables: xs, except });
                return Ok(());
            }
            _ => {}
        }
        let ad = multiply(&mut store.ctx, &self.alpha, &self.delta)?;
        let k = constant_sign(&ad);
        for (i, group) in [[1], [-1]].iter().enumerate() {
            let Some(c) = branch(store, &conds, &ad, group, k)? else {
                continue;
            };
            let up = i == 0;
            if let LSet::Intervals(list) = set {
                let mut ends = Vec::with_capacity(list.len());
                for (lo, hi, lc, hc) in list {
                    let a = match lo {
                        Some(l) => Some(val(self.x_of(store, *l)?)),
                        None => None,
                    };
                    let b = match hi {
                        Some(h) => Some(val(self.x_of(store, *h)?)),
                        None => None,
                    };
                    let (l, h, lcl, hcl) = if up { (a, b, *lc, *hc) } else { (b, a, *hc, *lc) };
                    ends.push(Interval {
                        lo_closed: l.is_some() && lcl,
                        hi_closed: h.is_some() && hcl,
                        lo: l.map_or(Endpoint::Infinity(-1), Endpoint::Value),
                        hi: h.map_or(Endpoint::Infinity(1), Endpoint::Value),
                    });
                }
                if !up {
                    ends.reverse();
                }
                self.emit(
                    c,
                    SolutionSet::Intervals {
                        variables: xs.clone(),
                        intervals: ends,
                    },
                );
                continue;
            }
            let (LSet::Family(values) | LSet::Arcs(values)) = set else {
                unreachable!("handled above")
            };
            let two = store.integer(BigInt::from(if up { 2i64 } else { -2 }))?;
            let pi = store.constant("pi")?;
            let ratio = store.div(self.delta_e, self.alpha_e)?;
            let period = store.mul(&[two, pi, ratio])?;
            let mut pts = Vec::with_capacity(values.len());
            for v in values {
                pts.push(self.x_of(store, *v)?);
            }
            let components: Vec<Interval> = if matches!(set, LSet::Family(_)) {
                pts.iter()
                    .map(|v| Interval {
                        lo: Endpoint::Value(val(*v)),
                        hi: Endpoint::Value(val(*v)),
                        lo_closed: true,
                        hi_closed: true,
                    })
                    .collect()
            } else {
                let mut out = Vec::with_capacity(values.len());
                for (j, v) in values.iter().enumerate() {
                    let next = if j + 1 < values.len() {
                        values[j + 1]
                    } else {
                        let two = store.integer(2u64)?;
                        let pi = store.constant("pi")?;
                        let m = store.mul(&[two, pi])?;
                        store.add(&[values[0], m])?
                    };
                    let (l, h) = if up {
                        let l = self.x_of(store, *v)?;
                        (l, self.x_of(store, next)?)
                    } else {
                        let l = self.x_of(store, next)?;
                        (l, self.x_of(store, *v)?)
                    };
                    out.push(Interval {
                        lo: Endpoint::Value(val(l)),
                        hi: Endpoint::Value(val(h)),
                        lo_closed: false,
                        hi_closed: false,
                    });
                }
                out
            };
            let line = self.line.clone();
            self.emit(
                c,
                SolutionSet::PeriodicSet(Box::new(PeriodicSet {
                    variables: xs.clone(),
                    period: val(period),
                    components,
                    range: line,
                })),
            );
        }
        Ok(())
    }

    // ---- inversion of f(L) rel τ ----

    fn invert(&mut self, store: &mut ExpressionStore, conds: Vec<Condition>, rel: Op) -> Res<()> {
        let closed = matches!(rel, Op::Le | Op::Ge);
        let below = matches!(rel, Op::Lt | Op::Le);
        let positive = self.tau_vs(store, 0)?;
        let tau = self.tau;
        match self.f {
            Kernel::Exp => {
                let l = store.log(tau)?;
                let k = constant_sign(&positive);
                for (i, group) in [&[1][..], &[-1, 0][..]].iter().enumerate() {
                    let Some(c) = branch(store, &conds, &positive, group, k)? else {
                        continue;
                    };
                    let set = if i == 1 {
                        if matches!(rel, Op::Ne | Op::Gt | Op::Ge) {
                            LSet::All
                        } else {
                            LSet::None
                        }
                    } else if rel == Op::Eq {
                        LSet::Points(vec![l])
                    } else if rel == Op::Ne {
                        LSet::Except(vec![l])
                    } else if below {
                        interval(None, Some(l), false, closed)
                    } else {
                        interval(Some(l), None, closed, false)
                    };
                    self.map_to_x(store, c, &set)?;
                }
                Ok(())
            }
            Kernel::Log => {
                let l = store.exp(tau)?;
                let z = store.integer(BigInt::ZERO)?;
                let set = if rel == Op::Eq {
                    LSet::Points(vec![l])
                } else if rel == Op::Ne {
                    LSet::Intervals(vec![(Some(z), Some(l), false, false), (Some(l), None, false, false)])
                } else if below {
                    interval(Some(z), Some(l), false, closed)
                } else {
                    interval(Some(l), None, closed, false)
                };
                self.map_to_x(store, conds, &set)
            }
            Kernel::Root => {
                let qe = store.integer(self.q.clone())?;
                let l = store.pow(tau, qe)?;
                let z = store.integer(BigInt::ZERO)?;
                if !self.q.is_even() {
                    let set = if rel == Op::Eq {
                        LSet::Points(vec![l])
                    } else if rel == Op::Ne {
                        LSet::Except(vec![l])
                    } else if below {
                        interval(None, Some(l), false, closed)
                    } else {
                        interval(Some(l), None, closed, false)
                    };
                    return self.map_to_x(store, conds, &set);
                }
                // Even root: t = L^{1/q} ≥ 0 on L ≥ 0.
                let k = constant_sign(&positive);
                for (i, group) in [[1], [0], [-1]].iter().enumerate() {
                    let Some(c) = branch(store, &conds, &positive, group, k)? else {
                        continue;
                    };
                    let sign = [1, 0, -1][i];
                    let set = if rel == Op::Eq {
                        if sign >= 0 { LSet::Points(vec![l]) } else { LSet::None }
                    } else if rel == Op::Ne {
                        if sign > 0 {
                            LSet::Intervals(vec![(Some(z), Some(l), true, false), (Some(l), None, false, false)])
                        } else if sign == 0 {
                            interval(Some(z), None, false, false)
                        } else {
                            self.domain.clone()
                        }
                    } else if below {
                        if sign > 0 {
                            interval(Some(z), Some(l), true, closed)
                        } else if sign == 0 && closed {
                            LSet::Points(vec![z])
                        } else {
                            LSet::None
                        }
                    } else if sign > 0 {
                        interval(Some(l), None, closed, false)
                    } else if sign == 0 {
                        interval(Some(z), None, closed, false)
                    } else {
                        self.domain.clone()
                    };
                    self.map_to_x(store, c, &set)?;
                }
                Ok(())
            }
            Kernel::Abs => {
                let m = store.neg(tau)?;
                let z = store.integer(BigInt::ZERO)?;
                let k = constant_sign(&positive);
                for (i, group) in [[1], [0], [-1]].iter().enumerate() {
                    let Some(c) = branch(store, &conds, &positive, group, k)? else {
                        continue;
                    };
                    let sign = [1, 0, -1][i];
                    let set = if rel == Op::Eq {
                        if sign > 0 {
                            LSet::Points(vec![m, tau])
                        } else if sign == 0 {
                            LSet::Points(vec![z])
                        } else {
                            LSet::None
                        }
                    } else if rel == Op::Ne {
                        if sign > 0 {
                            LSet::Except(vec![m, tau])
                        } else if sign == 0 {
                            LSet::Except(vec![z])
                        } else {
                            LSet::All
                        }
                    } else if below {
                        if sign > 0 {
                            interval(Some(m), Some(tau), closed, closed)
                        } else if sign == 0 && closed {
                            LSet::Points(vec![z])
                        } else {
                            LSet::None
                        }
                    } else if sign > 0 {
                        LSet::Intervals(vec![(None, Some(m), false, closed), (Some(tau), None, closed, false)])
                    } else if sign == 0 && !closed {
                        LSet::Except(vec![z])
                    } else {
                        LSet::All
                    };
                    self.map_to_x(store, c, &set)?;
                }
                Ok(())
            }
            Kernel::Sin | Kernel::Cos => {
                // sin, cos: = and ≠ only. |τ| < 1, τ = 1, τ = −1, |τ| > 1 partition the reals.
                let sin = self.f == Kernel::Sin;
                let pi = store.constant("pi")?;
                let h = store.fraction(1, 2)?;
                let half = store.mul(&[h, pi])?;
                let ctx = &mut store.ctx;
                let aa = multiply(ctx, &self.a0, &self.a0)?;
                let bb = multiply(ctx, &self.a1, &self.a1)?;
                let inside = subtract(ctx, &aa, &bb)?;
                let fam = |values: Vec<ExprId>| {
                    if rel == Op::Eq {
                        LSet::Family(values)
                    } else {
                        LSet::Arcs(values)
                    }
                };
                let outside = if rel == Op::Eq { LSet::None } else { LSet::All };
                let arc = store.apply(if sin { Func::Asin } else { Func::Acos }, tau)?;
                let k = constant_sign(&inside);
                for (i, group) in [[-1], [1]].iter().enumerate() {
                    let Some(c) = branch(store, &conds, &inside, group, k)? else {
                        continue;
                    };
                    let set = if i == 0 {
                        fam(if sin {
                            let other = store.sub(pi, arc)?;
                            vec![arc, other]
                        } else {
                            let n = store.neg(arc)?;
                            vec![n, arc]
                        })
                    } else {
                        outside.clone()
                    };
                    self.map_to_x(store, c, &set)?;
                }
                // τ = 1 ⇔ a₀ + a₁ = 0 and τ = −1 ⇔ a₀ − a₁ = 0 (given a₁ ≠ 0; each implies a₀² = a₁²).
                let g1 = add(&mut store.ctx, &self.a0, &self.a1)?;
                let v1 = if sin { half } else { store.integer(BigInt::ZERO)? };
                self.at(store, &conds, &g1, fam(vec![v1]))?;
                let g2 = subtract(&mut store.ctx, &self.a0, &self.a1)?;
                let v2 = if sin { store.neg(half)? } else { pi };
                self.at(store, &conds, &g2, fam(vec![v2]))
            }
        }
    }

    fn at(&mut self, store: &mut ExpressionStore, conds: &[Condition], g: &MPoly, set: LSet) -> Res<()> {
        if let Some(k) = constant_sign(g) {
            if k == 0 {
                self.map_to_x(store, conds.to_vec(), &set)?;
            }
            return Ok(());
        }
        let mut c = conds.to_vec();
        c.push(holds(store, g, Op::Eq)?);
        self.map_to_x(store, c, &set)
    }

    // ---- the tree ----

    fn level0(&mut self, store: &mut ExpressionStore, conds: &[Condition]) -> Res<()> {
        // a₁ = 0: the relation reads a₀ op 0; true gives the domain of the kernel.
        let a0 = self.a0.clone();
        let k = constant_sign(&a0);
        for (i, group) in [[0], [-1], [1]].iter().enumerate() {
            let Some(c) = branch(store, conds, &a0, group, k)? else {
                continue;
            };
            let sign = [0, -1, 1][i];
            if truth(self.op, sign) {
                let domain = self.domain.clone();
                self.map_to_x(store, c, &domain)?;
            } else {
                let none = self.none.clone();
                self.emit(c, none);
            }
        }
        Ok(())
    }

    fn leveled(&mut self, store: &mut ExpressionStore, conds: &[Condition]) -> Res<()> {
        let a1 = self.a1.clone();
        let groups: &[&[i32]] = if self.ordered {
            &[&[0], &[1], &[-1]]
        } else {
            &[&[0], &[-1, 1]]
        };
        let k = constant_sign(&a1);
        for (i, group) in groups.iter().enumerate() {
            let Some(c) = branch(store, conds, &a1, group, k)? else {
                continue;
            };
            if i == 0 {
                self.level0(store, &c)?;
                continue;
            }
            let flip = self.ordered && i == 2;
            let rel = if !self.ordered {
                self.op
            } else if flip {
                if self.op == Op::Lt { Op::Gt } else { Op::Ge }
            } else {
                self.op
            };
            self.invert(store, c, rel)?;
        }
        Ok(())
    }

    fn x_free(&mut self, store: &mut ExpressionStore, conds: &[Condition]) -> Res<()> {
        // α = 0: L = β/δ, so the relation does not involve the target.
        let zero = store.integer(BigInt::ZERO)?;
        let e0 = store.substitute(self.e, &BTreeMap::from([(self.x.clone(), zero)]))?;
        let rel_cond = match self.op {
            Op::Eq => {
                let z = store.integer(BigInt::ZERO)?;
                Condition::binary(ConditionKind::Equal, e0, z)
            }
            Op::Ne => Condition::unary(ConditionKind::Nonzero, e0),
            Op::Lt => Condition::unary(ConditionKind::Positive, store.neg(e0)?),
            _ => Condition::unary(ConditionKind::Nonnegative, store.neg(e0)?),
        };
        let neg_cond = match self.op {
            Op::Eq => Condition::unary(ConditionKind::Nonzero, e0),
            Op::Ne => {
                let z = store.integer(BigInt::ZERO)?;
                Condition::binary(ConditionKind::Equal, e0, z)
            }
            Op::Lt => Condition::unary(ConditionKind::Nonnegative, e0),
            _ => Condition::unary(ConditionKind::Positive, e0),
        };
        let bd = multiply(&mut store.ctx, &self.beta, &self.delta)?;
        let even_root = self.f == Kernel::Root && self.q.is_even();
        let domain_cond = if self.f == Kernel::Log {
            Some(holds(store, &bd, Op::Gt)?)
        } else if even_root {
            Some(holds(store, &bd, Op::Ge)?)
        } else {
            None
        };
        let known = if store.free_symbols(&[e0])?.is_empty() && (domain_cond.is_none() || constant_sign(&bd).is_some())
        {
            Some(exact_truth(store, e0, self.op)?)
        } else {
            None
        };
        let with_domain = |more: Condition| -> Vec<Condition> {
            let mut c = conds.to_vec();
            if let Some(d) = domain_cond {
                c.push(d);
            }
            c.push(more);
            c
        };
        if let Some(known) = known {
            let in_domain = domain_cond.is_none() || {
                let s = constant_sign(&bd).expect("known");
                if self.f == Kernel::Log { s > 0 } else { s >= 0 }
            };
            let set = if known && in_domain {
                self.all()
            } else {
                self.none.clone()
            };
            self.emit(conds.to_vec(), set);
            return Ok(());
        }
        let all = self.all();
        self.emit(with_domain(rel_cond), all);
        let none = self.none.clone();
        self.emit(with_domain(neg_cond), none);
        if domain_cond.is_some() {
            let mut c = conds.to_vec();
            c.push(holds(store, &bd, if self.f == Kernel::Log { Op::Le } else { Op::Lt })?);
            let none = self.none.clone();
            self.emit(c, none);
        }
        Ok(())
    }

    fn nonzero(&mut self, store: &mut ExpressionStore, i: usize, conds: &[Condition]) -> Res<()> {
        if i == 2 {
            let alpha = self.alpha.clone();
            let k = constant_sign(&alpha);
            for (j, group) in [&[0][..], &[-1, 1][..]].iter().enumerate() {
                let Some(c) = branch(store, conds, &alpha, group, k)? else {
                    continue;
                };
                if j == 0 {
                    self.x_free(store, &c)?;
                } else {
                    self.leveled(store, &c)?;
                }
            }
            return Ok(());
        }
        let g = if i == 0 { self.d.clone() } else { self.delta.clone() };
        let k = constant_sign(&g);
        for (j, group) in [&[-1, 1][..], &[0][..]].iter().enumerate() {
            let Some(c) = branch(store, conds, &g, group, k)? else {
                continue;
            };
            if j == 0 {
                self.nonzero(store, i + 1, &c)?;
            } else {
                let none = self.none.clone();
                self.emit(c, none);
            }
        }
        Ok(())
    }
}

/// The truth of e op 0 for a number-only expression, by certified sign (`exactTruth`).
fn exact_truth(store: &mut ExpressionStore, e: ExprId, op: Op) -> Res<bool> {
    Ok(truth(op, i32::from(real_sign(store, e)?)))
}

fn zero_of(vars: &[String]) -> MPoly {
    MPoly {
        vars: vars.to_vec(),
        terms: InsertionMap::new(),
    }
}

/// Whether `positive_lead` keeps `a` as it is (TypeScript compares the result with `a` by identity).
fn lead_positive(a: &MPoly) -> bool {
    let mut best: Option<Vec<i64>> = None;
    let mut c = None;
    for (k, v) in a.terms.iter() {
        let e = exps(k);
        let take = match &best {
            None => true,
            Some(b) => match e.iter().zip(b).position(|(x, y)| x != y) {
                Some(i) => e[i] > b[i],
                None => false,
            },
        };
        if take {
            best = Some(e);
            c = Some(v.num.is_negative());
        }
    }
    c != Some(true)
}

/// The case tree of one kernel of the target with parameters (`decideKernels`).
pub fn decide_kernels(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<CellsResult> {
    let x = problem.targets[0].clone();
    let params = &problem.parameters;
    if problem.domain != Domain::Real {
        return Ok(refusal(
            "kernels of the target with parameters over ℂ (follow-up ledger)",
        ));
    }
    if problem.relations.len() != 1 || !problem.conditions.is_empty() {
        return Ok(refusal(
            "a conjunction with a kernel of the target and parameters (follow-up ledger)",
        ));
    }
    let r = problem.relations[0];
    let e = store.sub(r.lhs, r.rhs)?;
    let op = r.op;
    // The kernel: one distinct function or root of the target, with the target nowhere else.
    let mut kernels: Vec<ExprId> = Vec::new();
    for n in store.postorder(&[e])? {
        match store.node(n).clone() {
            Node::Apply { func, arg } => {
                if store.free_symbols(&[arg])?.contains(&x) {
                    if !matches!(func, Func::Exp | Func::Log | Func::Sin | Func::Cos | Func::Abs) {
                        return Ok(refusal(&format!(
                            "{} of the target with parameters (follow-up ledger)",
                            func.name()
                        )));
                    }
                    if !kernels.contains(&n) {
                        kernels.push(n);
                    }
                }
            }
            Node::Pow { base, exponent } => {
                if store.free_symbols(&[exponent])?.contains(&x) {
                    return Ok(refusal("the target in an exponent with parameters (follow-up ledger)"));
                }
                if store.free_symbols(&[base])?.contains(&x)
                    && let Some(ev) = store.number_value(exponent).cloned()
                    && !ev.den.is_one()
                {
                    if !ev.num.is_one() {
                        return Ok(refusal(
                            "a non-unit rational power of the target with parameters (follow-up ledger)",
                        ));
                    }
                    if !kernels.contains(&n) {
                        kernels.push(n);
                    }
                }
            }
            _ => {}
        }
    }
    if kernels.len() != 1 {
        return Ok(refusal(
            "mixed or nested kernels of the target with parameters (follow-up ledger)",
        ));
    }
    let kk = kernels[0];
    let (f, q, lid) = match store.node(kk).clone() {
        Node::Apply { func, arg } => (
            match func {
                Func::Exp => Kernel::Exp,
                Func::Log => Kernel::Log,
                Func::Sin => Kernel::Sin,
                Func::Cos => Kernel::Cos,
                _ => Kernel::Abs,
            },
            BigInt::ONE,
            arg,
        ),
        Node::Pow { base, exponent } => (
            Kernel::Root,
            store.number_value(exponent).expect("a rational exponent").den.clone(),
            base,
        ),
        _ => unreachable!("a kernel"),
    };
    let mut t = "t".to_string();
    let mut i = 1;
    while !is_symbol_name(&t) || store.free_symbols(&[e])?.contains(&t) || t == x || params.contains(&t) {
        t = format!("t{i}");
        i += 1;
    }
    let ts = store.symbol(&t)?;
    let replaced = replace_node(store, e, kk, ts)?;
    let mut level_vars = vec![t.clone()];
    level_vars.extend(params.iter().cloned());
    let Some(level) = fraction_of(store, replaced, &level_vars)? else {
        return Ok(refusal(
            "the target outside its kernel with parameters (mixed kernels, follow-up ledger)",
        ));
    };
    if degree_in(&level.den, 0) > 0 || degree_in(&level.num, 0) > 1 {
        return Ok(refusal(
            "a kernel level of degree ≥ 2 with parameters (follow-up ledger)",
        ));
    }
    let mut arg_vars = vec![x.clone()];
    arg_vars.extend(params.iter().cloned());
    let arg = fraction_of(store, lid, &arg_vars)?;
    let Some(arg) = arg.filter(|a| degree_in(&a.den, 0) <= 0 && degree_in(&a.num, 0) <= 1) else {
        return Ok(refusal(
            "a kernel argument that is not affine in the target (follow-up ledger)",
        ));
    };
    if matches!(f, Kernel::Sin | Kernel::Cos) && !op.is_equality() {
        return Ok(refusal("sin/cos inequalities with parameters (follow-up ledger)"));
    }
    let lc = coefficients_in(&level.num, 0);
    let c0 = lc.first().cloned().unwrap_or_else(|| zero_of(&level.num.vars));
    let a = lc.get(1).cloned().unwrap_or_else(|| zero_of(&level.num.vars));
    let d = level.den.clone();
    let ac = coefficients_in(&arg.num, 0);
    let beta = ac.first().cloned().unwrap_or_else(|| zero_of(&arg.num.vars));
    let alpha = ac.get(1).cloned().unwrap_or_else(|| zero_of(&arg.num.vars));
    let delta = arg.den.clone();
    let ordered = matches!(op, Op::Lt | Op::Le);
    let a1 = if ordered { multiply(&mut store.ctx, &a, &d)? } else { a };
    let a0 = if ordered {
        multiply(&mut store.ctx, &c0, &d)?
    } else {
        c0
    };
    let alpha_e = to_expression(store, &alpha)?;
    let beta_e = to_expression(store, &beta)?;
    let delta_e = to_expression(store, &delta)?;
    // τ = −a₀/a₁ as one fraction over a denominator with a positive leading coefficient: (I + c)/c, never −(−I − c)/c
    // (TIDY1 step 1a; the same value by a ring identity).
    let keep = lead_positive(&a1);
    // `positiveLead` negates (charging the context) when it does not keep a₁; its result is discarded.
    if !keep {
        negate(&mut store.ctx, &a1)?;
    }
    let (tau_num, tau_den) = if keep {
        (negate(&mut store.ctx, &a0)?, a1.clone())
    } else {
        (a0.clone(), negate(&mut store.ctx, &a1)?)
    };
    let tn = to_expression(store, &tau_num)?;
    let td = to_expression(store, &tau_den)?;
    let tau = store.div(tn, td)?;
    let none = finite_set(std::slice::from_ref(&x), Vec::new())?;
    let line = Interval {
        lo: Endpoint::Infinity(-1),
        hi: Endpoint::Infinity(1),
        lo_closed: false,
        hi_closed: false,
    };
    let domain = if f == Kernel::Log {
        LSet::Intervals(vec![(Some(store.integer(BigInt::ZERO)?), None, false, false)])
    } else if f == Kernel::Root && q.is_even() {
        LSet::Intervals(vec![(Some(store.integer(BigInt::ZERO)?), None, true, false)])
    } else {
        LSet::All
    };
    let mut k = K {
        x,
        op,
        f,
        q,
        e,
        a0,
        a1,
        alpha,
        beta,
        delta,
        d,
        alpha_e,
        beta_e,
        delta_e,
        tau,
        ordered,
        none,
        line,
        domain,
        cases: Vec::new(),
    };
    k.nonzero(store, 0, &[])?;
    store.ctx.tick(1)?;
    Ok(CellsResult::Cases(k.cases))
}
