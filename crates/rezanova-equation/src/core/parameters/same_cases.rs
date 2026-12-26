// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! Whether two lists of cases say the same, for the checker. Two pairs are compared:
//! - an answer and the same answer under assumptions ([`Compared`], EQUATION-CHECK1);
//! - an answer and its tidied form ([`says_the_same`], EQUATION-TIDY2, `docs/architecture/equation/tidy2-spec.md` §4).
//!
//! Nothing here calls the code that wrote the second list (`core/tidy`). It uses the prover's exact answers, and rules
//! of its own for values: √(c·A) = √c·√A for a number c > 0, √(s²·t) = s·√t, and over ℂ √(−n) = i·√n for a number n > 0.

use rezanova_bigint::BigInt;

use crate::core::algebra::integer::{igcd, imul, iquot};
use crate::core::algebra::rational::{Rational, r_divide, r_from_integer, r_multiply, rational};
use crate::core::execution::{Code, EqError, Res};
use crate::core::parameters::prover::{Held, Implied, all_hold, can_hold, implies, look_inside, needs, written};
use crate::core::parameters::specialize::instantiate;
use crate::core::parameters::surd::Under;
use crate::core::parameters::verify::{Values, same_set};
use crate::core::representation::angles::expand_deep;
use crate::core::representation::closed_zero::closed_form_is_zero;
use crate::core::representation::expression::{ExprId, ExpressionStore, Func, Node};
use crate::core::representation::kernel_identity::{kernel_identity_holds, kernel_normal_form};
use crate::core::representation::relation::{Condition, Domain, condition_key};
use crate::core::representation::solution_set::{
    Case, Endpoint, Interval, Point, PointValue, RegionCell, SolutionSet, value_expression, value_key,
};

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn no_method<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::NotChecked,
        reason,
    })
}

/// The full and the assumed answer as cases, with the assumptions, for the checker.
pub struct Compared<'a> {
    /// ℝ or ℂ.
    pub domain: Domain,
    /// The assumptions.
    pub given: Vec<Condition>,
    /// The full answer's cases.
    pub full: &'a [Case],
    /// The assumed answer's cases.
    pub kept: &'a [Case],
    /// The keys of the full answer's sets: equal keys, equal sets.
    pub full_keys: Vec<String>,
    /// The keys of the assumed answer's sets.
    pub kept_keys: Vec<String>,
}

impl Compared<'_> {
    /// The two answers compared at one point where the assumptions hold: exactly one kept case holds there, with the
    /// set of the full answer's case. A difference is a contradiction, written with the point's values. A point where
    /// the full answer itself has no single case, or a condition is not decided, says nothing.
    fn compare_at(&self, store: &mut ExpressionStore, at: &Values) -> Res<bool> {
        if all_hold(store, &self.given, at, self.domain)? != Some(true) {
            return Ok(false);
        }
        let mut holding = [Vec::new(), Vec::new()];
        for (which, cases) in [self.full, self.kept].into_iter().enumerate() {
            for (i, c) in cases.iter().enumerate() {
                match all_hold(store, &c.conditions, at, self.domain)? {
                    Some(true) => holding[which].push(i),
                    Some(false) => {}
                    None => return Ok(false),
                }
            }
        }
        let [&[f], kept] = [holding[0].as_slice(), holding[1].as_slice()] else {
            return Ok(false);
        };
        let reason = match kept {
            [k] if self.kept_keys[*k] == self.full_keys[f] => return Ok(true),
            [k] => {
                // Two written forms may still agree at the point.
                let a = instantiate(store, &self.kept[*k].set, at, self.domain)?;
                let b = instantiate(store, &self.full[f].set, at, self.domain)?;
                if let (Some(a), Some(b)) = (&a, &b)
                    && same_set(store, a, b)?
                {
                    return Ok(true);
                }
                "the answer under the assumptions differs from the full answer"
            }
            [] => "no case covers these values, which the assumptions allow",
            _ => "two cases with different answers hold for these values",
        };
        let values = written(store, at)?;
        store.ctx.refute(values);
        fail(reason)
    }

    /// Whether `given` and `from` imply every condition of `to`. A point where they do not is compared.
    fn implied(&self, store: &mut ExpressionStore, from: &[Condition], to: &[Condition]) -> Res<bool> {
        let mut known = self.given.clone();
        known.extend(from.iter().copied());
        for c in to {
            match implies(store, &known, c, self.domain)? {
                Implied::Yes => {}
                Implied::No(at) => {
                    self.compare_at(store, &at)?;
                    return Ok(false);
                }
                Implied::Unknown => return Ok(false),
            }
        }
        Ok(true)
    }

    /// Whether the assumed answer equals the full one wherever the assumptions hold, given that the full answer's
    /// cases cover every value once:
    /// - every full case is impossible under the assumptions, or implies a kept case with the same set;
    /// - every kept case implies a full case with the same set, so it holds only there; otherwise no full case with
    ///   another set can hold with it.
    pub fn proven(&self, store: &mut ExpressionStore) -> Res<bool> {
        for (f, case) in self.full.iter().enumerate() {
            let mut with = self.given.clone();
            with.extend(case.conditions.iter().copied());
            match can_hold(store, &with, self.domain)? {
                Held::Never => continue,
                Held::At(at) => {
                    self.compare_at(store, &at)?;
                }
                Held::Unknown => {}
            }
            let mut found = false;
            for k in (0..self.kept.len()).filter(|&k| self.kept_keys[k] == self.full_keys[f]) {
                if self.implied(store, &case.conditions, &self.kept[k].conditions)? {
                    found = true;
                    break;
                }
            }
            if !found {
                return Ok(false);
            }
        }
        for (k, case) in self.kept.iter().enumerate() {
            let mut tied = false;
            for f in (0..self.full.len()).filter(|&f| self.full_keys[f] == self.kept_keys[k]) {
                if self.implied(store, &case.conditions, &self.full[f].conditions)? {
                    tied = true;
                    break;
                }
            }
            if tied {
                continue;
            }
            for f in (0..self.full.len()).filter(|&f| self.full_keys[f] != self.kept_keys[k]) {
                let mut both = self.given.clone();
                both.extend(case.conditions.iter().chain(&self.full[f].conditions).copied());
                match can_hold(store, &both, self.domain)? {
                    Held::Never => {}
                    Held::At(at) => {
                        self.compare_at(store, &at)?;
                        return Ok(false);
                    }
                    Held::Unknown => return Ok(false),
                }
            }
        }
        Ok(true)
    }

    /// One exact point inside each kept case, compared.
    pub fn tested(&self, store: &mut ExpressionStore) -> Res<()> {
        for case in self.kept {
            let mut with = self.given.clone();
            with.extend(case.conditions.iter().copied());
            let compared = match look_inside(store, &with, self.domain)? {
                Held::Never => true,
                Held::At(at) => self.compare_at(store, &at)?,
                Held::Unknown => false,
            };
            if !compared {
                return no_method("no exact value was found inside a case under the assumptions");
            }
        }
        Ok(())
    }
}

// ---- an answer and its tidied form ----

/// Whether `after` says the same as `before` wherever `given` holds. `leads_to[i]` is the new case the old case i
/// became, and `None` where the old case is claimed to be impossible; it is only a hint, everything is proven here:
/// - an old case without a new one can never hold, and any other implies its new case;
/// - every new case implies an old one that became it, so it claims nothing where the old list claims nothing;
/// - the two have the same solutions wherever the old case holds.
///
/// `false` means only that this is not shown.
pub fn says_the_same(
    store: &mut ExpressionStore,
    domain: Domain,
    given: &[Condition],
    before: &[Case],
    after: &[Case],
    leads_to: &[Option<usize>],
) -> Res<bool> {
    if leads_to.len() != before.len() {
        return Ok(false);
    }
    let follows = |store: &mut ExpressionStore, from: &[Condition], to: &[Condition]| -> Res<bool> {
        let mut known = given.to_vec();
        known.extend(from.iter().copied());
        for c in to {
            store.ctx.tick(1)?;
            if !matches!(implies(store, &known, c, domain)?, Implied::Yes) {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let mut from: Vec<Option<usize>> = vec![None; after.len()];
    for (i, (old, to)) in before.iter().zip(leads_to).enumerate() {
        let Some(k) = *to else {
            let mut all = given.to_vec();
            all.extend(old.conditions.iter().copied());
            if !matches!(can_hold(store, &all, domain)?, Held::Never) {
                return Ok(false);
            }
            continue;
        };
        let Some(new) = after.get(k) else {
            return Ok(false);
        };
        if !follows(store, &old.conditions, &new.conditions)? {
            return Ok(false);
        }
        if from[k].is_none() && follows(store, &new.conditions, &old.conditions)? {
            from[k] = Some(i);
        }
        let mut known = given.to_vec();
        known.extend(old.conditions.iter().copied());
        if !(Same { domain, known }).set(store, &old.set, &new.set)? {
            return Ok(false);
        }
    }
    Ok(from.iter().all(Option::is_some))
}

/// Whether two values exist at the same places among those where `known` holds, and are equal there. `false` means only
/// that this is not shown.
pub fn same_value(store: &mut ExpressionStore, domain: Domain, known: &[Condition], a: ExprId, b: ExprId) -> Res<bool> {
    let known = known.to_vec();
    Same { domain, known }.expression(store, a, b)
}

/// Sets and values compared wherever the known conditions hold.
struct Same {
    domain: Domain,
    known: Vec<Condition>,
}

/// Whether each of `a` has its like in `b`, and each of `b` in `a`.
fn paired<T>(
    store: &mut ExpressionStore,
    a: &[T],
    b: &[T],
    like: &mut dyn FnMut(&mut ExpressionStore, &T, &T) -> Res<bool>,
) -> Res<bool> {
    let mut met = vec![false; b.len()];
    for x in a {
        let mut found = false;
        for (y, met) in b.iter().zip(met.iter_mut()) {
            store.ctx.tick(1)?;
            if like(store, x, y)? {
                found = true;
                *met = true;
                break;
            }
        }
        if !found {
            return Ok(false);
        }
    }
    for (y, met) in b.iter().zip(met) {
        if met {
            continue;
        }
        let mut found = false;
        for x in a {
            if like(store, x, y)? {
                found = true;
                break;
            }
        }
        if !found {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Same {
    fn with(&self, more: &[Condition]) -> Same {
        let mut known = self.known.clone();
        known.extend(more.iter().copied());
        Same {
            domain: self.domain,
            known,
        }
    }

    fn set(&self, store: &mut ExpressionStore, a: &SolutionSet, b: &SolutionSet) -> Res<bool> {
        use SolutionSet as S;
        Ok(match (a, b) {
            (
                S::Finite {
                    variables: v,
                    points: p,
                },
                S::Finite {
                    variables: w,
                    points: q,
                },
            )
            | (
                S::Cofinite {
                    variables: v,
                    except: p,
                },
                S::Cofinite {
                    variables: w,
                    except: q,
                },
            ) => v == w && paired(store, p, q, &mut |s, x, y| self.point(s, x, y))?,
            (
                S::Intervals {
                    variables: v,
                    intervals: p,
                },
                S::Intervals {
                    variables: w,
                    intervals: q,
                },
            ) => v == w && paired(store, p, q, &mut |s, x, y| self.interval(s, x, y))?,
            (S::Union(p), S::Union(q)) => paired(store, p, q, &mut |s, x, y| self.set(s, x, y))?,
            (S::PeriodicSet(p), S::PeriodicSet(q)) => {
                p.variables == q.variables
                    && self.value(store, &p.period, &q.period)?
                    && self.interval(store, &p.range, &q.range)?
                    && paired(store, &p.components, &q.components, &mut |s, x, y| {
                        self.interval(s, x, y)
                    })?
            }
            (
                S::IntervalFamily {
                    variables: v,
                    parameter: n,
                    from: f,
                    to: t,
                    lo,
                    hi,
                    lo_closed: lc,
                    hi_closed: hc,
                },
                S::IntervalFamily {
                    variables: w,
                    parameter: m,
                    from: g,
                    to: u,
                    lo: lo2,
                    hi: hi2,
                    lo_closed: ld,
                    hi_closed: hd,
                },
            ) => {
                (v, n, f, t, lc, hc) == (w, m, g, u, ld, hd)
                    && self.expression(store, *lo, *lo2)?
                    && self.expression(store, *hi, *hi2)?
            }
            (S::RootSet { variables: v, poly: p }, S::RootSet { variables: w, poly: q }) => v == w && p == q,
            (
                S::Periodic {
                    variables: v,
                    values: p,
                    integer_parameters: n,
                    constraints: c,
                },
                S::Periodic {
                    variables: w,
                    values: q,
                    integer_parameters: m,
                    constraints: d,
                },
            )
            | (
                S::Parametric {
                    variables: v,
                    values: p,
                    free_parameters: n,
                    constraints: c,
                },
                S::Parametric {
                    variables: w,
                    values: q,
                    free_parameters: m,
                    constraints: d,
                },
            ) => {
                let keys =
                    |s: &ExpressionStore, l: &[Condition]| l.iter().map(|c| condition_key(s, c)).collect::<Vec<_>>();
                if v != w || n != m || p.len() != q.len() || keys(store, c) != keys(store, d) {
                    return Ok(false);
                }
                let inside = self.with(c);
                for (x, y) in p.iter().zip(q) {
                    if !inside.expression(store, *x, *y)? {
                        return Ok(false);
                    }
                }
                true
            }
            (S::Cylindrical { variables: v, cells: p }, S::Cylindrical { variables: w, cells: q }) => {
                v == w && self.cells(store, p, q)?
            }
            (S::ReducedForm(p), S::ReducedForm(q)) => p.hash == q.hash,
            // A list inside a set is not tidied.
            (S::CaseTree(p), S::CaseTree(q)) => {
                let keys = |s: &ExpressionStore, c: &Case| -> Vec<String> {
                    c.conditions.iter().map(|c| condition_key(s, c)).collect()
                };
                if p.len() != q.len() {
                    return Ok(false);
                }
                for (x, y) in p.iter().zip(q) {
                    if keys(store, x) != keys(store, y) || !self.with(&x.conditions).set(store, &x.set, &y.set)? {
                        return Ok(false);
                    }
                }
                true
            }
            (S::Truth(p), S::Truth(q)) => p == q,
            _ => false,
        })
    }

    fn cells(&self, store: &mut ExpressionStore, a: &[RegionCell], b: &[RegionCell]) -> Res<bool> {
        if a.len() != b.len() {
            return Ok(false);
        }
        for (x, y) in a.iter().zip(b) {
            let same = (x.lo_closed, x.hi_closed) == (y.lo_closed, y.hi_closed)
                && self.end(store, &x.lo, &y.lo)?
                && self.end(store, &x.hi, &y.hi)?
                && match (&x.children, &y.children) {
                    (None, None) => true,
                    (Some(p), Some(q)) => self.cells(store, p, q)?,
                    _ => false,
                };
            if !same {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn point(&self, store: &mut ExpressionStore, a: &Point, b: &Point) -> Res<bool> {
        if a.len() != b.len() {
            return Ok(false);
        }
        for (x, y) in a.iter().zip(b) {
            if !self.value(store, x, y)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn interval(&self, store: &mut ExpressionStore, a: &Interval, b: &Interval) -> Res<bool> {
        Ok((a.lo_closed, a.hi_closed) == (b.lo_closed, b.hi_closed)
            && self.end(store, &a.lo, &b.lo)?
            && self.end(store, &a.hi, &b.hi)?)
    }

    fn end(&self, store: &mut ExpressionStore, a: &Endpoint, b: &Endpoint) -> Res<bool> {
        match (a, b) {
            (Endpoint::Infinity(x), Endpoint::Infinity(y)) => Ok(x == y),
            (Endpoint::Value(x), Endpoint::Value(y)) => self.value(store, x, y),
            _ => Ok(false),
        }
    }

    fn value(&self, store: &mut ExpressionStore, a: &PointValue, b: &PointValue) -> Res<bool> {
        if let (PointValue::Root(x), PointValue::Root(y)) = (a, b) {
            return Ok(x == y);
        }
        if matches!(a, PointValue::Root(_)) || matches!(b, PointValue::Root(_)) {
            return Ok(false);
        }
        if let (PointValue::Algebraic { form: f, .. }, PointValue::Algebraic { form: g, .. }) = (a, b) {
            // The root is the value; a closed form beside it must stay one of that value.
            return Ok(value_key(store, a)? == value_key(store, b)?
                && match (f, g) {
                    (None, None) => true,
                    (Some(f), Some(g)) => self.expression(store, *f, *g)?,
                    _ => false,
                });
        }
        let (x, y) = (value_expression(store, a)?, value_expression(store, b)?);
        self.expression(store, x, y)
    }

    /// Whether x and y have a value at the same places, and there the same one.
    fn expression(&self, store: &mut ExpressionStore, x: ExprId, y: ExprId) -> Res<bool> {
        Ok(x == y || self.defined_alike(store, x, y)? && self.equal(store, x, y)?)
    }

    fn defined_alike(&self, store: &mut ExpressionStore, x: ExprId, y: ExprId) -> Res<bool> {
        let (Some(p), Some(q)) = (needs(store, x, self.domain)?, needs(store, y, self.domain)?) else {
            return Ok(false);
        };
        // Written alike, so that one condition is seen in both.
        let alike = |s: &mut ExpressionStore, list: Vec<Condition>| -> Res<Vec<Condition>> {
            let mut out = Vec::with_capacity(list.len());
            for c in list {
                let e = self.open(s, c.expr)?;
                // A number > 0 in front changes no sign.
                let terms = match s.node(e).clone() {
                    Node::Add(terms) => terms,
                    _ => vec![e],
                };
                let e = over_common_number(s, &terms)?.map_or(e, |(_, a)| a);
                out.push(Condition::unary(c.kind, e));
            }
            Ok(out)
        };
        let (p, q) = (alike(store, p)?, alike(store, q)?);
        for (from, to) in [(&p, &q), (&q, &p)] {
            let known = self.with(from).known;
            for c in to {
                if !matches!(implies(store, &known, c, self.domain)?, Implied::Yes) {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    }

    /// `e` multiplied out inside and outside its roots: two forms of one value are then mostly the same expression.
    /// What stands under a root is known only once it is multiplied out, so that powers of e are read twice.
    fn open(&self, store: &mut ExpressionStore, e: ExprId) -> Res<ExprId> {
        let e = functions_open(store, e, self.domain)?;
        let e = expand_deep(store, e)?;
        let e = plain_roots(store, e, self.domain)?;
        let e = functions_open(store, e, self.domain)?;
        expand_deep(store, e)
    }

    /// Whether x and y are the same where both are defined.
    fn equal(&self, store: &mut ExpressionStore, x: ExprId, y: ExprId) -> Res<bool> {
        let (x, y) = (where_defined(store, x)?, where_defined(store, y)?);
        let (x, y) = (self.open(store, x)?, self.open(store, y)?);
        if x == y || kernel_identity_holds(store, x, y)? == Some(true) {
            return Ok(true);
        }
        let d = store.sub(x, y)?;
        let letters = store.free_symbols(&[d])?;
        if letters.is_empty() {
            return closed_form_is_zero(store, d);
        }
        Under::new(&self.known, self.domain, &letters).zero(store, d)
    }
}

/// The largest number whose powers are looked for under a root.
const FACTORS: u64 = 1_000;

/// `e` as it is where it is defined: a product with a factor 0 is 0, and a whole power of a power is one power,
/// (√u)² = u. The store keeps 0·u and (√u)² where u is not defined everywhere; only values where they are defined are
/// compared. A whole power m of eᶻ is e^(mz) in ℂ too, so (u^q)^m = u^(qm) wherever u^q has a value.
fn where_defined(store: &mut ExpressionStore, e: ExprId) -> Res<ExprId> {
    let mut by: std::collections::BTreeMap<ExprId, ExprId> = std::collections::BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let part = |c: &ExprId| by.get(c).copied().unwrap_or(*c);
        let next = match store.node(n).clone() {
            Node::Mul(args) => {
                let args: Vec<ExprId> = args.iter().map(part).collect();
                if args
                    .iter()
                    .any(|a| store.number_value(*a).is_some_and(|q| q.num.is_zero()))
                {
                    store.integer(0)?
                } else {
                    store.mul(&args)?
                }
            }
            Node::Add(args) => {
                let args: Vec<ExprId> = args.iter().map(part).collect();
                store.add(&args)?
            }
            Node::Pow { base, exponent } => {
                let (base, exponent) = (part(&base), part(&exponent));
                let whole = store.number_value(exponent).is_some_and(|m| m.den.is_one());
                match store.node(base).clone() {
                    Node::Pow { base: u, exponent: q } if whole && store.number_value(q).is_some() => {
                        let k = store.mul2(q, exponent)?;
                        store.pow(u, k)?
                    }
                    _ => store.pow(base, exponent)?,
                }
            }
            Node::Apply { func, arg } => store.apply(func, part(&arg))?,
            _ => n,
        };
        // Like terms that cancel stay as 0·t in the store.
        let next = match store.node(next).clone() {
            Node::Mul(args)
                if args
                    .iter()
                    .any(|a| store.number_value(*a).is_some_and(|q| q.num.is_zero())) =>
            {
                store.integer(0)?
            }
            Node::Add(terms) => {
                let zero = |s: &ExpressionStore, t: ExprId| match s.node(t) {
                    Node::Mul(args) => args.iter().any(|a| s.number_value(*a).is_some_and(|q| q.num.is_zero())),
                    _ => s.number_value(t).is_some_and(|q| q.num.is_zero()),
                };
                let kept: Vec<ExprId> = terms.iter().copied().filter(|t| !zero(store, *t)).collect();
                if kept.len() == terms.len() {
                    next
                } else {
                    store.add(&kept)?
                }
            }
            _ => next,
        };
        if next != n {
            by.insert(n, next);
        }
    }
    Ok(by.get(&e).copied().unwrap_or(e))
}

/// Over ℝ, (eᵘ)^q as e^(qu), before products of powers of e are taken apart; and in every function, powers of sums
/// multiplied out: e^((k + 1)²) is e^(k² + 2k + 1).
fn functions_open(store: &mut ExpressionStore, e: ExprId, domain: Domain) -> Res<ExprId> {
    let mut by = std::collections::BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        match store.node(n).clone() {
            Node::Pow { base, exponent } if domain == Domain::Real && store.number_value(exponent).is_some() => {
                let base = store.replace(base, &by)?;
                if let Node::Apply { func: Func::Exp, arg } = store.node(base).clone() {
                    let u = store.mul2(exponent, arg)?;
                    let u = powers_open(store, u)?;
                    by.insert(n, store.exp(u)?);
                }
            }
            Node::Apply { func, arg } => {
                let u = store.replace(arg, &by)?;
                let u = powers_open(store, u)?;
                if u != arg {
                    by.insert(n, store.apply(func, u)?);
                }
            }
            _ => {}
        }
    }
    store.replace(e, &by)
}

/// `u` as one quotient of multiplied out polynomials, if it has a whole power of a sum.
fn powers_open(store: &mut ExpressionStore, u: ExprId) -> Res<ExprId> {
    for n in store.postorder(&[u])? {
        store.ctx.tick(1)?;
        if let Node::Pow { base, exponent } = store.node(n)
            && matches!(store.node(*base), Node::Add(_))
            && store.number_value(*exponent).is_some_and(|q| q.den.is_one())
        {
            return Ok(kernel_normal_form(store, u, None)?.unwrap_or(u));
        }
    }
    Ok(u)
}

/// The same value with numbers taken out of its roots, so that √(4a) and √a are read as one root, and with powers of
/// sums under them multiplied out.
fn plain_roots(store: &mut ExpressionStore, e: ExprId, domain: Domain) -> Res<ExprId> {
    let mut by = std::collections::BTreeMap::new();
    for n in store.postorder(&[e])? {
        store.ctx.tick(1)?;
        let Node::Pow { base, exponent } = store.node(n).clone() else {
            continue;
        };
        let Some(q) = store.number_value(exponent).cloned() else {
            continue;
        };
        if q.den.is_one() {
            continue;
        }
        let base = store.replace(base, &by)?;
        let base = powers_open(store, base)?;
        let new = match store.node(base).clone() {
            node @ (Node::Add(_) | Node::Mul(_)) => {
                let terms = match node {
                    Node::Add(terms) => terms,
                    _ => vec![base],
                };
                // The common number c > 0 of the terms: (c·A)^q = c^q·A^q.
                let Some((c, a)) = over_common_number(store, &terms)? else {
                    continue;
                };
                let c = store.number(c)?;
                let (r, a) = (number_root(store, c, exponent, domain)?, store.pow(a, exponent)?);
                store.mul(&[r, a])?
            }
            Node::Number(_) => number_root(store, base, exponent, domain)?,
            _ => store.pow(base, exponent)?,
        };
        by.insert(n, new);
    }
    store.replace(e, &by)
}

/// The common number c > 0 of the terms, and their sum over c.
fn over_common_number(store: &mut ExpressionStore, terms: &[ExprId]) -> Res<Option<(Rational, ExprId)>> {
    let (mut num, mut den) = (BigInt::ZERO, BigInt::ONE);
    let mut parts = Vec::with_capacity(terms.len());
    for t in terms {
        let (c, rest) = match store.number_value(*t).cloned() {
            Some(c) => (c, store.integer(1)?),
            None => store.split_coefficient(*t)?,
        };
        num = igcd(&mut store.ctx, &num, &c.num)?;
        let g = igcd(&mut store.ctx, &den, &c.den)?;
        let k = iquot(&mut store.ctx, &c.den, &g)?;
        den = imul(&mut store.ctx, &den, &k)?;
        parts.push((c, rest));
    }
    let c = rational(&mut store.ctx, num, den)?;
    if !c.num.is_positive() {
        return Ok(None);
    }
    let mut sum = Vec::with_capacity(parts.len());
    for (k, rest) in parts {
        let k = r_divide(&mut store.ctx, &k, &c)?;
        let k = store.number(k)?;
        sum.push(store.mul(&[k, rest])?);
    }
    Ok(Some((c, store.add(&sum)?)))
}

/// n^(p/k) for a number n: sᵏ taken out of n = sᵏ·t, each checked by multiplying back, and over ℂ i out of √n < 0.
fn number_root(store: &mut ExpressionStore, n: ExprId, exponent: ExprId, domain: Domain) -> Res<ExprId> {
    let plain = store.pow(n, exponent)?;
    let (Some(v), Some(q)) = (store.number_value(n).cloned(), store.number_value(exponent).cloned()) else {
        return Ok(plain);
    };
    let two = BigInt::from(2u64);
    if v.num.is_negative() {
        if domain != Domain::Complex || q.den != two {
            return Ok(plain);
        }
        let m = store.neg(n)?;
        let root = number_root(store, m, exponent, domain)?;
        let (i, p) = (store.imaginary_unit()?, store.integer(q.num)?);
        let turned = store.pow(i, p)?;
        return store.mul(&[turned, root]);
    }
    if v.num.is_zero() || q.den > BigInt::from(8u64) {
        return Ok(plain);
    }
    let mut outside = Vec::new();
    let mut inside = Vec::new();
    for part in [&v.num, &v.den] {
        let (mut s, mut t) = (BigInt::ONE, part.clone());
        for d in 2..=FACTORS {
            let mut power = BigInt::ONE;
            let mut k = BigInt::ZERO;
            while k < q.den {
                power = &power * &BigInt::from(d);
                k = &k + &BigInt::ONE;
            }
            if power > t {
                break;
            }
            store.ctx.tick(1)?;
            while (&t % &power).is_zero() {
                t = &t / &power;
                s = &s * &BigInt::from(d);
            }
        }
        outside.push(s);
        inside.push(t);
    }
    if outside.iter().all(BigInt::is_one) {
        return Ok(plain);
    }
    let s = rational(&mut store.ctx, outside[0].clone(), outside[1].clone())?;
    let t = rational(&mut store.ctx, inside[0].clone(), inside[1].clone())?;
    let mut back = r_from_integer(&mut store.ctx, &BigInt::ONE)?;
    let mut k = BigInt::ZERO;
    while k < q.den {
        back = r_multiply(&mut store.ctx, &back, &s)?;
        k = &k + &BigInt::ONE;
    }
    back = r_multiply(&mut store.ctx, &back, &t)?;
    if back != v {
        return fail("a power taken out of a root");
    }
    let (s, t, p) = (store.number(s)?, store.number(t)?, store.integer(q.num)?);
    let (s, t) = (store.pow(s, p)?, store.pow(t, exponent)?);
    store.mul(&[s, t])
}

#[cfg(test)]
#[path = "same_cases_tests.rs"]
mod tests;
