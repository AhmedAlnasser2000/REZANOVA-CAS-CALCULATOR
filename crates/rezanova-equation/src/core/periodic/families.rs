// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Families of zeros (port of `periodic/families.ts`).
//!
//! - An affine family {r + P·k : k ∈ ℤ} (P > 0) is a residue r modulo P; a set of residues is kept canonical (minimal
//!   period, principal residues) by the periodic-set normalization.
//! - A parametric family is a value in integer parameters, each ranging over a (possibly half-infinite) integer
//!   interval. Ranges are decided exactly: the condition on a level L(κ) is a one-dimensional problem in a real u,
//!   decided by the closed-form engine, then intersected with ℤ by exact floors. Levels are monotone in their
//!   parameter by construction (they are built by monotone inversions), so each condition gives integer intervals.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use rezanova_bigint::BigInt;

use crate::core::algebra::rational::rational;
use crate::core::decision::rational_form::Refusal;
use crate::core::execution::Res;
use crate::core::js_sort::js_sort_by;
use crate::core::representation::angles::canonical_angle;
use crate::core::representation::evaluate::{Evaluation, EvaluationDomain, ExactValue, evaluate_exact};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::real_order::{real_compare, real_sign};
use crate::core::representation::relation::{
    Condition, ConditionKind, Domain, Op, ProblemInput, Relation, relation_problem,
};
use crate::core::representation::solution_set::floor_exact;
use crate::core::representation::solution_set::{
    Endpoint, Interval, PeriodicSet, PointValue, SolutionSet, normalize_set, value_expression,
};

use super::inversion::{COMPOSITION, TRIG};
use crate::core::generators::closed_form_set::{ClosedDecision, decide_closed_form};
use crate::core::generators::inversion::ZeroInterval;
use crate::core::generators::lattice::{polynomial_coefficients, replace_subexpressions};
use crate::core::generators::normal_form::depends_on;
use crate::core::generators::solve::rewrite_generators;

/// An integer parameter with its range (either end may be open-ended).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    /// Its name.
    pub name: String,
    /// Lowest value.
    pub from: Option<BigInt>,
    /// Highest value.
    pub to: Option<BigInt>,
}

impl Param {
    /// A parameter over all of ℤ.
    pub fn named(name: &str) -> Param {
        Param {
            name: name.to_string(),
            from: None,
            to: None,
        }
    }
}

/// Affine zero families r + P·ℤ, and zero intervals of one period (abs of periodic expressions).
#[derive(Clone, Debug)]
pub struct PeriodicZeros {
    /// P.
    pub period: ExprId,
    /// The residues r.
    pub points: Vec<ExprId>,
    /// Zero intervals of one period, each by its left end.
    pub intervals: Vec<ZeroInterval>,
}

/// A value in integer parameters.
#[derive(Clone, Debug)]
pub struct FamilyZeros {
    /// The value.
    pub value: ExprId,
    /// Its parameters.
    pub params: Vec<Param>,
}

/// u = a·v + b with a number-only, exactly nonzero real a: (a, b); None otherwise.
pub fn affine_in(store: &mut ExpressionStore, u: ExprId, v: &str) -> Res<Option<(ExprId, ExprId)>> {
    let c = match polynomial_coefficients(store, u, v)? {
        Some(c) if c.len() == 2 => c,
        _ => return Ok(None),
    };
    if !store.free_symbols(&c)?.is_empty() {
        return Ok(None);
    }
    match evaluate_exact(store, c[1], EvaluationDomain::Real)? {
        Evaluation::Undefined(_) => return Ok(None),
        Evaluation::Exact(ExactValue::Rational(q)) if q.num.is_zero() => return Ok(None),
        _ => {}
    }
    Ok(Some((c[1], c[0])))
}

fn point(store: &mut ExpressionStore, id: ExprId) -> Res<Interval> {
    let v = PointValue::Expression(canonical_angle(store, id)?);
    Ok(Interval {
        lo: Endpoint::Value(v.clone()),
        hi: Endpoint::Value(v),
        lo_closed: true,
        hi_closed: true,
    })
}

/// The whole line as an interval.
pub fn full_line() -> Interval {
    Interval {
        lo: Endpoint::Infinity(-1),
        hi: Endpoint::Infinity(1),
        lo_closed: false,
        hi_closed: false,
    }
}

/// Canonical residue groups of a set of residues modulo P: rational multiples of π exact (asin(√3/2) → π/3), the
/// period minimal, and point families split into maximal orbits (so {0, π} mod 2π is 0 + πℤ).
pub fn residue_groups(store: &mut ExpressionStore, residues: &[ExprId], period: ExprId) -> Res<Vec<PeriodicZeros>> {
    if residues.is_empty() {
        return Ok(Vec::new());
    }
    let mut components = Vec::with_capacity(residues.len());
    for &r in residues {
        components.push(point(store, r)?);
    }
    let set = SolutionSet::PeriodicSet(Box::new(PeriodicSet {
        variables: vec!["x".to_string()],
        period: PointValue::Expression(period),
        components,
        range: full_line(),
    }));
    let set = normalize_set(store, &set, Domain::Real)?;
    groups_of(store, &set)
}

fn id_of(store: &mut ExpressionStore, v: &PointValue) -> Res<ExprId> {
    value_expression(store, v)
}

fn end_value(e: &Endpoint) -> &PointValue {
    match e {
        Endpoint::Value(v) => v,
        Endpoint::Infinity(_) => panic!("a finite end"),
    }
}

/// The point families of a normalized set of point families.
pub fn groups_of(store: &mut ExpressionStore, set: &SolutionSet) -> Res<Vec<PeriodicZeros>> {
    match set {
        SolutionSet::Union(sets) => {
            let mut out = Vec::new();
            for s in sets {
                out.extend(groups_of(store, s)?);
            }
            Ok(out)
        }
        SolutionSet::PeriodicSet(p) => {
            let period = id_of(store, &p.period)?;
            let mut points = Vec::with_capacity(p.components.len());
            for c in &p.components {
                points.push(id_of(store, end_value(&c.lo))?);
            }
            Ok(vec![PeriodicZeros {
                period,
                points,
                intervals: Vec::new(),
            }])
        }
        _ => Ok(Vec::new()),
    }
}

/// An integer interval [from, to] (either end may be open-ended).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerRange {
    /// Lowest.
    pub from: Option<BigInt>,
    /// Highest.
    pub to: Option<BigInt>,
}

fn ceil_of(store: &mut ExpressionStore, id: ExprId, closed: bool) -> Res<BigInt> {
    let (n, integer) = floor_exact(store, id)?;
    Ok(if integer && closed { n } else { n + BigInt::ONE })
}

fn floor_of(store: &mut ExpressionStore, id: ExprId, closed: bool) -> Res<BigInt> {
    let (n, integer) = floor_exact(store, id)?;
    Ok(if integer && !closed { n - BigInt::ONE } else { n })
}

/// The integers κ in `param`'s range with L(κ) op α for each condition, as integer intervals. L may depend on this
/// parameter only.
pub fn restrict_param(
    store: &mut ExpressionStore,
    level: ExprId,
    param: &Param,
    conditions: &[(Op, ExprId)],
) -> Res<Result<Vec<IntegerRange>, Refusal>> {
    let u = store.symbol(&param.name)?;
    let relations: Vec<Relation> = conditions
        .iter()
        .map(|&(op, against)| Relation {
            op,
            lhs: level,
            rhs: against,
        })
        .collect();
    // The current range first (conditions are evaluated before relations), then the level's natural domain.
    let mut bounds = Vec::new();
    if let Some(from) = &param.from {
        let f = store.integer(from.clone())?;
        bounds.push(Condition::unary(ConditionKind::Nonnegative, store.sub(u, f)?));
    }
    if let Some(to) = &param.to {
        let t = store.integer(to.clone())?;
        bounds.push(Condition::unary(ConditionKind::Nonnegative, store.sub(t, u)?));
    }
    let mut input = ProblemInput::new(Domain::Real, relations, vec![param.name.clone()]);
    input.conditions = bounds;
    let problem = relation_problem(store, input)?;
    let leaf = rewrite_generators(store, &problem)?.1;
    let set = match decide_closed_form(store, &leaf)? {
        ClosedDecision::Refused(r) => return Ok(Err(r)),
        ClosedDecision::Empty => return Ok(Ok(Vec::new())),
        ClosedDecision::Set(set) => set,
    };
    let mut out = Vec::new();
    match &set {
        SolutionSet::Finite { points, .. } => {
            for p in points {
                let id = id_of(store, &p[0])?;
                let (n, integer) = floor_exact(store, id)?;
                if integer {
                    out.push(IntegerRange {
                        from: Some(n.clone()),
                        to: Some(n),
                    });
                }
            }
            return Ok(Ok(out));
        }
        SolutionSet::Intervals { intervals, .. } => {
            for i in intervals {
                let from = match &i.lo {
                    Endpoint::Infinity(_) => None,
                    Endpoint::Value(v) => {
                        let id = id_of(store, v)?;
                        Some(ceil_of(store, id, i.lo_closed)?)
                    }
                };
                let to = match &i.hi {
                    Endpoint::Infinity(_) => None,
                    Endpoint::Value(v) => {
                        let id = id_of(store, v)?;
                        Some(floor_of(store, id, i.hi_closed)?)
                    }
                };
                if let (Some(f), Some(t)) = (&from, &to)
                    && f > t
                {
                    continue;
                }
                out.push(IntegerRange { from, to });
            }
        }
        _ => return Ok(Err(Refusal::new(COMPOSITION, "an unexpected parameter range"))),
    }
    Ok(Ok(out))
}

/// Residues of fn(u) = c over one period (sin, cos: 2π; tan: π), before canonicalization; none when c is out of
/// range.
pub fn trig_residues(store: &mut ExpressionStore, func: Func, c: ExprId) -> Res<(ExprId, Vec<ExprId>)> {
    let pi = store.constant("pi")?;
    let two = store.integer(2)?;
    let two_pi = store.mul(&[two, pi])?;
    if func == Func::Tan {
        return Ok((pi, vec![store.apply(Func::Atan, c)?]));
    }
    let one = store.integer(1)?;
    let d = store.sub(c, one)?;
    let above = real_sign(store, d)?;
    let one = store.integer(1)?;
    let s = store.add(&[c, one])?;
    let below = real_sign(store, s)?;
    if above > 0 || below < 0 {
        return Ok((two_pi, Vec::new()));
    }
    if func == Func::Sin {
        if above == 0 {
            let q = rational(&mut store.ctx, BigInt::ONE, BigInt::from(2))?;
            let q = store.number(q)?;
            return Ok((two_pi, vec![store.mul(&[q, pi])?]));
        }
        if below == 0 {
            let q = rational(&mut store.ctx, BigInt::from(-1), BigInt::from(2))?;
            let q = store.number(q)?;
            return Ok((two_pi, vec![store.mul(&[q, pi])?]));
        }
        let a = store.apply(Func::Asin, c)?;
        return Ok((two_pi, vec![a, store.sub(pi, a)?]));
    }
    if above == 0 {
        return Ok((two_pi, vec![store.integer(0)?]));
    }
    if below == 0 {
        return Ok((two_pi, vec![pi]));
    }
    let a = store.apply(Func::Acos, c)?;
    Ok((two_pi, vec![a, store.neg(a)?]))
}

/// Periods of the affine trig kernels of f (sin, cos: 2π/|a|; tan: π/|a|), any depth.
pub fn kernel_periods(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<Vec<ExprId>> {
    let mut out = Vec::new();
    let pi = store.constant("pi")?;
    for n in store.postorder(&[f])? {
        let Node::Apply { func, arg } = store.node(n).clone() else {
            continue;
        };
        if !TRIG.contains(&func) || !depends_on(store, arg, x)? {
            continue;
        }
        let Some((a, _)) = affine_in(store, arg, x)? else {
            continue;
        };
        let base = if func == Func::Tan {
            pi
        } else {
            let two = store.integer(2)?;
            store.mul(&[two, pi])?
        };
        let abs = if real_sign(store, a)? < 0 { store.neg(a)? } else { a };
        out.push(store.div(base, abs)?);
    }
    Ok(out)
}

/// Whether f has a trig kernel of x.
pub fn has_trig(store: &mut ExpressionStore, f: ExprId, x: &str) -> Res<bool> {
    for n in store.postorder(&[f])? {
        if let Node::Apply { func, arg } = store.node(n).clone()
            && TRIG.contains(&func)
            && depends_on(store, arg, x)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// lcm of commensurable periods; None when two are incommensurable (or there are none).
pub fn common_period(store: &mut ExpressionStore, periods: &[ExprId]) -> Res<Option<ExprId>> {
    let Some(&first) = periods.first() else {
        return Ok(None);
    };
    let mut p = first;
    for &q in &periods[1..] {
        let d = store.div(q, p)?;
        let Some(r) = store.number_value(d).cloned() else {
            return Ok(None);
        };
        let n = store.integer(r.num)?;
        p = store.mul(&[n, p])?;
    }
    Ok(Some(p))
}

/// f(x + P) = f(x) structurally: every occurrence of x is inside a trig kernel with an affine argument a·x + b, and
/// shifting each argument by a·P folds back to the same kernel (sin(u + 2πn) = sin u, …).
pub fn periodic_in(store: &mut ExpressionStore, f: ExprId, x: &str, period: ExprId) -> Res<bool> {
    let mut kernels: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    for n in store.postorder(&[f])? {
        let Node::Apply { func, arg } = store.node(n).clone() else {
            continue;
        };
        if !TRIG.contains(&func) || !depends_on(store, arg, x)? {
            continue;
        }
        let Some((a, _)) = affine_in(store, arg, x)? else {
            continue;
        };
        let m = store.mul(&[a, period])?;
        let s = store.add(&[arg, m])?;
        if store.apply(func, s)? != n {
            return Ok(false);
        }
        let name = format!("ω{}", kernels.len());
        kernels.insert(n, store.symbol(&name)?);
    }
    let r = replace_subexpressions(store, f, &kernels)?;
    Ok(!depends_on(store, r, x)?)
}

/// Whether a point is a member of one of the affine zero families (points or periodic zero intervals; exact).
pub fn in_families(store: &mut ExpressionStore, families: &[PeriodicZeros], point: ExprId) -> Res<bool> {
    for fam in families {
        for &r in &fam.points {
            let d = store.sub(point, r)?;
            let q = store.div(d, fam.period)?;
            if floor_exact(store, q)?.1 {
                return Ok(true);
            }
        }
        for i in &fam.intervals {
            let (lo, hi) = (i.lo.expect("a finite end"), i.hi.expect("a finite end"));
            // q = point − k·P in [lo, lo + P) for k = ⌊(point − lo)/P⌋ (components are shorter than P).
            let d = store.sub(point, lo)?;
            let t = store.div(d, fam.period)?;
            let (n, _) = floor_exact(store, t)?;
            let ni = store.integer(n)?;
            let m = store.mul(&[ni, fam.period])?;
            let q = store.sub(point, m)?;
            let a = real_compare(store, q, lo)?;
            let b = real_compare(store, q, hi)?;
            if (a > 0 || (a == 0 && i.lo_closed)) && (b < 0 || (b == 0 && i.hi_closed)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Sorted distinct closed forms (numerically equal ones merged).
pub fn sorted_distinct(store: &mut ExpressionStore, values: &[ExprId]) -> Res<Vec<ExprId>> {
    let mut seen = BTreeSet::new();
    let mut sorted: Vec<ExprId> = values.iter().copied().filter(|v| seen.insert(*v)).collect();
    js_sort_by(&mut sorted, |&a, &b| Ok(real_compare(store, a, b)?.cmp(&0)))?;
    let mut out: Vec<ExprId> = Vec::new();
    for c in sorted {
        if out.is_empty() || real_compare(store, *out.last().expect("nonempty"), c)? != 0 {
            out.push(c);
        }
    }
    Ok(out)
}

/// Members r + k·P of an affine family inside [lo, hi].
pub fn lifted(store: &mut ExpressionStore, r: ExprId, period: ExprId, lo: ExprId, hi: ExprId) -> Res<Vec<ExprId>> {
    let d = store.sub(lo, r)?;
    let q = store.div(d, period)?;
    let from = floor_exact(store, q)?;
    let d = store.sub(hi, r)?;
    let q = store.div(d, period)?;
    let to = floor_exact(store, q)?;
    let mut out = Vec::new();
    let mut k = if from.1 { from.0 } else { from.0 + BigInt::ONE };
    while k <= to.0 {
        store.ctx.tick(1)?;
        out.push(if k.is_zero() {
            r
        } else {
            let ki = store.integer(k.clone())?;
            let m = store.mul(&[ki, period])?;
            store.add(&[r, m])?
        });
        k = &k + &BigInt::ONE;
    }
    Ok(out)
}

/// Families merged into periodic ones.
#[derive(Clone, Debug)]
pub struct Merged {
    /// Finite zeros left.
    pub values: Vec<ExprId>,
    /// Families left.
    pub families: Vec<FamilyZeros>,
    /// Whole residue classes.
    pub periodic: Vec<PeriodicZeros>,
}

struct Member {
    family: usize,
    period: ExprId,
    b: ExprId,
    from: Option<BigInt>,
    to: Option<BigInt>,
}

fn by_from(a: &IntegerRange, b: &IntegerRange) -> Ordering {
    match (&a.from, &b.from) {
        (None, _) => Ordering::Less,
        (_, None) => Ordering::Greater,
        (Some(x), Some(y)) => x.cmp(y),
    }
}

/// Affine families b + a·κ over half-infinite parameter ranges (and finite zeros) that together cover a whole
/// residue class r + |a|·ℤ become one periodic family ({0} ∪ {πk : k ≥ 1} ∪ {−πk : k ≥ 1} is πℤ).
pub fn merge_affine_families(store: &mut ExpressionStore, values: &[ExprId], families: &[FamilyZeros]) -> Res<Merged> {
    let mut members: Vec<Member> = Vec::new();
    let mut kept: Vec<FamilyZeros> = Vec::new();
    for (fi, f) in families.iter().enumerate() {
        let aff = if f.params.len() == 1 {
            affine_in(store, f.value, &f.params[0].name)?
        } else {
            None
        };
        let (a, b) = match aff {
            Some((a, b)) if store.free_symbols(&[b])?.is_empty() => (a, b),
            _ => {
                kept.push(f.clone());
                continue;
            }
        };
        let p = &f.params[0];
        let positive = real_sign(store, a)? > 0;
        members.push(Member {
            family: fi,
            period: if positive { a } else { store.neg(a)? },
            b,
            from: if positive {
                p.from.clone()
            } else {
                p.to.as_ref().map(|t| -t)
            },
            to: if positive {
                p.to.clone()
            } else {
                p.from.as_ref().map(|f| -f)
            },
        });
    }
    let mut periodic = Vec::new();
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut used_values: BTreeSet<ExprId> = BTreeSet::new();
    for mi in 0..members.len() {
        if used.contains(&mi) {
            continue;
        }
        let (mp, mb) = (members[mi].period, members[mi].b);
        let mut group = Vec::new();
        for (oi, other) in members.iter().enumerate() {
            if used.contains(&oi) {
                continue;
            }
            let q = store.div(other.period, mp)?;
            let unit = match store.number_value(q) {
                None => true,
                Some(r) => r.num == r.den,
            };
            if !unit {
                continue;
            }
            let d = store.sub(other.b, mb)?;
            let t = store.div(d, mp)?;
            if floor_exact(store, t)?.1 {
                group.push(oi);
            }
        }
        // Index ranges relative to m.b, plus finite zeros in the class.
        let mut ranges = Vec::new();
        for &oi in &group {
            let d = store.sub(members[oi].b, mb)?;
            let t = store.div(d, mp)?;
            let shift = floor_exact(store, t)?.0;
            ranges.push(IntegerRange {
                from: members[oi].from.as_ref().map(|f| f + &shift),
                to: members[oi].to.as_ref().map(|t| t + &shift),
            });
        }
        let mut points = Vec::new();
        for &v in values {
            let d = store.sub(v, mb)?;
            let t = store.div(d, mp)?;
            if floor_exact(store, t)?.1 {
                points.push(v);
            }
        }
        for &v in &points {
            let d = store.sub(v, mb)?;
            let t = store.div(d, mp)?;
            let n = floor_exact(store, t)?.0;
            ranges.push(IntegerRange {
                from: Some(n.clone()),
                to: Some(n),
            });
        }
        js_sort_by(&mut ranges, |a, b| Ok(by_from(a, b)))?;
        let mut reach: Option<BigInt> = None;
        let mut covered = !ranges.is_empty() && ranges[0].from.is_none();
        let mut top = false;
        for r in &ranges {
            if let (Some(f), Some(re)) = (&r.from, &reach)
                && *f > re + &BigInt::ONE
            {
                covered = false;
                break;
            }
            let Some(t) = &r.to else {
                top = true;
                break;
            };
            reach = match reach {
                Some(re) if *t <= re => Some(re),
                _ => Some(t.clone()),
            };
        }
        if !(covered && top) {
            continue;
        }
        used.extend(group.iter().copied());
        used_values.extend(points.iter().copied());
        periodic.push(PeriodicZeros {
            period: mp,
            points: vec![mb],
            intervals: Vec::new(),
        });
    }
    for (mi, m) in members.iter().enumerate() {
        if !used.contains(&mi) {
            kept.push(families[m.family].clone());
        }
    }
    Ok(Merged {
        values: values.iter().copied().filter(|v| !used_values.contains(v)).collect(),
        families: kept,
        periodic,
    })
}
