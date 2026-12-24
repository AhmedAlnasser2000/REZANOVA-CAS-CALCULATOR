// SPDX-License-Identifier: Apache-2.0
// Copyright (c) 2026 Ahmed Faisal Alnasser

//! The Equation read model (port of `src/lib/symbolic-engine/equation/result-read.ts`): a document read back into core
//! values in a given store. Root binders are matched exactly: a real binder must isolate exactly one real root of its
//! (minimal) polynomial, which stands once in the document's list ([`crate::stored_polynomials`]), between its rational
//! bounds; a complex binder must carry the canonical isolation disk of one
//! root. Reading builds nodes in the store, as TypeScript's does, in the same order.
//!
//! An isolated real root is read back through its certificate (`certifyIsolated`, W0C-1 PORT3). Not ported yet
//! (PORT4): isolated points (`certifyPoint`), and `sameSet`, which the replay reaches only when two sets' keys differ.

use std::collections::BTreeMap;

use rezanova_contract::json::Json;

use crate::core::numeric::isolated::certify_isolated;
use crate::core::numeric::krawczyk::certify_point;
use crate::core::parameters::verify::same_set;

use crate::core::algebra::rational::Rational;
use crate::core::algebraic::root_of::{RootOf, compare_real};
use crate::core::execution::{Code, EqError, Res, Stop};
use crate::core::insertion::InsertionMap;
use crate::core::representation::evaluate::{ExactValue, as_root};
use crate::core::representation::expression::{ExprId, ExpressionStore, Node, PointBound};
use crate::core::representation::mathjson::read_expression;
use crate::core::representation::relation::{
    Condition, ConditionKind, Op, ProblemInput, Relation, RelationProblem, canonical_relation, relation_key,
    relation_problem,
};
use crate::core::representation::root_identity::minimal_polynomial;
use crate::core::representation::solution_set::{
    Case, Endpoint, EquationOutcome, Interval, PeriodicSet, PointValue, RegionCell, RootValue, SolutionSet,
    normalize_set, set_key,
};
use crate::stored_polynomials::StoredPolynomials;

fn fail<T>(reason: &'static str) -> Res<T> {
    Err(EqError {
        code: Code::VerificationFailed,
        reason,
    })
}

fn field<'a>(v: &'a Json, key: &str) -> &'a Json {
    const NULL: Json = Json::Null;
    v.get(key).unwrap_or(&NULL)
}

fn items(v: &Json) -> &[Json] {
    v.as_array().unwrap_or(&[])
}

fn names(v: &Json) -> Vec<String> {
    items(v).iter().filter_map(|s| s.as_str().map(str::to_string)).collect()
}

fn rational_of(store: &mut ExpressionStore, v: &Json) -> Res<Rational> {
    let Ok(id) = read_expression(store, field(v, "mathJson"))? else {
        return fail("a bound is not readable");
    };
    match store.node(id) {
        Node::Number(q) => Ok(q.clone()),
        _ => fail("a bound is not rational"),
    }
}

/// An indexed real root binder: its polynomial in its own symbol, its index and bounds.
#[derive(Clone, Debug)]
pub struct IndexedBinder {
    own: ExprId,
    symbol: String,
    index: usize,
    bounds: Option<(Rational, Rational)>,
}

/// Root binders of a document, decoded in a store, and a reader of math leaves that inlines them.
#[derive(Clone, Debug, Default)]
pub struct RootBinders {
    /// Algebraic numbers, by symbol, in the document's binder order (the display walks them in it).
    pub algebraic: InsertionMap<String, PointValue>,
    /// Indexed real roots, by symbol.
    pub indexed: BTreeMap<String, IndexedBinder>,
    /// Isolated values (certified numerics), by symbol.
    pub isolated: BTreeMap<String, ExprId>,
}

impl RootBinders {
    /// A math leaf as a core expression, with algebraic binders inlined (indexed roots are refused inside expressions).
    pub fn read(&self, store: &mut ExpressionStore, v: &Json) -> Res<ExprId> {
        let Ok(id) = read_expression(store, field(v, "mathJson"))? else {
            return fail("a math value is not readable by the core");
        };
        let free = store.free_symbols(&[id])?;
        if free.iter().any(|s| self.indexed.contains_key(s)) {
            return fail("an indexed root occurs inside an expression");
        }
        let mut env = BTreeMap::new();
        for s in &free {
            if let Some(PointValue::Algebraic { root, .. }) = self.algebraic.get(s) {
                let node = store.algebraic(root)?;
                env.insert(s.clone(), node);
            }
        }
        for s in &free {
            if let Some(&node) = self.isolated.get(s) {
                env.insert(s.clone(), node);
            }
        }
        if env.is_empty() {
            Ok(id)
        } else {
            store.substitute(id, &env)
        }
    }

    /// An indexed root as a root in `variable`.
    pub fn indexed_value(&self, store: &mut ExpressionStore, b: &IndexedBinder, variable: &str) -> Res<PointValue> {
        let x = store.symbol(variable)?;
        let poly = store.substitute(b.own, &BTreeMap::from([(b.symbol.clone(), x)]))?;
        let (lo, hi) = match &b.bounds {
            Some((lo, hi)) => (Some(lo.clone()), Some(hi.clone())),
            None => (None, None),
        };
        Ok(PointValue::Root(Box::new(RootValue {
            poly,
            variable: variable.to_string(),
            index: b.index,
            lo,
            hi,
        })))
    }
}

/// The isolated roots of one stored polynomial, once a binder has asked for them.
#[derive(Clone, Default)]
struct KnownRoots {
    reals: Option<Vec<RootOf>>,
    all: Option<Vec<RootOf>>,
}

/// `readRootBinders`.
pub fn read_root_binders(store: &mut ExpressionStore, doc: &Json) -> Res<RootBinders> {
    let p = field(doc, "primary");
    let mut out = RootBinders::default();
    let mut polynomials = StoredPolynomials::read(&mut store.ctx, p)?;
    let mut roots_of = vec![KnownRoots::default(); polynomials.len()];
    for b in items(field(p, "roots")) {
        let kind = field(b, "kind").as_str().unwrap_or("");
        let symbol = field(b, "symbol").as_str().unwrap_or("").to_string();
        match kind {
            "isolated-real-point" => {
                // Certified system solutions: the Krawczyk certificate is re-proven before the coordinates are trusted.
                let mut system = Vec::new();
                for e in items(field(b, "equations")) {
                    system.push(out.read(store, e)?);
                }
                let mut bounds = Vec::new();
                for iv in items(field(b, "box")) {
                    let lo = rational_of(store, field(iv, "lo"))?;
                    let hi = rational_of(store, field(iv, "hi"))?;
                    bounds.push(PointBound { lo, hi });
                }
                let symbols = names(field(b, "symbols"));
                certify_point(store, &system, &symbols, &bounds)?;
                for (i, s) in symbols.iter().enumerate() {
                    let node = store.isolated_point(&system, &symbols, &bounds, i)?;
                    out.isolated.insert(s.clone(), node);
                }
                continue;
            }
            "isolated-real-root" => {
                let f = out.read(store, field(b, "expression"))?;
                let lo = rational_of(store, field(b, "lo"))?;
                let hi = rational_of(store, field(b, "hi"))?;
                let sign = certify_isolated(store, f, &symbol, &lo, &hi)?;
                let node = store.isolated(f, &symbol, lo, hi, sign)?;
                out.isolated.insert(symbol, node);
                continue;
            }
            "indexed-real-root" => {
                let own = out.read(store, field(b, "polynomial"))?;
                let bounds = if b.has("lo") && b.has("hi") {
                    let lo = rational_of(store, field(b, "lo"))?;
                    let hi = rational_of(store, field(b, "hi"))?;
                    Some((lo, hi))
                } else {
                    None
                };
                let index = field(b, "index").as_safe_integer().unwrap_or(0) as usize;
                out.indexed.insert(
                    symbol.clone(),
                    IndexedBinder {
                        own,
                        symbol,
                        index,
                        bounds,
                    },
                );
                continue;
            }
            _ => {}
        }
        let place = polynomials.name(b)?;
        // Each polynomial is proven minimal and its roots are isolated once, for all the binders that name it. A real
        // binder needs the real roots alone: the others are never compared with it.
        let known = &mut roots_of[place];
        let list = if kind == "real-algebraic" {
            &mut known.reals
        } else {
            &mut known.all
        };
        if list.is_none() {
            let minimal = minimal_polynomial(&mut store.ctx, polynomials.coefficients(place))?;
            *list = Some(if kind == "real-algebraic" {
                store.roots.real_roots(&mut store.ctx, &minimal)?
            } else {
                store.roots.roots(&mut store.ctx, &minimal)?
            });
        }
        let roots = list.as_deref().unwrap_or(&[]);
        let mut matches: Vec<RootOf> = Vec::new();
        if kind == "real-algebraic" {
            let lo = rational_of(store, field(b, "lo"))?;
            let RootOf::Real(lo) = as_root(&mut store.ctx, &ExactValue::Rational(lo))? else {
                return fail("a bound is not rational");
            };
            let hi = rational_of(store, field(b, "hi"))?;
            let RootOf::Real(hi) = as_root(&mut store.ctx, &ExactValue::Rational(hi))? else {
                return fail("a bound is not rational");
            };
            for r in roots {
                if let RootOf::Real(x) = r
                    && compare_real(&mut store.ctx, &lo, x)? == std::cmp::Ordering::Less
                    && compare_real(&mut store.ctx, x, &hi)? == std::cmp::Ordering::Less
                {
                    matches.push(r.clone());
                }
            }
        } else {
            let re = rational_of(store, field(b, "re"))?;
            let im = rational_of(store, field(b, "im"))?;
            let radius = rational_of(store, field(b, "radius"))?;
            let same = |a: &Rational, c: &Rational| a.num == c.num && a.den == c.den;
            for r in roots {
                let c = store.roots.canonical(&mut store.ctx, r)?.root;
                if let RootOf::Complex(c) = &c
                    && same(&c.re, &re)
                    && same(&c.im, &im)
                    && same(&c.radius, &radius)
                {
                    matches.push(r.clone());
                }
            }
        }
        if matches.len() != 1 {
            return fail("a root binder does not isolate exactly one root");
        }
        let root = Box::new(matches.remove(0));
        let form = if b.has("form") {
            Some(out.read(store, field(b, "form"))?)
        } else {
            None
        };
        out.algebraic.insert(symbol, PointValue::Algebraic { root, form });
    }
    polynomials.finish()?;
    Ok(out)
}

/// The outcome a document reads back to (`ReadEquationOutcome`): the core outcome without its proof.
#[derive(Clone, Debug)]
pub enum ReadOutcome {
    /// Solved, with the set.
    Solved(SolutionSet),
    /// Empty.
    Empty,
    /// Undecided, with the reason.
    Undecided(String),
    /// Unsupported, with the reason.
    Unsupported(String),
    /// An incomplete implementation, with the reason (its owner first, when named).
    IncompleteImplementation(String),
    /// A resource stop.
    Resource(Stop),
}

impl ReadOutcome {
    fn kind(&self) -> &'static str {
        match self {
            ReadOutcome::Solved(_) => "solved",
            ReadOutcome::Empty => "empty",
            ReadOutcome::Undecided(_) => "undecided",
            ReadOutcome::Unsupported(_) => "unsupported",
            ReadOutcome::IncompleteImplementation(_) => "incomplete-implementation",
            ReadOutcome::Resource(_) => "resource",
        }
    }

    fn reason(&self) -> Option<&str> {
        match self {
            ReadOutcome::Undecided(r) | ReadOutcome::Unsupported(r) | ReadOutcome::IncompleteImplementation(r) => {
                Some(r)
            }
            _ => None,
        }
    }
}

fn outcome_reason(o: &EquationOutcome) -> Option<&str> {
    match o {
        EquationOutcome::Undecided(r)
        | EquationOutcome::Unsupported(r)
        | EquationOutcome::IncompleteImplementation(r) => Some(r),
        _ => None,
    }
}

struct Reader {
    binders: RootBinders,
    targets: Vec<String>,
    domain: crate::core::representation::relation::Domain,
}

impl Reader {
    /// A value; an indexed root is a root in `variable` (the single target by default, or a cell's variable).
    fn value(&self, store: &mut ExpressionStore, v: &Json, variable: Option<&str>) -> Res<PointValue> {
        let variable = variable.or(if self.targets.len() == 1 {
            Some(self.targets[0].as_str())
        } else {
            None
        });
        if let Some(s) = field(v, "mathJson").as_str() {
            if let Some(a) = self.binders.algebraic.get(&s.to_string()) {
                return Ok(a.clone());
            }
            if let Some(b) = self.binders.indexed.get(s) {
                let Some(x) = variable else {
                    return fail("an indexed root outside a cell needs a single target");
                };
                return self.binders.indexed_value(store, b, x);
            }
        }
        let id = self.binders.read(store, v)?;
        Ok(match store.node(id) {
            Node::Number(q) => PointValue::Rational(q.clone()),
            _ => PointValue::Expression(id),
        })
    }

    fn condition(&self, store: &mut ExpressionStore, c: &Json) -> Res<Condition> {
        let kind = match field(c, "kind").as_str() {
            Some("nonzero") => ConditionKind::Nonzero,
            Some("positive") => ConditionKind::Positive,
            Some("nonnegative") => ConditionKind::Nonnegative,
            Some("equal") => ConditionKind::Equal,
            Some("not-equal") => ConditionKind::NotEqual,
            Some("in-domain") => ConditionKind::InDomain,
            _ => return fail("an unknown condition"),
        };
        let expr = self.binders.read(store, field(c, "expr"))?;
        Ok(if matches!(kind, ConditionKind::Equal | ConditionKind::NotEqual) {
            let other = self.binders.read(store, field(c, "other"))?;
            Condition::binary(kind, expr, other)
        } else {
            Condition::unary(kind, expr)
        })
    }

    fn conditions(&self, store: &mut ExpressionStore, cs: &Json) -> Res<Vec<Condition>> {
        items(cs).iter().map(|c| self.condition(store, c)).collect()
    }

    fn endpoint(&self, store: &mut ExpressionStore, e: &Json, variable: Option<&str>) -> Res<Endpoint> {
        if field(e, "kind").as_str() == Some("infinity") {
            let sign = field(e, "sign").as_safe_integer().unwrap_or(1) as i8;
            return Ok(Endpoint::Infinity(sign));
        }
        Ok(Endpoint::Value(self.value(store, field(e, "value"), variable)?))
    }

    fn interval(&self, store: &mut ExpressionStore, i: &Json) -> Res<Interval> {
        let lo = self.endpoint(store, field(i, "lo"), None)?;
        let hi = self.endpoint(store, field(i, "hi"), None)?;
        Ok(Interval {
            lo,
            hi,
            lo_closed: field(i, "loClosed").as_bool().unwrap_or(false),
            hi_closed: field(i, "hiClosed").as_bool().unwrap_or(false),
        })
    }

    fn intervals(&self, store: &mut ExpressionStore, is: &Json) -> Res<Vec<Interval>> {
        items(is).iter().map(|i| self.interval(store, i)).collect()
    }

    fn cell(&self, store: &mut ExpressionStore, c: &Json, depth: usize) -> Res<RegionCell> {
        let x = self.targets.get(depth - 1).cloned();
        let lo = self.endpoint(store, field(c, "lo"), x.as_deref())?;
        let hi = self.endpoint(store, field(c, "hi"), x.as_deref())?;
        let children = match c.get("children") {
            Some(k) => Some(
                items(k)
                    .iter()
                    .map(|k| self.cell(store, k, depth + 1))
                    .collect::<Res<Vec<_>>>()?,
            ),
            None => None,
        };
        Ok(RegionCell {
            lo,
            hi,
            lo_closed: field(c, "loClosed").as_bool().unwrap_or(false),
            hi_closed: field(c, "hiClosed").as_bool().unwrap_or(false),
            children,
        })
    }

    /// A point: each coordinate is read in its own variable, so an indexed root in the k-th coordinate is a root in the
    /// k-th variable (W3a task 1: points of systems with parameters).
    fn point(&self, store: &mut ExpressionStore, pt: &Json, variables: &[String]) -> Res<Vec<PointValue>> {
        items(pt)
            .iter()
            .enumerate()
            .map(|(k, v)| self.value(store, v, variables.get(k).map(String::as_str)))
            .collect()
    }

    fn points(&self, store: &mut ExpressionStore, ps: &Json, variables: &[String]) -> Res<Vec<Vec<PointValue>>> {
        items(ps).iter().map(|p| self.point(store, p, variables)).collect()
    }

    fn reads(&self, store: &mut ExpressionStore, vs: &Json) -> Res<Vec<ExprId>> {
        items(vs).iter().map(|v| self.binders.read(store, v)).collect()
    }

    fn set(&self, store: &mut ExpressionStore, s: &Json) -> Res<SolutionSet> {
        let variables = names(field(s, "variables"));
        Ok(match field(s, "kind").as_str().unwrap_or("") {
            "finite" => SolutionSet::Finite {
                points: self.points(store, field(s, "points"), &variables)?,
                variables,
            },
            "cofinite" => SolutionSet::Cofinite {
                except: self.points(store, field(s, "except"), &variables)?,
                variables,
            },
            "intervals" => SolutionSet::Intervals {
                variables,
                intervals: self.intervals(store, field(s, "intervals"))?,
            },
            "union" => SolutionSet::Union(
                items(field(s, "sets"))
                    .iter()
                    .map(|x| self.set(store, x))
                    .collect::<Res<_>>()?,
            ),
            "case-tree" => {
                let mut cases = Vec::new();
                for c in items(field(s, "cases")) {
                    let conditions = self.conditions(store, field(c, "conditions"))?;
                    let set = self.set(store, field(c, "set"))?;
                    cases.push(Case { conditions, set });
                }
                SolutionSet::CaseTree(cases)
            }
            "periodic-set" => {
                let period = self.value(store, field(s, "period"), None)?;
                let components = self.intervals(store, field(s, "components"))?;
                let range = self.interval(store, field(s, "range"))?;
                SolutionSet::PeriodicSet(Box::new(PeriodicSet {
                    variables,
                    period,
                    components,
                    range,
                }))
            }
            "interval-family" => {
                let int = |key: &str| -> Res<Option<rezanova_bigint::BigInt>> {
                    match s.get(key) {
                        None => Ok(None),
                        Some(v) => match v.as_str().and_then(|t| t.parse().ok()) {
                            Some(n) => Ok(Some(n)),
                            None => fail("an interval family bound is not an integer"),
                        },
                    }
                };
                let (from, to) = (int("from")?, int("to")?);
                let lo = self.binders.read(store, field(s, "lo"))?;
                let hi = self.binders.read(store, field(s, "hi"))?;
                SolutionSet::IntervalFamily {
                    variables,
                    parameter: field(s, "parameter").as_str().unwrap_or("").to_string(),
                    from,
                    to,
                    lo,
                    hi,
                    lo_closed: field(s, "loClosed").as_bool().unwrap_or(false),
                    hi_closed: field(s, "hiClosed").as_bool().unwrap_or(false),
                }
            }
            "root-set" => SolutionSet::RootSet {
                variables,
                poly: self.binders.read(store, field(s, "polynomial"))?,
            },
            "periodic" => {
                let values = self.reads(store, field(s, "values"))?;
                let constraints = self.conditions(store, field(s, "constraints"))?;
                SolutionSet::Periodic {
                    variables,
                    values,
                    integer_parameters: names(field(s, "integerParameters")),
                    constraints,
                }
            }
            "parametric" => {
                let values = self.reads(store, field(s, "values"))?;
                let constraints = self.conditions(store, field(s, "constraints"))?;
                SolutionSet::Parametric {
                    variables,
                    values,
                    free_parameters: names(field(s, "freeParameters")),
                    constraints,
                }
            }
            "reduced-form" => {
                let mut relations = Vec::new();
                for r in items(field(s, "relations")) {
                    let Some(op) = field(r, "op").as_str().and_then(Op::from_name) else {
                        return fail("an unknown relation");
                    };
                    let lhs = self.binders.read(store, field(r, "lhs"))?;
                    let rhs = self.binders.read(store, field(r, "rhs"))?;
                    relations.push(Relation { op, lhs, rhs });
                }
                let conditions = self.conditions(store, field(s, "conditions"))?;
                let mut input = ProblemInput::new(self.domain, relations, names(field(s, "targets")));
                input.conditions = conditions;
                SolutionSet::ReducedForm(Box::new(relation_problem(store, input)?))
            }
            "cylindrical" => SolutionSet::Cylindrical {
                variables,
                cells: items(field(s, "cells"))
                    .iter()
                    .map(|c| self.cell(store, c, 1))
                    .collect::<Res<_>>()?,
            },
            "truth" => SolutionSet::Truth(field(s, "value").as_bool().unwrap_or(false)),
            _ => return fail("an unknown set kind"),
        })
    }
}

/// `readEquationOutcome`: the document's outcome as core values (the document is Rust's own, so its shape is not
/// checked again; TypeScript's validator checks it at the boundary).
pub fn read_equation_outcome(store: &mut ExpressionStore, doc: &Json) -> Res<ReadOutcome> {
    let p = field(doc, "primary");
    let binders = read_root_binders(store, doc)?;
    let domain = match field(p, "domain").as_str() {
        Some("complex") => crate::core::representation::relation::Domain::Complex,
        _ => crate::core::representation::relation::Domain::Real,
    };
    let reader = Reader {
        binders,
        targets: names(field(p, "targets")),
        domain,
    };
    let o = field(p, "outcome");
    let reason = || field(o, "reason").as_str().unwrap_or("").to_string();
    Ok(match field(o, "kind").as_str().unwrap_or("") {
        "solved" => ReadOutcome::Solved(reader.set(store, field(o, "set"))?),
        "empty" => ReadOutcome::Empty,
        "undecided" => ReadOutcome::Undecided(reason()),
        "unsupported" => ReadOutcome::Unsupported(reason()),
        "incomplete" => {
            let owner = field(o, "owner").as_str().unwrap_or("");
            ReadOutcome::IncompleteImplementation(if owner == "unassigned" {
                reason()
            } else {
                format!("{owner}: {}", reason())
            })
        }
        "stopped" => match field(o, "stop").as_str() {
            Some("work") => ReadOutcome::Resource(Stop::Work),
            Some("allocation") => ReadOutcome::Resource(Stop::Allocation),
            Some("result-size") => return fail("a result-size stop has no core outcome"),
            _ => return fail("an unknown stop"),
        },
        _ => return fail("an unknown outcome"),
    })
}

/// `readAssumptions`: the document's assumptions, read in `store` (canonical relations).
pub fn read_assumptions(store: &mut ExpressionStore, doc: &Json) -> Res<Vec<Relation>> {
    let assumptions = items(field(field(doc, "primary"), "assumptions"));
    if assumptions.is_empty() {
        return Ok(Vec::new());
    }
    let binders = read_root_binders(store, doc)?;
    let mut out = Vec::new();
    for r in assumptions {
        let Some(op) = field(r, "op").as_str().and_then(Op::from_name) else {
            return fail("an unknown relation");
        };
        let lhs = binders.read(store, field(r, "lhs"))?;
        let rhs = binders.read(store, field(r, "rhs"))?;
        out.push(canonical_relation(store, &Relation { op, lhs, rhs }));
    }
    Ok(out)
}

/// The document must read back to the same outcome: the same kind and reason, or the same set by value; and to the
/// same assumptions (`replayEquationDocument`).
pub fn replay_equation_document(
    store: &mut ExpressionStore,
    problem: &RelationProblem,
    outcome: &EquationOutcome,
    doc: &Json,
    assumptions: &[Relation],
) -> Res<()> {
    let back = read_equation_outcome(store, doc)?;
    let keys = |store: &mut ExpressionStore, rs: &[Relation]| -> String {
        let mut ks: Vec<String> = rs
            .iter()
            .map(|r| relation_key(store, &canonical_relation(store, r)))
            .collect();
        ks.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        ks.join("\u{0}")
    };
    let read = read_assumptions(store, doc)?;
    if keys(store, &read) != keys(store, assumptions) {
        return fail("the document reads back to different assumptions");
    }
    if back.kind() != outcome.kind() {
        return fail("the document reads back to a different outcome");
    }
    match (&back, outcome) {
        (ReadOutcome::Solved(a), EquationOutcome::Solved { set: b, .. }) => {
            let a = normalize_set(store, a, problem.domain)?;
            let b = normalize_set(store, b, problem.domain)?;
            if set_key(store, &a)? != set_key(store, &b)? && !same_set(store, &a, &b)? {
                return fail("the document reads back to a different set");
            }
        }
        _ => {
            if let (Some(x), Some(y)) = (back.reason(), outcome_reason(outcome))
                && x != y
            {
                return fail("the document reads back to a different reason");
            }
            if let (ReadOutcome::Resource(x), EquationOutcome::Resource(y)) = (&back, outcome)
                && x != y
            {
                return fail("the document reads back to a different stop");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use rezanova_contract::json::parse;

    use super::*;
    use crate::core::execution::{Code, Ctx};

    /// A document whose only root binder is cos r₁ − r₁ = 0 between `lo` and `hi`.
    fn isolated_doc(lo: &str, hi: &str) -> Json {
        parse(&format!(
            r#"{{"primary":{{"roots":[{{"kind":"isolated-real-root","symbol":"r_1","expression":{{"mathJson":["Add",["Cos","r_1"],["Multiply",-1,"r_1"]]}},"lo":{{"mathJson":{lo}}},"hi":{{"mathJson":{hi}}}}}]}}}}"#
        ))
        .unwrap()
    }

    /// An isolated binder is read back through its certificate (`certifyIsolated`): the true interval reads as the
    /// isolated zero, and an interval without a sign change is refused.
    #[test]
    fn isolated_binders_are_read_back_through_their_certificate() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let doc = isolated_doc(r#"["Rational",1,2]"#, r#"["Rational",3,4]"#);
        let b = read_root_binders(&mut s, &doc).unwrap();
        let node = b.isolated["r_1"];
        assert!(matches!(s.node(node), Node::Isolated { lo_sign: 1, .. }));
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let forged = isolated_doc("0", r#"["Rational",1,2]"#);
        let e = read_root_binders(&mut s, &forged).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
        assert_eq!(e.reason, "no sign change on the interval");
    }

    /// A document whose only root binder is the certified solution of r₁ − r₂ = 0, r₁² + r₂² − 2 = 0 in the box
    /// [`lo`, `hi`]² (W0C-1 PORT4).
    fn point_doc(lo: &str, hi: &str) -> Json {
        let side = format!(r#"{{"lo":{{"mathJson":{lo}}},"hi":{{"mathJson":{hi}}}}}"#);
        parse(&format!(
            r#"{{"primary":{{"roots":[{{"kind":"isolated-real-point","symbols":["r_1","r_2"],"equations":[{{"mathJson":["Add","r_1",["Multiply",-1,"r_2"]]}},{{"mathJson":["Add",["Power","r_1",2],["Power","r_2",2],-2]}}],"box":[{side},{side}]}}]}}}}"#
        ))
        .unwrap()
    }

    /// A certified system point is read back through its certificate (`certifyPoint`): the box around (1, 1) reads as
    /// the point's two coordinates, and a box holding no solution is refused.
    #[test]
    fn certified_points_are_read_back_through_their_certificate() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let doc = point_doc(r#"["Rational",9,10]"#, r#"["Rational",11,10]"#);
        let b = read_root_binders(&mut s, &doc).unwrap();
        for (symbol, index) in [("r_1", 0), ("r_2", 1)] {
            assert!(matches!(s.node(b.isolated[symbol]), Node::IsolatedPoint { index: i, .. } if *i == index));
        }
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let forged = point_doc(r#"["Rational",-1,2]"#, r#"["Rational",-1,4]"#);
        let e = read_root_binders(&mut s, &forged).unwrap_err();
        assert_eq!(e.code, Code::VerificationFailed, "{e:?}");
        assert_eq!(
            e.reason,
            "the Krawczyk test does not prove exactly one solution in the box"
        );
    }

    /// W3a task 1: a numbered root in a point of several unknowns is a root in its own coordinate's variable (it was
    /// refused as "an indexed root outside a cell needs a single target", as for xy = a, x² + y² = b).
    #[test]
    fn a_numbered_root_in_a_point_is_a_root_in_its_coordinate() {
        for (point, variable, at) in [
            (r#"[{"mathJson":"r_1"},{"mathJson":0}]"#, "x", 0),
            (r#"[{"mathJson":0},{"mathJson":"r_1"}]"#, "y", 1),
        ] {
            let mut s = ExpressionStore::new(Ctx::unbounded());
            let doc = parse(&format!(
                r#"{{"primary":{{"domain":"real","targets":["x","y"],"roots":[{{"kind":"indexed-real-root","symbol":"r_1","polynomial":{{"mathJson":["Add",["Power","r_1",2],["Multiply",-1,"a"]]}},"index":1}}],"outcome":{{"kind":"solved","set":{{"kind":"finite","variables":["x","y"],"points":[{point}]}}}}}}}}"#
            ))
            .unwrap();
            let Ok(ReadOutcome::Solved(SolutionSet::Finite { points, .. })) = read_equation_outcome(&mut s, &doc)
            else {
                panic!("the point is not read");
            };
            let PointValue::Root(r) = &points[0][at] else {
                panic!("not a numbered root: {:?}", points[0][at]);
            };
            assert_eq!((r.variable.as_str(), r.index), (variable, 1));
            assert_eq!(
                s.free_symbols(&[r.poly]).unwrap().into_iter().collect::<Vec<_>>(),
                vec!["a".to_string(), variable.to_string()]
            );
        }
    }

    /// The `unconfirmed` set kind is deleted (W1a): a document carrying it is an unknown set kind.
    #[test]
    fn the_deleted_unconfirmed_kind_is_refused() {
        let mut s = ExpressionStore::new(Ctx::unbounded());
        let doc = parse(
            r#"{"primary":{"domain":"real","targets":["x"],"roots":[],"outcome":{"kind":"solved","set":{"kind":"unconfirmed","variables":["x"],"candidates":[{"point":[{"mathJson":2}],"derivations":["a candidate"]}]}}}}"#,
        )
        .unwrap();
        let Err(e) = read_equation_outcome(&mut s, &doc) else {
            panic!("an unconfirmed set is read");
        };
        assert_eq!(e.reason, "an unknown set kind");
    }
}
