// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Sets of values v(k) for whole numbers k: read from a branch of the unfolding and from an answer, and compared. A
//! match k → mk + s between two of them is found with digits at small k, and then proven for every k.

use std::collections::BTreeMap;

use rezanova_bigint::{BigInt, Round};

use crate::core::algebra::integer::igcd;
use crate::core::algebra::rational::Rational;
use crate::core::execution::{Code, Res};
use crate::core::parameters::given::given_letters;
use crate::core::parameters::same_cases::same_value;
use crate::core::parameters::signs::expression_of;
use crate::core::parameters::surd::Under;
use crate::core::representation::closed_zero::closed_form_is_zero;
use crate::core::representation::enclosure::{Enclosed, enclose};
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::kernel_normal_form;
use crate::core::representation::real_order::real_sign;
use crate::core::representation::relation::{Condition, ConditionKind, Domain};
use crate::core::representation::solution_set::{Endpoint, Interval, PointValue, SolutionSet, value_expression};
use crate::core::unfold::conditions::{Whole, substituted};
use crate::core::unfold::real::Branch;
use crate::core::unfold::shape::ratio;

/// The name of k in a family.
pub const K: &str = "ᚲ";
/// k is tried from −n to n: near 0 first, since far from it small values need many bits.
const WINDOWS: [i64; 2] = [3, 12];
/// Bits for the digits that suggest a match.
const BITS: u64 = 64;
/// The most bits tried.
const MOST_BITS: u64 = 1024;

/// The intervals from lo(k) to hi(k), or one interval. A value is an interval of length zero.
#[derive(Clone, Debug)]
pub struct Family {
    /// lo, in [`K`]; `None` for −∞.
    pub lo: Option<ExprId>,
    /// hi, in [`K`]; `None` for ∞.
    pub hi: Option<ExprId>,
    /// Whether lo and hi belong to it.
    pub closed: (bool, bool),
    /// Which k; `None` for one interval.
    pub whole: Option<Whole>,
}

impl Family {
    /// The values v(k), or one value.
    pub fn values(value: ExprId, whole: Option<Whole>) -> Family {
        Family {
            lo: Some(value),
            hi: Some(value),
            closed: (true, true),
            whole,
        }
    }

    /// Every x.
    pub fn all() -> Family {
        Family {
            lo: None,
            hi: None,
            closed: (false, false),
            whole: None,
        }
    }

    /// The value, where it is one.
    pub fn value(&self) -> Option<ExprId> {
        self.lo.filter(|_| self.lo == self.hi && self.closed == (true, true))
    }

    /// The family with its ends changed by `f`.
    pub fn map(
        &self,
        store: &mut ExpressionStore,
        f: &mut dyn FnMut(&mut ExpressionStore, ExprId) -> Res<ExprId>,
    ) -> Res<Family> {
        let lo = self.lo.map(|e| f(store, e)).transpose()?;
        let hi = if self.hi == self.lo {
            lo
        } else {
            self.hi.map(|e| f(store, e)).transpose()?
        };
        Ok(Family {
            lo,
            hi,
            closed: self.closed,
            whole: self.whole.clone(),
        })
    }
}

/// Part of a solution set, with the conditions on the letters under which it is one.
pub struct Part {
    /// The x.
    pub family: Family,
    /// Conditions on the letters.
    pub letters: Vec<Condition>,
}

/// Why a branch or an answer has no parts here.
pub enum Read<T> {
    /// The parts.
    Parts(T),
    /// Something here is not handled.
    Unknown,
}

/// The parts of one branch: the conditions on k decide which k, those on numbers are decided, and the others stay.
pub fn parts_of(store: &mut ExpressionStore, branch: Branch) -> Res<Read<Vec<Part>>> {
    let mut out = Vec::new();
    let mut open = vec![branch];
    'branches: while let Some(mut b) = open.pop() {
        store.ctx.tick(1)?;
        match without_turns(store, &mut b)? {
            1 => {}
            // k = nk′ + r for each r.
            n => {
                let Some(k) = b.whole.first().cloned() else {
                    return Ok(Read::Unknown);
                };
                for r in 0..n {
                    open.push(at_residue(store, &b, &k, n, r)?);
                }
                continue;
            }
        }
        let mut sets: BTreeMap<String, Whole> = b.whole.iter().map(|k| (k.clone(), Whole::default())).collect();
        let mut letters = Vec::new();
        let mut later = Vec::new();
        for c in &b.conditions {
            let e = expression_of(store, c)?;
            let names = store.free_symbols(&[e])?;
            let ks: Vec<String> = names.iter().filter(|n| b.whole.contains(n)).cloned().collect();
            if names.is_empty() {
                if !holds_for_numbers(store, c.kind, e)? {
                    continue 'branches;
                }
            } else if ks.is_empty() {
                letters.push(*c);
            } else if ks.len() == 1
                && names.len() == 1
                && sets.entry(ks[0].clone()).or_default().cut(store, c, &ks[0])?
            {
                // The k are cut.
            } else {
                later.push((c.kind, e));
            }
        }
        if sets.values().any(Whole::is_empty) {
            continue;
        }
        // A whole number with finitely many values is put in, one after the other.
        let finite = b
            .whole
            .iter()
            .find_map(|k| sets[k].list().map(|list| (k.clone(), list)));
        if let Some((k, list)) = finite {
            b.whole.retain(|w| *w != k);
            for n in list {
                let n = store.integer(n)?;
                let by = BTreeMap::from([(k.clone(), n)]);
                let value = b.value.map(|v| store.substitute(v, &by)).transpose()?;
                let mut conditions = Vec::with_capacity(b.conditions.len());
                for c in &b.conditions {
                    conditions.push(substituted(store, c, &by)?);
                }
                open.push(Branch {
                    value,
                    conditions,
                    whole: b.whole.clone(),
                });
            }
            continue;
        }
        for (kind, e) in later {
            if !always(store, kind, e)? {
                return Ok(Read::Unknown);
            }
        }
        if b.whole.len() > 1 {
            return Ok(Read::Unknown);
        }
        let Some(value) = b.value else {
            let family = Family::all();
            out.push(Part { family, letters });
            continue;
        };
        let family = match b.whole.first() {
            None => Family::values(value, None),
            Some(k) => {
                let name = store.symbol(K)?;
                let value = store.substitute(value, &BTreeMap::from([(k.clone(), name)]))?;
                Family::values(value, Some(sets.remove(k).unwrap_or_default()))
            }
        };
        out.push(Part { family, letters });
    }
    Ok(Read::Parts(out))
}

/// The most residues of k that are taken apart.
const RESIDUES: i64 = 12;

/// Whole turns taken out of sin, cos and tan in the conditions: sin(π/2 + 2πk) ≠ 0 is sin(π/2) ≠ 0. The answer is n > 1
/// where k = nk′ + r is needed first, as for sin(πk/2), with the one whole number of the branch; the conditions are then
/// left as they are.
fn without_turns(store: &mut ExpressionStore, b: &mut Branch) -> Res<i64> {
    let [k] = b.whole.as_slice() else {
        return Ok(1);
    };
    let k = k.clone();
    let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
    let mut all = Vec::with_capacity(b.conditions.len());
    for c in &b.conditions {
        all.push(expression_of(store, c)?);
    }
    let pi = store.pi()?;
    for n in store.postorder(&all)? {
        let Node::Apply {
            func: func @ (Func::Sin | Func::Cos | Func::Tan),
            arg,
        } = store.node(n).clone()
        else {
            continue;
        };
        let Some(r) = ratio(store, arg, &k)? else { continue };
        let ([rest, turn], [one]) = (r.num.as_slice(), r.den.as_slice()) else {
            continue;
        };
        let turn = store.div(*turn, *one)?;
        let (q, angle) = store.split_coefficient(turn)?;
        if angle != pi {
            continue;
        }
        // The period is 2π, and π for tan.
        let half = if func == Func::Tan { 1 } else { 2 };
        let den = &q.den * &BigInt::from(half as u64);
        let steps = igcd(&mut store.ctx, &den, &q.num)?;
        let Some(steps) = (&den / &steps).to_i64() else {
            continue;
        };
        if steps > RESIDUES {
            continue;
        }
        if steps > 1 {
            return Ok(steps);
        }
        let rest = store.div(*rest, *one)?;
        by.insert(n, store.apply(func, rest)?);
    }
    if !by.is_empty() {
        let zero = store.integer(0)?;
        for (c, e) in b.conditions.iter_mut().zip(all) {
            let e = store.replace(e, &by)?;
            *c = match c.kind {
                ConditionKind::Equal | ConditionKind::NotEqual => Condition::binary(c.kind, e, zero),
                _ => Condition::unary(c.kind, e),
            };
        }
    }
    Ok(1)
}

/// The branch at k = nk′ + r, written with k again.
fn at_residue(store: &mut ExpressionStore, b: &Branch, k: &str, n: i64, r: i64) -> Res<Branch> {
    let name = store.symbol(k)?;
    let (n, r) = (store.integer(n)?, store.integer(r)?);
    let new = store.mul2(n, name)?;
    let new = store.add2(new, r)?;
    let by = BTreeMap::from([(k.to_string(), new)]);
    let mut conditions = Vec::with_capacity(b.conditions.len());
    for c in &b.conditions {
        conditions.push(substituted(store, c, &by)?);
    }
    Ok(Branch {
        value: b.value.map(|v| store.substitute(v, &by)).transpose()?,
        conditions,
        whole: b.whole.clone(),
    })
}

/// Whether a condition between numbers holds.
fn holds_for_numbers(store: &mut ExpressionStore, kind: ConditionKind, e: ExprId) -> Res<bool> {
    let sign = real_sign(store, e)?;
    Ok(match kind {
        ConditionKind::Equal => sign == 0,
        ConditionKind::NotEqual | ConditionKind::Nonzero => sign != 0,
        ConditionKind::Positive => sign > 0,
        ConditionKind::Nonnegative => sign >= 0,
        ConditionKind::InDomain => true,
    })
}

/// Whether e compares with zero as `kind` says for every value of its names, such as eᵏ > 0.
fn always(store: &mut ExpressionStore, kind: ConditionKind, e: ExprId) -> Res<bool> {
    Under::new(&[], Domain::Real, &[]).is(store, kind, e)
}

/// The set of an answer in one unknown.
pub fn shown(store: &mut ExpressionStore, set: &SolutionSet) -> Res<Read<Vec<Family>>> {
    let mut out = Vec::new();
    let sets: Vec<&SolutionSet> = match set {
        SolutionSet::Union(sets) => sets.iter().collect(),
        one => vec![one],
    };
    for s in sets {
        match s {
            SolutionSet::Finite { points, .. } => {
                for p in points {
                    let [v] = p.as_slice() else {
                        return Ok(Read::Unknown);
                    };
                    let Some(value) = plain(store, v)? else {
                        return Ok(Read::Unknown);
                    };
                    out.push(Family::values(value, None));
                }
            }
            SolutionSet::Periodic {
                values,
                integer_parameters,
                constraints,
                ..
            } => {
                let ([value], [k]) = (values.as_slice(), integer_parameters.as_slice()) else {
                    return Ok(Read::Unknown);
                };
                let mut whole = Whole::default();
                for c in constraints {
                    if !whole.cut(store, c, k)? {
                        return Ok(Read::Unknown);
                    }
                }
                let name = store.symbol(K)?;
                let value = store.substitute(*value, &BTreeMap::from([(k.clone(), name)]))?;
                out.push(Family::values(value, Some(whole)));
            }
            SolutionSet::PeriodicSet(p) => {
                let Some(period) = plain(store, &p.period)? else {
                    return Ok(Read::Unknown);
                };
                let name = store.symbol(K)?;
                let turn = store.mul2(period, name)?;
                for c in &p.components {
                    let Some(one) = interval(store, c, None)? else {
                        return Ok(Read::Unknown);
                    };
                    let mut family = one.map(store, &mut |s, e| s.add2(e, turn))?;
                    let mut whole = Whole::default();
                    let whole_line = matches!(
                        (&p.range.lo, &p.range.hi),
                        (Endpoint::Infinity(_), Endpoint::Infinity(_))
                    );
                    match family.value() {
                        Some(value) => {
                            if !in_range(store, value, &p.range, &mut whole)? {
                                return Ok(Read::Unknown);
                            }
                        }
                        None if whole_line => {}
                        None => return Ok(Read::Unknown),
                    }
                    family.whole = Some(whole);
                    out.push(family);
                }
            }
            SolutionSet::Intervals { intervals, .. } => {
                for i in intervals {
                    let Some(one) = interval(store, i, None)? else {
                        return Ok(Read::Unknown);
                    };
                    out.push(one);
                }
            }
            SolutionSet::IntervalFamily {
                parameter,
                from,
                to,
                lo,
                hi,
                lo_closed,
                hi_closed,
                ..
            } => {
                let name = store.symbol(K)?;
                let by = BTreeMap::from([(parameter.clone(), name)]);
                let end = |n: &Option<BigInt>| match n {
                    None => Some(None),
                    Some(n) => n.to_i64().map(Some),
                };
                let (Some(from), Some(to)) = (end(from), end(to)) else {
                    return Ok(Read::Unknown);
                };
                out.push(Family {
                    lo: Some(store.substitute(*lo, &by)?),
                    hi: Some(store.substitute(*hi, &by)?),
                    closed: (*lo_closed, *hi_closed),
                    whole: Some(Whole {
                        lo: from,
                        hi: to,
                        not: Vec::new(),
                    }),
                });
            }
            _ => return Ok(Read::Unknown),
        }
    }
    Ok(Read::Parts(out))
}

fn interval(store: &mut ExpressionStore, i: &Interval, whole: Option<Whole>) -> Res<Option<Family>> {
    let mut ends = [None, None];
    for (at, end) in ends.iter_mut().zip([&i.lo, &i.hi]) {
        if let Endpoint::Value(v) = end {
            let Some(v) = plain(store, v)? else {
                return Ok(None);
            };
            *at = Some(v);
        }
    }
    Ok(Some(Family {
        lo: ends[0],
        hi: ends[1],
        closed: (i.lo_closed, i.hi_closed),
        whole,
    }))
}

fn plain(store: &mut ExpressionStore, v: &PointValue) -> Res<Option<ExprId>> {
    Ok(match v {
        PointValue::Root(_) => None,
        PointValue::Algebraic { form: Some(f), .. } => {
            // The root is the value; the form shown beside it must be that value.
            let root = value_expression(store, v)?;
            let d = store.sub(*f, root)?;
            closed_form_is_zero(store, d)?.then_some(*f)
        }
        _ => Some(value_expression(store, v)?),
    })
}

/// Keeps the k at which `value` lies in `range`.
fn in_range(store: &mut ExpressionStore, value: ExprId, range: &Interval, whole: &mut Whole) -> Res<bool> {
    for (end, closed, below) in [(&range.lo, range.lo_closed, true), (&range.hi, range.hi_closed, false)] {
        let Endpoint::Value(v) = end else { continue };
        let Some(v) = plain(store, v)? else {
            return Ok(false);
        };
        let e = if below {
            store.sub(value, v)?
        } else {
            store.sub(v, value)?
        };
        let kind = if closed {
            ConditionKind::Nonnegative
        } else {
            ConditionKind::Positive
        };
        if !whole.cut(store, &Condition::unary(kind, e), K)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Two lists of families compared where `known` holds; `at` are exact values of the letters there.
pub struct Compare<'a> {
    /// The conditions of the case.
    pub known: &'a [Condition],
    /// ℝ or ℂ.
    pub domain: Domain,
    /// Values of all the letters, at which `known` holds.
    pub at: &'a BTreeMap<String, ExprId>,
}

/// A family with its digits at the k of [`order`].
struct Seen {
    family: Family,
    digits: Vec<(i64, Digits)>,
}

/// The digits of the two ends, ±∞ among them.
type Digits = (f64, f64);

/// a(k) = b(mk + s) for every k.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    /// m.
    pub m: i64,
    /// s.
    pub s: i64,
}

impl Compare<'_> {
    /// `value` with the letters that the case's own equations give, and with what then stands inside a function reduced:
    /// arcsin((d − c)/a) beside d = c + a is arcsin(1).
    fn settled(&self, store: &mut ExpressionStore, value: ExprId) -> Res<ExprId> {
        let mut value = value;
        for c in self.known {
            let names = store.free_symbols(&[value])?;
            let found = given_letters(store, c)?
                .into_iter()
                .find(|(letter, _)| names.contains(letter));
            if let Some(given) = found {
                value = store.substitute(value, &BTreeMap::from([given]))?;
            }
        }
        let under = Under::new(self.known, self.domain, &[]);
        let mut by: BTreeMap<ExprId, ExprId> = BTreeMap::new();
        for n in store.postorder(&[value])? {
            let Node::Apply { func, arg } = store.node(n).clone() else {
                continue;
            };
            let arg = store.replace(arg, &by)?;
            if under.defined(store, arg)? == Some(true)
                && let Some(reduced) = kernel_normal_form(store, arg, None)?
            {
                by.insert(n, store.apply(func, reduced)?);
            }
        }
        store.replace(value, &by)
    }

    /// Whether the two lists have the same intervals. The sets are then the same; two lists that cut a set differently are
    /// not compared here.
    pub fn same(&self, store: &mut ExpressionStore, a: &[Family], b: &[Family]) -> Res<bool> {
        let settle = |store: &mut ExpressionStore, list: &[Family]| -> Res<Vec<Family>> {
            // Every x holds all the others.
            if list.iter().any(|f| f.lo.is_none() && f.hi.is_none()) {
                return Ok(vec![Family::all()]);
            }
            let mut settled = |s: &mut ExpressionStore, e: ExprId| self.settled(s, e);
            list.iter().map(|f| f.map(store, &mut settled)).collect()
        };
        let (a, b) = (settle(store, a)?, settle(store, b)?);
        for window in WINDOWS {
            let (a, b) = (seen(store, &a, self.at, window)?, seen(store, &b, self.at, window)?);
            if self.covers(store, &a, &b)? && self.covers(store, &b, &a)? {
                return Ok(true);
            }
            if a.iter().chain(&b).all(|f| f.family.whole.is_none()) {
                break;
            }
        }
        Ok(false)
    }

    /// Whether every value of `a` is one of `b`.
    fn covers(&self, store: &mut ExpressionStore, a: &[Seen], b: &[Seen]) -> Res<bool> {
        for f in a {
            if !self.covered(store, f, b)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn covered(&self, store: &mut ExpressionStore, f: &Seen, by: &[Seen]) -> Res<bool> {
        let Some(whole) = &f.family.whole else {
            for g in by {
                for k in near(f, g) {
                    let has = g.family.whole.as_ref().is_none_or(|ks| ks.has(k));
                    let v = g.family.map(store, &mut |s, e| at_k(s, e, k))?;
                    if has && self.equal(store, &f.family, &v)? {
                        return Ok(true);
                    }
                }
            }
            return Ok(false);
        };
        // Which k of f are met, by the links and single points found so far.
        let mut met = Met::default();
        for g in by {
            let Some(ks) = &g.family.whole else {
                for k in near(g, f) {
                    let v = f.family.map(store, &mut |s, e| at_k(s, e, k))?;
                    if self.equal(store, &g.family, &v)? {
                        met.points.push(k);
                    }
                }
                continue;
            };
            if let Some(link) = self.link(store, f, g)? {
                met.links.push((link, ks.clone(), true));
            } else if let Some(link) = self.link(store, g, f)? {
                met.links.push((link, ks.clone(), false));
            } else {
                continue;
            }
            if met.all_of(whole) {
                return Ok(true);
            }
        }
        Ok(met.all_of(whole))
    }

    /// a(k) = b(mk + s) for every k where a has a value: found with digits and proven.
    fn link(&self, store: &mut ExpressionStore, a: &Seen, b: &Seen) -> Res<Option<Link>> {
        let mut found: Vec<(i64, i64)> = Vec::new();
        for (k, d) in &a.digits {
            if let Some((n, _)) = b.digits.iter().find(|(_, e)| close(*d, *e)) {
                found.push((*k, *n));
                if found.len() == 2 {
                    break;
                }
            }
        }
        let [(k, n), (l, o)] = found.as_slice() else {
            return Ok(None);
        };
        if (o - n) % (l - k) != 0 || o == n {
            return Ok(None);
        }
        let m = (o - n) / (l - k);
        let link = Link { m, s: n - m * k };
        let name = store.symbol(K)?;
        let (m, s) = (store.integer(link.m)?, store.integer(link.s)?);
        let turned = store.mul2(m, name)?;
        let turned = store.add2(turned, s)?;
        let by = BTreeMap::from([(K.to_string(), turned)]);
        let w = b.family.map(store, &mut |s, e| s.substitute(e, &by))?;
        Ok(self.equal(store, &a.family, &w)?.then_some(link))
    }

    /// Whether the ends of the two are the same, and the same ends belong to them.
    fn equal(&self, store: &mut ExpressionStore, a: &Family, b: &Family) -> Res<bool> {
        if a.closed != b.closed {
            return Ok(false);
        }
        for (x, y) in [(a.lo, b.lo), (a.hi, b.hi)] {
            let same = match (x, y) {
                (None, None) => true,
                (Some(x), Some(y)) => same_value(store, self.domain, self.known, x, y)?,
                _ => false,
            };
            if !same {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

/// The families with their digits at the k of the window, where the letters are `at`.
fn seen(store: &mut ExpressionStore, list: &[Family], at: &BTreeMap<String, ExprId>, window: i64) -> Res<Vec<Seen>> {
    let mut out = Vec::with_capacity(list.len());
    for family in list {
        let there = family.map(store, &mut |s, e| s.substitute(e, at))?;
        let mut found = Vec::new();
        for k in order(window).take(if family.whole.is_some() { usize::MAX } else { 1 }) {
            let one = there.map(store, &mut |s, e| at_k(s, e, k))?;
            let of = |store: &mut ExpressionStore, e: Option<ExprId>, far: f64| match e {
                None => Ok(Some(far)),
                Some(e) => digits(store, e),
            };
            let lo = of(store, one.lo, f64::NEG_INFINITY)?;
            let hi = if one.hi == one.lo && one.lo.is_some() {
                lo
            } else {
                of(store, one.hi, f64::INFINITY)?
            };
            if let (Some(lo), Some(hi)) = (lo, hi) {
                found.push((k, (lo, hi)));
            }
        }
        out.push(Seen {
            family: family.clone(),
            digits: found,
        });
    }
    Ok(out)
}

/// The k at which the family g agrees in its digits with the one value f.
fn near(f: &Seen, g: &Seen) -> Vec<i64> {
    // One value has no k, and the digits of √(5 − y²) at y = √5 are not found.
    if g.family.whole.is_none() && (f.digits.is_empty() || g.digits.is_empty()) {
        return vec![0];
    }
    let Some((_, d)) = f.digits.first() else {
        return Vec::new();
    };
    g.digits
        .iter()
        .filter(|(_, e)| close(*d, *e))
        .map(|(k, _)| *k)
        .collect()
}

/// The k of one family that others are shown to have.
#[derive(Default)]
pub struct Met {
    /// A link, the k of the other family, and whether the link leads to it (or from it).
    pub links: Vec<(Link, Whole, bool)>,
    /// Single k.
    pub points: Vec<i64>,
}

impl Met {
    /// Whether every k of `whole` is met. Beyond every end the pattern repeats with the product of the steps, so one
    /// such period on each side is enough.
    pub fn all_of(&self, whole: &Whole) -> bool {
        let steps = self.links.iter().filter(|l| !l.2).map(|l| l.0.m.abs());
        let period = steps.fold(1i64, |a, m| a.saturating_mul(m));
        let mut far = whole.reach();
        for (link, ks, forward) in &self.links {
            let reach = ks.reach();
            far = far.max(if *forward {
                reach + link.s.abs()
            } else {
                reach * link.m.abs() + link.s.abs()
            });
        }
        far = self.points.iter().map(|k| k.abs()).fold(far, i64::max);
        let far = far.saturating_add(period.saturating_mul(2)).saturating_add(2);
        if far > 100_000 {
            return false;
        }
        let met = |k: i64| {
            self.points.contains(&k)
                || self.links.iter().any(|(l, ks, forward)| {
                    if *forward {
                        ks.has(l.m * k + l.s)
                    } else {
                        (k - l.s) % l.m == 0 && ks.has((k - l.s) / l.m)
                    }
                })
        };
        (-far..=far).filter(|k| whole.has(*k)).all(met)
    }
}

/// `q` as a floating-point number.
pub fn to_float(q: &Rational) -> f64 {
    let big = q.num.bit_len().max(q.den.bit_len());
    // Both parts within the range of f64.
    let shift = big.saturating_sub(1000) as i64;
    let part = |n: &BigInt| n.to_f64_scaled(-shift, false, Round::Nearest).unwrap_or(f64::NAN);
    part(&q.num) / part(&q.den)
}

/// Digits of a number, only to suggest a match; `None` where it has no value or none is found. The precision grows until
/// a small value such as 1/√(e^(64π²)) shows its digits. What still cannot be told from 0 is given as 0.
pub fn digits(store: &mut ExpressionStore, e: ExprId) -> Res<Option<f64>> {
    let mut found = None;
    let mut bits = BITS;
    while bits <= MOST_BITS {
        match enclose(store, e, bits) {
            Ok(Enclosed::Bounds(b)) => {
                let (lo, hi) = (to_float(&b.lo), to_float(&b.hi));
                if hi - lo <= 1e-12 * lo.abs().max(hi.abs()) {
                    return Ok(lo.is_finite().then_some(lo));
                }
                found = (hi - lo < 1e-9).then_some(0.0);
            }
            Ok(Enclosed::Unknown) => {}
            Ok(_) => return Ok(None),
            Err(e) if matches!(e.code, Code::Resource(_)) => return Err(e),
            Err(_) => return Ok(None),
        }
        bits *= 4;
    }
    Ok(found)
}

fn close(a: Digits, b: Digits) -> bool {
    // Small values are told apart too: 1/√(e^(π²k²)). A zero is seen only up to its digits.
    let one = |a: f64, b: f64| {
        let size = a.abs().max(b.abs());
        a == b || size < 1e-16 || (a - b).abs() <= 1e-9 * size
    };
    one(a.0, b.0) && one(a.1, b.1)
}

/// 0, 1, −1, 2, −2, …
pub fn order(window: i64) -> impl Iterator<Item = i64> {
    std::iter::once(0).chain((1..=window).flat_map(|n| [n, -n]))
}

/// The value at k = n.
pub fn at_k(store: &mut ExpressionStore, value: ExprId, n: i64) -> Res<ExprId> {
    let n = store.integer(n)?;
    store.substitute(value, &BTreeMap::from([(K.to_string(), n)]))
}
