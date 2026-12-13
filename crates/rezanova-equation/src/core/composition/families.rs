// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Inequalities whose trig kernels share one non-affine argument u = φ(x) (sin eˣ > 1/2, sin √x ≥ 0, sin x² > 0):
//! `EQUATION-COMPOSITION1` (port of `composition/families.ts`).
//!
//! The line is cut where φ′ vanishes and where the trig-free atoms change truth, so φ is strictly monotone on every
//! piece J. On J the problem is a problem in t = φ(x) over the exact image φ(J) (ends by exact limits), decided by
//! the periodic engine of slice 4; its answer maps back through the inverse of φ on J. A periodic tail [a, b] + P·k
//! becomes an `interval-family` whose members φ⁻¹(a + P·k), φ⁻¹(b + P·k) are pairwise disjoint and ordered in k because
//! φ⁻¹ is strictly monotone and the components are disjoint modulo P.

use std::collections::BTreeMap;

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::decision::rational_form::Refusal;
use crate::core::execution::{Code, Res};
use crate::core::js_sort::js_sort_by;
use crate::core::representation::angles::expand_constant;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::{real_compare, real_sign};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, RelationProblem, relation_problem,
};
use crate::core::representation::solution_set::floor_exact;
use crate::core::representation::solution_set::{
    Endpoint, Interval, PointValue, SolutionSet, normalize_set, value_expression,
};

use super::derivative::derivative;
use super::limits::{End, Lim, limit};
use crate::core::generators::closed_form_set::{ClosedDecision, condition_operator, decide_closed_form};
use crate::core::generators::inversion::{Thrown, Z, ZeroResult, zeros_of_alone};
use crate::core::generators::lattice::replace_subexpressions;
use crate::core::generators::samples::sample_between;
use crate::core::generators::solve::rewrite_generators;
use crate::core::periodic::families::{full_line, has_trig};
use crate::core::periodic::inversion::{COMPOSITION, TRIG};

fn refuse<T>(detail: impl Into<String>) -> Z<T> {
    Err(Thrown::Refused(Refusal::new(COMPOSITION, detail)))
}

/// The trig kernels' common argument, when every trig kernel has the same non-affine one.
fn common_argument(store: &mut ExpressionStore, roots: &[ExprId], x: &str) -> Res<Option<ExprId>> {
    let mut u = None;
    for n in store.postorder(roots)? {
        let Node::Apply { func, arg } = store.node(n).clone() else {
            continue;
        };
        if !TRIG.contains(&func) || !store.free_symbols(&[arg])?.iter().any(|s| s == x) {
            continue;
        }
        if u.is_some_and(|v| v != arg) {
            return Ok(None);
        }
        u = Some(arg);
    }
    Ok(u)
}

fn dependent(store: &mut ExpressionStore, id: ExprId, x: &str) -> Res<bool> {
    Ok(store.free_symbols(&[id])?.iter().any(|s| s == x))
}

fn split_args(store: &mut ExpressionStore, args: &[ExprId], x: &str) -> Res<(Vec<ExprId>, Vec<ExprId>)> {
    let (mut dep, mut rest) = (Vec::new(), Vec::new());
    for &a in args {
        if dependent(store, a, x)? {
            dep.push(a);
        } else {
            rest.push(a);
        }
    }
    Ok((dep, rest))
}

/// The inverse of φ on a piece where it is strictly monotone: x with φ(x) = y, peeled layer by layer.
fn inverse(store: &mut ExpressionStore, phi: ExprId, x: &str, y: ExprId, sample: ExprId) -> Z<ExprId> {
    let (mut f, mut target) = (phi, y);
    loop {
        store.ctx.tick(1)?;
        match store.node(f).clone() {
            Node::Symbol(name) if name == x => return Ok(target),
            Node::Add(args) => {
                let (dep, rest) = split_args(store, &args, x)?;
                if dep.len() != 1 {
                    return refuse("the inverse of a sum with several variable terms");
                }
                let s = store.add(&rest)?;
                target = store.sub(target, s)?;
                f = dep[0];
            }
            Node::Mul(args) => {
                let (dep, rest) = split_args(store, &args, x)?;
                if dep.len() != 1 {
                    return refuse("the inverse of a product with several variable factors");
                }
                let m = store.mul(&rest)?;
                target = store.div(target, m)?;
                f = dep[0];
            }
            Node::Apply {
                func: func @ (Func::Exp | Func::Log),
                arg,
            } => {
                target = if func == Func::Exp {
                    store.log(target)?
                } else {
                    store.exp(target)?
                };
                f = arg;
            }
            Node::Pow { base, exponent } => {
                let Some(r) = store.number_value(exponent).cloned() else {
                    return refuse("the inverse of a variable power");
                };
                let inv = rational(&mut store.ctx, r.den.clone(), r.num.clone())?;
                let inv = store.number(inv)?;
                // ψ^{p/q} = y: with p even the sign of ψ on the piece decides ±.
                let root = store.pow(target, inv)?;
                target = if r.num.is_even() && {
                    let s = store.substitute(base, &BTreeMap::from([(x.to_string(), sample)]))?;
                    real_sign(store, s)? < 0
                } {
                    store.neg(root)?
                } else {
                    root
                };
                f = base;
            }
            _ => return refuse("an inverse through this function"),
        }
    }
}

fn id_of(store: &mut ExpressionStore, v: &PointValue) -> Res<ExprId> {
    value_expression(store, v)
}

fn holds_op(op: Op, s: i8) -> bool {
    match op {
        Op::Eq => s == 0,
        Op::Ne => s != 0,
        Op::Lt => s < 0,
        Op::Le => s <= 0,
        Op::Gt => s > 0,
        Op::Ge => s >= 0,
    }
}

#[derive(Clone, Copy)]
struct Atom {
    f: ExprId,
    op: Op,
}

/// Decides a problem whose trig kernels share one non-affine argument.
pub fn decide_interval_families(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<ClosedDecision> {
    match families_inner(store, problem) {
        Ok(d) => Ok(d),
        Err(Thrown::Refused(r)) => Ok(ClosedDecision::Refused(r)),
        Err(Thrown::Err(e)) => Err(e),
    }
}

struct Piece<'p> {
    x: &'p str,
    phi: ExprId,
    dphi: ExprId,
    t: &'p str,
    big_t: ExprId,
    k_name: &'p str,
    lifted: Vec<Atom>,
}

fn families_inner(store: &mut ExpressionStore, problem: &RelationProblem) -> Z<ClosedDecision> {
    let x = problem.targets[0].clone();
    let mut atoms = Vec::new();
    for r in &problem.relations {
        atoms.push(Atom {
            f: store.sub(r.lhs, r.rhs)?,
            op: r.op,
        });
    }
    for c in &problem.conditions {
        if c.kind == ConditionKind::InDomain {
            continue;
        }
        let f = match c.other {
            Some(o) => store.sub(c.expr, o)?,
            None => c.expr,
        };
        atoms.push(Atom {
            f,
            op: condition_operator(c.kind),
        });
    }
    let (mut trig_atoms, mut plain) = (Vec::new(), Vec::new());
    for a in &atoms {
        if has_trig(store, a.f, &x)? {
            trig_atoms.push(*a);
        }
    }
    for a in &atoms {
        if !has_trig(store, a.f, &x)? {
            plain.push(*a);
        }
    }
    let roots: Vec<ExprId> = trig_atoms.iter().map(|a| a.f).collect();
    let Some(phi) = common_argument(store, &roots, &x)? else {
        return refuse("trig kernels with different arguments");
    };
    let t = if x == "τ0" { "τ1" } else { "τ0" };
    let big_t = store.symbol(t)?;
    let k_name = if x == "k" { "n" } else { "k" };
    let mut lifted = Vec::with_capacity(trig_atoms.len());
    for a in &trig_atoms {
        let g = replace_subexpressions(store, a.f, &BTreeMap::from([(phi, big_t)]))?;
        if dependent(store, g, &x)? {
            return refuse("an atom that is not a function of the common argument");
        }
        lifted.push(Atom { f: g, op: a.op });
    }
    // Where the trig-free atoms hold (ℝ when there are none).
    let mut base = vec![full_line()];
    let mut isolated = Vec::new();
    if !plain.is_empty() {
        let mut relations = Vec::with_capacity(plain.len());
        for a in &plain {
            relations.push(Relation {
                op: a.op,
                lhs: a.f,
                rhs: store.integer(0)?,
            });
        }
        let p = relation_problem(store, ProblemInput::new(Domain::Real, relations, vec![x.clone()]))?;
        let set = match decide_closed_form(store, &p)? {
            ClosedDecision::Set(set) => set,
            other => return Ok(other),
        };
        let parts = match set {
            SolutionSet::Union(sets) => sets,
            s => vec![s],
        };
        base = Vec::new();
        for p in parts {
            match p {
                SolutionSet::Intervals { intervals, .. } => base.extend(intervals),
                SolutionSet::Finite { points, .. } => {
                    for q in points {
                        isolated.push(id_of(store, &q[0])?);
                    }
                }
                _ => return refuse("trig-free atoms that are not intervals"),
            }
        }
    }
    // Monotone pieces: cut where φ′ vanishes.
    let Some(dphi) = derivative(store, phi, &x)? else {
        return refuse("a common argument without a derivative");
    };
    let z = match zeros_of_alone(store, dphi, &x)? {
        ZeroResult::Zeros(z) if z.periodic.is_empty() && z.families.is_empty() && z.intervals.is_empty() => z,
        _ => return refuse("a common argument with infinitely many turning points"),
    };
    // φ′ may be undefined where φ is defined (x^{1/3} at 0, x^{2/3} at 0, which turns there): those points cut too.
    let mut turning = z.values;
    for n in store.postorder(&[dphi])? {
        let Node::Pow { base: b, exponent } = store.node(n).clone() else {
            continue;
        };
        let Some(e) = store.number_value(exponent).cloned() else {
            continue;
        };
        if (e.num.is_positive() && e.den.is_one()) || !dependent(store, b, &x)? {
            continue;
        }
        let w = match zeros_of_alone(store, b, &x)? {
            ZeroResult::Zeros(w) if w.periodic.is_empty() && w.families.is_empty() && w.intervals.is_empty() => w,
            _ => {
                return refuse("a common argument whose derivative is undefined at infinitely many points");
            }
        };
        for v in w.values {
            let mut known = false;
            for &c in &turning {
                if real_compare(store, c, v)? == 0 {
                    known = true;
                    break;
                }
            }
            if !known {
                turning.push(v);
            }
        }
    }
    let piece_ctx = Piece {
        x: &x,
        phi,
        dphi,
        t,
        big_t,
        k_name,
        lifted,
    };
    let mut out: Vec<SolutionSet> = Vec::new();
    let mut points = isolated;
    for iv in &base {
        let lo = match &iv.lo {
            Endpoint::Infinity(_) => None,
            Endpoint::Value(v) => Some(id_of(store, v)?),
        };
        let hi = match &iv.hi {
            Endpoint::Infinity(_) => None,
            Endpoint::Value(v) => Some(id_of(store, v)?),
        };
        let mut inside = Vec::new();
        for &c in &turning {
            let above = match lo {
                None => true,
                Some(l) => real_compare(store, l, c)? < 0,
            };
            if above
                && match hi {
                    None => true,
                    Some(h) => real_compare(store, c, h)? < 0,
                }
            {
                inside.push(c);
            }
        }
        js_sort_by(&mut inside, |&a, &b| Ok(real_compare(store, a, b)?.cmp(&0)))?;
        points.extend(inside.iter().copied());
        let mut cuts = vec![lo];
        cuts.extend(inside.iter().map(|&c| Some(c)));
        cuts.push(hi);
        for i in 0..cuts.len() - 1 {
            let (a, b) = (cuts[i], cuts[i + 1]);
            let a_closed = i == 0 && iv.lo_closed && a.is_some();
            let b_closed = i + 2 == cuts.len() && iv.hi_closed && b.is_some();
            out.extend(piece(store, &piece_ctx, a, b, a_closed, b_closed)?);
        }
    }
    // Isolated points and turning points: decided directly.
    let mut kept = Vec::new();
    for p in points {
        let mut ok = true;
        for a in &atoms {
            let e = store.substitute(a.f, &BTreeMap::from([(x.clone(), p)]))?;
            let sg = match real_sign(store, e) {
                Ok(s) => s,
                Err(e) if e.code == Code::InvalidInput => {
                    ok = false;
                    break;
                }
                Err(e) => return Err(e.into()),
            };
            if !holds_op(a.op, sg) {
                ok = false;
                break;
            }
        }
        if ok {
            kept.push(p);
        }
    }
    if !kept.is_empty() {
        out.push(SolutionSet::Finite {
            variables: vec![x.clone()],
            points: kept.into_iter().map(|p| vec![PointValue::Expression(p)]).collect(),
        });
    }
    if out.is_empty() {
        return Ok(ClosedDecision::Empty);
    }
    Ok(ClosedDecision::Set(if out.len() == 1 {
        out.remove(0)
    } else {
        SolutionSet::Union(out)
    }))
}

fn piece(
    store: &mut ExpressionStore,
    p: &Piece<'_>,
    a: Option<ExprId>,
    b: Option<ExprId>,
    a_closed: bool,
    b_closed: bool,
) -> Z<Vec<SolutionSet>> {
    let x = p.x;
    let sample = sample_between(store, a, b)?;
    let ds = store.substitute(p.dphi, &BTreeMap::from([(x.to_string(), sample)]))?;
    let increasing = real_sign(store, ds)? > 0;
    let la = limit(store, p.phi, x, a.map_or(End::Inf(-1), End::At), sample)?;
    let lb = limit(store, p.phi, x, b.map_or(End::Inf(1), End::At), sample)?;
    let (Some(la), Some(lb)) = (la, lb) else {
        return refuse("an image end without an exact limit");
    };
    // The image of J in t, with its ends ordered.
    let (ulo, uhi, lo_c, hi_c) = if increasing {
        (la, lb, a_closed, b_closed)
    } else {
        (lb, la, b_closed, a_closed)
    };
    let mut relations = Vec::new();
    for l in &p.lifted {
        relations.push(Relation {
            op: l.op,
            lhs: l.f,
            rhs: store.integer(0)?,
        });
    }
    if let Lim::V(v) = ulo {
        relations.push(Relation {
            op: if lo_c { Op::Ge } else { Op::Gt },
            lhs: p.big_t,
            rhs: v,
        });
    }
    if let Lim::V(v) = uhi {
        relations.push(Relation {
            op: if hi_c { Op::Le } else { Op::Lt },
            lhs: p.big_t,
            rhs: v,
        });
    }
    let problem = relation_problem(store, ProblemInput::new(Domain::Real, relations, vec![p.t.to_string()]))?;
    let leaf = rewrite_generators(store, &problem)?.1;
    let set = match decide_closed_form(store, &leaf)? {
        ClosedDecision::Refused(r) => return refuse(r.detail),
        ClosedDecision::Empty => return Ok(Vec::new()),
        ClosedDecision::Set(set) => set,
    };
    // Image ends that are limits at an unbounded end of J (eˣ → 0 as x → −∞): there φ⁻¹ is not defined, the x end is
    // ±∞.
    let mut limits: Vec<(ExprId, Endpoint)> = Vec::new();
    if let (Lim::V(v), None) = (la, a) {
        limits.push((v, Endpoint::Infinity(-1)));
    }
    if let (Lim::V(v), None) = (lb, b) {
        limits.push((v, Endpoint::Infinity(1)));
    }
    let set = normalize_set(store, &set, Domain::Real)?;
    let mut m = Mapper {
        x,
        phi: p.phi,
        sample,
        increasing,
        a,
        b,
        limits,
        k_name: p.k_name,
        result: Vec::new(),
    };
    m.visit(store, &set)?;
    Ok(m.result)
}

struct Mapper<'p> {
    x: &'p str,
    phi: ExprId,
    sample: ExprId,
    increasing: bool,
    a: Option<ExprId>,
    b: Option<ExprId>,
    limits: Vec<(ExprId, Endpoint)>,
    k_name: &'p str,
    result: Vec<SolutionSet>,
}

impl Mapper<'_> {
    fn at_limit(&self, store: &mut ExpressionStore, id: ExprId) -> Res<Option<Endpoint>> {
        for (v, e) in &self.limits {
            if real_compare(store, *v, id)? == 0 {
                return Ok(Some(e.clone()));
            }
        }
        Ok(None)
    }

    fn x_end(&self, store: &mut ExpressionStore, e: &Endpoint, lo_side: bool) -> Z<Endpoint> {
        if let Endpoint::Infinity(_) = e {
            // An unbounded image end comes from the matching end of J.
            let xe = if lo_side == self.increasing { self.a } else { self.b };
            return Ok(match xe {
                None => Endpoint::Infinity(if lo_side == self.increasing { -1 } else { 1 }),
                Some(xe) => Endpoint::Value(PointValue::Expression(xe)),
            });
        }
        let Endpoint::Value(v) = e else { unreachable!("finite") };
        let id = id_of(store, v)?;
        if let Some(lim) = self.at_limit(store, id)? {
            return Ok(lim);
        }
        Ok(Endpoint::Value(PointValue::Expression(inverse(
            store,
            self.phi,
            self.x,
            id,
            self.sample,
        )?)))
    }

    fn map_interval(&self, store: &mut ExpressionStore, iv: &Interval) -> Z<Interval> {
        let lo = self.x_end(store, &iv.lo, true)?;
        let hi = self.x_end(store, &iv.hi, false)?;
        Ok(if self.increasing {
            Interval {
                lo,
                hi,
                lo_closed: iv.lo_closed,
                hi_closed: iv.hi_closed,
            }
        } else {
            Interval {
                lo: hi,
                hi: lo,
                lo_closed: iv.hi_closed,
                hi_closed: iv.lo_closed,
            }
        })
    }

    fn occurrence(store: &mut ExpressionStore, e: ExprId, m: &BigInt, period: ExprId) -> Res<ExprId> {
        let mi = store.integer(m.clone())?;
        let p = store.mul(&[mi, period])?;
        let s = store.add(&[e, p])?;
        expand_constant(store, s)
    }

    fn visit(&mut self, store: &mut ExpressionStore, set: &SolutionSet) -> Z<()> {
        let x = self.x.to_string();
        match set {
            SolutionSet::Union(sets) => {
                for s in sets {
                    self.visit(store, s)?;
                }
                Ok(())
            }
            SolutionSet::Finite { points, .. } => {
                let mut out = Vec::with_capacity(points.len());
                for p in points {
                    let id = id_of(store, &p[0])?;
                    out.push(vec![PointValue::Expression(inverse(
                        store,
                        self.phi,
                        self.x,
                        id,
                        self.sample,
                    )?)]);
                }
                self.result.push(SolutionSet::Finite {
                    variables: vec![x],
                    points: out,
                });
                Ok(())
            }
            SolutionSet::Intervals { intervals, .. } => {
                // φ⁻¹ is monotone: the order of the intervals is kept, or reversed when φ decreases.
                let mut mapped = Vec::with_capacity(intervals.len());
                for iv in intervals {
                    mapped.push(self.map_interval(store, iv)?);
                }
                if !self.increasing {
                    mapped.reverse();
                }
                self.result.push(SolutionSet::Intervals {
                    variables: vec![x],
                    intervals: mapped,
                });
                Ok(())
            }
            SolutionSet::PeriodicSet(ps) => {
                let period = id_of(store, &ps.period)?;
                let range = &ps.range;
                let k = store.symbol(self.k_name)?;
                for c in &ps.components {
                    let (Endpoint::Value(clo), Endpoint::Value(chi)) = (&c.lo, &c.hi) else {
                        unreachable!("components are bounded")
                    };
                    let ca = id_of(store, clo)?;
                    let cb = id_of(store, chi)?;
                    // k-range of the occurrences inside the range (the range starts or ends at an occurrence).
                    let mut from = None;
                    let mut to = None;
                    if let Endpoint::Value(rl) = &range.lo {
                        let r = id_of(store, rl)?;
                        let d = store.sub(r, ca)?;
                        let q = store.div(d, period)?;
                        let (n, integer) = floor_exact(store, q)?;
                        from = Some(if integer { n } else { n + BigInt::ONE });
                    }
                    if let Endpoint::Value(rh) = &range.hi {
                        let r = id_of(store, rh)?;
                        let d = store.sub(r, cb)?;
                        let q = store.div(d, period)?;
                        to = Some(floor_exact(store, q)?.0);
                    }
                    // A member touching an image limit is mapped as an interval (its end goes to ±∞); the family
                    // starts after it.
                    let edge = |this: &mut Self, store: &mut ExpressionStore, m: &BigInt| -> Z<()> {
                        let lo = Self::occurrence(store, ca, m, period)?;
                        let hi = Self::occurrence(store, cb, m, period)?;
                        let iv = Interval {
                            lo: Endpoint::Value(PointValue::Expression(lo)),
                            hi: Endpoint::Value(PointValue::Expression(hi)),
                            lo_closed: c.lo_closed,
                            hi_closed: c.hi_closed,
                        };
                        let mapped = this.map_interval(store, &iv)?;
                        this.result.push(SolutionSet::Intervals {
                            variables: vec![this.x.to_string()],
                            intervals: vec![mapped],
                        });
                        Ok(())
                    };
                    if let Some(f) = from.clone() {
                        let o = Self::occurrence(store, ca, &f, period)?;
                        if self.at_limit(store, o)?.is_some() {
                            edge(self, store, &f)?;
                            from = Some(f + BigInt::ONE);
                        }
                    }
                    if let Some(tt) = to.clone() {
                        let o = Self::occurrence(store, cb, &tt, period)?;
                        if self.at_limit(store, o)?.is_some() {
                            edge(self, store, &tt)?;
                            to = Some(tt - BigInt::ONE);
                        }
                    }
                    if let (Some(f), Some(tt)) = (&from, &to)
                        && f > tt
                    {
                        continue;
                    }
                    let shift = from.clone().or_else(|| to.clone()).unwrap_or(BigInt::ZERO);
                    let member = |this: &Self, store: &mut ExpressionStore, e: ExprId| -> Z<ExprId> {
                        let o = Self::occurrence(store, e, &shift, period)?;
                        let pk = store.mul(&[period, k])?;
                        let s = store.add(&[o, pk])?;
                        inverse(store, this.phi, this.x, s, this.sample)
                    };
                    let range_from = from.as_ref().map(|_| BigInt::ZERO);
                    let range_to = to.as_ref().map(|t| t - &shift);
                    if ca == cb {
                        // Point components: a family of values in k.
                        let mut constraints = Vec::new();
                        if from.is_some() {
                            constraints.push(Condition::unary(ConditionKind::Nonnegative, k));
                        }
                        if let Some(t) = &to {
                            let ti = store.integer(t - &shift)?;
                            constraints.push(Condition::unary(ConditionKind::Nonnegative, store.sub(ti, k)?));
                        }
                        let value = member(self, store, ca)?;
                        self.result.push(SolutionSet::Periodic {
                            variables: vec![x.clone()],
                            values: vec![value],
                            integer_parameters: vec![self.k_name.to_string()],
                            constraints,
                        });
                        continue;
                    }
                    let lo = member(self, store, ca)?;
                    let hi = member(self, store, cb)?;
                    self.result.push(if self.increasing {
                        SolutionSet::IntervalFamily {
                            variables: vec![x.clone()],
                            parameter: self.k_name.to_string(),
                            from: range_from,
                            to: range_to,
                            lo,
                            hi,
                            lo_closed: c.lo_closed,
                            hi_closed: c.hi_closed,
                        }
                    } else {
                        SolutionSet::IntervalFamily {
                            variables: vec![x.clone()],
                            parameter: self.k_name.to_string(),
                            from: range_from,
                            to: range_to,
                            lo: hi,
                            hi: lo,
                            lo_closed: c.hi_closed,
                            hi_closed: c.lo_closed,
                        }
                    });
                }
                Ok(())
            }
            other => refuse(format!("a {} set in the common argument", other.kind())),
        }
    }
}
