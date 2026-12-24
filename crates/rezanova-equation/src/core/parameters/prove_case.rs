// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! One case of a list, proven for every value of the letters it holds at (EQUATION-CHECK1 part 3,
//! `docs/architecture/equation/check1-spec.md` §6), where the unknown x occurs
//! - in one equation or inequality of degree 2 or less, beside excluded values;
//! - in a product of such factors that is zero; or
//! - in one exponential or logarithm of a linear expression, in one equation.
//!
//! The case's own conditions give the degree and the signs. Then:
//! - a·x² + b·x + c with a ≠ 0 has exactly the zeros e and f when e + f = −b/a and e·f = c/a: it is then
//!   a·(x − e)·(x − f), which leaves no room for another, over ℝ and over ℂ. One zero is e = f, and over ℝ there is
//!   none when b² − 4ac < 0;
//! - a product is zero exactly where one of its factors is: every factor's zeros are claimed, and nothing else;
//! - A·e^L + B = 0 with A ≠ 0 and L = (α·x + β)/δ, α ≠ 0, has exactly one solution when −B/A > 0, where L is its
//!   logarithm, and none otherwise. A·ln L + B = 0 has exactly one, where L = e^(−B/A).
//!
//! Over ℂ an equation may have any degree, and its answer may name "every root of" a polynomial (`prove_roots.rs`).
//!
//! `false` proves nothing: such a case is tested at a point instead.

use std::cell::Cell;
use std::collections::BTreeMap;

use crate::core::decision::rules::domain_bases;
use crate::core::execution::Res;
use crate::core::generators::normal_form::expressions_of;
use crate::core::parameters::mpoly::{MPoly, coefficients_in, degree_in, fraction_of, to_expression};
use crate::core::parameters::product::product_factors;
use crate::core::parameters::prove_roots::zeros_are;
use crate::core::parameters::prover::{Held, can_hold};
use crate::core::parameters::signs::zero_factors;
use crate::core::parameters::specialize::{ParamAtom, parametric_atoms, target_in_kernel};
use crate::core::parameters::surd::{Under, Value};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::relation::{Condition, ConditionKind, Domain, Op, RelationProblem};
use crate::core::representation::solution_set::{Case, Endpoint, Interval, PointValue, SolutionSet, value_expression};

/// A polynomial in the unknown: its coefficients, constant first.
type Coefficients = Vec<ExprId>;

/// What the unknown's row says, read once for all the cases.
pub enum Shape {
    /// One polynomial compared with zero: of degree 2 or less, or an equation of any degree over ℂ.
    Polynomial {
        /// The polynomial; empty when every value satisfies the row.
        p: Coefficients,
        /// `Eq`, `Lt` or `Le`.
        op: Op,
        /// Polynomials that must not be zero.
        excluded: Vec<Coefficients>,
        /// Comparisons with zero without the unknown.
        beside: Vec<(ExprId, Op)>,
    },
    /// A product of polynomials of degree 2 or less is zero.
    Product(Vec<Coefficients>),
    /// A·K + B = 0 with K one exponential or logarithm of (α·x + β)/δ.
    Kernel(Box<Kernel>),
}

/// A·K + B = 0 with K = func((α·x + β)/δ).
pub struct Kernel {
    func: Func,
    a: ExprId,
    b: ExprId,
    alpha: ExprId,
    beta: ExprId,
    delta: ExprId,
    /// (α·x + β)/δ as it is written.
    arg: ExprId,
    /// The left side minus the right side, as it is written and with K named.
    whole: ExprId,
    opened: ExprId,
}

fn expressions(store: &mut ExpressionStore, list: &[MPoly]) -> Res<Coefficients> {
    list.iter().map(|p| to_expression(store, p)).collect()
}

/// The shape of `problem`, or `None` when no proof here is for it.
pub fn shape_of(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<Shape>> {
    if problem.targets.len() != 1
        || !(problem.formulas.is_empty() && problem.constraints.is_empty() && problem.generators.is_empty())
    {
        return Ok(None);
    }
    if target_in_kernel(store, problem)? {
        return kernel_shape(store, problem);
    }
    if let Some(factors) = product_shape(store, problem)? {
        return Ok(Some(Shape::Product(factors)));
    }
    let Ok((_, atoms)) = parametric_atoms(store, problem)? else {
        return Ok(None);
    };
    let (free, atoms): (Vec<&ParamAtom>, Vec<&ParamAtom>) =
        atoms.iter().partition(|a| a.op != Op::Ne && degree_in(&a.poly, 0) <= 0);
    let mut beside = Vec::with_capacity(free.len());
    for a in free {
        beside.push((to_expression(store, &a.poly)?, a.op));
    }
    let (own, not): (Vec<&ParamAtom>, Vec<&ParamAtom>) = atoms.iter().partition(|a| a.op != Op::Ne);
    let (p, op) = match own.as_slice() {
        [] => (Vec::new(), Op::Eq),
        [a] if matches!(a.op, Op::Eq | Op::Lt | Op::Le) => (coefficients_in(&a.poly, 0), a.op),
        _ => return Ok(None),
    };
    let not: Vec<Vec<MPoly>> = not.iter().map(|a| coefficients_in(&a.poly, 0)).collect();
    let any_degree = problem.domain == Domain::Complex && op == Op::Eq;
    if !any_degree && (p.len() > 3 || not.iter().any(|q| q.len() > 3)) {
        return Ok(None);
    }
    let p = expressions(store, &p)?;
    let excluded = not.iter().map(|q| expressions(store, q)).collect::<Res<_>>()?;
    Ok(Some(Shape::Polynomial {
        p,
        op,
        excluded,
        beside,
    }))
}

/// The factors of a product that is zero, read one by one: multiplied out, a product with many letters is large.
fn product_shape(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<Vec<Coefficients>>> {
    let Some(factors) = product_factors(store, problem)? else {
        return Ok(None);
    };
    if !domain_bases(store, &expressions_of(problem))?.is_empty() {
        return Ok(None);
    }
    let mut vars = problem.targets.clone();
    vars.extend(problem.parameters.iter().cloned());
    let mut out = Vec::with_capacity(factors.len());
    for f in factors {
        let Some(f) = fraction_of(store, f, &vars)? else {
            return Ok(None);
        };
        let c = coefficients_in(&f.num, 0);
        if c.len() > 3 {
            return Ok(None);
        }
        out.push(expressions(store, &c)?);
    }
    Ok(Some(out))
}

/// The name of the exponential or logarithm: a letter no one can type.
const NAMED: &str = "ᛚ";

fn kernel_shape(store: &mut ExpressionStore, problem: &RelationProblem) -> Res<Option<Shape>> {
    let [r] = problem.relations.as_slice() else {
        return Ok(None);
    };
    if r.op != Op::Eq || problem.domain != Domain::Real || !problem.conditions.is_empty() {
        return Ok(None);
    }
    let x = &problem.targets[0];
    let whole = store.sub(r.lhs, r.rhs)?;
    let mut kernel = None;
    for n in store.postorder(&[whole])? {
        if let Node::Apply { func, arg } = store.node(n).clone()
            && store.free_symbols(&[arg])?.contains(x)
        {
            if !matches!(func, Func::Exp | Func::Log) || kernel.is_some() {
                return Ok(None);
            }
            kernel = Some((func, arg, n));
        }
    }
    let Some((func, arg, k)) = kernel else {
        return Ok(None);
    };
    let name = store.symbol(NAMED)?;
    let opened = store.replace(whole, &BTreeMap::from([(k, name)]))?;
    // Without x beside the kernel, and linear in the kernel.
    let mut vars = vec![NAMED.to_string()];
    vars.extend(problem.parameters.iter().cloned());
    let Some(f) = fraction_of(store, opened, &vars)? else {
        return Ok(None);
    };
    vars[0] = x.clone();
    let Some(l) = fraction_of(store, arg, &vars)? else {
        return Ok(None);
    };
    let (in_k, in_x) = (coefficients_in(&f.num, 0), coefficients_in(&l.num, 0));
    let free = |p: &MPoly| coefficients_in(p, 0).len() <= 1;
    if in_k.len() != 2 || in_x.len() != 2 || !free(&f.den) || !free(&l.den) {
        return Ok(None);
    }
    Ok(Some(Shape::Kernel(Box::new(Kernel {
        func,
        a: to_expression(store, &in_k[1])?,
        b: to_expression(store, &in_k[0])?,
        alpha: to_expression(store, &in_x[1])?,
        beta: to_expression(store, &in_x[0])?,
        delta: to_expression(store, &l.den)?,
        arg,
        whole,
        opened,
    }))))
}

/// One end of a claimed interval, and whether it belongs.
type End = (Option<ExprId>, bool);

/// A claimed set, in the shapes a proof can compare.
enum Claim {
    Points(Vec<ExprId>),
    /// Every value but these.
    AllBut(Vec<ExprId>),
    Intervals(Vec<(End, End)>),
    /// Every root of each polynomial in the unknown, and single values.
    Roots(Vec<Coefficients>, Vec<ExprId>),
}

impl Claim {
    fn of(store: &mut ExpressionStore, problem: &RelationProblem, set: &SolutionSet) -> Res<Option<Claim>> {
        Ok(match set {
            SolutionSet::RootSet { poly, .. } => {
                let mut vars = problem.targets.clone();
                vars.extend(problem.parameters.iter().cloned());
                let Some(f) = fraction_of(store, *poly, &vars)?.filter(|f| degree_in(&f.den, 0) <= 0) else {
                    return Ok(None);
                };
                let c = expressions(store, &coefficients_in(&f.num, 0))?;
                Some(Claim::Roots(vec![c], Vec::new()))
            }
            SolutionSet::Union(sets) => {
                let (mut polys, mut points) = (Vec::new(), Vec::new());
                for s in sets {
                    match Claim::of(store, problem, s)? {
                        Some(Claim::Roots(p, v)) => {
                            polys.extend(p);
                            points.extend(v);
                        }
                        Some(Claim::Points(v)) => points.extend(v),
                        _ => return Ok(None),
                    }
                }
                Some(if polys.is_empty() {
                    Claim::Points(points)
                } else {
                    Claim::Roots(polys, points)
                })
            }
            SolutionSet::Finite { points, .. } => values(store, points)?.map(Claim::Points),
            SolutionSet::Cofinite { except, .. } => values(store, except)?.map(Claim::AllBut),
            SolutionSet::Intervals { intervals, .. } => {
                let mut out = Vec::with_capacity(intervals.len());
                for i in intervals {
                    let Some(ends) = ends(store, i)? else {
                        return Ok(None);
                    };
                    out.push(ends);
                }
                Some(match out.as_slice() {
                    [] => Claim::Points(Vec::new()),
                    [((None, _), (None, _))] => Claim::AllBut(Vec::new()),
                    [((None, _), (Some(e), false)), ((Some(f), false), (None, _))] if e == f => Claim::AllBut(vec![*e]),
                    _ => Claim::Intervals(out),
                })
            }
            _ => None,
        })
    }

    fn is_nothing(&self) -> bool {
        matches!(self, Claim::Points(p) if p.is_empty())
    }

    /// Every value it names.
    fn named(&self) -> Vec<ExprId> {
        match self {
            Claim::Points(p) | Claim::AllBut(p) | Claim::Roots(_, p) => p.clone(),
            Claim::Intervals(list) => list.iter().flat_map(|(l, h)| [l.0, h.0]).flatten().collect(),
        }
    }
}

fn values(store: &mut ExpressionStore, points: &[Vec<PointValue>]) -> Res<Option<Vec<ExprId>>> {
    let mut out = Vec::with_capacity(points.len());
    for p in points {
        let [v] = p.as_slice() else {
            return Ok(None);
        };
        let Some(e) = value(store, v)? else {
            return Ok(None);
        };
        out.push(e);
    }
    Ok(Some(out))
}

fn value(store: &mut ExpressionStore, v: &PointValue) -> Res<Option<ExprId>> {
    Ok(match v {
        PointValue::Root(_) => None,
        PointValue::Algebraic { form: Some(f), .. } => Some(*f),
        v => Some(value_expression(store, v)?),
    })
}

/// `None` when an end is not a value read here; a line's two infinities are (−∞, +∞), as every set has them.
fn ends(store: &mut ExpressionStore, i: &Interval) -> Res<Option<(End, End)>> {
    let mut out = Vec::with_capacity(2);
    for (e, closed) in [(&i.lo, i.lo_closed), (&i.hi, i.hi_closed)] {
        out.push(match e {
            Endpoint::Infinity(_) => (None, false),
            Endpoint::Value(v) => match value(store, v)? {
                Some(e) => (Some(e), closed),
                None => return Ok(None),
            },
        });
    }
    Ok(Some((out[0], out[1])))
}

/// The excluded polynomials as the case leaves them.
enum Excluded {
    /// One is zero everywhere: no value is allowed.
    Everything,
    /// Those that can be zero somewhere, or everywhere where that is not decided.
    These(Vec<Coefficients>),
}

/// How often one case may be split by a sign its conditions leave open.
const SPLITS: usize = 2;

/// Whether `case` is right wherever its conditions hold, or they never do.
pub fn prove(store: &mut ExpressionStore, problem: &RelationProblem, shape: &Shape, case: &Case) -> Res<bool> {
    match Claim::of(store, problem, &case.set)? {
        Some(claim) => under(store, problem, shape, &claim, &case.conditions, SPLITS),
        None => Ok(false),
    }
}

/// [`prove`] under `conditions`. Where they leave a sign open that the proof needs, as in "c ≥ 0: no solution of
/// c < 0", each sign is a case of its own.
fn under(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    shape: &Shape,
    claim: &Claim,
    conditions: &[Condition],
    splits: usize,
) -> Res<bool> {
    let proof = Proof {
        case: Under::new(conditions, problem.domain, &problem.parameters),
        open: Cell::new(None),
    };
    if proof.right(store, problem, shape, claim)? {
        return Ok(true);
    }
    // A product that is zero: one of its factors is.
    for (i, c) in conditions.iter().enumerate() {
        let Some(factors) = zero_factors(store, c)?.filter(|_| splits > 0) else {
            continue;
        };
        for f in factors {
            let mut with = conditions.to_vec();
            with[i] = Condition::binary(ConditionKind::Equal, f, store.integer(0)?);
            if !under(store, problem, shape, claim, &with, splits - 1)? {
                return Ok(matches!(can_hold(store, conditions, problem.domain)?, Held::Never));
            }
        }
        return Ok(true);
    }
    if let (Some(e), true) = (proof.open.get(), splits > 0) {
        let mut all = true;
        for kind in [ConditionKind::Equal, ConditionKind::Positive, ConditionKind::Nonzero] {
            let more = match (kind, problem.domain) {
                (ConditionKind::Equal, _) => Condition::binary(kind, e, store.integer(0)?),
                (ConditionKind::Positive, Domain::Real) => Condition::unary(kind, e),
                // The third sign.
                (_, Domain::Real) => Condition::unary(ConditionKind::Positive, store.neg(e)?),
                (ConditionKind::Nonzero, Domain::Complex) => Condition::unary(kind, e),
                (_, Domain::Complex) => continue,
            };
            let mut with = conditions.to_vec();
            with.push(more);
            if !under(store, problem, shape, claim, &with, splits - 1)? {
                all = false;
                break;
            }
        }
        if all {
            return Ok(true);
        }
    }
    Ok(matches!(can_hold(store, conditions, problem.domain)?, Held::Never))
}
struct Proof<'a> {
    case: Under<'a>,
    /// The first expression whose sign the proof needed and the conditions leave open.
    open: Cell<Option<ExprId>>,
}

impl Proof<'_> {
    fn left_open(&self, e: ExprId) {
        if self.open.get().is_none() {
            self.open.set(Some(e));
        }
    }

    /// Whether the claim is right in the case, its values defined.
    fn right(&self, store: &mut ExpressionStore, problem: &RelationProblem, shape: &Shape, claim: &Claim) -> Res<bool> {
        for e in claim.named() {
            if self.case.defined(store, e)? != Some(true) {
                return Ok(false);
            }
        }
        match shape {
            Shape::Kernel(k) => self.kernel(store, k, &problem.targets[0], claim),
            Shape::Product(factors) => self.product(store, factors, claim),
            Shape::Polynomial {
                p,
                op,
                excluded,
                beside,
            } => {
                for (e, op) in beside {
                    match self.truth(store, *e, *op)? {
                        Some(true) => {}
                        Some(false) => return Ok(claim.is_nothing()),
                        None => return Ok(false),
                    }
                }
                let excluded = match self.excluded(store, excluded)? {
                    Excluded::Everything => return Ok(claim.is_nothing()),
                    Excluded::These(list) => list,
                };
                let Some(p) = self.leading(store, p)? else {
                    return Ok(false);
                };
                match op {
                    Op::Eq => self.equation(store, &p, &excluded, claim),
                    _ => self.inequality(store, &p, *op == Op::Le, &excluded, claim),
                }
            }
        }
    }

    /// Whether e op 0 is true or false everywhere in the case.
    fn truth(&self, store: &mut ExpressionStore, e: ExprId, op: Op) -> Res<Option<bool>> {
        use ConditionKind::{Equal, Nonnegative, Nonzero, Positive};
        let minus = store.neg(e)?;
        let (yes, no) = match op {
            Op::Eq => ((Equal, e), (Nonzero, e)),
            Op::Ne => ((Nonzero, e), (Equal, e)),
            Op::Lt => ((Positive, minus), (Nonnegative, e)),
            Op::Le => ((Nonnegative, minus), (Positive, e)),
            Op::Gt => ((Positive, e), (Nonnegative, minus)),
            Op::Ge => ((Nonnegative, e), (Positive, minus)),
        };
        if self.case.is(store, yes.0, yes.1)? {
            return Ok(Some(true));
        }
        if self.case.is(store, no.0, no.1)? {
            return Ok(Some(false));
        }
        self.left_open(e);
        Ok(None)
    }

    /// c₀ + c₁·x + … at x = e.
    fn at(&self, store: &mut ExpressionStore, p: &[ExprId], e: ExprId) -> Res<ExprId> {
        let mut terms = Vec::with_capacity(p.len());
        for (i, c) in p.iter().enumerate() {
            // The constant term as it is: e⁰ has no value where e = 0.
            terms.push(if i == 0 {
                *c
            } else {
                let k = store.integer(i as u64)?;
                let power = store.pow(e, k)?;
                store.mul(&[*c, power])?
            });
        }
        store.add(&terms)
    }

    /// Whether p(e) = 0 in the case.
    fn root(&self, store: &mut ExpressionStore, p: &[ExprId], e: ExprId) -> Res<bool> {
        let v = self.at(store, p, e)?;
        self.case.zero(store, v)
    }

    /// The coefficients up to one that is not zero in the case; `None` when that is not decided for one.
    fn leading(&self, store: &mut ExpressionStore, p: &[ExprId]) -> Res<Option<Coefficients>> {
        let mut c = p.to_vec();
        while let Some(&top) = c.last() {
            if self.case.is(store, ConditionKind::Nonzero, top)? {
                break;
            }
            if !self.case.is(store, ConditionKind::Equal, top)? {
                self.left_open(top);
                return Ok(None);
            }
            c.pop();
        }
        Ok(Some(c))
    }

    fn excluded(&self, store: &mut ExpressionStore, list: &[Coefficients]) -> Res<Excluded> {
        let mut out = Vec::with_capacity(list.len());
        for q in list {
            match self.leading(store, q)? {
                Some(c) if c.is_empty() => return Ok(Excluded::Everything),
                Some(c) if c.len() == 1 => {}
                Some(c) => out.push(c),
                None => out.push(q.clone()),
            }
        }
        Ok(Excluded::These(out))
    }

    /// Whether e is allowed (`Some(true)`) or excluded (`Some(false)`) everywhere in the case.
    fn allowed(&self, store: &mut ExpressionStore, excluded: &[Coefficients], e: ExprId) -> Res<Option<bool>> {
        let mut all = true;
        for q in excluded {
            let v = self.at(store, q, e)?;
            if self.case.zero(store, v)? {
                return Ok(Some(false));
            }
            all = all && self.case.nonzero(store, v)?;
        }
        Ok(all.then_some(true))
    }

    /// b² − 4ac.
    fn discriminant(&self, store: &mut ExpressionStore, p: &[ExprId]) -> Res<ExprId> {
        let (two, four) = (store.integer(2)?, store.integer(-4)?);
        let square = store.pow(p[1], two)?;
        let product = store.mul(&[four, p[2], p[0]])?;
        store.add(&[square, product])
    }

    /// Whether a·x² + b·x + c = a·(x − e)·(x − f) in the case.
    fn factors(&self, store: &mut ExpressionStore, p: &[ExprId], e: ExprId, f: ExprId) -> Res<bool> {
        let sum = store.add(&[e, f])?;
        let sum = store.mul(&[p[2], sum])?;
        let sum = store.add(&[sum, p[1]])?;
        if !self.case.zero(store, sum)? {
            return Ok(false);
        }
        let product = store.mul(&[p[2], e, f])?;
        let product = store.sub(product, p[0])?;
        self.case.zero(store, product)
    }

    /// Whether p, of degree 1 or 2 in the case, has exactly the zeros `e` (one, or two, or none).
    fn zeros(&self, store: &mut ExpressionStore, p: &[ExprId], e: &[ExprId]) -> Res<bool> {
        match (p.len(), e) {
            (2, [e]) => self.root(store, p, *e),
            (3, [e]) => self.factors(store, p, *e, *e),
            (3, [e, f]) => self.factors(store, p, *e, *f),
            (3, []) if self.case.domain == Domain::Real => {
                let d = self.discriminant(store, p)?;
                self.case.negative(store, d)
            }
            _ => Ok(false),
        }
    }

    /// The zeros of p, of degree 1 or 2 in the case, by the formula; none over ℝ when b² − 4ac < 0. `None` when it is
    /// not known whether they exist.
    fn solve(&self, store: &mut ExpressionStore, p: &[ExprId]) -> Res<Option<Vec<ExprId>>> {
        if p.len() == 2 {
            let q = store.div(p[0], p[1])?;
            return Ok(Some(vec![store.neg(q)?]));
        }
        if self.zeros(store, p, &[])? {
            return Ok(Some(Vec::new()));
        }
        let d = self.discriminant(store, p)?;
        if self.case.domain == Domain::Real && !self.case.is(store, ConditionKind::Nonnegative, d)? {
            self.left_open(d);
        }
        let (r, two) = (store.sqrt(d)?, store.integer(2)?);
        let below = store.mul(&[two, p[2]])?;
        let mut out = Vec::with_capacity(2);
        for sign in [1, -1] {
            let s = store.integer(sign)?;
            let r = store.mul(&[s, r])?;
            let top = store.sub(r, p[1])?;
            out.push(store.div(top, below)?);
        }
        Ok((self.case.defined(store, out[0])? == Some(true)).then_some(out))
    }

    /// A product of polynomials is zero.
    fn product(&self, store: &mut ExpressionStore, factors: &[Coefficients], claim: &Claim) -> Res<bool> {
        let mut own = Vec::with_capacity(factors.len());
        for f in factors {
            match self.leading(store, f)? {
                None => return Ok(false),
                Some(c) if c.is_empty() => return self.all(store, &[], claim),
                Some(c) => own.push(c),
            }
        }
        let Claim::Points(points) = claim else {
            return Ok(false);
        };
        let mut used = vec![false; points.len()];
        for c in own.iter().filter(|c| c.len() > 1) {
            let mut zeros = Vec::new();
            for (i, e) in points.iter().enumerate() {
                if self.root(store, c, *e)? {
                    used[i] = true;
                    zeros.push(*e);
                }
            }
            if !self.zeros(store, c, &zeros)? {
                if self.case.domain == Domain::Real && c.len() == 3 {
                    self.left_open(self.discriminant(store, c)?);
                }
                return Ok(false);
            }
        }
        Ok(used.iter().all(|u| *u))
    }

    /// p(x) = 0 beside the excluded values.
    fn equation(
        &self,
        store: &mut ExpressionStore,
        p: &[ExprId],
        excluded: &[Coefficients],
        claim: &Claim,
    ) -> Res<bool> {
        if p.is_empty() {
            return self.all(store, excluded, claim);
        }
        if p.len() > 3 || matches!(claim, Claim::Roots(..)) {
            return self.any_degree(store, p, excluded, claim);
        }
        let Claim::Points(points) = claim else {
            return Ok(false);
        };
        if p.len() == 1 {
            return Ok(points.is_empty());
        }
        let mut allowed = true;
        for e in points {
            allowed = allowed && self.allowed(store, excluded, *e)? == Some(true);
        }
        if !allowed {
            return Ok(false);
        }
        if self.zeros(store, p, points)? {
            return Ok(true);
        }
        // Every zero that is not claimed must be an excluded value.
        if excluded.is_empty() {
            return Ok(false);
        }
        if points.is_empty() && p.len() == 3 && self.excluded_pair(store, p, excluded)? {
            return Ok(true);
        }
        let others = match points.as_slice() {
            [e] if p.len() == 3 => {
                // e + f = −b/a.
                let q = store.div(p[1], p[2])?;
                let s = store.add(&[q, *e])?;
                let f = store.neg(s)?;
                if !self.factors(store, p, *e, f)? {
                    return Ok(false);
                }
                vec![f]
            }
            [] => match self.solve(store, p)? {
                Some(list) => list,
                None => return Ok(false),
            },
            _ => return Ok(false),
        };
        for f in others {
            if self.allowed(store, excluded, f)? != Some(false) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// p(x) = 0 of degree 1 or more over ℂ, by division.
    fn any_degree(
        &self,
        store: &mut ExpressionStore,
        p: &[ExprId],
        excluded: &[Coefficients],
        claim: &Claim,
    ) -> Res<bool> {
        let (polys, points) = match claim {
            Claim::Roots(polys, points) => (polys.as_slice(), points),
            Claim::Points(points) => (&[][..], points),
            _ => return Ok(false),
        };
        if self.case.domain != Domain::Complex {
            return Ok(false);
        }
        let mut claimed = Vec::with_capacity(polys.len() + points.len());
        for g in polys {
            match self.leading(store, g)? {
                Some(g) if g.len() > 1 => claimed.push(g),
                _ => return Ok(false),
            }
        }
        for v in points {
            claimed.push(vec![store.neg(*v)?, store.integer(1)?]);
        }
        let mut others = Vec::with_capacity(excluded.len());
        for q in excluded {
            match self.leading(store, q)? {
                Some(q) => others.push(q),
                None => return Ok(false),
            }
        }
        zeros_are(store, &self.case, p, &others, &claimed)
    }

    /// Whether the two zeros of p, of degree 2, are zeros of excluded polynomials of degree 1: found without a root, as
    /// where (x + b)(x − d) = k·(x + b)(x − d).
    fn excluded_pair(&self, store: &mut ExpressionStore, p: &[ExprId], excluded: &[Coefficients]) -> Res<bool> {
        let mut roots = Vec::new();
        for q in excluded {
            if let Some(q) = self.leading(store, q)?.filter(|q| q.len() == 2)
                && let Some(zeros) = self.solve(store, &q)?
            {
                roots.extend(zeros);
            }
        }
        for (i, e) in roots.iter().enumerate() {
            for f in &roots[i..] {
                if self.factors(store, p, *e, *f)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether the claim is every value but the excluded ones.
    fn all(&self, store: &mut ExpressionStore, excluded: &[Coefficients], claim: &Claim) -> Res<bool> {
        let Claim::AllBut(except) = claim else {
            return Ok(false);
        };
        let mut used = vec![false; except.len()];
        for q in excluded {
            let Some(q) = self.leading(store, q)? else {
                return Ok(false);
            };
            let mut own = Vec::new();
            for (i, e) in except.iter().enumerate() {
                if self.root(store, &q, *e)? {
                    used[i] = true;
                    own.push(*e);
                }
            }
            if !self.zeros(store, &q, &own)? {
                return Ok(false);
            }
        }
        Ok(used.iter().all(|u| *u))
    }

    /// p(x) < 0, or ≤ 0 when `closed`, beside the excluded values.
    fn inequality(
        &self,
        store: &mut ExpressionStore,
        p: &[ExprId],
        closed: bool,
        excluded: &[Coefficients],
        claim: &Claim,
    ) -> Res<bool> {
        let everywhere = |store: &mut ExpressionStore, yes: bool| {
            if yes {
                self.all(store, excluded, claim)
            } else {
                Ok(claim.is_nothing())
            }
        };
        let Some(&top) = p.last() else {
            return everywhere(store, closed);
        };
        let up = self.case.is(store, ConditionKind::Positive, top)?;
        if !up && !self.case.negative(store, top)? {
            self.left_open(top);
            return Ok(false);
        }
        if p.len() == 1 || p.len() == 3 && self.zeros(store, p, &[])? {
            return everywhere(store, !up);
        }
        // From here p has a zero. An excluded value must be one of its zeros: then it only opens an end.
        let mut cut = false;
        for q in excluded {
            // Its degree must be known: a polynomial that can be zero everywhere would exclude every value.
            let Some(q) = self.leading(store, q)? else {
                return Ok(false);
            };
            let Some(list) = self.solve(store, &q)? else {
                return Ok(false);
            };
            cut = cut || !list.is_empty();
            for r in list {
                if !self.root(store, p, r)? {
                    return Ok(false);
                }
            }
        }
        // Whether a zero of p belongs.
        let belongs = |store: &mut ExpressionStore, e: ExprId, said: bool| -> Res<bool> {
            if !closed {
                return Ok(!said);
            }
            Ok(self.allowed(store, excluded, e)? == Some(said))
        };
        if p.len() == 3 {
            let d = self.discriminant(store, p)?;
            if self.case.is(store, ConditionKind::Equal, d)? {
                // a·(x − e)².
                let met = self.ends_met(store, claim)?;
                let claim = met.as_ref().unwrap_or(claim);
                return match (up, claim) {
                    (true, Claim::Points(e)) if e.len() == 1 => {
                        Ok(self.factors(store, p, e[0], e[0])? && belongs(store, e[0], true)?)
                    }
                    (true, _) => Ok(claim.is_nothing() && (!closed || cut)),
                    (false, Claim::AllBut(e)) if e.len() == 1 => {
                        Ok(self.factors(store, p, e[0], e[0])? && belongs(store, e[0], false)?)
                    }
                    (false, Claim::AllBut(e)) if e.is_empty() => Ok(closed && !cut),
                    _ => Ok(false),
                };
            }
            if !self.case.is(store, ConditionKind::Positive, d)? {
                self.left_open(d);
            }
        }
        let Claim::Intervals(list) = claim else {
            return Ok(false);
        };
        let zeros = match (p.len(), up, list.as_slice()) {
            (2, true, [((None, _), (Some(e), c))]) | (2, false, [((Some(e), c), (None, _))]) => vec![(*e, *c)],
            (3, true, [((Some(e), c), (Some(f), d))]) => vec![(*e, *c), (*f, *d)],
            (3, false, [((None, _), (Some(e), c)), ((Some(f), d), (None, _))]) => vec![(*e, *c), (*f, *d)],
            _ => return Ok(false),
        };
        if let [(e, _), (f, _)] = zeros.as_slice() {
            // In this order: e < f.
            let width = store.sub(*f, *e)?;
            if !self.case.positive(store, width)? {
                return Ok(false);
            }
        }
        for (e, c) in &zeros {
            if !belongs(store, *e, *c)? {
                return Ok(false);
            }
        }
        let e: Vec<ExprId> = zeros.iter().map(|z| z.0).collect();
        self.zeros(store, p, &e)
    }

    /// The claim's intervals between e and f, or outside them, where e = f in the case: (e, e] is empty, [e, e] is the
    /// point, and (−∞, e) ∪ (e, ∞) is every value but e. `None` for any other claim.
    fn ends_met(&self, store: &mut ExpressionStore, claim: &Claim) -> Res<Option<Claim>> {
        let Claim::Intervals(list) = claim else {
            return Ok(None);
        };
        let (e, f, closed, between) = match list.as_slice() {
            [((Some(e), c), (Some(f), d))] => (*e, *f, *c && *d, true),
            [((None, _), (Some(e), c)), ((Some(f), d), (None, _))] => (*e, *f, *c || *d, false),
            _ => return Ok(None),
        };
        let width = store.sub(f, e)?;
        if !self.case.zero(store, width)? {
            return Ok(None);
        }
        Ok(Some(match (between, closed) {
            (true, true) => Claim::Points(vec![e]),
            (true, false) => Claim::Points(Vec::new()),
            (false, true) => Claim::AllBut(Vec::new()),
            (false, false) => Claim::AllBut(vec![e]),
        }))
    }

    /// A·K + B = 0 with K = e^L or ln L, L = (α·x + β)/δ.
    fn kernel(&self, store: &mut ExpressionStore, k: &Kernel, x: &str, claim: &Claim) -> Res<bool> {
        let case = &self.case;
        let nothing = claim.is_nothing();
        let everything = matches!(claim, Claim::AllBut(p) if p.is_empty());
        for e in [k.opened, k.arg] {
            match case.defined(store, e)? {
                Some(true) => {}
                // Nowhere defined: no solution.
                Some(false) => return Ok(nothing),
                None => return Ok(false),
            }
        }
        let log = k.func == Func::Log;
        if case.is(store, ConditionKind::Equal, k.alpha)? {
            // The unknown drops out: L = β/δ.
            if log {
                let bd = store.mul(&[k.beta, k.delta])?;
                let minus = store.neg(bd)?;
                if case.is(store, ConditionKind::Nonnegative, minus)? {
                    return Ok(nothing);
                }
                if !case.is(store, ConditionKind::Positive, bd)? {
                    return Ok(false);
                }
            }
            let zero = store.integer(0)?;
            let fixed = store.substitute(k.whole, &BTreeMap::from([(x.to_string(), zero)]))?;
            return Ok(if case.is(store, ConditionKind::Equal, fixed)? {
                everything
            } else {
                nothing && case.is(store, ConditionKind::Nonzero, fixed)?
            });
        }
        if !case.is(store, ConditionKind::Nonzero, k.alpha)? {
            return Ok(false);
        }
        if case.is(store, ConditionKind::Equal, k.a)? {
            if case.is(store, ConditionKind::Nonzero, k.b)? {
                return Ok(nothing);
            }
            if !case.is(store, ConditionKind::Equal, k.b)? {
                return Ok(false);
            }
            // Every x where K is defined.
            return if log {
                self.where_positive(store, k, claim)
            } else {
                Ok(everything)
            };
        }
        if !case.is(store, ConditionKind::Nonzero, k.a)? {
            return Ok(false);
        }
        // K = T with T = −B/A, and T > 0 exactly when A·B < 0.
        if !log {
            let ab = store.mul(&[k.a, k.b])?;
            if nothing {
                return case.is(store, ConditionKind::Nonnegative, ab);
            }
            if !case.negative(store, ab)? {
                return Ok(false);
            }
        }
        match claim {
            Claim::Points(p) if p.len() == 1 => self.inverse(store, k, p[0]),
            _ => Ok(false),
        }
    }

    /// Whether the claim is (α·x + β)/δ > 0, with α ≠ 0.
    fn where_positive(&self, store: &mut ExpressionStore, k: &Kernel, claim: &Claim) -> Res<bool> {
        let slope = store.mul(&[k.alpha, k.delta])?;
        let end = match claim {
            Claim::Intervals(list) => match list.as_slice() {
                [((Some(e), false), (None, _))] if self.case.is(store, ConditionKind::Positive, slope)? => *e,
                [((None, _), (Some(e), false))] if self.case.negative(store, slope)? => *e,
                _ => return Ok(false),
            },
            _ => return Ok(false),
        };
        self.root(store, &[k.beta, k.alpha], end)
    }

    /// Whether e is the x where K = T: (α·e + β)/δ is ln T for K = e^L, and e^T for K = ln L. The one ln t (or e^t) in
    /// e has A·t + B = 0 and is then a name; α·e + β − δ·name must be zero.
    fn inverse(&self, store: &mut ExpressionStore, k: &Kernel, e: ExprId) -> Res<bool> {
        let log = k.func == Func::Log;
        let mut found = None;
        for n in store.postorder(&[e])? {
            let Node::Apply { func, arg } = store.node(n).clone() else {
                continue;
            };
            if func != (if log { Func::Exp } else { Func::Log }) || found.is_some() {
                return Ok(false);
            }
            if !self.root(store, &[k.b, k.a], arg)? {
                return Ok(false);
            }
            found = Some(n);
        }
        let known = match found {
            Some(n) => n,
            None => {
                // ln 1 = 0 and e⁰ = 1 are written as their values.
                let (t, v) = if log { (0, 1) } else { (1, 0) };
                let t = store.integer(t)?;
                if !self.root(store, &[k.b, k.a], t)? {
                    return Ok(false);
                }
                store.integer(v)?
            }
        };
        let left = self.at(store, &[k.beta, k.alpha], e)?;
        let right = store.mul(&[k.delta, known])?;
        let difference = store.sub(left, right)?;
        match Value::of(store, difference, self.case.letters, found)? {
            Some(v) => v.vanishes(store, &self.case),
            None => Ok(false),
        }
    }
}
